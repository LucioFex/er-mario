//! The God of War specials (Part 16): L1 + R1 (starpower.rs's chord; with Star Power on it's still
//! its STAR BLAST) for one coin. The weapon's special move plays (artmoves.rs SPECIALS: Inferno
//! Nova, Storm Crown, Glacial Quake, Cyclone of Chaos, Toxic Tempest), Mario untouchable through it;
//! every PULSE ticks a burst round him (Attack::Special(level)), and the last one twice as big
//! (Attack::SpecialEnd). Mashing B makes it grow: each press a level (up to LEVELS), a little longer
//! (up to MOST), a bigger reach and a rising chime.

use std::sync::Mutex;

use eldenring::cs::ChrIns;
use eldenring::position::HavokPosition;
use glam::Vec3;

use crate::combat::{self, Attack, Combat};
use crate::log;

/// one coin a special
pub const COST: u32 = 1;
/// its length (ticks): at first, each B more, at most
const BASE: u32 = 36;
const PER_B: u32 = 9;
const MOST: u32 = 105;
const LEVELS: u8 = 5;
/// a burst every this many ticks
const PULSE: u32 = 8;
/// its reach round him (m): at level 0, more a level, the last burst's x this
const REACH: f32 = 4.5;
const REACH_PER_LEVEL: f32 = 0.6;
const END_REACH: f32 = 1.4;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Live {
    weapon: u8,
    since: u32,
    len: u32,
    level: u8,
    last_pulse: u32,
    /// its move was seen playing (one that never started is no burst, the coin back)
    seen: bool,
    /// pulses so far (the loud looks every other one)
    pulses: u32,
}

static LIVE: Mutex<Option<Live>> = Mutex::new(None);

/// The slot in artmoves.rs's tables (fists, sword, hammer, chomp, boomerang) of weapon `w`.
pub fn slot(w: u8) -> u16 {
    use crate::weapons::{CHOMP, HAMMER, RANG, SWORD};
    match w {
        SWORD => 1,
        HAMMER => 2,
        CHOMP => 3,
        RANG => 4,
        _ => 0,
    }
}

/// One playing.
pub fn active() -> bool {
    LIVE.lock().unwrap_or_else(|e| e.into_inner()).is_some()
}

/// L1 + R1 went (lib.rs): the coin paid, it starts; the move's id to play (None: no coin).
pub fn start(weapon: u8, tick: u32) -> Option<u16> {
    let mut l = LIVE.lock().unwrap_or_else(|e| e.into_inner());
    if l.is_some() {
        return None;
    }
    // (no coin: pay's own NEED COINS)
    if !crate::coins::pay(COST, "special") {
        return None;
    }
    *l = Some(Live { weapon, since: tick, len: BASE, level: 0, last_pulse: tick, seen: false, pulses: 0 });
    log(format!("special: {} (weapon {weapon})", NAMES[slot(weapon) as usize]));
    crate::style::callout(NAMES[slot(weapon) as usize], None, TINTS[slot(weapon) as usize], true, 0.0);
    Some(crate::script::SPECIAL + slot(weapon))
}

const NAMES: [&str; 5] = ["INFERNO NOVA", "STORM CROWN", "GLACIAL QUAKE", "CYCLONE OF CHAOS", "TOXIC TEMPEST"];
const TINTS: [[f32; 3]; 5] = [[1.0, 0.45, 0.15], [1.0, 0.95, 0.4], [0.6, 0.9, 1.0], [0.95, 0.2, 0.25], [0.5, 1.0, 0.35]];

/// A B press while it plays: a level more and a little longer (false at the top already).
fn mash(l: &mut Live) -> bool {
    if l.level >= LEVELS {
        return false;
    }
    l.level += 1;
    l.len = (l.len + PER_B).min(MOST);
    true
}

/// What the tick comes to.
#[derive(Debug, PartialEq)]
enum Step {
    Nothing,
    Pulse(u8),
    End(u8),
    /// its move never played (the request lost the tick): over, no burst, the coin back
    Fizzle,
}

fn step(l: &mut Live, tick: u32) -> Step {
    let age = tick.wrapping_sub(l.since);
    if age >= l.len {
        return Step::End(l.level);
    }
    if tick.wrapping_sub(l.last_pulse) >= PULSE {
        l.last_pulse = tick;
        return Step::Pulse(l.level);
    }
    Step::Nothing
}

