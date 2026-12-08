//! Cappy (Part 16, D-pad left; the Rock Mushroom's place): Super Mario Odyssey's cap throw, a quick
//! move for the combo and for getting about, no cooldown, no coins, one cap out at a time.
//! Tapped, the cap flies at the enemy aimed at (the nearest ahead within REACH) or straight ahead
//! OUT_FREE, spins where it stops for SPIN s (D-pad left held: up to SPIN_HELD) and flies back to
//! his head. It strikes on its way and while it spins (Attack::CapHit: small ones popped up, the
//! launchers' way; a big one **marked**: Mario's blows on it x MARK_BONUS for MARK_TIME s); while
//! it spins it drags small enemies within VORTEX m toward it; falling onto it in the air (or A near
//! it) bounces Mario up, the **cap jump**, once an airtime. Throwing doesn't touch his action, so
//! a string goes on through it. Drawn by hud.rs (the hook's spinning cap sprite).

use std::sync::Mutex;

use eldenring::cs::ChrIns;
use eldenring::position::HavokPosition;
use glam::Vec3;

use crate::combat::{self, Attack, Combat};
use crate::moves::Request;
use crate::{log, sm64, worker};

/// aimed at an enemy this far at most (m), else thrown this far ahead (m); its flight's time out
/// and back (ticks), its spin (ticks: tapped, held at most)
const REACH: f32 = 12.0;
const OUT_FREE: f32 = 8.0;
const OUT_TICKS: u32 = 8;
const BACK_TICKS: u32 = 8;
const SPIN: u32 = 30;
const SPIN_HELD: u32 = 75;
/// it strikes within this of its middle (m, beyond a body's radius)
const HIT_REACH: f32 = 0.7;
/// the spin drags small enemies this far round it toward it (m), this much a tick (m)
const VORTEX: f32 = 3.5;
const VORTEX_PULL: f32 = 0.06;
/// the cap jump: within this of the cap (m, his chest), its rise (SM64 units a tick), the speed
/// along kept
const JUMP_NEAR: f32 = 1.3;
const JUMP_NEAR_A: f32 = 1.8;
const JUMP_UP: f32 = 52.0;
const JUMP_KEEP: f32 = 0.7;
/// a mark on a big one: blows x this, this long (s)
pub const MARK_BONUS: f32 = 1.2;
const MARK_TIME: f32 = 3.0;
/// bigger than this is "big" (m: the hook's medium limits)
const BIG_WIDE: f32 = 1.4;
const BIG_TALL: f32 = 3.4;
/// his head over his feet (m)
const HEAD: f32 = 1.45;

const SOUND_THROW: i32 = 0x0437_8081;
const SOUND_CATCH: i32 = 0x0436_8081;
const SOUND_JUMP: i32 = 0x2400_8081;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Phase {
    Idle,
    Out { from: Vec3, to: Vec3, since: u32 },
    Spin { at: Vec3, since: u32 },
    Back { from: Vec3, since: u32 },
}

struct State {
    phase: Phase,
    /// the cap jump used this airtime
    jumped: bool,
    /// D-pad left down last tick
    was: bool,
    /// A down last tick (the cap jump's A is a press)
    a_was: bool,
    /// the cap jump's bounce and its tick (lib.rs takes it the next tick, or it's dropped)
    pending: Option<(Request, u32)>,
    /// marked big enemies: key, until (s since start)
    marks: Vec<(u64, std::time::Instant)>,
    spin: f32,
    /// where hud.rs draws it (and its spin), None on his head
    drawn: Option<(Vec3, f32)>,
}

static STATE: Mutex<State> = Mutex::new(State { phase: Phase::Idle, jumped: false, was: false, a_was: false, pending: None, marks: Vec::new(), spin: 0.0, drawn: None });

/// Where the cap is at `t` ticks into its flight of `len` (eased out: quick, then settling).
fn along(from: Vec3, to: Vec3, t: u32, len: u32) -> Vec3 {
    let p = (t as f32 / len.max(1) as f32).clamp(0.0, 1.0);
    from.lerp(to, 1.0 - (1.0 - p) * (1.0 - p))
}

