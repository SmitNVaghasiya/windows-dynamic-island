//! Fork: the panel's app list, closing an app, and the saved readings.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;

use serde::Serialize;
use serde_json::Value;
use tauri::Manager;

use super::apps::{self, App, ProcId, Reader};
use super::usage_log::{self, Recorder};
use super::{Ctx, ID, Sample, endtask};
use crate::providers::screentime;
use crate::settings::{self, Settings};

/// Both also in `src/modules/monitor/settings.ts`, with the same defaults.
const LOG_KEY: &str = "monitor.log";
const DAYS_KEY: &str = "monitor.logDays";
const KEEP_DAYS: u64 = 90;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Row {
    id: String,
    name: String,
    cpu: f64,
    gpu: f64,
    memory: u64,
    io: f64,
    can_end: bool,
    window: bool,
}

#[derive(Default)]
pub struct Tasks {
    /// For the panel's list, while it's open.
    reader: Mutex<Reader>,
    /// The last second's GPU share by pid.
    gpu: Mutex<HashMap<u32, f64>>,
    /// The processes of the apps asked to close, by the app's id.
    closing: Mutex<HashMap<String, Vec<ProcId>>>,
}

impl Tasks {
    pub fn set_gpu(&self, gpu: HashMap<u32, f64>) {
        *self.gpu.lock().unwrap() = gpu;
    }

    /// The panel closed: the next list measures afresh.
    pub fn closed(&self) {
        *self.reader.lock().unwrap() = Reader::default();
        self.closing.lock().unwrap().clear();
    }

    pub fn action(&self, ctx: &Ctx, action: &str, payload: &Value) -> Result<Value, String> {
        let id = payload.as_str().unwrap_or_default();
        match action {
            "apps" => {
                let gpu = self.gpu.lock().unwrap().clone();
                let apps = self.reader.lock().unwrap().read(&gpu, cores());
                let rows: Vec<Row> = apps.iter().map(row).collect();
                serde_json::to_value(rows).map_err(|e| e.to_string())
            }
            // How many windows were asked to close.
            "close" => {
                let app = endable(id).ok_or("notAllowed")?;
                self.closing
                    .lock()
                    .unwrap()
                    .insert(id.to_string(), app.procs.clone());
                Ok(endtask::ask_to_close(&app.procs)?.into())
            }
            "running" => Ok(self
                .closing
                .lock()
                .unwrap()
                .get(id)
                .is_some_and(|procs| !apps::alive(procs).is_empty())
                .into()),
            "force" => {
                // What was asked to close, even if the program itself is gone
                // by now, and what it has started since.
                let mut procs = self
                    .closing
                    .lock()
                    .unwrap()
                    .get(id)
                    .cloned()
                    .unwrap_or_default();
                if let Some(app) = endable(id) {
                    for p in app.procs {
                        if !procs.contains(&p) {
                            procs.push(p);
                        }
                    }
                }
                if procs.is_empty() {
                    return Err("notAllowed".into());
                }
                procs.retain(|p| p.pid != std::process::id());
                endtask::force(&procs)?;
                Ok(Value::Null)
            }
            "openLog" => {
                let dir = log_dir(ctx).ok_or("no data folder")?;
                std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
                settings::open_url(&dir.to_string_lossy());
                Ok(Value::Null)
            }
            _ => Err(format!("{ID}: unknown action '{action}'")),
        }
    }

    /// Called every second; writes a line a minute.
    pub fn record(
        &self,
        ctx: &Ctx,
        recorder: &mut Recorder,
        sample: Sample,
        gpu: &HashMap<u32, f64>,
        cores: usize,
    ) {
        if !ctx.setting(LOG_KEY, true) {
            *recorder = Recorder::default();
            return;
        }
        let Some((samples, apps)) = recorder.add(sample, gpu, cores) else {
            return;
        };
        let Some(dir) = log_dir(ctx) else { return };
        let named: Vec<(String, &App)> = apps
            .iter()
            .map(|app| (app.name(), app))
            .filter(|(name, app)| !screentime::is_private(ctx.hub.app(), &app.image, name))
            .collect();
        let keep = ctx
            .hub
            .app()
            .state::<Settings>()
            .get(DAYS_KEY)
            .and_then(|v| v.as_u64())
            .unwrap_or(KEEP_DAYS);
        if let Err(e) = usage_log::append(&dir, &usage_log::line(&samples, &named), keep) {
            log::warn!("{ID}: couldn't save the readings: {e}");
        }
    }
}

fn row(app: &App) -> Row {
    Row {
        id: app.root.key(),
        name: app.name(),
        cpu: app.cpu,
        gpu: app.gpu,
        memory: app.memory,
        io: app.io,
        can_end: app.can_end,
        window: app.window,
    }
}

fn cores() -> usize {
    std::thread::available_parallelism().map_or(1, |n| n.get())
}

/// The app with this id in a list read now, if it may be ended: the UI's word
/// isn't taken for either.
fn endable(id: &str) -> Option<App> {
    Reader::default()
        .read(&HashMap::new(), 1)
        .into_iter()
        .find(|app| app.can_end && app.root.key() == id)
}

fn log_dir(ctx: &Ctx) -> Option<PathBuf> {
    Some(ctx.hub.app().path().app_data_dir().ok()?.join("usage-log"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_apps_that_may_be_ended_are_found() {
        // This test process is "our own app" to the list.
        let apps = Reader::default().read(&HashMap::new(), 1);
        let own = apps
            .iter()
            .find(|a| a.procs.iter().any(|p| p.pid == std::process::id()))
            .unwrap();
        assert!(endable(&own.root.key()).is_none());
        assert!(endable("4:1").is_none());
    }
}
