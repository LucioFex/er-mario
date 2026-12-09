//! Mario's body against the enemies' (collision with enemies and bosses). SM64 only knows the
//! map's triangles, and the Tarnished is placed wherever Mario is every frame, so Mario walked
//! straight through knights, beasts and bosses alike and fought from inside them. Now every SM64
//! tick he's eased out of the upright bodies he's sunk into, flat (never up or down):
//! - he slides round a body he runs into, the way he slides along a wall;
//! - a boss walking into him shoves him along (at most `MOST` a tick: no snap, no fling), and off a
//!   ledge if that's where it goes;
//! - a big beast's capsule is far wider than its legs: only its inner share counts, so he still gets
//!   under a dragon's belly between its legs' reach;
//! - landing on a head stays a stomp's business: the top band of a body pushes nothing in the air.
//! What moves Mario through on purpose leaves him alone (dodges, rolls, the hook's zip, rides,
//! Mega, the kart...), and so do the bodies the mod itself moves (thrown, juggled, carried, pulled).

use glam::{Vec2, Vec3};

/// Mario's body (SM64 units): radius, height
pub const MARIO_R: f32 = 34.0;
const MARIO_H: f32 = 150.0;
/// at most this far out a tick (units: ~12 m/s at 30 Hz), all bodies together
pub const MOST: f32 = 40.0;
/// coming back to it (out of a grab, a throw, a knockdown, a dodge...): the push grows from a
/// share of `MOST` to all of it over these ticks, so a body he was dropped in eases him out instead
/// of dragging him
const EASE_TICKS: f32 = 15.0;
const EASE_FROM: f32 = 0.15;
/// under this he's left inside (units): no shimmer at the edge
const SLOP: f32 = 1.5;
/// in the air, a body's top band this deep (units) is a stomp's, not a wall
const HEAD_BAND: f32 = 70.0;
/// a beast's capsule wider than this (units) counts down to `BIG_SHARE` of it at `BIG_AT`
const HUMAN_R: f32 = 90.0;
const BIG_AT: f32 = 220.0;
const BIG_SHARE: f32 = 0.7;

/// An upright body in SM64 space: its feet, capsule radius and height (units).
#[derive(Clone, Copy, Debug)]
pub struct Body {
    pub feet: Vec3,
    pub r: f32,
    pub h: f32,
}

/// The part of a capsule's radius that is really body (units).
pub fn solid_radius(r: f32) -> f32 {
    if r <= HUMAN_R {
        return r;
    }
    let t = ((r - HUMAN_R) / (BIG_AT - HUMAN_R)).clamp(0.0, 1.0);
    r * (1.0 + (BIG_SHARE - 1.0) * t)
}

/// How far (flat, SM64 x and z) Mario at `mario` moves out of `bodies` this tick, if at all.
/// `face`: his facing (SM64 radians), the way back out of a body he's right in the middle of;
/// `air`: off the ground.
pub fn push(mario: Vec3, face: f32, air: bool, bodies: &[Body], most: f32) -> Option<Vec2> {
    let me = Vec2::new(mario.x, mario.z);
    let mut out = Vec2::ZERO;
    for b in bodies {
        let top = b.feet.y + b.h;
        // above it or below it (another floor, a ledge)
        if mario.y > top - if air { HEAD_BAND } else { 10.0 } || mario.y + MARIO_H < b.feet.y + 10.0 {
            continue;
        }
        let d = me - Vec2::new(b.feet.x, b.feet.z);
        let len = d.length();
        let want = solid_radius(b.r) + MARIO_R;
        let gap = want - len;
        if gap <= SLOP {
            continue;
        }
        // (right in its middle: back out the way he came)
        let dir = if len > 1.0 { d / len } else { -Vec2::new(face.sin(), face.cos()) };
        out += dir * gap;
    }
    (out.length() > SLOP).then(|| out.clamp_length_max(most))
}

/// How far he may be pushed this tick: `ticks` since bodies last stopped holding him (0: just now).
pub fn most_after(ticks: u32) -> f32 {
    MOST * (ticks as f32 / EASE_TICKS).clamp(EASE_FROM, 1.0)
}

/// SM64 worker, every tick: whether bodies hold him now; how far they may push him (most_after).
pub fn engage(on: bool) -> f32 {
    use std::sync::atomic::{AtomicU32, Ordering};
    static TICKS: AtomicU32 = AtomicU32::new(0);
    if !on {
        TICKS.store(0, Ordering::Relaxed);
        return 0.0;
    }
    most_after(TICKS.fetch_add(1, Ordering::Relaxed).saturating_add(1))
}

/// The bodies of `targets` Mario collides with: enemies (not props, friends or allies) on their
/// feet and not in the mod's hands.
pub fn of(targets: &[crate::combat::Target]) -> Vec<Body> {
    targets
        .iter()
        .filter_map(|t| {
            let h = t.shootable()?;
            (!crate::unstack::busy(h) && !crate::juggle::is_pulled(h))
                .then(|| Body { feet: Vec3::from(t.sm), r: t.radius, h: t.height })
        })
        .collect()
}

