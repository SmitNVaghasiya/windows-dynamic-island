//! Fork: the readings kept on disk, one line a minute in a file per day
//! (`usage-log/2026-12-25.jsonl`): averages of the minute and the apps that
//! used the most. Names only, and none of the apps screen time never records.

use std::collections::{HashMap, HashSet};
use std::io::Write;
use std::path::Path;
use std::time::{Duration, Instant};

use chrono::{Local, NaiveDate};
use serde_json::{Value, json};

use super::apps::{App, Reader};
use super::{Sample, round};

const TOP: usize = 5;
const MIB: f64 = 1024.0 * 1024.0;
const KIB: f64 = 1024.0;
const EVERY: Duration = Duration::from_secs(60);

/// Collects a minute of samples; the apps are read only once per line, so
/// their CPU and disk use is the minute's average.
#[derive(Default)]
pub struct Recorder {
    since: Option<Instant>,
    reader: Reader,
    samples: Vec<Sample>,
    /// Summed percent by pid.
    gpu: HashMap<u32, f64>,
}

impl Recorder {
    /// Takes a second's sample; returns the minute once it's full, as the
    /// samples and the apps.
    pub fn add(
        &mut self,
        sample: Sample,
        gpu: &HashMap<u32, f64>,
        cores: usize,
    ) -> Option<(Vec<Sample>, Vec<App>)> {
        let Some(since) = self.since else {
            // The point the first minute's use is counted from.
            self.reader.read(&HashMap::new(), cores);
            self.since = Some(Instant::now());
            return None;
        };
        self.samples.push(sample);
        for (pid, share) in gpu {
            *self.gpu.entry(*pid).or_default() += share;
        }
        if since.elapsed() < EVERY {
            return None;
        }
        self.since = Some(Instant::now());
        let samples = std::mem::take(&mut self.samples);
        let mut gpu = std::mem::take(&mut self.gpu);
        gpu.values_mut()
            .for_each(|share| *share /= samples.len() as f64);
        let apps = self.reader.read(&gpu, cores);
        Some((samples, apps))
    }
}

/// The average of the samples that have a value.
fn average(samples: &[Sample], of: impl Fn(&Sample) -> Option<f64>) -> Option<f64> {
    let values: Vec<f64> = samples.iter().filter_map(of).collect();
    (!values.is_empty()).then(|| values.iter().sum::<f64>() / values.len() as f64)
}

pub fn line(samples: &[Sample], apps: &[(String, &App)]) -> Value {
    let whole = |v: Option<f64>, unit: f64| v.map(|v| (v / unit).round() as u64);
    json!({
        "time": Local::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, false),
        "cpu": average(samples, |s| s.cpu.map(f64::from)).map(round),
        "gpu": average(samples, |s| s.gpu.map(f64::from)).map(round),
        "memMB": whole(average(samples, |s| s.memory.map(|m| m.0 as f64)), MIB),
        "downKB": whole(average(samples, |s| s.down), KIB),
        "upKB": whole(average(samples, |s| s.up), KIB),
        "diskKB": whole(average(samples, |s| s.disk), KIB),
        "apps": top(apps).into_iter().map(|(name, app)| json!({
            "name": name,
            "cpu": round(app.cpu),
            "gpu": round(app.gpu),
            "memMB": whole(Some(app.memory as f64), MIB),
            "ioKB": whole(Some(app.io), KIB),
        })).collect::<Vec<_>>(),
    })
}

/// The apps using the most CPU, then those using the most memory.
fn top<'a>(apps: &'a [(String, &'a App)]) -> Vec<&'a (String, &'a App)> {
    let mut by_cpu: Vec<_> = apps.iter().collect();
    by_cpu.sort_by(|a, b| b.1.cpu.total_cmp(&a.1.cpu));
    let mut by_memory: Vec<_> = apps.iter().collect();
    by_memory.sort_by_key(|a| std::cmp::Reverse(a.1.memory));
    let mut seen = HashSet::new();
    by_cpu
        .into_iter()
        .take(TOP)
        .chain(by_memory.into_iter().take(TOP))
        .filter(|a| seen.insert(a.1.root))
        .collect()
}

/// Adds the line; a new day's first one also deletes the files older than
/// `keep_days` (0: none).
pub fn append(dir: &Path, line: &Value, keep_days: u64) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    let today = Local::now().date_naive();
    let path = dir.join(format!("{today}.jsonl"));
    if !path.exists() && keep_days > 0 {
        prune(dir, today, keep_days);
    }
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)?
        .write_all(format!("{line}\n").as_bytes())
}

/// By the date in the name; any other file is left alone.
fn prune(dir: &Path, today: NaiveDate, keep_days: u64) {
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        let old = path.extension().is_some_and(|e| e == "jsonl")
            && path
                .file_stem()
                .and_then(|s| s.to_str())
                .and_then(|s| s.parse::<NaiveDate>().ok())
                .is_some_and(|day| (today - day).num_days() > keep_days as i64);
        if old {
            let _ = std::fs::remove_file(path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::apps::ProcId;
    use super::*;

    fn app(pid: u32, cpu: f64, memory: u64) -> App {
        App {
            root: ProcId { pid, started: 1 },
            procs: vec![],
            image: String::new(),
            exe: None,
            cpu,
            gpu: 0.0,
            memory,
            io: 0.0,
            can_end: true,
            window: true,
        }
    }

    #[test]
    fn a_line_has_the_averages_and_the_top_apps_once() {
        let samples = [
            Sample {
                cpu: Some(10.0),
                ..Default::default()
            },
            Sample {
                cpu: Some(20.0),
                ..Default::default()
            },
        ];
        let apps: Vec<App> = (0..20)
            .map(|i| app(i, i.into(), (100 - u64::from(i)) << 20))
            .collect();
        let named: Vec<_> = apps.iter().map(|a| (a.root.pid.to_string(), a)).collect();
        let line = line(&samples, &named);
        assert_eq!(line["cpu"], 15.0);
        assert_eq!(line["gpu"], Value::Null);
        assert_eq!(line["apps"].as_array().unwrap().len(), 10);
        assert_eq!(line["apps"][0]["name"], "19");
        assert_eq!(top(&named[..3]).len(), 3);
    }

    #[test]
    fn only_old_day_files_are_deleted() {
        let dir = std::env::temp_dir().join(format!("island-usage-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        for name in ["2026-01-01.jsonl", "2026-12-20.jsonl", "notes.jsonl"] {
            std::fs::write(dir.join(name), "").unwrap();
        }
        prune(&dir, "2026-12-25".parse().unwrap(), 90);
        assert!(!dir.join("2026-01-01.jsonl").exists());
        assert!(dir.join("2026-12-20.jsonl").exists() && dir.join("notes.jsonl").exists());
        let _ = std::fs::remove_dir_all(dir);
    }
}
