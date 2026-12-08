//! L2's parkour (Part 15): on the ground L2 is the roll (Super Mario Odyssey's, libsm64's
//! ACT_ER_ROLL in er_moves.c): a ball where the stick points, faster down slopes, boosted by L2
//! again; A a long jump with its speed, X the tackle (a slide kick), B the dash. The scenery joins
//! in: into a wall with an enemy near, Mario kicks off it in a flying kick at it (the wall kick
//! strike, ACT_ER_WALL_STRIKE; SM64's own wall kick too, three an airtime); a regular enemy struck
//! with a drop right behind it goes over the edge (the ring-out); off a crest at speed the ball
//! flies on. A ground pound's landing rolls on with the stick pushed, or springs up with A.
//! Rolling into enemies bowls the small ones up, knocks the medium ones down and bounces Mario off
//! the big ones. Here: the rules (pure, tested) and the little state they need.

use std::sync::Mutex;

use glam::Vec3;

use crate::moves::Request;

pub const ACT_ER_ROLL: u32 = 0x0080_047E;
pub const ACT_ER_WALL_STRIKE: u32 = 0x0080_08B7;
pub const ACT_GROUND_POUND_LAND: u32 = 0x0080_023C;
pub const ACT_WALL_KICK_AIR: u32 = 0x0300_0886;
pub const ACT_BACKFLIP: u32 = 0x0100_0883;
/// SM64's ACT_IDLE (the tuck let go for the grab or the hook)
pub const ACT_IDLE: u32 = 0x0C40_0201;
/// the roll's arg: from a tuck, out of a ground pound's landing
pub const FROM_TUCK: u32 = 0;
pub const FROM_POUND: u32 = 1;
/// the tuck's length (ticks): R3 / RT in it end it for the grab / the hook
pub const TUCK: u32 = 4;

/// the wall strike reaches an enemy this far (m, off its body), three an airtime
const STRIKE_REACH: f32 = 8.0;
const STRIKES: u8 = 3;
/// a soft-locked enemy is preferred over a nearer one unless that one is this much nearer (m)
const STICKY_BONUS: f32 = 2.5;
/// the pound jump: A this soon (ticks) after a ground pound lands; its rise (SM64 units a tick)
const POUND_JUMP_WITHIN: u32 = 6;
pub const POUND_JUMP_UP: f32 = 72.0;
/// the stick pushed this far (0..1) as a pound lands: it rolls on
const POUND_ROLL_STICK: f32 = 0.5;
/// the ring-out: how far past the enemy the drop is looked for, how deep it must be (m); the
/// landing's damage by the drop (% of max HP a metre, its floor and top); this deep or no floor in
/// reach (an abyss): the fall finishes it
const EDGE_PAST: f32 = 1.5;
const EDGE_DEPTH: f32 = 4.0;
const EDGE_REACH: f32 = 40.0;
const DROP_PCT: f32 = 2.5;
const DROP_MIN: f32 = 8.0;
const DROP_MAX: f32 = 40.0;
const DROP_KILL: f32 = 16.0;
/// thrown over the edge: out and up (m/s)
pub const RING_OUT_SPEED: f32 = 9.0;
pub const RING_OUT_UP: f32 = 3.0;
/// bowled in one roll: a STRIKE!
const STRIKE_BOWLED: usize = 3;

/// Whether L2 on the ground may start the roll from `action` (SM64's, last tick): standing,
/// walking, running, landing, the end of the dash; not a blow, not invulnerable (the dash
/// itself), not in water or a cutscene, not already rolling.
pub fn may_start(action: u32) -> bool {
    const GROUP: u32 = 0x1C0;
    const STATIONARY: u32 = 0x000;
    const MOVING: u32 = 0x040;
    const ATTACKING: u32 = 0x0080_0000;
    const INVULNERABLE: u32 = 0x0002_0000;
    const WATER_OR_TEXT: u32 = 0x2000_0000;
    const INTANGIBLE: u32 = 0x0000_1000;
    let group = action & GROUP;
    (group == STATIONARY || group == MOVING)
        && action & (ATTACKING | INVULNERABLE | WATER_OR_TEXT | INTANGIBLE) == 0
        && action != ACT_ER_ROLL
}

/// What a ground pound's landing turns into: rolling on (the stick pushed as it lands), the pound
/// jump (A soon after), or nothing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PoundExit {
    Roll,
    Jump,
}

/// `ticks`: how long he's been in the landing (0 its first tick), `stick` how far the stick is
/// pushed (0..1), `a` A pressed this tick.
pub fn pound_exit(ticks: u32, stick: f32, a: bool) -> Option<PoundExit> {
    if a && ticks < POUND_JUMP_WITHIN {
        return Some(PoundExit::Jump);
    }
    (ticks <= 1 && stick >= POUND_ROLL_STICK).then_some(PoundExit::Roll)
}