/// The phase after this tick: `held` D-pad left still down, `now` the tick.
fn next(phase: Phase, held: bool, now: u32, head: Vec3) -> Phase {
    match phase {
        Phase::Out { to, since, .. } if now.wrapping_sub(since) >= OUT_TICKS => Phase::Spin { at: to, since: now },
        Phase::Spin { at, since } => {
            let age = now.wrapping_sub(since);
            if age >= SPIN_HELD || (age >= SPIN && !held) {
                Phase::Back { from: at, since: now }
            } else {
                phase
            }
        }
        Phase::Back { since, .. } if now.wrapping_sub(since) >= BACK_TICKS => {
            let _ = head;
            Phase::Idle
        }
        p => p,
    }
}

/// Where the cap is now (None: on his head).
fn place(phase: Phase, now: u32, head: Vec3) -> Option<Vec3> {
    match phase {
        Phase::Idle => None,
        Phase::Out { from, to, since } => Some(along(from, to, now.wrapping_sub(since), OUT_TICKS)),
        Phase::Spin { at, .. } => Some(at),
        Phase::Back { from, since } => Some(along(from, head, now.wrapping_sub(since), BACK_TICKS)),
    }
}

/// Whether the cap jump goes now: in the air, the jump not used, the cap spinning, him falling onto
/// it (or A, a little farther).
fn cap_jump(phase: Phase, air: bool, jumped: bool, falling: bool, a: bool, chest: Vec3) -> bool {
    let Phase::Spin { at, .. } = phase else { return false };
    let d = chest.distance(at);
    air && !jumped && ((falling && d <= JUMP_NEAR) || (a && d <= JUMP_NEAR_A))
}

/// What lib.rs hands over every SM64 tick.
pub struct In {
    /// D-pad left down now
    pub held: bool,
    /// a throw may start (no menu, on his own feet, not dead, not riding...)
    pub allowed: bool,
    pub a_pressed: bool,
    pub feet: Vec3,
    /// where he faces (flat)
    pub facing: Vec3,
    pub air: bool,
    /// SM64's velocity (units a tick)
    pub vel: [f32; 3],
    pub origin: [f32; 3],
    pub tick: u32,
}

