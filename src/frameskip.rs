//! Generic, game-agnostic adaptive frame skipping.
//!
//! Measures real frame delivery time, estimates a smoothed frame budget and
//! present/skip cadence without any per-game tables, and compensates delta time
//! on presented frames so skipped frames do not slow down game simulation.

use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FrameSkipMode {
    Off,
    Manual,
    Auto,
    AutoAggressive,
    Eco,
}

impl FrameSkipMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "Desactivado",
            Self::Manual => "Manual",
            Self::Auto => "Auto global (adaptativo)",
            Self::AutoAggressive => "Auto agresivo",
            Self::Eco => "Eco (bajo consumo)",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FrameSkipConfig {
    pub enabled: bool,
    pub mode: FrameSkipMode,
    pub target_fps: u32,
    pub min_fps_floor: u32,
    pub manual_skip: u32,
    pub max_skip: u32,
    pub hysteresis_ms: f32,
    pub sample_window: usize,
    pub consecutive_slow: u32,
    pub consecutive_fast: u32,
    pub delta_compensation: bool,
    pub learn_per_game: bool,
    pub spike_boost: bool,
    pub spike_percentile: f32,
    pub input_latency_guard: bool,
}

impl Default for FrameSkipConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            mode: FrameSkipMode::Auto,
            target_fps: 60,
            min_fps_floor: 25,
            manual_skip: 1,
            max_skip: 6,
            hysteresis_ms: 1.2,
            sample_window: 90,
            consecutive_slow: 4,
            consecutive_fast: 16,
            delta_compensation: true,
            learn_per_game: true,
            spike_boost: true,
            spike_percentile: 0.95,
            input_latency_guard: true,
        }
    }
}

impl FrameSkipConfig {
    pub fn effective_max_skip(&self) -> u32 {
        let floor = self.min_fps_floor.clamp(10, self.target_fps.max(10));
        let by_floor = (self.target_fps / floor).saturating_sub(1);
        self.max_skip.min(by_floor).min(12)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FrameDecision {
    pub present: bool,
    pub skip_count: u32,
    pub dt_ms: f32,
    pub frame_time_ema_ms: f32,
    pub p95_ms: f32,
    pub estimated_fps: f32,
    pub reason: &'static str,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LearnedProfile {
    pub avg_skip: f32,
    pub avg_frame_ms: f32,
    pub frames: u64,
    pub last_seen: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone)]
pub struct AdaptiveFrameSkip {
    samples: VecDeque<f32>,
    ema_ms: f32,
    p95_ms: f32,
    skip_count: u32,
    slow_streak: u32,
    fast_streak: u32,
    frames_since_present: u32,
    accumulated_ms: f32,
    total_frames: u64,
    total_presented: u64,
    total_skipped: u64,
    input_active: bool,
    frame_index: u64,
    pub learned: HashMap<String, LearnedProfile>,
}

impl Default for AdaptiveFrameSkip {
    fn default() -> Self {
        Self::new()
    }
}

impl AdaptiveFrameSkip {
    pub fn new() -> Self {
        Self {
            samples: VecDeque::with_capacity(128),
            ema_ms: 16.67,
            p95_ms: 16.67,
            skip_count: 0,
            slow_streak: 0,
            fast_streak: 0,
            frames_since_present: 0,
            accumulated_ms: 0.0,
            total_frames: 0,
            total_presented: 0,
            total_skipped: 0,
            input_active: false,
            frame_index: 0,
            learned: HashMap::new(),
        }
    }

    pub fn set_input_active(&mut self, active: bool) {
        self.input_active = active;
    }

    pub fn reset(&mut self) {
        self.samples.clear();
        self.ema_ms = 16.67;
        self.p95_ms = 16.67;
        self.skip_count = 0;
        self.slow_streak = 0;
        self.fast_streak = 0;
        self.frames_since_present = 0;
        self.accumulated_ms = 0.0;
        self.frame_index = 0;
    }

    pub fn prior_for(&self, title_id: &str) -> Option<u32> {
        self.learned
            .get(title_id)
            .map(|p| p.avg_skip.round().clamp(0.0, 12.0) as u32)
    }

    pub fn stats(&self) -> (u64, u64, u64) {
        (self.total_frames, self.total_presented, self.total_skipped)
    }

    /// Frame time accumulated toward the next presented frame under delta compensation.
    pub fn pending_ms(&self) -> f32 {
        self.accumulated_ms
    }

