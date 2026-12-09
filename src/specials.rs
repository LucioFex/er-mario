//! The God of War specials (Part 16): L1 + R1 (starpower.rs's chord; with Star Power on it's still
//! its STAR BLAST) for one coin. The weapon's special move plays (artmoves.rs SPECIALS: Inferno
//! Nova, Storm Crown, Glacial Quake, Cyclone of Chaos, Toxic Tempest), Mario untouchable through it;
//! every PULSE ticks a burst round him (Attack::Special(level)), and the last one twice as big
//! (Attack::SpecialEnd). Mashing B makes it grow: each press a level (up to LEVELS), a little longer
//! (up to MOST), a bigger reach and a rising chime. Its end is a release move of its own
//! (artmoves.rs RELEASES: a dive, a downward cut, a giant slam, a last fling, a burst), the last
//! burst landing on its impact (RELEASE_AT). specialfx.rs draws it all in 3D from `snap`.

use std::sync::Mutex;
use std::time::Instant;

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
    /// its release move playing: the tick its last burst lands on
    release: Option<u32>,
}

/// Ticks into each weapon's release move its last burst lands (the fists' dive, the sword's cut,
/// the hammer's slam, the Chomp's crash, the boomerangs flung out).
const RELEASE_AT: [u32; 5] = [5, 8, 13, 14, 5];

/// What specialfx.rs draws (the game thread's, every tick): which weapon, where his feet are and
/// the ground he rose from, its level and reach, when it began, whether he's still gathering it,
/// when the last B grew it, its last bursts, its finale (when, where, how far it reached).
#[derive(Clone, Copy, Debug)]
pub struct Snap {
    pub slot: usize,
    pub feet: Vec3,
    pub ground: f32,
    pub level: u8,
    pub reach: f32,
    pub since: Instant,
    pub channel: bool,
    pub level_at: Option<Instant>,
    pub pulses: [Option<Instant>; 4],
    pub finale: Option<(Instant, Vec3, f32)>,
    /// a bolt just fell (the sword's storm cloud lit from inside)
    pub flash_at: Option<Instant>,
}

static SNAP: Mutex<Option<Snap>> = Mutex::new(None);

/// how long the finale's looks last (s)
pub const FINALE_SECS: f32 = 1.6;

/// The look now (render thread), None once it's all over.
pub fn snap() -> Option<Snap> {
    let s = (*SNAP.lock().unwrap_or_else(|e| e.into_inner()))?;
    if !s.channel && s.finale.is_none_or(|(at, _, _)| at.elapsed().as_secs_f32() > FINALE_SECS) {
        return None;
    }
    Some(s)
}

fn with_snap(f: impl FnOnce(&mut Snap)) {
    if let Some(s) = SNAP.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
        f(s);
    }
}

/// The Storm Crown's cloud over him (fx.rs hands it to the HUD with the sword's own).
pub fn storm() -> Option<crate::fx::Storm> {
    let s = snap()?;
    if s.slot != 1 {
        return None;
    }
    let age = s.since.elapsed().as_secs_f32();
    let flash = s.flash_at.map_or(0.0, |t| (1.0 - t.elapsed().as_secs_f32() / 0.25).max(0.0));
    let fade = s.finale.map_or(1.0, |(at, _, _)| (1.0 - at.elapsed().as_secs_f32() / FINALE_SECS).max(0.0));
    if fade <= 0.02 {
        return None;
    }
    let c = Vec3::new(s.feet.x, s.ground, s.feet.z);
    Some(crate::fx::Storm { pos: c + Vec3::Y * (7.5 + s.level as f32 * 0.4), radius: (s.reach * 1.5) * fade.sqrt(), t: (age / 3.5).min(0.99), flash })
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
    *l = Some(Live { weapon, since: tick, len: BASE, level: 0, last_pulse: tick, seen: false, pulses: 0, release: None });
    // (its looks start at the next tick, where his feet are)
    *SNAP.lock().unwrap_or_else(|e| e.into_inner()) = None;
    log(format!("special: {} (weapon {weapon})", NAMES[slot(weapon) as usize]));
    crate::style::callout(NAMES[slot(weapon) as usize], None, TINTS[slot(weapon) as usize], true, 0.0);
    Some(crate::script::SPECIAL + slot(weapon))
}

