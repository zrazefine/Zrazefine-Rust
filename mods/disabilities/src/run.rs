//! The countdown belongs to the world. Players only carry a copy for their HUD.
use super::{INTERVAL, State};
use mod_api::{ConfigPath, ServerHost};
use serde::{Deserialize, Serialize};
use std::sync::Mutex;

pub const MAX_INTERVAL: u32 = 720 * 1200;
#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Clock {
    pub enabled: bool,
    pub interval: u32,
    pub remaining: u32,
    pub generation: u64,
}

impl Default for Clock {
    fn default() -> Self {
        Self {
            enabled: true,
            interval: INTERVAL,
            remaining: INTERVAL,
            generation: 0,
        }
    }
}

impl Clock {
    pub fn from_player(s: &State) -> Self {
        Self {
            enabled: s.timer,
            interval: s.interval,
            remaining: s.remaining,
            generation: s.generation,
        }
    }

    pub fn tick(&mut self, occupied: bool) -> bool {
        if !occupied || !self.enabled {
            return false;
        }
        self.remaining = self.remaining.saturating_sub(1);
        if self.remaining != 0 {
            return false;
        }
        self.remaining = self.interval;
        true
    }

    pub fn copy_to(self, s: &mut State) {
        s.timer = self.enabled;
        s.interval = self.interval;
        s.remaining = self.remaining;
        if s.generation != self.generation {
            s.mask = 0;
            s.clear_inactive_state();
            s.generation = self.generation;
        }
    }

    pub fn set_minutes(&mut self, minutes: f64) -> bool {
        if !(0.05..=720.0).contains(&minutes) {
            return false;
        }
        self.interval = (minutes * 1200.0).round() as u32;
        self.remaining = self.interval;
        self.enabled = true;
        true
    }
}

pub static CLOCK: Mutex<Option<Clock>> = Mutex::new(None);

pub fn load(host: &dyn ServerHost) {
    let path = ConfigPath::new("run.json").unwrap();
    let saved = host
        .world_data_files()
        .read(&path)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Clock>(&bytes).ok())
        .filter(|c| (60..=MAX_INTERVAL).contains(&c.interval) && c.remaining <= c.interval);
    *CLOCK.lock().unwrap() = saved;
}

pub fn save(host: &dyn ServerHost, clock: Clock) {
    let path = ConfigPath::new("run.json").unwrap();
    if let Ok(bytes) = serde_json::to_vec(&clock) {
        let _ = host.world_data_files().write(&path, &bytes);
    }
}
