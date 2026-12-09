//! The POW Block (Part 17, D-pad left; Cappy's place): Mario Bros.' block, summoned over his head
//! and punched from below. A tap: he punches straight up (script.rs POW_PUNCH), a block pops in over
//! his head, and at the punch's impact the ground shakes: a shockwave rolls out to REACH m and every
//! enemy standing on it takes a small hit (Attack::Pow) that topples it, the regular-sized ones
//! popped up into the air (the launchers' way, combat.rs); the ones already off the ground (juggled,
//! flying, thrown) feel nothing, it's only the ground that shakes. The block has MAX_USES hits in it
//! (100%, 75%, 50% of its size) and wins one back every RECHARGE_TICKS; with none, a tap is a dull
//! no. powfx.rs draws the block and the wave, all in 3D, from `snap`.

use std::sync::Mutex;
use std::time::Instant;

use eldenring::cs::{ChrIns, FieldInsHandle};
use eldenring::position::HavokPosition;
use glam::Vec3;

use crate::combat::{self, Attack, Combat};
use crate::script::Ease::*;
use crate::script::{k, Cancel, Clip, Move, ALL, BASE};
use crate::{log, sm64, worker};

/// hits in the block, and the ticks (30 a second) to win one back: 15 s
pub const MAX_USES: u8 = 3;
pub const RECHARGE_TICKS: u32 = 450;
/// the wave's reach (m, from his feet to an enemy's body)
pub const REACH: f32 = 9.0;
/// the punch lands on this tick of its move; its action starts about LEAD ticks after the request
pub const IMPACT_AT: u16 = 4;
const LEAD: u32 = 1;
/// enemies' bodies reach this far past their middle (m): the roster's search margin
const BODY_MOST: f32 = 15.0;
/// the enemies' feet within these of his (m, down and up): about his height, as the Specials' bursts
const BELOW: f32 = -5.0;
const ABOVE: f32 = 4.0;
/// the block hangs this far over his feet (its underside, m) at its full size
pub const HANG: f32 = 1.7;

const SOUND_THUMP: i32 = 0x0460_8081;
const SOUND_NO: i32 = 0x700E_0081;

const FIRST_PUNCH: i32 = 0x67;
const SECOND_PUNCH_FAST: i32 = 0x6A;
const GENERAL_LAND: i32 = 0x57;
const SWISH: u32 = 0x305C_0081;
const HOO: u32 = 0x241F_8081;

/// The punch up: a short crouch, then the fist driven straight overhead into the block (impact at
/// IMPACT_AT). In the air he hangs there through it (no gravity for a few ticks).
pub const PUNCH: Move = Move {
    name: "POW punch",
    len: 20,
    clips: &[Clip { from: 0, anim: FIRST_PUNCH, frames: &[k(0, 0.0, Linear)] }, Clip { from: 3, anim: SECOND_PUNCH_FAST, frames: &[] }, Clip { from: 12, anim: GENERAL_LAND, frames: &[] }],
    pitch: &[k(0, 0.0, Linear), k(2, 8.0, Out), k(4, -14.0, Out), k(14, 0.0, InOut)],
    // (it hangs in the air through the punch)
    hold: (0, 12),
    squash: &[k(0, 1.0, Linear), k(2, 0.88, Out), k(4, 1.18, Out), k(11, 1.0, InOut)],
    dip: &[k(0, 0.0, Linear), k(2, 8.0, Out), k(4, 0.0, Out)],
    reach: &[k(0, 0.2, Linear), k(3, 0.45, Out), k(4, 1.0, Out), k(13, 1.0, Linear), k(19, 0.0, InOut)],
    // (straight overhead)
    reach_pitch: 90.0,
    cancels: &[Cancel { into: ALL, from: 12, on_hit: 12 }],
    sounds: &[(0, HOO, 0.0), (3, SWISH, 0.4)],
    locked: (0, 8),
    ..BASE
};

/// The block's hits and its recharge, all in ticks: pure.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Charges {
    pub n: u8,
    /// ticks towards the next hit won back
    pub fill: u32,
}

impl Charges {
    pub const FULL: Charges = Charges { n: MAX_USES, fill: 0 };

    /// One tick on.
    pub fn step(&mut self) {
        if self.n >= MAX_USES {
            self.fill = 0;
            return;
        }
        self.fill += 1;
        if self.fill >= RECHARGE_TICKS {
            self.n += 1;
            self.fill = 0;
        }
    }

    /// One hit used (false: none left). The recharge runs on as it was.
    pub fn spend(&mut self) -> bool {
        if self.n == 0 {
            return false;
        }
        self.n -= 1;
        true
    }

    /// How far to the next hit (0-1; 1 when it's full).
    pub fn progress(&self) -> f32 {
        if self.n >= MAX_USES {
            1.0
        } else {
            self.fill as f32 / RECHARGE_TICKS as f32
        }
    }
}