    /// Feed one emulated frame duration in milliseconds.
    pub fn on_frame(
        &mut self,
        raw_dt_ms: f32,
        title_id: Option<&str>,
        cfg: &FrameSkipConfig,
    ) -> FrameDecision {
        if !cfg.enabled || cfg.mode == FrameSkipMode::Off {
            self.skip_count = 0;
            self.frames_since_present = 0;
            self.accumulated_ms = 0.0;
            self.total_frames += 1;
            self.total_presented += 1;
            let dt = raw_dt_ms.clamp(0.1, 500.0);
            self.ema_ms = self.ema_ms * 0.9 + dt * 0.1;
            return FrameDecision {
                present: true,
                skip_count: 0,
                dt_ms: dt,
                frame_time_ema_ms: self.ema_ms,
                p95_ms: self.p95_ms,
                estimated_fps: 1000.0 / self.ema_ms.max(0.1),
                reason: "off",
            };
        }

        let dt = raw_dt_ms.clamp(0.1, 500.0);
        self.total_frames += 1;
        self.frame_index += 1;

        let window = cfg.sample_window.clamp(16, 512);
        let alpha = (2.0 / (window as f32 + 1.0)).clamp(0.01, 0.5);
        self.ema_ms += alpha * (dt - self.ema_ms);

        if self.samples.len() >= window {
            self.samples.pop_front();
        }
        self.samples.push_back(dt);
        if self.frame_index % 8 == 0 {
            self.p95_ms = self.percentile(cfg.spike_percentile.clamp(0.5, 0.99));
        }

        let mut reason;
        if cfg.mode == FrameSkipMode::Manual {
            self.skip_count = cfg.manual_skip.min(cfg.effective_max_skip());
            reason = "manual";
        } else {
            let mut budget = 1000.0 / (cfg.target_fps.max(10) as f32);
            if cfg.input_latency_guard && self.input_active {
                budget *= 1.15;
            }
            let hyst = cfg.hysteresis_ms.max(0.0);
            let slow = self.ema_ms > budget + hyst;
            let mut desired = (self.ema_ms / budget).ceil() as i32 - 1;
            desired = desired.max(0);
            // Inside the hysteresis band a lower desired cadence still counts as
            // recovery, otherwise a 60 Hz stream can never decay its skip count.
            let fast = self.ema_ms < budget - hyst
                || (!slow && (desired as u32) < self.skip_count);

            if slow {
                self.slow_streak += 1;
                self.fast_streak = 0;
            } else if fast {
                self.fast_streak += 1;
                self.slow_streak = 0;
            }

            let spike = cfg.spike_boost
                && self.p95_ms > budget * 1.45
                && (cfg.mode == FrameSkipMode::AutoAggressive || slow);
            if spike {
                desired += 1;
            }
            match cfg.mode {
                FrameSkipMode::AutoAggressive if slow => desired += 1,
                FrameSkipMode::Eco if self.ema_ms > budget * 0.8 => desired += 1,
                _ => {}
            }
            reason = if slow {
                "slow"
            } else if spike {
                "spike"
            } else if fast {
                "fast"
            } else {
                "steady"
            };

            let desired = desired.clamp(0, cfg.effective_max_skip() as i32) as u32;
            if self.slow_streak >= cfg.consecutive_slow.max(1) && desired > self.skip_count {
                self.skip_count = (self.skip_count + 1).min(desired);
                self.slow_streak = 0;
                reason = "ramp-up";
            } else if self.fast_streak >= cfg.consecutive_fast.max(1) && desired < self.skip_count {
                self.skip_count = (self.skip_count - 1).max(desired);
                self.fast_streak = 0;
                reason = "ramp-down";
            }

            // Warm-start from a previously learned profile for this exact title.
            if cfg.learn_per_game && self.frame_index == 1 {
                if let Some(tid) = title_id {
                    if let Some(prior) = self.prior_for(tid) {
                        self.skip_count = prior.min(cfg.effective_max_skip());
                        reason = "learned";
                    }
                }
            }
        }

        self.accumulated_ms += dt;
        self.frames_since_present += 1;
        let present = self.frames_since_present > self.skip_count;
        let out_dt = if present {
            let value = if cfg.delta_compensation {
                self.accumulated_ms.max(dt)
            } else {
                dt
            };
            self.accumulated_ms = 0.0;
            self.frames_since_present = 0;
            self.total_presented += 1;
            if cfg.learn_per_game {
                if let Some(tid) = title_id {
                    self.record_learning(tid, self.skip_count as f32, dt);
                }
            }
            value
        } else {
            self.total_skipped += 1;
            0.0
        };

        FrameDecision {
            present,
            skip_count: self.skip_count,
            dt_ms: out_dt,
            frame_time_ema_ms: self.ema_ms,
            p95_ms: self.p95_ms,
            estimated_fps: 1000.0 / self.ema_ms.max(0.1),
            reason,
        }
    }