/// Game thread, every SM64 tick: `b_pressed` a fresh B, `feet` Mario's (Elden Ring), whether his
/// action is still its move (`playing`; a hit through it or a fall ends it). True when it ended now
/// (lib.rs puts him back on his feet).
pub fn tick(b_pressed: bool, feet: Vec3, playing: bool, origin: [f32; 3], tick: u32, combat: &mut Combat, player: &ChrIns) -> bool {
    let mut g = LIVE.lock().unwrap_or_else(|e| e.into_inner());
    let Some(l) = g.as_mut() else { return false };
    let s = slot(l.weapon) as usize;
    if b_pressed && mash(l) {
        crate::style::chime(l.level);
        crate::impact::element_spark(feet + Vec3::Y * 1.0, TINTS[s], 0.6 + 0.15 * l.level as f32);
        log(format!("special: level {}", l.level));
    }
    l.seen |= playing;
    let what = if playing || tick.wrapping_sub(l.since) < 3 {
        step(l, tick)
    } else if l.seen {
        Step::End(l.level)
    } else {
        Step::Fizzle
    };
    if let Step::Pulse(_) = what {
        l.pulses += 1;
    }
    let loud = l.pulses % 2 == 1;
    if matches!(what, Step::End(_) | Step::Fizzle) {
        *g = None;
    }
    drop(g);
    match what {
        Step::Nothing => false,
        Step::Fizzle => {
            crate::coins::refund(COST, "special");
            log("special: its move never played, no burst");
            true
        }
        Step::Pulse(level) => {
            let reach = REACH + REACH_PER_LEVEL * level as f32;
            burst(feet, reach, Attack::Special(level), origin, tick, combat, player);
            // (the big looks every other pulse: no flashing strobe through it)
            if loud {
                looks(s, feet, reach, false);
            } else {
                crate::impact::element_spark(feet + Vec3::Y * 0.9, TINTS[s], 0.8);
            }
            false
        }
        Step::End(level) => {
            let reach = (REACH + REACH_PER_LEVEL * level as f32) * END_REACH;
            let n = burst(feet, reach, Attack::SpecialEnd, origin, tick, combat, player);
            looks(s, feet, reach, true);
            log(format!("special: over at level {level}, the last burst on {n}"));
            true
        }
    }
}

/// Hits every enemy whose body is within `reach` of him (about his height): how many.
fn burst(me: Vec3, reach: f32, attack: Attack, origin: [f32; 3], tick: u32, combat: &mut Combat, player: &ChrIns) -> usize {
    const BODY_MOST: f32 = 15.0;
    let near = combat::nearby(&HavokPosition(me.x, me.y, me.z, 0.0), reach + BODY_MOST, origin);
    let hits: Vec<(usize, Attack, bool)> = near
        .iter()
        .enumerate()
        .filter(|(_, t)| t.shootable().is_some() && !t.friendly() && !t.is_prop())
        .filter(|(_, t)| {
            let f = t.feet();
            let gap = ((f - me).with_y(0.0).length() - t.radius * crate::scale()).max(0.0);
            gap <= reach && (-5.0..=4.0).contains(&(f.y - me.y))
        })
        .map(|(i, _)| (i, attack, false))
        .collect();
    if !hits.is_empty() {
        combat.deal(player, &near, &hits, tick);
    }
    hits.len()
}

/// The weapon's look of a burst (slot `s`), the last one's bigger.
fn looks(s: usize, feet: Vec3, reach: f32, last: bool) {
    let mid = feet + Vec3::Y * 0.9;
    match s {
        0 => crate::impact::fire_blast(mid, reach),
        1 => {
            crate::impact::zap(mid);
            crate::impact::element_spark(mid + Vec3::Y * 1.5, TINTS[1], if last { 2.0 } else { 1.0 });
        }
        2 => {
            if last {
                crate::impact::max_quake(feet);
            }
            crate::impact::element_spark(feet + Vec3::Y * 0.3, TINTS[2], 1.2);
        }
        _ => crate::impact::element_spark(mid, TINTS[s], if last { 2.0 } else { 1.1 }),
    }
    if last {
        crate::impact::max_burst(mid);
    } else {
        crate::lakitu::shake(0.12);
    }
}

/// Death, a load: none playing.
pub fn clear() {
    *LIVE.lock().unwrap_or_else(|e| e.into_inner()) = None;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mashing_b_grows_it_up_to_the_top() {
        let mut l = Live { weapon: 0, since: 0, len: BASE, level: 0, last_pulse: 0, seen: false, pulses: 0 };
        for n in 1..=LEVELS {
            assert!(mash(&mut l));
            assert_eq!(l.level, n);
        }
        assert!(!mash(&mut l));
        assert_eq!(l.len, BASE + PER_B * LEVELS as u32);
        assert!(l.len <= MOST);
    }

    #[test]
    fn it_pulses_then_ends_with_its_level() {
        let mut l = Live { weapon: 0, since: 0, len: BASE, level: 2, last_pulse: 0, seen: false, pulses: 0 };
        let pulses = (1..BASE).filter(|&t| step(&mut l, t) == Step::Pulse(2)).count();
        assert_eq!(pulses as u32, (BASE - 1) / PULSE);
        assert_eq!(step(&mut l, BASE), Step::End(2));
    }

    #[test]
    fn its_slots_follow_artmoves() {
        use crate::weapons::*;
        assert_eq!([FISTS, SWORD, HAMMER, CHOMP, RANG].map(slot), [0, 1, 2, 3, 4]);
    }
}
