//! Imbue (Part 18, D-pad left; the POW Block's place): the weapon in Mario's hand takes its
//! element (element.rs) for DURATION, then COOLDOWN after it ends before the next. No coins.
//! - A tap when ready: the flourish (script.rs IMBUE, a spin with the weapon thrust overhead), and
//!   at its FLASH_AT tick the "pium": a shell of the element bursting off him, its ring on the
//!   ground, a callout, the sweep (sfx.rs Imbue), a rumble, the camera punched in. The imbue starts
//!   then even if the flourish was cut short: a tap always pays off.
//! - While on: the weapon looks it (imbuefx.rs, all 3D: fists on fire, the sword crackling, the
//!   hammer's head in a block of ice, the Chain Chomp bleeding darkness, the boomerang dripping
//!   venom), its element hums softly (sfx.rs drone), every blow is DAMAGE harder (no status ticks)
//!   and lands with the element's accent in 3D and sound, and the weapon's moves play at TEMPO:
//!   the same moves, snappier.
//! - It follows the weapon in hand: swapping (LB) while on imbues the new one at once, a small
//!   flash, no flourish.
//! - A tap while it's on does nothing; while it recharges, a dull buzz. Death or a load: ready.

use std::collections::VecDeque;
use std::sync::Mutex;
use std::time::Instant;

use glam::{Quat, Vec3};

use crate::combat::Attack;
use crate::element::Element;
use crate::script::Ease::*;
use crate::script::{k, Cancel, Clip, Move, ALL, BASE};
use crate::{log, sm64, worker};

/// how long it's on, and how long after it ends until the next (s)
pub const DURATION: f32 = 20.0;
pub const COOLDOWN: f32 = 60.0;
/// its last seconds, the look fading out
pub const FADE: f32 = 2.0;
/// every blow while on (no status ticks)
pub const DAMAGE: f32 = 1.05;
/// the imbued weapon's moves play this much faster (the sim's pace while a move plays, lib.rs)
pub const TEMPO: f32 = 1.1;
/// the flash lands on this tick of the flourish; its action starts about LEAD ticks after the tap
pub const FLASH_AT: u16 = 6;
const LEAD: u32 = 1;
/// at most one blow's accent this often (s): a whirl's many hits aren't a storm of them
const HIT_GAP: f32 = 0.08;
/// a scripted move's squash and stretch this much wider while on
pub const FLAIR: f32 = 1.25;
/// the hammer drawn this much bigger while it's a block of ice
pub const HAMMER_SIZE: f32 = 1.12;
/// the accents' and flashes' lives (s)
pub const ACCENT_SECS: f32 = 0.55;
pub const FLASH_SECS: f32 = 0.9;
/// the trail kept (SM64 ticks)
pub const TRAIL: usize = 8;

const SOUND_NO: i32 = 0x700E_0081;

const FIRST_PUNCH: i32 = 0x67;
const SECOND_PUNCH_FAST: i32 = 0x6A;
const GENERAL_LAND: i32 = 0x57;
const SWISH: u32 = 0x305C_0081;
const HOO: u32 = 0x241F_8081;