const NAMES: [&str; 5] = ["INFERNO NOVA", "STORM CROWN", "GLACIAL QUAKE", "CYCLONE OF CHAOS", "TOXIC TEMPEST"];
const TINTS: [[f32; 3]; 5] = [[1.0, 0.45, 0.15], [1.0, 0.95, 0.4], [0.6, 0.9, 1.0], [0.95, 0.2, 0.25], [0.5, 1.0, 0.35]];

/// A B press while it plays: a level more and a little longer (false at the top already).
fn mash(l: &mut Live) -> bool {
    if l.level >= LEVELS || l.release.is_some() {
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
/// action is still its move (`playing`; a hit through it or a fall ends it). Some(move) when its
/// gathering ended now and his release move is to play (lib.rs queues it).
pub fn tick(b_pressed: bool, feet: Vec3, playing: bool, origin: [f32; 3], tick: u32, combat: &mut Combat, player: &ChrIns) -> Option<u16> {
    let mut g = LIVE.lock().unwrap_or_else(|e| e.into_inner());
    let Some(l) = g.as_mut() else { return None };
    let s = slot(l.weapon) as usize;
    let reach_now = REACH + REACH_PER_LEVEL * l.level as f32;
    {
        // (the looks follow him; the ground he rose from stays)
        let mut sn = SNAP.lock().unwrap_or_else(|e| e.into_inner());
        match sn.as_mut() {
            Some(x) if x.channel || x.finale.is_none() => {
                x.feet = feet;
                x.reach = reach_now;
            }
            _ => {
                *sn = Some(Snap {
                    slot: s,
                    feet,
                    ground: feet.y,
                    level: 0,
                    reach: reach_now,
                    since: Instant::now(),
                    channel: true,
                    level_at: None,
                    pulses: [None; 4],
                    finale: None,
                    flash_at: None,
                })
            }
        }
    }
    // his release playing: its last burst lands on its impact (or now, if it was cut)
    if let Some(due) = l.release {
        // (not there yet: wrapping, a tick before it is "far ahead")
        if playing && (due.wrapping_sub(tick) as i32) > 0 {
            return None;
        }
        let level = l.level;
        *g = None;
        drop(g);
        let reach = (REACH + REACH_PER_LEVEL * level as f32) * END_REACH;
        let n = finale(s, feet, reach, origin, tick, combat, player);
        log(format!("special: over at level {level}, the last burst on {n}"));
        return None;
    }
    if b_pressed && mash(l) {
        crate::style::chime(l.level);
        let level = l.level;
        with_snap(|x| {
            x.level = level;
            x.level_at = Some(Instant::now());
        });
        crate::rumble::pulse(0.25 + 0.08 * level as f32, 0.4, 0.12);
        crate::lakitu::shake(0.1 + 0.03 * level as f32);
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
    match what {
        Step::Nothing => None,
        Step::Fizzle => {
            *g = None;
            drop(g);
            *SNAP.lock().unwrap_or_else(|e| e.into_inner()) = None;
            crate::coins::refund(COST, "special");
            log("special: its move never played, no burst");
            None
        }
        Step::Pulse(level) => {
            drop(g);
            let reach = REACH + REACH_PER_LEVEL * level as f32;
            let hit = burst(feet, reach, Attack::Special(level), origin, tick, combat, player);
            pulse_looks(s, feet, reach, &hit, loud);
            None
        }
        Step::End(level) => {
            // (cut short, no release to play: the last burst at once)
            if !playing {
                *g = None;
                drop(g);
                let reach = (REACH + REACH_PER_LEVEL * level as f32) * END_REACH;
                let n = finale(s, feet, reach, origin, tick, combat, player);
                log(format!("special: cut at level {level}, the last burst on {n}"));
                return None;
            }
            l.release = Some(tick.wrapping_add(RELEASE_AT[s]));
            log(format!("special: release at level {level}"));
            Some(crate::script::RELEASE + s as u16)
        }
    }
}

/// Hits every enemy whose body is within `reach` of him (about his height): where each was.
fn burst(me: Vec3, reach: f32, attack: Attack, origin: [f32; 3], tick: u32, combat: &mut Combat, player: &ChrIns) -> Vec<Vec3> {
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
    let at: Vec<Vec3> = hits.iter().map(|&(i, _, _)| near[i].feet()).collect();
    if !hits.is_empty() {
        combat.deal(player, &near, &hits, tick);
    }
    at
}

/// A point `r` from `c` on the ground round him, the `i`-th of `n` (turned by `turn`).
fn round(c: Vec3, r: f32, i: usize, n: usize, turn: f32) -> Vec3 {
    let a = turn + std::f32::consts::TAU * i as f32 / n.max(1) as f32;
    c + Vec3::new(a.cos(), 0.0, a.sin()) * r
}

/// A burst's looks besides specialfx.rs's wave (it reads the pulse's time): the sword's bolts
/// falling on those it hit and round the edge of its reach, a shake every other one.
fn pulse_looks(s: usize, feet: Vec3, reach: f32, hit: &[Vec3], loud: bool) {
    with_snap(|x| {
        x.pulses.rotate_right(1);
        x.pulses[0] = Some(Instant::now());
    });
    let ground = SNAP.lock().unwrap_or_else(|e| e.into_inner()).map_or(feet.y, |x| x.ground);
    let c = Vec3::new(feet.x, ground, feet.z);
    if s == 1 {
        let sky = c + Vec3::Y * 7.5;
        let turn = crate::rand01() * std::f32::consts::TAU;
        for i in 0..3 {
            let to = round(c, reach * (0.55 + 0.4 * crate::rand01()), i, 3, turn);
            crate::bolt::slash(sky + (to - c) * 0.3, to, 0.22);
        }
        for &h in hit.iter().take(4) {
            crate::bolt::slash(sky + (h - c) * 0.3, h + Vec3::Y * 0.8, 0.3);
        }
        crate::sfx::play(crate::sfx::Sfx::Thunder(false), if loud { 0.22 } else { 0.14 });
        with_snap(|x| x.flash_at = Some(Instant::now()));
    }
    crate::rumble::pulse(0.3, 0.3, 0.1);
    if loud {
        crate::lakitu::shake(0.14);
    }
}

/// The last burst, `reach` round him: the hits, its finale's looks (specialfx.rs reads its time;
/// the sword's ring of bolts and the giant one, the flash, the camera's punch). How many it hit.
fn finale(s: usize, feet: Vec3, reach: f32, origin: [f32; 3], tick: u32, combat: &mut Combat, player: &ChrIns) -> usize {
    let hit = burst(feet, reach, Attack::SpecialEnd, origin, tick, combat, player);
    let ground = SNAP.lock().unwrap_or_else(|e| e.into_inner()).map_or(feet.y, |x| x.ground);
    // (he came down onto the ground he rose from, or near it)
    let c = Vec3::new(feet.x, feet.y.min(ground + 0.3), feet.z);
    with_snap(|x| {
        x.channel = false;
        x.finale = Some((Instant::now(), c, reach));
        x.flash_at = Some(Instant::now());
    });
    if s == 1 {
        let sky = c + Vec3::Y * 9.0;
        crate::bolt::slash(sky, c + Vec3::Y * 0.2, 0.9);
        let turn = crate::rand01() * std::f32::consts::TAU;
        for i in 0..8 {
            let to = round(c, reach * 0.7, i, 8, turn);
            crate::bolt::slash(sky + (to - c) * 0.4, to, 0.35);
        }
        for &h in hit.iter().take(4) {
            crate::bolt::slash(sky + (h - c) * 0.3, h + Vec3::Y * 0.8, 0.4);
        }
        crate::sfx::play(crate::sfx::Sfx::Thunder(true), 0.35);
    }
    crate::impact::flash(TINTS[s], 0.3, 0.45);
    crate::lakitu::punch(0.5);
    crate::lakitu::shake(1.0);
    crate::rumble::pulse(0.9, 0.9, 0.35);
    hit.len()
}

/// Death, a load: none playing.
pub fn clear() {
    *LIVE.lock().unwrap_or_else(|e| e.into_inner()) = None;
    *SNAP.lock().unwrap_or_else(|e| e.into_inner()) = None;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mashing_b_grows_it_up_to_the_top() {
        let mut l = Live { weapon: 0, since: 0, len: BASE, level: 0, last_pulse: 0, seen: false, pulses: 0, release: None };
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
        let mut l = Live { weapon: 0, since: 0, len: BASE, level: 2, last_pulse: 0, seen: false, pulses: 0, release: None };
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