/// The block's size with `n` hits left in it (1 whole, then three quarters, then half).
pub fn block_size(n: u8) -> f32 {
    match n {
        0 | 1 => 0.5,
        2 => 0.75,
        _ => 1.0,
    }
}

/// Whether the wave takes an enemy: its feet `feet` and body `radius` (m), `airborne` (juggled,
/// flying, thrown), against his feet `me`. Within REACH of him (past its body), about his height.
pub fn takes(me: Vec3, feet: Vec3, radius: f32, airborne: bool) -> bool {
    let gap = ((feet - me).with_y(0.0).length() - radius).max(0.0);
    !airborne && gap <= REACH && (BELOW..=ABOVE).contains(&(feet.y - me.y))
}

fn airborne(h: &FieldInsHandle) -> bool {
    crate::juggle::is_juggled(h) || crate::bat::is_flying(h) || crate::knock::is_flying(h)
}

/// What powfx.rs draws: where the block hangs (his feet, following him until it is hit; the wave's
/// middle after), which way it faces, its size, when it came and when it was hit.
#[derive(Clone, Copy)]
pub struct Snap {
    pub feet: Vec3,
    pub yaw: f32,
    pub size: f32,
    pub since: Instant,
    pub hit: Option<Instant>,
}

/// the look is over this long after the hit (s)
pub const LOOK_SECS: f32 = 1.2;

struct State {
    charges: Charges,
    /// D-pad left down last tick
    was: bool,
    /// the tick the punch lands on, once a tap has started one
    due: Option<u32>,
    snap: Option<Snap>,
}

static STATE: Mutex<State> = Mutex::new(State { charges: Charges::FULL, was: false, due: None, snap: None });

/// What lib.rs hands over every SM64 tick.
pub struct In {
    /// D-pad left down now
    pub held: bool,
    /// a punch may start (no menu, on his own feet, not dead, not riding...)
    pub allowed: bool,
    /// his action is a scripted move now (the punch playing)
    pub playing: bool,
    pub feet: Vec3,
    /// his facing (SM64's radians)
    pub face_angle: f32,
    pub origin: [f32; 3],
    pub tick: u32,
}

/// Game thread, every SM64 tick. Some(move) when the punch is to start (lib.rs queues it).
pub fn tick(i: &In, combat: &mut Combat, player: &ChrIns) -> Option<u16> {
    let mut s = STATE.lock().unwrap_or_else(|e| e.into_inner());
    s.charges.step();
    let pressed = i.held && !s.was;
    s.was = i.held;
    if let Some(snap) = s.snap.as_mut().filter(|x| x.hit.is_none()) {
        snap.feet = i.feet;
    }
    if s.snap.is_some_and(|x| x.hit.is_some_and(|t| t.elapsed().as_secs_f32() > LOOK_SECS)) {
        s.snap = None;
    }
    // the punch coming down on the block
    if let Some(due) = s.due {
        if (i.tick.wrapping_sub(due) as i32) < 0 {
            return None;
        }
        s.due = None;
        let before = s.charges.n;
        if i.playing && s.charges.spend() {
            let size = block_size(before);
            let snap = Snap { feet: i.feet, yaw: s.snap.map_or(i.face_angle + 0.5, |x| x.yaw), size, since: s.snap.map_or_else(Instant::now, |x| x.since), hit: Some(Instant::now()) };
            s.snap = Some(snap);
            let left = s.charges.n;
            drop(s);
            let n = blast(i.feet, i.origin, i.tick, combat, player);
            log(format!("pow: hit at {:.0}% size, {n} enemies on the ground, {left} hits left", size * 100.0));
            crate::lakitu::shake(1.3);
            crate::lakitu::punch(0.08);
            crate::rumble::pulse(0.8, 0.55, 0.28);
            sound(SOUND_THUMP, 0.9);
        } else {
            s.snap = None;
            log("pow: the punch never played, no hit spent");
        }
        return None;
    }
    if pressed && i.allowed {
        if s.charges.n == 0 {
            let left = (RECHARGE_TICKS - s.charges.fill) / 30;
            drop(s);
            log(format!("pow: none left, the next in {left} s"));
            sound(SOUND_NO, 0.3);
            return None;
        }
        s.due = Some(i.tick.wrapping_add(LEAD + IMPACT_AT as u32));
        s.snap = Some(Snap { feet: i.feet, yaw: i.face_angle + 0.5, size: block_size(s.charges.n), since: Instant::now(), hit: None });
        log(format!("pow: punch ({} hits in the block)", s.charges.n));
        return Some(crate::script::POW_PUNCH);
    }
    None
}

