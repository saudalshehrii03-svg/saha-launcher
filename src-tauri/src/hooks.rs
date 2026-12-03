//! Per-game steps around a launch (settings.launch_hooks): a command before the game,
//! a command after it closes, and the High performance power plan while playing.
use std::sync::Mutex;
use std::time::Duration;

use crate::settings;
use crate::sys;

const HIGH_PERFORMANCE: &str = "8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c";

/// Power plan to restore once the game closes.
static PREVIOUS_PLAN: Mutex<Option<String>> = Mutex::new(None);

/// Run a user command hidden, waiting at most 30 s so a stuck command can't block the launch.
fn run(cmd: &str) {
    let cmd = cmd.trim();
    if cmd.is_empty() || !cfg!(windows) {
        return;
    }
    if let Ok(mut child) = sys::hidden("cmd").args(["/C", cmd]).spawn() {
        for _ in 0..60 {
            if matches!(child.try_wait(), Ok(Some(_))) {
                return;
            }
            std::thread::sleep(Duration::from_millis(500));
        }
    }
}

fn active_plan() -> Option<String> {
    let out = sys::hidden("powercfg").arg("/getactivescheme").output().ok()?;
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    // "Power Scheme GUID: 381b4222-f694-41f0-9685-ff5bb260df2e  (Balanced)"
    text.split_whitespace().find(|w| w.len() == 36 && w.matches('-').count() == 4).map(str::to_string)
}

pub fn before(key: &str) {
    let Some(h) = settings::load().launch_hooks.get(key).cloned() else { return };
    run(&h.before);
    if h.boost && cfg!(windows) {
        if let Some(prev) = active_plan().filter(|p| p != HIGH_PERFORMANCE) {
            if sys::hidden("powercfg").args(["/setactive", HIGH_PERFORMANCE]).status().is_ok_and(|s| s.success()) {
                *PREVIOUS_PLAN.lock().unwrap_or_else(|e| e.into_inner()) = Some(prev);
            }
        }
    }
}

pub fn after(key: &str) {
    if let Some(prev) = PREVIOUS_PLAN.lock().unwrap_or_else(|e| e.into_inner()).take() {
        let _ = sys::hidden("powercfg").args(["/setactive", &prev]).status();
    }
    if let Some(h) = settings::load().launch_hooks.get(key) {
        run(&h.after);
    }
}