/// The flourish: a crouch, a full turn on the spot with the weapon swept up, thrust overhead at
/// FLASH_AT (stretched tall, the flash), then settling. In the air he hangs there through it.
pub const FLOURISH: Move = Move {
    name: "imbue flourish",
    len: 20,
    clips: &[Clip { from: 0, anim: FIRST_PUNCH, frames: &[k(0, 0.0, Linear)] }, Clip { from: 4, anim: SECOND_PUNCH_FAST, frames: &[] }, Clip { from: 13, anim: GENERAL_LAND, frames: &[] }],
    // (a whole turn, 360 degrees over ticks 1-6, fast in the middle)
    turn: &[k(0, 0.0, Linear), k(1, 40.0, Linear), k(3, 80.0, Linear), k(4, 80.0, Linear), k(6, 40.0, Linear), k(7, 0.0, Linear)],
    pitch: &[k(0, 0.0, Linear), k(2, 10.0, Out), k(6, -12.0, Out), k(14, 0.0, InOut)],
    hold: (0, 13),
    squash: &[k(0, 1.0, Linear), k(3, 0.84, Out), k(6, 1.22, Out), k(9, 0.96, InOut), k(13, 1.0, InOut)],
    dip: &[k(0, 0.0, Linear), k(3, 9.0, Out), k(6, 0.0, Out)],
    reach: &[k(0, 0.2, Linear), k(4, 0.5, Out), k(6, 1.0, Out), k(14, 1.0, Linear), k(19, 0.0, InOut)],
    reach_pitch: 90.0,
    blade_pitch: &[k(2, 20.0, Linear), k(6, 85.0, Out), k(14, 85.0, Linear)],
    blade_held: (2, 15),
    weapon_scale: &[k(2, 1.0, Linear), k(6, 1.25, Out), k(10, 1.0, InOut)],
    cancels: &[Cancel { into: ALL, from: 13, on_hit: 13 }],
    sounds: &[(0, HOO, 0.0), (4, SWISH, 0.4)],
    locked: (0, 9),
    invulnerable: (2, 9),
    ..BASE
};

/// The imbue's clock, pure: when it's on until, and when the next can start (s on one clock).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Timer {
    pub on_until: Option<f32>,
    pub ready_at: f32,
}

/// What a tap does now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Press {
    Start,
    On,
    /// recharging: this many seconds left
    Cooling(f32),
}

impl Timer {
    pub const READY: Timer = Timer { on_until: None, ready_at: f32::MIN };

    pub fn press(&self, now: f32) -> Press {
        if self.on(now) {
            Press::On
        } else if now < self.ready_at {
            Press::Cooling(self.ready_at - now)
        } else {
            Press::Start
        }
    }

    pub fn start(&mut self, now: f32) {
        self.on_until = Some(now + DURATION);
        self.ready_at = now + DURATION + COOLDOWN;
    }

    pub fn on(&self, now: f32) -> bool {
        self.on_until.is_some_and(|u| now < u)
    }

    /// How much of it is left (1 just started, 0 off).
    pub fn left(&self, now: f32) -> f32 {
        self.on_until.map_or(0.0, |u| ((u - now) / DURATION).clamp(0.0, 1.0))
    }

    /// How strong its look is now: full, fading over its last FADE seconds.
    pub fn strength(&self, now: f32) -> f32 {
        self.on_until.map_or(0.0, |u| ((u - now) / FADE).clamp(0.0, 1.0))
    }

    /// How far the recharge has come (1: ready; 0 while it's on).
    pub fn recharge(&self, now: f32) -> f32 {
        if self.on(now) {
            0.0
        } else {
            (1.0 - (self.ready_at - now) / COOLDOWN).clamp(0.0, 1.0)
        }
    }

    /// True once, the first time it's asked after it ran out.
    pub fn expired(&mut self, now: f32) -> bool {
        match self.on_until {
            Some(u) if now >= u => {
                self.on_until = None;
                true
            }
            _ => false,
        }
    }
}

/// the anchors this old (s) are his no more (the sim stopped: a cutscene's follow mode)
const STALE: f32 = 0.25;

/// Where the weapon is (Elden Ring world, m), one SM64 tick's: what imbuefx.rs anchors the look to.
#[derive(Clone, Copy, Debug)]
pub struct Anchors {
    pub weapon: u8,
    pub feet: Vec3,
    /// left and right hands, and their turn
    pub hands: [Vec3; 2],
    pub hand_rot: [Quat; 2],
    /// the weapon's grip and its head (the hammer's head, the blade's tip, the Chomp's ball), if
    /// it's out
    pub blade: Option<(Vec3, Vec3)>,
    /// the hammer part's turn and size (its block of ice turns with it)
    pub hammer: Option<(Quat, f32)>,
    /// the Chain Chomp's ball and its size, its chain's links
    pub chomp: Option<(Vec3, f32)>,
    pub links: [Option<Vec3>; crate::engine_mario::CHAIN_LINKS],
    /// the boomerangs (in his hand or flying)
    pub rangs: [Option<Vec3>; crate::engine_mario::RANGS],
}