/// The wave: hits every enemy on the ground within REACH (small damage, a heavy stance blow; the
/// regular-sized popped up). How many.
fn blast(me: Vec3, origin: [f32; 3], tick: u32, combat: &mut Combat, player: &ChrIns) -> usize {
    let near = combat::nearby(&HavokPosition(me.x, me.y, me.z, 0.0), REACH + BODY_MOST, origin);
    let hits: Vec<(usize, Attack, bool)> = near
        .iter()
        .enumerate()
        .filter(|(_, t)| t.shootable().is_some_and(|h| !t.friendly() && !t.is_prop() && takes(me, t.feet(), t.radius * crate::scale(), airborne(h))))
        .map(|(i, _)| (i, Attack::Pow, false))
        .collect();
    if !hits.is_empty() {
        for &(i, _, _) in hits.iter().take(6) {
            crate::impact::thud_small(near[i].feet());
        }
        combat.deal(player, &near, &hits, tick);
    }
    hits.len()
}

/// What powfx.rs and the HUD read.
pub fn snap() -> Option<Snap> {
    STATE.lock().unwrap_or_else(|e| e.into_inner()).snap
}

/// The hits left in the block, and how far to the next one (0-1).
pub fn hud() -> (u8, f32) {
    let s = STATE.lock().unwrap_or_else(|e| e.into_inner());
    (s.charges.n, s.charges.progress())
}

/// A punch is on (the HUD's icon lit).
pub fn active() -> bool {
    STATE.lock().unwrap_or_else(|e| e.into_inner()).snap.is_some()
}

/// Death, a load: the block's whole again.
pub fn clear() {
    let mut s = STATE.lock().unwrap_or_else(|e| e.into_inner());
    s.charges = Charges::FULL;
    s.due = None;
    s.snap = None;
}

/// The world's origin shifted by `d` (lib.rs): the block's place with it.
pub fn shift(d: Vec3) {
    let mut s = STATE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(x) = s.snap.as_mut() {
        x.feet += d;
    }
}

fn sound(bits: i32, volume: f32) {
    worker::call("pow sound", move |_| unsafe {
        sm64::sm64_play_sound_volume(bits, volume);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_hits_then_none_and_one_back_every_fifteen_seconds() {
        let mut c = Charges::FULL;
        assert!(c.spend() && c.spend() && c.spend());
        assert_eq!(c.n, 0);
        assert!(!c.spend());
        for _ in 0..RECHARGE_TICKS - 1 {
            c.step();
        }
        assert_eq!(c.n, 0);
        c.step();
        assert_eq!(c.n, 1);
        // (and so on, to three; no more than that)
        for _ in 0..RECHARGE_TICKS * 5 {
            c.step();
        }
        assert_eq!(c, Charges::FULL);
        assert_eq!(RECHARGE_TICKS, 15 * 30);
    }

    #[test]
    fn spending_does_not_restart_a_recharge_under_way() {
        let mut c = Charges::FULL;
        c.spend();
        for _ in 0..300 {
            c.step();
        }
        assert!((c.progress() - 300.0 / RECHARGE_TICKS as f32).abs() < 1e-6);
        c.spend();
        assert_eq!(c.fill, 300);
        assert_eq!(Charges::FULL.progress(), 1.0);
    }

    #[test]
    fn the_block_shrinks_with_each_hit() {
        assert_eq!([block_size(3), block_size(2), block_size(1)], [1.0, 0.75, 0.5]);
    }

    #[test]
    fn the_wave_takes_those_on_the_ground_in_reach_at_his_height() {
        let me = Vec3::new(10.0, 5.0, 10.0);
        let at = |dx: f32, dy: f32| me + Vec3::new(dx, dy, 0.0);
        assert!(takes(me, at(4.0, 0.0), 0.5, false));
        // (its body counts: the middle 9.5 m off, the edge 9)
        assert!(takes(me, at(9.5, 0.0), 0.5, false));
        assert!(!takes(me, at(9.6, 0.0), 0.5, false));
        // (a big body's edge in reach, its middle far)
        assert!(takes(me, at(14.0, 0.0), 5.0, false));
        // (up on a roof, down in a pit: no; a step up or down: yes)
        assert!(!takes(me, at(3.0, 4.5), 0.5, false));
        assert!(!takes(me, at(3.0, -5.5), 0.5, false));
        assert!(takes(me, at(3.0, 2.0), 0.5, false));
        // (in the air: nothing, it's only the ground that shakes)
        assert!(!takes(me, at(3.0, 0.0), 0.5, true));
    }

    #[test]
    fn the_punch_lands_on_its_impact_tick_and_can_be_cut_after() {
        let m = &PUNCH;
        assert!(m.windows.is_empty());
        assert!(m.len > IMPACT_AT + 8);
        // (locked through the impact, free to dash or jump a few ticks after)
        assert!(m.locked.1 > IMPACT_AT);
        assert!(m.cancels.iter().all(|c| c.from > IMPACT_AT + 4));
        // (the arm is straight up at the impact)
        assert_eq!(crate::script::eval(m.reach, IMPACT_AT as f32, 0.0), 1.0);
        assert_eq!(m.reach_pitch, 90.0);
        assert!(crate::script::MOVES[crate::script::POW_PUNCH as usize].name == m.name);
    }
}
