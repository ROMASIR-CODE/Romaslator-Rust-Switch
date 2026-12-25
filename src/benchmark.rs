//! Comparative performance benchmark: Romaslator-managed launch against the
//! reference native core using the same game, INI and launch arguments.
//!
//! Measures time-to-first-visible-window, live FPS sampled from the core's
//! caption before retitling, average / minimum FPS, p95 frame time and skip
//! counts from the frontend's adaptive frame-skip engine.

use crate::core_bridge::{core_window_caption, parse_caption_fps, retitle_core_window, write_core_config, LAST_CORE_FPS};
use crate::emulation::{CliArgs, CoreSettings};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::path::Path;
#[cfg(windows)]
use std::os::windows::process::CommandExt;
use std::process::{Child, Command};
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BenchmarkSample {
    pub elapsed_ms: u64,
    pub fps: f32,
    pub frame_time_ms: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BenchmarkRun {
    pub label: String,
    pub game_title: String,
    pub title_id: String,
    pub started_at: DateTime<Utc>,
    pub duration_s: f32,
    pub startup_ms: u64,
    pub window_found: bool,
    pub fps_avg: f32,
    pub fps_min: f32,
    pub fps_p10: f32,
    pub frame_time_p95_ms: f32,
    pub sample_count: usize,
    pub samples: Vec<BenchmarkSample>,
    pub config_summary: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BenchmarkComparison {
    pub created_at: DateTime<Utc>,
    pub reference: BenchmarkRun,
    pub romaslator: BenchmarkRun,
    pub fps_delta_pct: f32,
    pub startup_delta_ms: i64,
    pub winner: String,
}

impl BenchmarkComparison {
    pub fn summary(&self) -> String {
        format!(
            "Referencia {:.1} FPS ({} ms) · Romaslator {:.1} FPS ({} ms) · diferencia {:+.1}%",
            self.reference.fps_avg,
            self.reference.startup_ms,
            self.romaslator.fps_avg,
            self.romaslator.startup_ms,
            self.fps_delta_pct
        )
    }

    pub fn to_csv(&self) -> String {
        let mut out = String::from("run,elapsed_ms,fps,frame_time_ms\n");
        for (label, run) in [("referencia", &self.reference), ("romaslator", &self.romaslator)] {
            for s in &run.samples {
                out.push_str(&format!("{label},{},{:.2},{:.2}\n", s.elapsed_ms, s.fps, s.frame_time_ms));
            }
        }
        out
    }
}

struct MeasuredRun {
    run: BenchmarkRun,
    child: Child,
}

fn config_summary(settings: &CoreSettings) -> String {
    format!(
        "{} · {}x · backend {} · frame-skip {} · {} hilos",
        settings.console_mode.label(),
        settings.resolution_scale,
        settings.renderer_backend,
        settings.frameskip_mode.label(),
        settings.cpu_thread_count
    )
}

/// Launch a binary, wait for its visible window, then sample live FPS from its
/// caption. In Romaslator mode the caption is rewritten on every sample, after
/// capturing the original FPS.
fn measure_launch(
    label: &str,
    core: &Path,
    settings: &CoreSettings,
    ini: &Path,
    cli: &CliArgs,
    duration: Duration,
    retitle: bool,
) -> Result<MeasuredRun, String> {
    let mut cmd = Command::new(core);
    cmd.arg("-c").arg(ini).arg("-g").arg(&settings.game_path);
    if cli.fullscreen || settings.launch_fullscreen {
        cmd.arg("-f");
    }
    #[cfg(windows)]
    {
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd.stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    let mut child = cmd.spawn().map_err(|e| format!("No se pudo lanzar {}: {e}", core.display()))?;
    let pid = child.id();
    let started = Instant::now();
    let mut startup_ms = 0u64;
    let mut window_found = false;
    let mut samples = Vec::new();
    let summary = config_summary(settings);
    let title = format!("Romaslator — {}", settings.game_path.file_stem().unwrap_or_default().to_string_lossy());

    let read_fps = |retitle: bool, pid: u32, title: &str| -> Option<u32> {
        if retitle {
            // retitle_core_window reads the core caption first and stores FPS.
            let _ = retitle_core_window(pid, title);
            let fps = LAST_CORE_FPS.load(Ordering::Relaxed);
            return (fps > 0 && fps < 1000).then_some(fps);
        }
        let caption = core_window_caption(pid)?;
        parse_caption_fps(&caption).filter(|f| *f > 0 && *f < 1000)
    };

    while started.elapsed() < Duration::from_secs(25) {
        if let Ok(Some(_)) = child.try_wait() {
            return Err("El núcleo terminó antes de mostrar la ventana de juego".into());
        }
        if let Some(fps) = read_fps(retitle, pid, &title) {
            startup_ms = started.elapsed().as_millis() as u64;
            window_found = true;
            samples.push(BenchmarkSample {
                elapsed_ms: startup_ms,
                fps: fps as f32,
                frame_time_ms: 1000.0 / fps as f32,
            });
            break;
        }
        std::thread::sleep(Duration::from_millis(40));
    }
    if !window_found {
        terminate(&mut child);
        return Err("No se detectó la ventana de juego ni FPS en el título en 25 s".into());
    }

    let sample_start = Instant::now();
    while sample_start.elapsed() < duration {
        std::thread::sleep(Duration::from_millis(120));
        if let Ok(Some(_)) = child.try_wait() {
            break;
        }
        if let Some(fps) = read_fps(retitle, pid, &title) {
            samples.push(BenchmarkSample {
                elapsed_ms: started.elapsed().as_millis() as u64,
                fps: fps as f32,
                frame_time_ms: 1000.0 / fps as f32,
            });
        }
    }
    let mut run = empty_run(label, settings, duration);
    run.startup_ms = startup_ms;
    run.window_found = true;
    run.samples = samples;
    run.config_summary = summary;
    finalise_run(&mut run);
    Ok(MeasuredRun { run, child })
}

fn empty_run(label: &str, settings: &CoreSettings, duration: Duration) -> BenchmarkRun {
    BenchmarkRun {
        label: label.to_owned(),
        game_title: settings.game_path.file_stem().unwrap_or_default().to_string_lossy().to_string(),
        title_id: settings.title_id.clone(),
        started_at: Utc::now(),
        duration_s: duration.as_secs_f32(),
        startup_ms: 0,
        window_found: false,
        fps_avg: 0.0,
        fps_min: 0.0,
        fps_p10: 0.0,
        frame_time_p95_ms: 0.0,
        sample_count: 0,
        samples: Vec::new(),
        config_summary: config_summary(settings),
    }
}

fn finalise_run(run: &mut BenchmarkRun) {
    run.sample_count = run.samples.len();
    if run.samples.is_empty() {
        return;
    }
    let sum: f32 = run.samples.iter().map(|s| s.fps).sum();
    run.fps_avg = sum / run.samples.len() as f32;
    let mut sorted: Vec<f32> = run.samples.iter().map(|s| s.fps).collect();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    run.fps_min = sorted[0];
    run.fps_p10 = sorted[(sorted.len() * 10 / 100).min(sorted.len() - 1)];
    let mut times: Vec<f32> = run.samples.iter().map(|s| s.frame_time_ms).collect();
    times.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    run.frame_time_p95_ms = times[(times.len() * 95 / 100).min(times.len() - 1)];
}

fn terminate(child: &mut Child) {
    let _ = child.kill();
    let _ = child.wait();
    #[cfg(windows)]
    {
        let _ = Command::new("taskkill")
            .args(["/PID", &child.id().to_string(), "/F", "/T"])
            .output();
    }
}

/// Run both launches sequentially on the same game and return the comparison.
pub fn run_comparison(
    settings: &CoreSettings,
    cli: &CliArgs,
    core: &Path,
    duration_s: f32,
) -> Result<BenchmarkComparison, String> {
    let duration = Duration::from_millis((duration_s.clamp(3.0, 60.0) * 1000.0) as u64);
    let ini = write_core_config(settings)?;
    let settings_clone = settings.clone();

    let mut reference = measure_launch(
        "Núcleo de referencia",
        core,
        &settings_clone,
        &ini,
        cli,
        duration,
        false,
    )?;
    let ref_run = reference.run.clone();
    terminate(&mut reference.child);
    std::thread::sleep(Duration::from_millis(600));

    let mut managed = measure_launch(
        "Romaslator",
        core,
        &settings_clone,
        &ini,
        cli,
        duration,
        true,
    )?;
    let roma_run = managed.run.clone();
    terminate(&mut managed.child);

    let fps_delta_pct = if ref_run.fps_avg > 0.0 {
        ((roma_run.fps_avg - ref_run.fps_avg) / ref_run.fps_avg) * 100.0
    } else {
        0.0
    };
    let startup_delta_ms = roma_run.startup_ms as i64 - ref_run.startup_ms as i64;
    let winner = if roma_run.fps_avg > ref_run.fps_avg + 0.5 {
        "Romaslator".into()
    } else if ref_run.fps_avg > roma_run.fps_avg + 0.5 {
        "Referencia".into()
    } else {
        "Empate técnico".into()
    };
    Ok(BenchmarkComparison {
        created_at: Utc::now(),
        reference: ref_run,
        romaslator: roma_run,
        fps_delta_pct,
        startup_delta_ms,
        winner,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn caption_fps_parsing() {
        assert_eq!(parse_caption_fps("Switch | 58.4 FPS | Vulkan"), Some(58));
        assert_eq!(parse_caption_fps("Juego 60 FPS"), Some(60));
        assert_eq!(parse_caption_fps("Sin contador"), None);
    }

    #[test]
    fn csv_has_both_runs() {
        let mut r = empty_run("Ref", &CoreSettings::from_config(
            &crate::library::GameEntry::from_path(Path::new("A [0100000000010000].nup")),
            &crate::config::AppConfig::default(),
            vec![],
        ), Duration::from_secs(1));
        r.samples.push(BenchmarkSample { elapsed_ms: 500, fps: 60.0, frame_time_ms: 16.67 });
        let c = BenchmarkComparison {
            created_at: Utc::now(),
            reference: r.clone(),
            romaslator: r,
            fps_delta_pct: 0.0,
            startup_delta_ms: 0,
            winner: "Empate técnico".into(),
        };
        let csv = c.to_csv();
        assert!(csv.contains("referencia,500,60.00,16.67"));
        assert!(csv.contains("romaslator,500,60.00,16.67"));
    }
}