/// A flash: the big one (the flourish's) or a swap's.
#[derive(Clone, Copy, Debug)]
pub struct Flash {
    pub at: Vec3,
    pub el: Element,
    pub since: Instant,
    pub big: bool,
}

/// A blow's accent where it landed.
#[derive(Clone, Copy, Debug)]
pub struct Accent {
    pub at: Vec3,
    /// the feet of the one struck (the ground under it)
    pub ground: Vec3,
    pub el: Element,
    pub since: Instant,
    /// its seed, its spray's way
    pub seed: u32,
}

/// What imbuefx.rs draws.
#[derive(Clone, Debug)]
pub struct Snap {
    pub el: Element,
    /// 0-1: the look's strength (fading at its end)
    pub strength: f32,
    /// the anchors the tick before and now, and how far between them to draw (0-1)
    pub prev: Anchors,
    pub cur: Anchors,
    pub alpha: f32,
    /// the trail, newest first (the hands' and the rangs' and the Chomp's places)
    pub trail: Vec<Anchors>,
}

struct State {
    /// the imbue's clock (s): the SM64 ticks' (a pause, a load, the follow mode stop it)
    clock: f32,
    last_tick: Option<u32>,
    timer: Timer,
    was: bool,
    due: Option<u32>,
    weapon: u8,
    flashes: Vec<Flash>,
    accents: Vec<Accent>,
    hit_at: Option<Instant>,
    cur: Option<(Anchors, Instant)>,
    prev: Option<Anchors>,
    trail: VecDeque<Anchors>,
    seed: u32,
}

static STATE: Mutex<State> = Mutex::new(State {
    clock: 0.0,
    last_tick: None,
    timer: Timer::READY,
    was: false,
    due: None,
    weapon: 255,
    flashes: Vec::new(),
    accents: Vec::new(),
    hit_at: None,
    cur: None,
    prev: None,
    trail: VecDeque::new(),
    seed: 0x1F35,
});

fn state() -> std::sync::MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

/// What lib.rs hands over every SM64 tick.
pub struct In {
    /// D-pad left down now
    pub held: bool,
    /// a flourish may start (no menu, on his own feet, not dead, not riding...)
    pub allowed: bool,
    pub feet: Vec3,
    pub tick: u32,
}

/// The callout for each weapon's imbue.
fn name(w: u8) -> &'static str {
    match w {
        crate::weapons::HAMMER => "GLACIER HAMMER!",
        crate::weapons::CHOMP => "BLOOD CHOMP!",
        crate::weapons::RANG => "VENOM RANG!",
        crate::weapons::SWORD => "THUNDER BLADE!",
        _ => "BLAZING FISTS!",
    }
}

