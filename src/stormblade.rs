//! Storm Blade: a perfect dodge with the Star Sword in hand (the Star Step's Phantom Cut, its parry
//! or its dodge of a colossus, B's dash dodging a blow) charges the blade with lightning for
//! `DURATION`: its blows hit `DAMAGE` times harder and each one cracks a bolt down through the
//! enemy struck; the blade crackles all along itself meanwhile (3D bolts, fx.rs), fading as the
//! charge runs out. Another perfect dodge charges it full again.

use std::sync::Mutex;
use std::time::Instant;

use glam::Vec3;

use crate::combat::Attack;
use crate::{log, sm64, worker};

/// how long the charge lasts (s), how much harder the sword's blows hit then
pub const DURATION: f32 = 8.0;
pub const DAMAGE: f32 = 1.3;
/// the blade crackles every this many ticks (more often while the charge is fresh)
const CRACKLE_EVERY: u32 = 2;
/// a struck enemy's bolt: from this high over it (m), this thick; at most one a this long (s)
const STRUCK_FROM: f32 = 3.5;
const STRUCK_WIDTH: f32 = 0.14;
const STRUCK_GAP: f32 = 0.12;

const SOUND_ZAP: i32 = 0x1416_0001;
const TINT: [f32; 3] = [0.55, 0.8, 1.0];

struct State {
    until: Option<Instant>,
    struck: Option<Instant>,
}

static STATE: Mutex<State> = Mutex::new(State { until: None, struck: None });

/// How much of the charge is left (0: none, 1: full).
pub fn left() -> f32 {
    let s = STATE.lock().unwrap_or_else(|e| e.into_inner());
    s.until.map_or(0.0, |t| (t.saturating_duration_since(Instant::now()).as_secs_f32() / DURATION).clamp(0.0, 1.0))
}

pub fn active() -> bool {
    left() > 0.0
}

/// A perfect dodge with the sword in hand: the blade charged full. `at`: Mario's feet (Elden Ring).
pub fn grant(at: Vec3) {
    if crate::weapons::current() != crate::weapons::SWORD {
        return;
    }
    let fresh = !active();
    STATE.lock().unwrap_or_else(|e| e.into_inner()).until = Some(Instant::now() + std::time::Duration::from_secs_f32(DURATION));
    log(format!("storm blade: the sword charged for {DURATION} s{}", if fresh { "" } else { " (again)" }));
    crate::style::callout("STORM BLADE!", Some(at + Vec3::Y * 2.0), TINT, true, 0.0);
    // (a bolt down onto him, the blade taking it)
    crate::bolt::slash(at + Vec3::Y * 6.0, at + Vec3::Y * 1.2, 0.22);
    crate::impact::element_spark(at + Vec3::Y * 1.2, TINT, 1.0);
    crate::sfx::play(crate::sfx::Sfx::Thunder(false), 0.3);
    crate::rumble::pulse(0.4, 0.6, 0.25);
}

/// Charge gone (death, a load, the sword put away).
pub fn clear() {
    STATE.lock().unwrap_or_else(|e| e.into_inner()).until = None;
}

/// Whether the charge makes `attack` hit harder: the sword's blows up close (not its shots, not
/// an ailment's tick).
pub fn boosts(attack: Attack) -> bool {
    active() && crate::weapons::current() == crate::weapons::SWORD && !attack.ranged() && !attack.status() && attack != Attack::StarBlast
}

/// A charged blow landed on an enemy whose feet are `feet`, `height` m tall: a bolt down through
/// it (one a blow's moment: a whirl's many hits aren't a storm of them).
pub fn struck(feet: Vec3, height: f32) {
    {
        let mut s = STATE.lock().unwrap_or_else(|e| e.into_inner());
        if s.struck.is_some_and(|t| t.elapsed().as_secs_f32() < STRUCK_GAP) {
            return;
        }
        s.struck = Some(Instant::now());
    }
    let h = height.clamp(1.0, 6.0);
    let chest = feet + Vec3::Y * h * 0.6;
    let side = Vec3::new(crate::rand01() - 0.5, 0.0, crate::rand01() - 0.5) * 1.2;
    crate::bolt::slash(chest + Vec3::Y * STRUCK_FROM + side, chest, STRUCK_WIDTH);
    crate::impact::element_spark(chest, TINT, 1.0);
    worker::call("storm blade zap", |_| unsafe { sm64::sm64_play_sound_volume(SOUND_ZAP, 0.2) });
}

/// Every tick the sword is out, its blade from `grip` to `tip` (Elden Ring): crackling while charged.
pub fn crackle(grip: Vec3, tip: Vec3, tick: u32) {
    let left = left();
    if left <= 0.0 {
        return;
    }
    // (fewer and thinner as the charge runs out)
    let every = if left > 0.5 { CRACKLE_EVERY } else { CRACKLE_EVERY + 1 };
    if tick % every != 0 {
        return;
    }
    let along = tip - grip;
    if along.length_squared() < 0.01 {
        return;
    }
    let jitter = || Vec3::new(crate::rand01() - 0.5, crate::rand01() - 0.5, crate::rand01() - 0.5) * 0.12;
    let width = 0.03 + 0.04 * left;
    crate::bolt::slash(grip + along * 0.15 + jitter(), tip + jitter(), width);
    // (now and then a spark leaps off the edge)
    if crate::rand01() < 0.35 * left {
        let at = grip + along * (0.4 + 0.6 * crate::rand01());
        crate::bolt::slash(at, at + jitter() * 4.0, width * 0.7);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_without_a_perfect_dodge() {
        clear();
        assert!(!active());
        assert_eq!(left(), 0.0);
    }
}