/// Whether Mario in `action` goes through bodies on purpose (a dodge, a roll, a zip, a ride...).
pub fn passes(action: u32) -> bool {
    use crate::moves;
    const ACT_FLAG_INTANGIBLE: u32 = 0x0000_1000;
    // (knocked back, knocked down, thrown: SM64's hurt actions, and the dodges)
    const ACT_FLAG_INVULNERABLE: u32 = 0x0002_0000;
    const ACT_GROUP_CUTSCENE: u32 = 0x0000_0100;
    action & (ACT_FLAG_INTANGIBLE | ACT_FLAG_INVULNERABLE) != 0
        || action & 0x1C0 == ACT_GROUP_CUTSCENE
        || moves::untouchable(action)
        || matches!(
            action,
            crate::roll::ACT_ER_ROLL | moves::ACT_ER_ZIP | crate::colossus::ACT_ER_CLING | crate::grab::ACT_ER_GRABBED | crate::bossride::ACT_ER_BOSS_RIDE | moves::ACT_ER_GLIDE
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn knight(x: f32, z: f32) -> Body {
        Body { feet: Vec3::new(x, 0.0, z), r: 50.0, h: 180.0 }
    }

    #[test]
    fn walked_into_he_slides_out() {
        let p = push(Vec3::new(60.0, 0.0, 0.0), 0.0, false, &[knight(0.0, 0.0)], MOST).unwrap();
        assert!(p.x > 0.0 && p.y.abs() < 1e-3);
        // just out: at its edge
        assert!((60.0 + p.x - (50.0 + MARIO_R)).abs() < 1e-3);
    }

    #[test]
    fn apart_nothing() {
        assert!(push(Vec3::new(200.0, 0.0, 0.0), 0.0, false, &[knight(0.0, 0.0)], MOST).is_none());
        // touching, within the slop
        assert!(push(Vec3::new(50.0 + MARIO_R - 1.0, 0.0, 0.0), 0.0, false, &[knight(0.0, 0.0)], MOST).is_none());
    }

    #[test]
    fn a_boss_on_top_of_him_shoves_at_most_a_step() {
        let boss = Body { feet: Vec3::ZERO, r: 300.0, h: 800.0 };
        let p = push(Vec3::new(10.0, 0.0, 0.0), 0.0, false, &[boss], MOST).unwrap();
        assert!((p.length() - MOST).abs() < 1e-3 && p.x > 0.0);
    }

    #[test]
    fn in_its_very_middle_he_backs_out_the_way_he_came() {
        // facing +z (SM64 face angle 0): out toward -z
        let p = push(Vec3::new(0.0, 0.0, 0.0), 0.0, false, &[knight(0.0, 0.0)], MOST).unwrap();
        assert!(p.y < 0.0 && p.x.abs() < 1e-3);
    }

    #[test]
    fn coming_down_on_a_head_is_a_stomp_not_a_wall() {
        let k = knight(0.0, 0.0);
        assert!(push(Vec3::new(20.0, 150.0, 0.0), 0.0, true, &[k], MOST).is_none());
        // lower down its side, in the air: pushed off
        assert!(push(Vec3::new(20.0, 60.0, 0.0), 0.0, true, &[k], MOST).is_some());
        // on another floor
        assert!(push(Vec3::new(20.0, 400.0, 0.0), 0.0, false, &[k], MOST).is_none());
        assert!(push(Vec3::new(20.0, -300.0, 0.0), 0.0, false, &[k], MOST).is_none());
    }

    #[test]
    fn back_from_a_grab_he_is_eased_out() {
        assert!((most_after(0) - MOST * EASE_FROM).abs() < 1e-4);
        assert!(most_after(5) < most_after(10));
        assert_eq!(most_after(100), MOST);
        let boss = Body { feet: Vec3::ZERO, r: 300.0, h: 800.0 };
        let p = push(Vec3::new(10.0, 0.0, 0.0), 0.0, false, &[boss], most_after(0)).unwrap();
        assert!(p.length() <= MOST * EASE_FROM + 1e-4);
    }

    #[test]
    fn a_beast_counts_only_its_inner_body() {
        assert_eq!(solid_radius(50.0), 50.0);
        assert!((solid_radius(BIG_AT) - BIG_AT * BIG_SHARE).abs() < 1e-3);
        assert!(solid_radius(150.0) < 150.0 && solid_radius(150.0) > 150.0 * BIG_SHARE);
    }

    #[test]
    fn between_two_he_is_squeezed_out_sideways() {
        let p = push(Vec3::new(0.0, 0.0, 10.0), 0.0, false, &[knight(-60.0, 0.0), knight(60.0, 0.0)], MOST).unwrap();
        assert!(p.x.abs() < 1e-3 && p.y > 0.0);
    }
}