/// A candidate for the wall strike: its key, its chest (Elden Ring, m), how far off its body Mario
/// is (m).
#[derive(Clone, Copy, Debug)]
pub struct Cand {
    pub key: u64,
    pub chest: Vec3,
    pub gap: f32,
}

/// The enemy the wall strike flies at: within reach and in sight (`visible`), the soft-locked one
/// (combat::sticky) unless another is clearly nearer, else the nearest.
pub fn strike_target(cands: &[Cand], sticky: Option<u64>, visible: impl Fn(&Cand) -> bool) -> Option<Cand> {
    let mut best: Option<(f32, Cand)> = None;
    for c in cands.iter().filter(|c| c.gap <= STRIKE_REACH) {
        let score = c.gap - if Some(c.key) == sticky { STICKY_BONUS } else { 0.0 };
        if best.as_ref().is_some_and(|(s, _)| *s <= score) {
            continue;
        }
        if visible(c) {
            best = Some((score, *c));
        }
    }
    best.map(|(_, c)| c)
}

/// The ring-out's landing: its share of max HP and whether the fall finishes it, by the drop
/// (m; None: no floor within reach).
pub fn ring_out_pct(drop: Option<f32>) -> (f32, bool) {
    match drop {
        Some(d) if d < DROP_KILL => ((d * DROP_PCT).clamp(DROP_MIN, DROP_MAX), false),
        _ => (100.0, true),
    }
}

/// A drop right behind an enemy (`feet`, Elden Ring) struck along `dir` (flat): None if there's
/// floor there (or a wall in between: the WALL! takes that), else the drop's depth (m; None in it:
/// an abyss). `ray(from, to)`: the map's first hit.
pub fn edge_behind(feet: Vec3, dir: Vec3, ray: impl Fn(Vec3, Vec3) -> Option<Vec3>) -> Option<Option<f32>> {
    let dir = dir.with_y(0.0).normalize_or_zero();
    if dir == Vec3::ZERO {
        return None;
    }
    let probe = feet + dir * EDGE_PAST;
    if ray(feet + Vec3::Y * 0.5, probe + Vec3::Y * 0.5).is_some() {
        return None;
    }
    if ray(probe + Vec3::Y, probe - Vec3::Y * EDGE_DEPTH).is_some() {
        return None;
    }
    Some(ray(probe, probe - Vec3::Y * EDGE_REACH).map(|hit| feet.y - hit.y))
}

struct State {
    /// wall strikes used this airtime
    strikes: u8,
    /// the regular enemies bowled over in this roll (a STRIKE! at three)
    bowled: Vec<u64>,
    /// the action before, for fresh starts (a wall kick, a pound's landing) and how long in it
    last: u32,
    since: u32,
    /// what the roll's hits asked of Mario (a bounce off a big body, the strike's pop-up)
    request: Option<Request>,
}

static STATE: Mutex<State> = Mutex::new(State { strikes: 0, bowled: Vec::new(), last: 0, since: 0, request: None });

/// Each tick, with SM64's action now: the airtime's strikes come back on the ground, a new roll
/// starts its count. Returns how long (ticks) he's been in this action (0: it just began).
pub fn tick(action: u32) -> u32 {
    let mut s = STATE.lock().unwrap_or_else(|e| e.into_inner());
    if action != s.last {
        s.since = 0;
        if action == ACT_ER_WALL_STRIKE {
            s.strikes = s.strikes.saturating_add(1);
        }
        if action != ACT_ER_ROLL {
            s.bowled.clear();
        }
    } else {
        s.since = s.since.saturating_add(1);
    }
    s.last = action;
    // (on his feet, not flying off a wall: the strikes come back)
    if action & 0x800 == 0 && action != ACT_ER_ROLL {
        s.strikes = 0;
    }
    s.since
}

/// A wall strike may still go this airtime.
pub fn strikes_left() -> bool {
    STATE.lock().unwrap_or_else(|e| e.into_inner()).strikes < STRIKES
}

/// A regular enemy bowled over by the roll: true on the third of one roll (a STRIKE!).
pub fn bowled(key: u64) -> bool {
    let mut s = STATE.lock().unwrap_or_else(|e| e.into_inner());
    if s.bowled.contains(&key) {
        return false;
    }
    s.bowled.push(key);
    s.bowled.len() == STRIKE_BOWLED
}

/// The roll ran into a big body: Mario flips back off it (SM64's backflip, facing it).
pub fn bounce_off() {
    STATE.lock().unwrap_or_else(|e| e.into_inner()).request.get_or_insert(Request::Action(ACT_BACKFLIP, 0));
}

/// The wall strike landed: he pops back up off it. True the first time this tick (its callout).
pub fn struck() -> bool {
    let mut s = STATE.lock().unwrap_or_else(|e| e.into_inner());
    if s.request.is_some() {
        return false;
    }
    s.request = Some(Request::Action(ACT_ER_WALL_STRIKE, 1));
    true
}