/// Game thread, every SM64 tick. Some(move) when the flourish is to start (lib.rs queues it).
pub fn tick(i: &In) -> Option<u16> {
    let weapon = crate::weapons::current();
    let el = Element::of_weapon(weapon);
    let mut s = state();
    // (its clock runs with the ticks: a few at most at once, after a hitch)
    // (his ticks counted from 0 again, a new Mario: a flash waiting for an old tick never comes)
    if s.last_tick.is_some_and(|l| l.wrapping_sub(i.tick) < u32::MAX / 2 && l != i.tick) {
        s.due = None;
    }
    let step = s.last_tick.map_or(1, |l| i.tick.wrapping_sub(l).min(5));
    s.last_tick = Some(i.tick);
    s.clock += step as f32 / 30.0;
    let t = s.clock;
    let pressed = i.held && !s.was;
    s.was = i.held;
    s.flashes.retain(|f| f.since.elapsed().as_secs_f32() < FLASH_SECS);
    s.accents.retain(|a| a.since.elapsed().as_secs_f32() < ACCENT_SECS);
    // ran out
    if s.timer.expired(t) {
        // (nothing of its look kept for the next one)
        s.cur = None;
        s.prev = None;
        s.trail.clear();
        drop(s);
        log(format!("imbue: {} wore off, the next in {COOLDOWN} s", el.name()));
        crate::sfx::play(crate::sfx::Sfx::ImbueEnd, 0.3);
        crate::sfx::drone(None, 0.0);
        return None;
    }
    let on = s.timer.on(t);
    crate::sfx::drone(on.then_some(el as u8), s.timer.strength(t).max(0.25));
    // a swap while it's on: the new weapon takes it at once
    if on && weapon != s.weapon {
        s.flashes.push(Flash { at: i.feet, el, since: Instant::now(), big: false });
        s.trail.clear();
        drop(s);
        log(format!("imbue: swapped, now {}", el.name()));
        crate::sfx::play(crate::sfx::Sfx::Imbue(el as u8), 0.3);
        state().weapon = weapon;
        return None;
    }
    s.weapon = weapon;
    // the flourish's flash: on now, played or not
    if let Some(due) = s.due {
        if (i.tick.wrapping_sub(due) as i32) < 0 {
            return None;
        }
        s.due = None;
        s.timer.start(t);
        s.flashes.push(Flash { at: i.feet, el, since: Instant::now(), big: true });
        s.trail.clear();
        drop(s);
        log(format!("imbue: {} on for {DURATION} s ({})", el.name(), crate::weapons::NAMES[weapon.min(4) as usize]));
        crate::style::callout(name(weapon), Some(i.feet + Vec3::Y * 2.2), el.tint(), true, 0.0);
        crate::sfx::play(crate::sfx::Sfx::Imbue(el as u8), 0.6);
        crate::sfx::drone(Some(el as u8), 1.0);
        crate::lakitu::punch(0.06);
        crate::lakitu::shake(0.5);
        crate::rumble::pulse(0.55, 0.8, 0.3);
        return None;
    }
    // (a second tap before the first one's flash: nothing)
    if pressed && i.allowed && s.due.is_none() {
        match s.timer.press(t) {
            Press::Start => {
                s.due = Some(i.tick.wrapping_add(LEAD + FLASH_AT as u32));
                drop(s);
                log(format!("imbue: flourish ({})", el.name()));
                return Some(crate::script::IMBUE);
            }
            Press::On => {}
            Press::Cooling(left) => {
                drop(s);
                log(format!("imbue: recharging, {left:.0} s left"));
                worker::call("imbue no", |_| unsafe { sm64::sm64_play_sound_volume(SOUND_NO, 0.3) });
            }
        }
    }
    None
}

/// It's on now.
pub fn on() -> bool {
    let s = state();
    s.timer.on(s.clock)
}

/// Every blow's factor (combat.rs): DAMAGE while on, but not an ailment's ticks.
pub fn damage(attack: Attack) -> f32 {
    if !attack.status() && on() {
        DAMAGE
    } else {
        1.0
    }
}

/// The pace of the sim while scripted move `id` plays (lib.rs): TEMPO while on, for the blows (a
/// move with a hit window; not a parry's slide, nor the flourish).
pub fn tempo(id: Option<u16>) -> f32 {
    if id.is_some_and(crate::script::strikes) && on() {
        TEMPO
    } else {
        1.0
    }
}

/// A scripted move's curve while it's on: its swing from `rest` a little wider (FLAIR): the same
/// moves, a touch more extreme, the squash deeper, the stretch taller.
pub fn flair(id: u16, v: f32, rest: f32) -> f32 {
    if id == crate::script::IMBUE {
        return v;
    }
    let s = state();
    // (fading with the look: no jump as it runs out mid-move)
    rest + (v - rest) * (1.0 + (FLAIR - 1.0) * s.timer.strength(s.clock))
}

/// The hammer's size while it's a block of ice.
pub fn hammer_size() -> f32 {
    if crate::weapons::current() != crate::weapons::HAMMER {
        return 1.0;
    }
    let s = state();
    // (fading back with the look)
    1.0 + (HAMMER_SIZE - 1.0) * s.timer.strength(s.clock)
}