/// Game thread, every SM64 tick.
pub fn tick(i: &In, combat: &mut Combat, player: &ChrIns) {
    let mut s = STATE.lock().unwrap_or_else(|e| e.into_inner());
    let head = i.feet + Vec3::Y * HEAD;
    let pressed = i.held && !s.was;
    s.was = i.held;
    let a_fresh = i.a_pressed && !s.a_was;
    s.a_was = i.a_pressed;
    if !i.air {
        s.jumped = false;
    }
    s.marks.retain(|(_, t)| t.elapsed().as_secs_f32() < MARK_TIME);
    // the throw
    if pressed && i.allowed && s.phase == Phase::Idle {
        let to = aim(head, i.facing, i.origin).unwrap_or(head + i.facing.with_y(0.0).normalize_or(Vec3::Z) * OUT_FREE);
        s.phase = Phase::Out { from: head, to, since: i.tick };
        log(format!("cappy: thrown {:.1} m", head.distance(to)));
        sound(SOUND_THROW, 0.45);
    }
    // the cap jump
    let chest = i.feet + Vec3::Y * 0.8;
    if i.allowed && cap_jump(s.phase, i.air, s.jumped, i.vel[1] < 0.0, a_fresh, chest) {
        s.jumped = true;
        s.pending = Some((Request::Bounce([i.vel[0] * JUMP_KEEP, JUMP_UP, i.vel[2] * JUMP_KEEP]), i.tick));
        if let Some(at) = place(s.phase, i.tick, head) {
            s.phase = Phase::Back { from: at, since: i.tick };
            crate::impact::glint(at, [1.0, 1.0, 1.0, 0.9], 0.6);
        }
        log("cappy: cap jump");
        sound(SOUND_JUMP, 0.0);
        crate::style::flow();
    }
    let before = s.phase;
    s.phase = next(s.phase, i.held, i.tick, head);
    if matches!(before, Phase::Back { .. }) && s.phase == Phase::Idle {
        sound(SOUND_CATCH, 0.35);
    }
    let Some(at) = place(s.phase, i.tick, head) else {
        s.drawn = None;
        return;
    };
    s.spin += 0.6;
    s.drawn = Some((at, s.spin));
    let spinning = matches!(s.phase, Phase::Spin { .. });
    let striking = matches!(s.phase, Phase::Out { .. } | Phase::Spin { .. });
    drop(s);
    if !striking {
        return;
    }
    // its strikes, and the spin's vortex
    let near = combat::nearby(&HavokPosition(at.x, at.y, at.z, 0.0), VORTEX + 2.0, i.origin);
    let mut hits = Vec::new();
    for (k, t) in near.iter().enumerate() {
        let Some(h) = t.shootable() else { continue };
        let feet = Vec3::new(t.er.0, t.er.1, t.er.2);
        let (r, ht) = (t.radius * crate::scale(), t.height * crate::scale());
        let flat = (feet - at).with_y(0.0).length();
        let level = at.y >= feet.y - 0.5 && at.y <= feet.y + ht + 0.5;
        if flat <= r + HIT_REACH && level {
            hits.push((k, Attack::CapHit, false));
            if (r > BIG_WIDE || ht > BIG_TALL) && mark(t.key()) {
                crate::style::callout("MARKED", Some(feet + Vec3::Y * (ht + 0.4)), [1.0, 0.9, 0.4], false, 0.0);
                log("cappy: marked a big one");
            }
        } else if spinning && flat <= VORTEX && crate::juggle::pull_size(h, r, ht) == crate::juggle::PullSize::Small {
            // (drawn in: the far side of it mirrored, shove_back pushes away from that)
            let from = feet * 2.0 - Vec3::new(at.x, feet.y, at.z);
            combat::shove_back(h, from, VORTEX_PULL);
        }
    }
    if !hits.is_empty() {
        combat.deal(player, &near, &hits, i.tick);
    }
}

/// The nearest enemy ahead within REACH (its chest), the cap's aim.
fn aim(head: Vec3, facing: Vec3, origin: [f32; 3]) -> Option<Vec3> {
    let ahead = facing.with_y(0.0).normalize_or(Vec3::Z);
    combat::nearby(&HavokPosition(head.x, head.y, head.z, 0.0), REACH, origin)
        .iter()
        .filter(|t| t.shootable().is_some())
        .map(|t| Vec3::new(t.er.0, t.er.1 + (t.height * crate::scale() * 0.5).min(1.2), t.er.2))
        .filter(|c| {
            let d = (*c - head).with_y(0.0);
            d.length() <= REACH && d.normalize_or_zero().dot(ahead) > 0.5
        })
        .min_by(|a, b| a.distance(head).total_cmp(&b.distance(head)))
}

/// Marks `key` (a big one); false if it was marked already.
fn mark(key: u64) -> bool {
    let mut s = STATE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(m) = s.marks.iter_mut().find(|(k, _)| *k == key) {
        m.1 = std::time::Instant::now();
        return false;
    }
    s.marks.push((key, std::time::Instant::now()));
    true
}

/// Mario's blows on `key`: x MARK_BONUS while it's marked (combat.rs).
pub fn mark_bonus(key: u64) -> f32 {
    let s = STATE.lock().unwrap_or_else(|e| e.into_inner());
    if s.marks.iter().any(|(k, t)| *k == key && t.elapsed().as_secs_f32() < MARK_TIME) {
        MARK_BONUS
    } else {
        1.0
    }
}

/// The cap jump's bounce, once (lib.rs applies it with the tick's other requests); one a couple of
/// ticks old (another request had the tick) is dropped: no late launch off the ground.
pub fn take_request(tick: u32) -> Option<Request> {
    let mut s = STATE.lock().unwrap_or_else(|e| e.into_inner());
    match s.pending {
        Some((r, at)) if tick.wrapping_sub(at) <= 1 => {
            s.pending = None;
            Some(r)
        }
        Some(_) => {
            s.pending = None;
            None
        }
        None => None,
    }
}

