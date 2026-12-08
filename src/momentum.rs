//! The hammer's momentum (Part 16): the hammer was the least used weapon ("it's slow, a hit slows
//! the screen down and you wait"). Its blows play quicker now, and every hammer blow that lands in
//! a string adds a stack (at most MAX): the hammer's own actions and moves play PER_STACK faster a
//! stack (lib.rs ticks SM64 that much faster while one plays, as Mega Mario's pace does the other
//! way), a chime a note higher each; at MAX its blows fling regular enemies (combat.rs, pinball).
//! The stacks go LINGER s after the last landed blow, or on a hurt.

use std::sync::Mutex;
use std::time::Instant;

/// stacks at most, the pace each adds, how long they last after the last landed blow (s)
pub const MAX: u8 = 3;
const PER_STACK: f32 = 0.1;
const LINGER: f32 = 1.2;
/// the hammer's blows play this much quicker even with no stack (its wind-ups were a wait)
const BASE: f32 = 1.15;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Stacks {
    n: u8,
    last: f32,
}

impl Stacks {
    /// A blow landed at `now` (s): one more (the same swing's hits on a crowd count once:
    /// within `SAME_SWING` of the last).
    fn landed(self, now: f32) -> Stacks {
        let n = self.at(now);
        if n > 0 && now - self.last < SAME_SWING {
            return Stacks { n, last: now };
        }
        Stacks { n: (n + 1).min(MAX), last: now }
    }

    /// The stacks still on at `now` (s).
    fn at(self, now: f32) -> u8 {
        if now - self.last > LINGER {
            0
        } else {
            self.n
        }
    }
}

/// one swing striking several enemies within this long (s) is one stack
const SAME_SWING: f32 = 0.15;

/// The pace of the hammer's blows with `n` stacks.
fn pace_of(n: u8) -> f32 {
    BASE + PER_STACK * n.min(MAX) as f32
}

static STATE: Mutex<Option<(Instant, Stacks)>> = Mutex::new(None);

fn now_s(epoch: Instant) -> f32 {
    epoch.elapsed().as_secs_f32()
}

/// Game thread: a hammer blow landed (combat.rs). The new count, when it rose.
pub fn landed() -> Option<u8> {
    let mut s = STATE.lock().unwrap_or_else(|e| e.into_inner());
    let (epoch, st) = s.get_or_insert_with(|| (Instant::now(), Stacks { n: 0, last: -100.0 }));
    let now = now_s(*epoch);
    let before = st.at(now);
    *st = st.landed(now);
    (st.n > before).then_some(st.n)
}

/// The stacks on now.
pub fn stacks() -> u8 {
    let s = STATE.lock().unwrap_or_else(|e| e.into_inner());
    s.as_ref().map_or(0, |(epoch, st)| st.at(now_s(*epoch)))
}

/// All the stacks on: the hammer's blows fling (combat.rs).
pub fn full() -> bool {
    stacks() >= MAX
}

/// Mario was hurt: the momentum's lost.
pub fn lose() {
    *STATE.lock().unwrap_or_else(|e| e.into_inner()) = None;
}

/// How fast SM64 runs Mario now (lib.rs): `hammer_move` (one of the hammer's actions or scripted
/// moves plays) at its pace, else 1.
pub fn pace(hammer_move: bool) -> f32 {
    if hammer_move {
        pace_of(stacks())
    } else {
        1.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn landed_blows_stack_up_to_three_and_linger() {
        let s = Stacks { n: 0, last: -100.0 };
        let s = s.landed(0.0);
        assert_eq!(s.at(0.0), 1);
        let s = s.landed(0.5).landed(1.0).landed(1.5);
        assert_eq!(s.at(1.5), MAX);
        // (gone LINGER after the last)
        assert_eq!(s.at(1.5 + LINGER - 0.01), MAX);
        assert_eq!(s.at(1.5 + LINGER + 0.01), 0);
        // (after it lapsed, a blow starts over at one)
        assert_eq!(s.landed(5.0).at(5.0), 1);
    }

    #[test]
    fn one_swing_through_a_crowd_is_one_stack() {
        let s = Stacks { n: 0, last: -100.0 }.landed(0.0).landed(0.03).landed(0.06);
        assert_eq!(s.at(0.06), 1);
    }

    #[test]
    fn the_pace_rises_with_the_stacks() {
        assert!((pace_of(0) - 1.15).abs() < 1e-6);
        assert!((pace_of(3) - 1.45).abs() < 1e-6);
        assert!((pace_of(9) - 1.45).abs() < 1e-6);
        assert_eq!(pace(false), 1.0);
    }
}