/// What the roll's hits ask of Mario this tick (lib.rs applies it before SM64's tick).
pub fn take_request() -> Option<Request> {
    STATE.lock().unwrap_or_else(|e| e.into_inner()).request.take()
}

/// Dead, reset, warped: nothing carries over.
pub fn clear() {
    let mut s = STATE.lock().unwrap_or_else(|e| e.into_inner());
    s.strikes = 0;
    s.bowled.clear();
    s.request = None;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_roll_starts_from_his_feet_only() {
        // ACT_IDLE, ACT_WALKING, ACT_DECELERATING, the dash's end, a landing
        for a in [0x0C40_0201, 0x0400_0440, 0x0400_0444, 0x0000_047D, 0x0400_0470] {
            assert!(may_start(a), "{a:#x}");
        }
        // a punch, the dash (invulnerable), a jump, swimming, the roll itself, the pound's landing
        for a in [0x0080_0380, 0x0002_047B, 0x0300_0880, 0x380022C0, ACT_ER_ROLL, ACT_GROUND_POUND_LAND] {
            assert!(!may_start(a), "{a:#x}");
        }
    }

    #[test]
    fn a_pound_rolls_on_or_springs_up() {
        assert_eq!(pound_exit(0, 0.8, false), Some(PoundExit::Roll));
        assert_eq!(pound_exit(0, 0.2, false), None);
        assert_eq!(pound_exit(3, 0.8, false), None);
        assert_eq!(pound_exit(2, 0.0, true), Some(PoundExit::Jump));
        assert_eq!(pound_exit(0, 0.9, true), Some(PoundExit::Jump));
        assert_eq!(pound_exit(6, 0.0, true), None);
    }

    #[test]
    fn the_strike_goes_for_the_locked_one_in_sight() {
        let c = |key, gap| Cand { key, chest: Vec3::ZERO, gap };
        let cands = [c(1, 3.0), c(2, 4.5), c(3, 9.0)];
        assert_eq!(strike_target(&cands, None, |_| true).map(|c| c.key), Some(1));
        // (locked on, a little farther: still that one)
        assert_eq!(strike_target(&cands, Some(2), |_| true).map(|c| c.key), Some(2));
        // (out of reach, locked or not)
        assert_eq!(strike_target(&[c(3, 9.0)], Some(3), |_| true).map(|c| c.key), None);
        // (behind a wall: the next one)
        assert_eq!(strike_target(&cands, None, |c| c.key != 1).map(|c| c.key), Some(2));
        assert!(strike_target(&cands, None, |_| false).is_none());
    }

    #[test]
    fn the_deeper_the_drop_the_harder_the_landing() {
        assert_eq!(ring_out_pct(Some(1.0)), (8.0, false));
        assert_eq!(ring_out_pct(Some(10.0)), (25.0, false));
        assert_eq!(ring_out_pct(Some(15.9)).1, false);
        assert_eq!(ring_out_pct(Some(20.0)), (100.0, true));
        assert_eq!(ring_out_pct(None), (100.0, true));
    }

    #[test]
    fn only_a_real_drop_is_an_edge() {
        let feet = Vec3::new(0.0, 10.0, 0.0);
        let dir = Vec3::X;
        // floor all the way: no edge
        let flat = |from: Vec3, to: Vec3| (to.y < from.y && to.y <= 10.0).then(|| Vec3::new(to.x, 10.0, to.z));
        assert_eq!(edge_behind(feet, dir, flat), None);
        // a cliff past 1 m: 12 m down
        let cliff = |from: Vec3, to: Vec3| {
            if to.y >= from.y {
                return None;
            }
            Some(if from.x > 1.0 { Vec3::new(from.x, -2.0, from.z) } else { Vec3::new(from.x, 10.0, from.z) }).filter(|h| h.y >= to.y)
        };
        assert_eq!(edge_behind(feet, dir, cliff), Some(Some(12.0)));
        // nothing below at all: an abyss
        assert_eq!(edge_behind(feet, dir, |_, _| None), Some(None));
        // a wall right behind: the WALL! instead
        assert_eq!(edge_behind(feet, dir, |from: Vec3, to: Vec3| (from.y == to.y).then_some(to)), None);
    }

    #[test]
    fn three_strikes_an_airtime_and_three_bowled_a_strike() {
        clear();
        tick(0x0C40_0201);
        for _ in 0..3 {
            assert!(strikes_left());
            tick(ACT_ER_WALL_STRIKE);
            tick(0x0300_0886);
        }
        assert!(!strikes_left());
        tick(0x0C40_0201);
        assert!(strikes_left());
        tick(ACT_ER_ROLL);
        assert!(!bowled(1));
        assert!(!bowled(1));
        assert!(!bowled(2));
        assert!(bowled(3));
        tick(0x0C40_0201);
        assert!(!bowled(3));
    }
}