/// What hud.rs draws: where the cap is and its spin (radians); None on his head.
pub fn sprite() -> Option<(Vec3, f32)> {
    STATE.lock().unwrap_or_else(|e| e.into_inner()).drawn
}

/// The cap is out (the HUD's icon lit).
pub fn out() -> bool {
    STATE.lock().unwrap_or_else(|e| e.into_inner()).phase != Phase::Idle
}

/// Death, a load: the cap's back on his head.
pub fn clear() {
    let mut s = STATE.lock().unwrap_or_else(|e| e.into_inner());
    s.phase = Phase::Idle;
    s.pending = None;
    s.marks.clear();
    s.drawn = None;
}

/// The world's origin shifted by `d` (lib.rs): the cap's places with it.
pub fn shift(d: Vec3) {
    let mut s = STATE.lock().unwrap_or_else(|e| e.into_inner());
    s.phase = match s.phase {
        Phase::Out { from, to, since } => Phase::Out { from: from + d, to: to + d, since },
        Phase::Spin { at, since } => Phase::Spin { at: at + d, since },
        Phase::Back { from, since } => Phase::Back { from: from + d, since },
        p => p,
    };
    s.drawn = s.drawn.map(|(p, spin)| (p + d, spin));
}

fn sound(bits: i32, volume: f32) {
    worker::call("cappy sound", move |_| unsafe {
        if volume <= 0.0 {
            sm64::sm64_play_sound_global(bits);
        } else {
            sm64::sm64_play_sound_volume(bits, volume);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_flies_out_spins_and_comes_back() {
        let head = Vec3::new(0.0, 1.45, 0.0);
        let mut p = Phase::Out { from: head, to: Vec3::new(0.0, 1.45, 8.0), since: 0 };
        // (out: quick, then settling, there at OUT_TICKS)
        assert!(place(p, 4, head).unwrap().z > 4.0);
        for t in 1..=OUT_TICKS {
            p = next(p, false, t, head);
        }
        assert!(matches!(p, Phase::Spin { .. }));
        // (tapped: SPIN ticks; then back, and on his head again)
        for t in OUT_TICKS + 1..=OUT_TICKS + SPIN {
            p = next(p, false, t, head);
        }
        assert!(matches!(p, Phase::Back { .. }));
        for t in OUT_TICKS + SPIN + 1..=OUT_TICKS + SPIN + BACK_TICKS {
            p = next(p, false, t, head);
        }
        assert_eq!(p, Phase::Idle);
        assert_eq!(place(p, 100, head), None);
    }

    #[test]
    fn held_it_spins_longer_but_not_forever() {
        let head = Vec3::ZERO;
        let mut p = Phase::Spin { at: Vec3::X, since: 0 };
        for t in 1..SPIN_HELD {
            p = next(p, true, t, head);
            assert!(matches!(p, Phase::Spin { .. }), "tick {t}");
        }
        p = next(p, true, SPIN_HELD, head);
        assert!(matches!(p, Phase::Back { .. }));
    }

    #[test]
    fn the_cap_jump_wants_the_air_a_spinning_cap_and_once() {
        let spin = Phase::Spin { at: Vec3::new(0.0, 2.0, 0.0), since: 0 };
        let chest = Vec3::new(0.0, 2.5, 0.0);
        assert!(cap_jump(spin, true, false, true, false, chest));
        // (rising past it: no; A a little farther: yes)
        assert!(!cap_jump(spin, true, false, false, false, chest));
        assert!(cap_jump(spin, true, false, false, true, Vec3::new(0.0, 3.5, 0.0)));
        // (on the ground, used already, or the cap on its way: no)
        assert!(!cap_jump(spin, false, false, true, false, chest));
        assert!(!cap_jump(spin, true, true, true, false, chest));
        assert!(!cap_jump(Phase::Out { from: Vec3::ZERO, to: Vec3::Y * 2.0, since: 0 }, true, false, true, false, chest));
    }
}