/// A blow of Mario's landed (combat.rs) on an enemy whose feet are `feet`, `height` m tall: the
/// element's accent there (one a blow's moment), and for the sword a bolt down through it.
pub fn struck(attack: Attack, feet: Vec3, height: f32) {
    if attack.status() || attack.continuous() {
        return;
    }
    let el = {
        let mut s = state();
        if !s.timer.on(s.clock) || s.hit_at.is_some_and(|t| t.elapsed().as_secs_f32() < HIT_GAP) {
            return;
        }
        // (the sound softer in a quick run of blows: a whirl's many aren't a din)
        let quick = s.hit_at.is_some_and(|t| t.elapsed().as_secs_f32() < 0.3);
        s.hit_at = Some(Instant::now());
        s.seed = s.seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let el = Element::of_weapon(crate::weapons::current());
        let h = height.clamp(1.0, 6.0);
        let at = feet + Vec3::Y * h * 0.55;
        let seed = s.seed;
        if s.accents.len() >= 12 {
            s.accents.remove(0);
        }
        s.accents.push(Accent { at, ground: feet, el, since: Instant::now(), seed });
        if el == Element::Lightning {
            // (the bolt down, forked: two arcs off it to the sides)
            let side = |a: f32| Vec3::new(a.cos(), 0.0, a.sin());
            let a0 = (seed % 628) as f32 / 100.0;
            crate::bolt::slash(at + Vec3::Y * 4.5 + side(a0) * 0.6, at, 0.2);
            crate::bolt::slash(at + Vec3::Y * 0.3, at + side(a0 + 2.0) * 1.6 - Vec3::Y * 0.4, 0.09);
            crate::bolt::slash(at + Vec3::Y * 0.3, at + side(a0 + 4.2) * 1.4 - Vec3::Y * 0.5, 0.08);
        }
        crate::impact::element_spark(at, el.tint(), 1.3);
        (el, quick)
    };
    let (el, quick) = el;
    // (a blow that isn't one of a quick run: the camera nudged in a touch, the hit felt)
    if !quick {
        crate::lakitu::punch(0.025);
    }
    crate::sfx::play(crate::sfx::Sfx::ImbueHit(el as u8), if quick { 0.18 } else { 0.32 });
}

/// Game thread, every SM64 tick: where the weapon is now (imbuefx.rs's anchors).
pub fn anchor(a: Anchors) {
    let mut s = state();
    if !s.timer.on(s.clock) {
        s.cur = None;
        s.prev = None;
        s.trail.clear();
        return;
    }
    let prev = s.cur.map(|c| c.0);
    // (a weapon switched or a jump: no blending across it)
    s.prev = Some(match prev {
        Some(p) if p.weapon == a.weapon && p.feet.distance(a.feet) < 4.0 => p,
        _ => a,
    });
    if s.trail.front().is_some_and(|f| f.weapon != a.weapon || f.feet.distance(a.feet) > 4.0) {
        s.trail.clear();
    }
    s.trail.push_front(a);
    s.trail.truncate(TRAIL);
    s.cur = Some((a, Instant::now()));
}

/// What imbuefx.rs draws (None when it's off and nothing's left of it).
pub fn snap() -> Option<Snap> {
    let s = state();
    let t = s.clock;
    let (cur, at) = s.cur?;
    if !s.timer.on(t) || at.elapsed().as_secs_f32() > STALE {
        return None;
    }
    Some(Snap {
        el: Element::of_weapon(cur.weapon),
        strength: s.timer.strength(t),
        prev: s.prev.unwrap_or(cur),
        cur,
        // (the sim's own share of the way to the next tick, as his pose is drawn: engine_mario.rs)
        alpha: crate::engine_mario::alpha(),
        trail: s.trail.iter().copied().collect(),
    })
}

/// The flashes and the blows' accents now (imbuefx.rs).
pub fn bursts() -> (Vec<Flash>, Vec<Accent>) {
    let s = state();
    (s.flashes.clone(), s.accents.clone())
}

/// Anything of it to draw this frame.
pub fn shows() -> bool {
    let s = state();
    s.cur.is_some_and(|(_, at)| at.elapsed().as_secs_f32() <= STALE) && s.timer.on(s.clock) || !s.flashes.is_empty() || !s.accents.is_empty()
}

