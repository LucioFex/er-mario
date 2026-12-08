//! Crowds that end up inside or on top of each other (Part 14): the mod moves enemies by writing
//! their position (the hook's drag, the beam's push and pull, knock-back landings, juggles), which
//! goes round the game's own character collision, and a crowd round little Mario piled up into one
//! glitchy heap. Every tick the regular enemies near him whose bodies overlap are eased apart a few
//! centimetres, never into a wall; one standing on another's head slides off it sideways.

use eldenring::cs::{FieldInsHandle, WorldChrMan};
use eldenring::position::HavokPosition;
use fromsoftware_shared::FromStatic;
use glam::Vec3;

use crate::combat::{self, Target};

/// An upright body: its feet (Elden Ring), radius and height (m).
#[derive(Clone, Copy, Debug)]
pub struct Body {
    pub feet: Vec3,
    pub r: f32,
    pub h: f32,
}

/// Bodies closer (flat) than this share of their radii summed overlap; each moves at most this far
/// a tick (m); one this close (m) above the other's top is standing on it.
const OVERLAP: f32 = 0.6;
const STEP: f32 = 0.06;
const TOUCH: f32 = 0.4;
/// a body on another's head (its feet above this share of the lower one's height) slides off
const ON_TOP: f32 = 0.6;
/// only near Mario (m), and at most this many bodies (the pairs grow as their square)
const NEAR: f32 = 12.0;
const MOST: usize = 16;

/// How two overlapping bodies move apart this tick (a's move, b's move), if they overlap.
pub fn apart(a: &Body, b: &Body) -> Option<(Vec3, Vec3)> {
    // (one far above the other: another floor, a ledge)
    if b.feet.y > a.feet.y + a.h + TOUCH || a.feet.y > b.feet.y + b.h + TOUCH {
        return None;
    }
    let flat = (b.feet - a.feet).with_y(0.0);
    let d = flat.length();
    let want = OVERLAP * (a.r + b.r);
    if d >= want {
        return None;
    }
    // (on the very same spot: split along X)
    let dir = if d > 0.02 { flat / d } else { Vec3::X };
    let gap = want - d;
    // (one on the other's head: only the top one moves, sideways off it)
    if b.feet.y > a.feet.y + a.h * ON_TOP {
        return Some((Vec3::ZERO, dir * gap.min(STEP)));
    }
    if a.feet.y > b.feet.y + b.h * ON_TOP {
        return Some((-dir * gap.min(STEP), Vec3::ZERO));
    }
    let s = (gap * 0.5).min(STEP);
    Some((-dir * s, dir * s))
}

/// Busy with something of the mod's that moves it itself (a juggle, a throw, a carry, a freeze).
fn busy(h: &FieldInsHandle) -> bool {
    crate::juggle::is_juggled(h)
        || crate::carry::is_carried(h)
        || crate::knock::is_flying(h)
        || crate::bat::is_flying(h)
        || crate::swing::is_down(h)
        || crate::swing::busy_with(h)
        || crate::stopwatch::frozen(h)
        || crate::bossride::is_ridden(h)
        || combat::hands_off(h)
}

/// Game thread, every SM64 tick: the regular enemies among `targets` near Mario's feet `mario`
/// (Elden Ring) that overlap are eased apart; `ray` keeps them out of walls.
pub fn tick(targets: &[Target], mario: Vec3, ray: &impl Fn(Vec3, Vec3) -> Option<Vec3>) {
    if crate::coop::guest() {
        return;
    }
    let scale = crate::scale();
    let mut bodies: Vec<(FieldInsHandle, Body)> = targets
        .iter()
        .filter_map(|t| {
            let h = t.shootable()?;
            let feet = t.feet();
            ((feet - mario).with_y(0.0).length() < NEAR && combat::liftable(h) && !busy(h)).then(|| (*h, Body { feet, r: t.radius * scale, h: t.height * scale }))
        })
        .collect();
    if bodies.len() < 2 {
        return;
    }
    bodies.sort_by(|a, b| (a.1.feet - mario).length_squared().total_cmp(&(b.1.feet - mario).length_squared()));
    bodies.truncate(MOST);
    let mut moves = vec![Vec3::ZERO; bodies.len()];
    for i in 0..bodies.len() {
        for j in i + 1..bodies.len() {
            if let Some((a, b)) = apart(&bodies[i].1, &bodies[j].1) {
                moves[i] += a;
                moves[j] += b;
            }
        }
    }
    if moves.iter().all(|m| *m == Vec3::ZERO) {
        return;
    }
    let Ok(wcm) = (unsafe { WorldChrMan::instance_mut() }) else { return };
    for ((h, body), m) in bodies.iter().zip(moves) {
        let m = m.with_y(0.0).clamp_length_max(STEP);
        if m.length_squared() < 1e-6 {
            continue;
        }
        let chest = body.feet + Vec3::Y * (body.h * 0.5).clamp(0.3, 1.2);
        if ray(chest, chest + m.normalize_or_zero() * (body.r + m.length())).is_some() {
            continue;
        }
        let Some(chr) = wcm.chr_ins_by_handle_mut(h) else { continue };
        if chr.modules.data.hp <= 0 {
            continue;
        }
        let ph = &mut chr.modules.physics;
        let to = Vec3::new(ph.position.0, ph.position.1, ph.position.2) + m;
        ph.position = HavokPosition(to.x, to.y, to.z, 0.0);
        ph.chr_proxy_pos_update_requested = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn body(x: f32, y: f32, z: f32) -> Body {
        Body { feet: Vec3::new(x, y, z), r: 0.5, h: 1.8 }
    }

    #[test]
    fn side_by_side_they_move_apart() {
        let (a, b) = apart(&body(0.0, 0.0, 0.0), &body(0.2, 0.0, 0.0)).unwrap();
        assert!(a.x < 0.0 && b.x > 0.0);
        assert!(a.length() <= STEP + 1e-6 && b.length() <= STEP + 1e-6);
        assert_eq!(a.y, 0.0);
    }

    #[test]
    fn the_one_on_top_slides_off() {
        let (a, b) = apart(&body(0.0, 0.0, 0.0), &body(0.1, 1.9, 0.0)).unwrap();
        assert_eq!(a, Vec3::ZERO);
        assert!(b.x > 0.0 && b.y == 0.0);
    }

    #[test]
    fn apart_or_on_another_floor_nothing() {
        assert!(apart(&body(0.0, 0.0, 0.0), &body(2.0, 0.0, 0.0)).is_none());
        assert!(apart(&body(0.0, 0.0, 0.0), &body(0.1, 4.8, 0.0)).is_none());
    }

    #[test]
    fn on_the_same_spot_they_split() {
        let (a, b) = apart(&body(1.0, 0.0, 1.0), &body(1.0, 0.0, 1.0)).unwrap();
        assert!(a.x < 0.0 && b.x > 0.0);
    }
}