    fn percentile(&self, q: f32) -> f32 {
        if self.samples.is_empty() {
            return self.ema_ms;
        }
        let mut sorted: Vec<f32> = self.samples.iter().copied().collect();
        sorted.sort_by(|a, b| a.total_cmp(b));
        let idx = ((sorted.len() - 1) as f32 * q).round() as usize;
        sorted[idx.min(sorted.len() - 1)]
    }

    fn record_learning(&mut self, title_id: &str, skip: f32, frame_ms: f32) {
        const MAX_LEARNED: usize = 512;
        match self.learned.get_mut(title_id) {
            Some(profile) => {
                profile.avg_skip = profile.avg_skip * 0.92 + skip * 0.08;
                profile.avg_frame_ms = profile.avg_frame_ms * 0.92 + frame_ms * 0.08;
                profile.frames += 1;
                profile.last_seen = chrono::Utc::now();
            }
            None => {
                if self.learned.len() >= MAX_LEARNED {
                    let oldest = self
                        .learned
                        .iter()
                        .min_by_key(|(_, p)| p.last_seen)
                        .map(|(k, _)| k.clone());
                    if let Some(k) = oldest {
                        self.learned.remove(&k);
                    }
                }
                self.learned.insert(
                    title_id.to_owned(),
                    LearnedProfile {
                        avg_skip: skip,
                        avg_frame_ms: frame_ms,
                        frames: 1,
                        last_seen: chrono::Utc::now(),
                    },
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn steady(cfg: &FrameSkipConfig, dt_ms: f32, frames: usize, tid: Option<&str>) -> (AdaptiveFrameSkip, Vec<FrameDecision>) {
        let mut engine = AdaptiveFrameSkip::new();
        let mut out = Vec::with_capacity(frames);
        for _ in 0..frames {
            out.push(engine.on_frame(dt_ms, tid, cfg));
        }
        (engine, out)
    }

    #[test]
    fn fast_game_never_skips() {
        let cfg = FrameSkipConfig::default();
        let (_, out) = steady(&cfg, 16.6, 200, None);
        assert!(out.iter().all(|d| d.present));
    }

    #[test]
    fn overloaded_game_ramps_skip_and_respects_floor() {
        let mut cfg = FrameSkipConfig::default();
        cfg.target_fps = 60;
        cfg.min_fps_floor = 25;
        cfg.spike_boost = false;
        cfg.consecutive_slow = 2;
        let (engine, out) = steady(&cfg, 45.0, 300, None);
        assert!(engine.skip_count >= 1);
        assert!(engine.skip_count <= cfg.effective_max_skip());
        assert!(out.iter().filter(|d| d.present).count() < 300);
        // presented cadence: at most target_fps/min_fps_floor frames per interval
        let presented = out.iter().filter(|d| d.present).count() as f32;
        assert!(presented >= 300.0 * (cfg.min_fps_floor as f32 / cfg.target_fps as f32) * 0.75);
    }

    #[test]
    fn skip_decays_when_frame_time_recovers() {
        let mut cfg = FrameSkipConfig::default();
        cfg.spike_boost = false;
        cfg.consecutive_slow = 2;
        cfg.consecutive_fast = 4;
        let mut engine = AdaptiveFrameSkip::new();
        for _ in 0..160 {
            engine.on_frame(50.0, None, &cfg);
        }
        let peak = engine.skip_count;
        assert!(peak >= 1);
        for _ in 0..300 {
            engine.on_frame(16.6, None, &cfg);
        }
        assert!(engine.skip_count < peak);
    }

    #[test]
    fn delta_compensation_preserves_total_elapsed_time() {
        let mut cfg = FrameSkipConfig::default();
        cfg.spike_boost = false;
        cfg.consecutive_slow = 2;
        let (engine, out) = steady(&cfg, 40.0, 120, None);
        let sum: f32 = out.iter().map(|d| d.dt_ms).sum();
        assert!((sum + engine.pending_ms() - 120.0 * 40.0).abs() < 1.0);
    }

    #[test]
    fn manual_mode_is_exact_and_bounded() {
        let mut cfg = FrameSkipConfig::default();
        cfg.mode = FrameSkipMode::Manual;
        cfg.manual_skip = 99;
        cfg.min_fps_floor = 20;
        let (engine, _) = steady(&cfg, 16.6, 20, None);
        assert_eq!(engine.skip_count, cfg.effective_max_skip());
    }

    #[test]
    fn per_game_learning_warm_starts() {
        let mut cfg = FrameSkipConfig::default();
        cfg.spike_boost = false;
        cfg.consecutive_slow = 2;
        let (mut engine, _) = steady(&cfg, 45.0, 120, Some("0100000000010000"));
        assert!(engine.skip_count >= 1);
        engine.reset();
        let d = engine.on_frame(16.6, Some("0100000000010000"), &cfg);
        assert_eq!(d.reason, "learned");
        assert!(d.skip_count >= 1);
    }
}