/// The HUD's: the element in hand, how much is left while on (Some), how far the recharge has come.
pub fn hud() -> (Element, Option<f32>, f32) {
    let s = state();
    let t = s.clock;
    let el = Element::of_weapon(crate::weapons::current());
    (el, s.timer.on(t).then(|| s.timer.left(t)), s.timer.recharge(t))
}

/// Death, a load: off, and ready again.
pub fn clear() {
    let mut s = state();
    let was = s.timer.on(s.clock);
    s.timer = Timer::READY;
    s.due = None;
    s.flashes.clear();
    s.accents.clear();
    s.cur = None;
    s.prev = None;
    s.trail.clear();
    drop(s);
    crate::sfx::drone(None, 0.0);
    if was {
        log("imbue: off (death or a load), ready again");
    }
}

/// The world's origin shifted by `d` (lib.rs): what's drawn moves with it.
pub fn shift(d: Vec3) {
    let mut s = state();
    let move_a = |a: &mut Anchors| {
        a.feet += d;
        a.hands.iter_mut().for_each(|h| *h += d);
        if let Some(b) = a.blade.as_mut() {
            b.0 += d;
            b.1 += d;
        }
        if let Some(c) = a.chomp.as_mut() {
            c.0 += d;
        }
        a.links.iter_mut().flatten().for_each(|l| *l += d);
        a.rangs.iter_mut().flatten().for_each(|r| *r += d);
    };
    if let Some(c) = s.cur.as_mut() {
        move_a(&mut c.0);
    }
    if let Some(p) = s.prev.as_mut() {
        move_a(p);
    }
    s.trail.iter_mut().for_each(move_a);
    s.flashes.iter_mut().for_each(|f| f.at += d);
    s.accents.iter_mut().for_each(|a| {
        a.at += d;
        a.ground += d;
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn on_for_its_time_then_a_minute_to_recharge() {
        let mut t = Timer::READY;
        assert_eq!(t.press(100.0), Press::Start);
        t.start(100.0);
        assert!(t.on(100.0) && t.on(119.9));
        assert_eq!(t.press(110.0), Press::On);
        assert!((t.left(110.0) - 0.5).abs() < 1e-4);
        assert!(!t.expired(119.0));
        assert!(t.expired(120.0), "runs out at 20 s");
        assert!(!t.expired(120.5), "once");
        assert!(!t.on(120.0));
        match t.press(150.0) {
            Press::Cooling(left) => assert!((left - 30.0).abs() < 1e-3, "{left}"),
            p => panic!("{p:?}"),
        }
        assert!((t.recharge(150.0) - 0.5).abs() < 1e-4);
        assert_eq!(t.press(180.0), Press::Start, "a minute after it ended");
        assert_eq!(t.recharge(180.0), 1.0);
    }

    #[test]
    fn its_look_fades_over_the_last_seconds() {
        let mut t = Timer::READY;
        t.start(0.0);
        assert_eq!(t.strength(5.0), 1.0);
        assert!((t.strength(DURATION - FADE / 2.0) - 0.5).abs() < 1e-4);
        assert_eq!(t.strength(DURATION + 1.0), 0.0);
        assert_eq!(t.recharge(5.0), 0.0, "no recharge while on");
    }

    #[test]
    fn the_flourish_flashes_held_up_and_ends_cancelable() {
        let m = &FLOURISH;
        assert!(FLASH_AT < m.len && m.locked.1 <= m.cancels[0].from);
        assert!(m.invulnerable.0 <= FLASH_AT && FLASH_AT < m.invulnerable.1);
        assert!(m.hold.1 >= FLASH_AT, "in the air it hangs through the flash");
        // (a whole turn: 360 degrees in all, back facing where he did)
        let turned: f32 = (0..m.len).map(|t| crate::script::eval(m.turn, t as f32, 0.0)).sum();
        assert!((turned - 360.0).abs() < 1.0, "{turned}");
    }

    #[test]
    fn status_ticks_are_never_boosted() {
        clear();
        assert_eq!(damage(Attack::Punch), 1.0, "off: nothing");
        assert_eq!(tempo(Some(crate::script::IMBUE)), 1.0);
    }
}
