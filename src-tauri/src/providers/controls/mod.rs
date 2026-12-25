//! Quick Controls: volume per app, the output device, the microphone and
//! screen brightness. Read only while the panel is open.
//!
//! Sound and brightness each have a thread: asking a monitor can take seconds,
//! and the rest of the panel shouldn't wait for it.

mod audio;
mod display;

use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use serde::Serialize;
use serde_json::Value;
use tauri::Manager;
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};

use self::audio::{AppVolume, Audio, Output, Watch};
use self::display::{Display, Screen};
use super::Provider;
use crate::hub::Hub;

pub const ID: &str = "controls";
/// Several changes in a row (a drag) are read once.
const SETTLE: Duration = Duration::from_millis(50);
/// How often brightness changes made elsewhere are collected from WMI.
const COLLECT: Duration = Duration::from_millis(400);

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Volume {
    level: f32,
    muted: bool,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
struct State {
    volume: Option<Volume>,
    /// Whether the microphone is muted; `None` without one.
    mic_muted: Option<bool>,
    outputs: Vec<Output>,
    can_switch: bool,
    apps: Vec<AppVolume>,
    screens: Vec<Screen>,
}

#[derive(Clone)]
enum Sound {
    Watch(bool),
    Changed,
    Volume(Option<f32>, Option<bool>),
    App(String, Option<f32>, Option<bool>),
    Output(String),
    Mic(bool),
}

enum Light {
    Watch(bool),
    Set(String, f32),
}

struct Ctx {
    hub: Arc<Hub>,
    state: Mutex<State>,
}

impl Ctx {
    fn update(&self, change: impl FnOnce(&mut State)) {
        let mut state = self.state.lock().unwrap();
        change(&mut state);
        self.hub.publish(ID, &*state);
    }
}

fn sound(ctx: Arc<Ctx>, tx: Sender<Sound>, inbox: Receiver<Sound>) {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }
    let mut audio: Option<Audio> = None;
    let mut watch: Option<Watch> = None;
    let mut watching = false;
    let mut switch_failed = false;
    while let Ok(first) = inbox.recv() {
        std::thread::sleep(SETTLE);
        if audio.is_none() {
            audio = Audio::new()
                .inspect_err(|e| log::debug!("controls: no audio: {e}"))
                .ok();
        }
        for message in std::iter::once(first).chain(inbox.try_iter()) {
            if let Sound::Watch(on) = message {
                watching = on;
                continue;
            }
            let Some(audio) = &audio else { continue };
            let done = match message {
                Sound::Volume(level, muted) => audio.set_volume(level, muted),
                Sound::App(key, level, muted) => audio.set_app(&key, level, muted),
                Sound::Mic(muted) => audio.set_mic_mute(muted),
                Sound::Output(id) => {
                    audio::set_default_output(&id).inspect_err(|_| switch_failed = true)
                }
                Sound::Watch(_) | Sound::Changed => Ok(()),
            };
            if let Err(e) = done {
                log::warn!("controls: {e}");
            }
        }
        // Registered again from scratch: devices and sessions come and go.
        watch = None;
        let Some(audio) = audio.as_ref().filter(|_| watching) else {
            continue;
        };
        watch = Watch::new(audio, tx.clone(), Sound::Changed)
            .inspect_err(|e| log::debug!("controls: no audio events: {e}"))
            .ok();
        let volume = audio.volume().map(|(level, muted)| Volume { level, muted });
        let (mic_muted, outputs, apps) = (audio.mic_muted(), audio.outputs(), audio.apps());
        let can_switch = !switch_failed && audio::can_switch_output();
        ctx.update(|state| {
            state.volume = volume;
            state.mic_muted = mic_muted;
            state.outputs = outputs;
            state.apps = apps;
            state.can_switch = can_switch;
        });
    }
    drop(watch);
}

fn light(ctx: Arc<Ctx>, inbox: Receiver<Light>) {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }
    let mut display = Display::default();
    loop {
        let message = if display.listening() {
            inbox.recv_timeout(COLLECT)
        } else {
            inbox.recv().map_err(|_| RecvTimeoutError::Disconnected)
        };
        let first = match message {
            Ok(m) => Some(m),
            Err(RecvTimeoutError::Timeout) => None,
            Err(RecvTimeoutError::Disconnected) => return,
        };
        // Monitors are slow: of a drag's steps, only the newest is sent.
        let mut levels: Vec<(String, f32)> = Vec::new();
        for message in first.into_iter().chain(inbox.try_iter()) {
            match message {
                Light::Watch(true) => {
                    let Ok(dir) = ctx.hub.app().path().app_data_dir() else {
                        continue;
                    };
                    display.open(dir.join("monitors.json"), |screens| {
                        ctx.update(|state| state.screens = screens);
                    });
                }
                Light::Watch(false) => display.close(),
                Light::Set(id, level) => {
                    levels.retain(|(other, _)| *other != id);
                    levels.push((id, level));
                }
            }
        }
        let set = !levels.is_empty();
        for (id, level) in levels {
            display.set(&id, level);
        }
        if display.changed() || set {
            let screens = display.screens();
            ctx.update(|state| state.screens = screens);
        }
    }
}

#[derive(Default)]
pub struct ControlsProvider {
    threads: OnceLock<(Sender<Sound>, Sender<Light>)>,
}

/// A level from the UI, kept within 0..=1.
fn level(payload: &Value) -> Option<f32> {
    payload["level"].as_f64().map(|l| l.clamp(0.0, 1.0) as f32)
}

impl Provider for ControlsProvider {
    fn id(&self) -> &'static str {
        ID
    }

    fn start(self: Arc<Self>, hub: Arc<Hub>) {
        let ctx = Arc::new(Ctx {
            hub,
            state: Mutex::default(),
        });
        let (sounds, sound_inbox) = mpsc::channel();
        let (lights, light_inbox) = mpsc::channel();
        // Both sleep until the panel is opened.
        let (c, tx) = (ctx.clone(), sounds.clone());
        std::thread::spawn(move || sound(c, tx, sound_inbox));
        std::thread::spawn(move || light(ctx, light_inbox));
        let _ = self.threads.set((sounds, lights));
    }

    fn action(&self, action: &str, payload: Value) -> Result<Value, String> {
        let (sounds, lights) = self.threads.get().ok_or("controls not started")?;
        let text = |key: &str| {
            payload[key]
                .as_str()
                .map(str::to_string)
                .ok_or_else(|| format!("{ID}: {action} needs '{key}'"))
        };
        let muted = payload["muted"].as_bool();
        let stopped = |_| "controls stopped".to_string();
        match action {
            "watch" => {
                let on = payload.as_bool().unwrap_or(false);
                sounds.send(Sound::Watch(on)).map_err(stopped)?;
                lights
                    .send(Light::Watch(on))
                    .map_err(|_| "controls stopped")?;
            }
            "volume" => sounds
                .send(Sound::Volume(level(&payload), muted))
                .map_err(stopped)?,
            "app" => sounds
                .send(Sound::App(text("key")?, level(&payload), muted))
                .map_err(stopped)?,
            "output" => sounds.send(Sound::Output(text("id")?)).map_err(stopped)?,
            "mic" => sounds
                .send(Sound::Mic(muted.ok_or("controls: mic needs 'muted'")?))
                .map_err(stopped)?,
            "brightness" => {
                let level = level(&payload).ok_or("controls: brightness needs 'level'")?;
                lights
                    .send(Light::Set(text("id")?, level))
                    .map_err(|_| "controls stopped")?;
            }
            _ => return Err(format!("{ID}: unknown action '{action}'")),
        }
        Ok(Value::Null)
    }
}
