//! How the weapons' elements look (element.rs, fireball.rs; ours and a co-op partner's alike, from
//! fx.rs's few numbers each), in 3D and low-poly like flame.rs's fireballs, with soft glows round
//! them:
//! - the hammer's ice block: a tumbling cube of clear ice with a frosted heart, glinting, a trail of
//!   snow behind; it shatters into shards that fall, in a puff of frost
//! - the Chain Chomp's dark orb: a black ball with crimson cracks glowing over it, a red rim, two
//!   eyes gleaming in front, wisps of darkness trailing; it bursts in a spray of blood and smoke
//! - the boomerang's poison glob: a wobbling ball of green and purple goo, a shine on it, bubbles,
//!   drops falling off it; it splashes, and its cloud lingers on the ground, bubbling
//! - the statuses on enemies: frostbite's ice crystals clinging to him, blood loss's spray, poison's
//!   bubbles rising off him; each with its burst as it goes off
//! - the motes round a weapon: embers, snowflakes of ice, wisps of darkness, little bubbles

use std::f32::consts::TAU;

use glam::{Quat, Vec3};

use crate::element::Element;
use crate::flame::{across, cone, fbm, hash, noise, rgba, sphere, spread, Eye, Look, Sprite, Tri, FRAME_GLOW};
use crate::fx::{Aura, Beam, Blast, Carpet, Cloud, Mote, Orb, AURA_LONG, ORB_CHARGE};

/// light from above, a little to the side
const LIGHT: Vec3 = Vec3::new(0.3, 0.9, 0.25);
/// the ice's colours: its clear body, its frosted edges, the white of frost
const ICE: [f32; 3] = [0.55, 0.8, 0.98];
const ICE_EDGE: [f32; 3] = [0.9, 0.97, 1.0];
const FROST: [f32; 3] = [0.85, 0.94, 1.0];
/// the dark orb's: its black, its cracks, its rim
const DARK: [f32; 3] = [0.05, 0.0, 0.02];
const CRACK: [f32; 3] = [1.0, 0.16, 0.22];
/// lightning's glow, and its white-hot sparks
const THUNDER: [f32; 3] = [1.0, 0.92, 0.45];
const SPARK: [f32; 3] = [0.92, 0.97, 1.0];
const CRIMSON: [f32; 3] = [0.7, 0.04, 0.1];
const BLOOD: [f32; 3] = [0.55, 0.02, 0.05];
/// the poison's: its green, its purple, the haze
const VENOM: [f32; 3] = [0.38, 0.8, 0.18];
const VENOM_DARK: [f32; 3] = [0.5, 0.2, 0.62];
const HAZE_GREEN: [f32; 3] = [0.42, 0.72, 0.22];
const HAZE_PURPLE: [f32; 3] = [0.46, 0.22, 0.58];
/// gravity on the shards, drops and splashes (m/s²)
const FALL: f32 = 9.0;

fn mix(a: [f32; 3], b: [f32; 3], k: f32) -> [f32; 3] {
    let k = k.clamp(0.0, 1.0);
    [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k, a[2] + (b[2] - a[2]) * k]
}

fn scaled(c: [f32; 3], k: f32) -> [f32; 3] {
    [c[0] * k, c[1] * k, c[2] * k]
}

fn glow(look: &mut Look, pos: Vec3, size: f32, c: [f32; 3], a: f32) {
    if a > 0.01 && size > 0.005 {
        look.sprites.push(Sprite { pos, size, frame: FRAME_GLOW, tint: rgba(c, a) });
    }
}

/// A seed from where something is (to 2 m): the same pattern frame to frame, a partner's too.
fn seed_of(p: Vec3) -> i32 {
    (p.x * 0.5).floor() as i32 * 7 + (p.z * 0.5).floor() as i32 * 13
}

/// A closed body of faces round `c` (`corners` from its middle, `faces` of three of them), only
/// those turned to the eye, coloured by their way out and how square they face the eye.
fn body(look: &mut Look, c: Vec3, corners: &[Vec3], faces: &[[usize; 3]], eye: Vec3, col: &dyn Fn(Vec3, f32) -> [f32; 4]) {
    for f in faces {
        let (a, b, d) = (c + corners[f[0]], c + corners[f[1]], c + corners[f[2]]);
        let n = (b - a).cross(d - a).normalize_or_zero();
        // (out from its middle, whichever way round the corners go)
        let n = if n.dot(a + b + d - c * 3.0) < 0.0 { -n } else { n };
        let mid = (a + b + d) / 3.0;
        let facing = n.dot((eye - mid).normalize_or(Vec3::Y));
        if facing <= 0.0 {
            continue;
        }
        let colour = col(n, facing);
        if colour[3] >= 0.01 {
            look.tris.push(Tri { p: [a, b, d], col: colour });
        }
    }
}

const CUBE_FACES: [[usize; 3]; 12] = [
    [0, 1, 2], [0, 2, 3], [4, 6, 5], [4, 7, 6], [0, 4, 5], [0, 5, 1],
    [1, 5, 6], [1, 6, 2], [2, 6, 7], [2, 7, 3], [3, 7, 4], [3, 4, 0],
];

/// A cube (`half` its half side) turned by `rot`.
fn cube(look: &mut Look, c: Vec3, half: f32, rot: Quat, eye: Vec3, col: &dyn Fn(Vec3, f32) -> [f32; 4]) {
    let k = [(-1.0, -1.0, -1.0), (1.0, -1.0, -1.0), (1.0, -1.0, 1.0), (-1.0, -1.0, 1.0), (-1.0, 1.0, -1.0), (1.0, 1.0, -1.0), (1.0, 1.0, 1.0), (-1.0, 1.0, 1.0)];
    let corners: [Vec3; 8] = k.map(|(x, y, z)| rot * (Vec3::new(x, y, z) * half));
    body(look, c, &corners, &CUBE_FACES, eye, col);
}

const DIAMOND_FACES: [[usize; 3]; 8] = [[0, 2, 4], [2, 1, 4], [1, 3, 4], [3, 0, 4], [2, 0, 5], [1, 2, 5], [3, 1, 5], [0, 3, 5]];

/// A crystal of ice: a long diamond (`size` its length) along `up`, turned about it by `spin`.
pub(crate) fn crystal(look: &mut Look, c: Vec3, size: f32, up: Vec3, spin: f32, eye: Vec3, alpha: f32) {
    let up = up.normalize_or(Vec3::Y);
    let rot = Quat::from_rotation_arc(Vec3::Y, up) * Quat::from_rotation_y(spin);
    let w = size * 0.28;
    let corners = [Vec3::X * w, -Vec3::X * w, Vec3::Z * w, -Vec3::Z * w, Vec3::Y * size * 0.65, -Vec3::Y * size * 0.35].map(|p| rot * p);
    let light = LIGHT.normalize();
    body(look, c, &corners, &DIAMOND_FACES, eye, &|n, facing| {
        let lit = 0.6 + 0.4 * n.dot(light).max(0.0);
        rgba(scaled(mix(ICE, ICE_EDGE, (1.0 - facing) * 1.2), lit), alpha * (0.6 + 0.35 * (1.0 - facing)))
    });
}

/// A shard of ice: a small wedge of four faces.
pub(crate) fn shard(look: &mut Look, c: Vec3, size: f32, rot: Quat, eye: Vec3, alpha: f32) {
    let corners = [Vec3::new(0.0, size, 0.0), Vec3::new(size * 0.5, -size * 0.3, size * 0.2), Vec3::new(-size * 0.45, -size * 0.3, size * 0.3), Vec3::new(0.0, -size * 0.25, -size * 0.5)].map(|p| rot * p);
    let light = LIGHT.normalize();
    body(look, c, &corners, &[[0, 1, 2], [0, 2, 3], [0, 3, 1], [1, 3, 2]], eye, &|n, facing| {
        let lit = 0.55 + 0.45 * n.dot(light).max(0.0);
        rgba(scaled(mix(ICE, ICE_EDGE, 1.0 - facing), lit), alpha * 0.85)
    });
}

/// A ball whose radius wobbles (`wob` by the way out, 1 round), only its faces turned to the eye.
#[allow(clippy::too_many_arguments)]
fn blob(look: &mut Look, c: Vec3, r: f32, rings: usize, slices: usize, eye: Vec3, wob: &dyn Fn(Vec3) -> f32, col: &dyn Fn(Vec3, f32) -> [f32; 4]) {
    let point = |i: usize, j: usize| {
        let (th, ph) = (std::f32::consts::PI * i as f32 / rings as f32, TAU * j as f32 / slices as f32);
        let n = Vec3::new(th.sin() * ph.cos(), th.cos(), th.sin() * ph.sin());
        c + n * r * wob(n)
    };
    for i in 0..rings {
        for j in 0..slices {
            let (a, b, cc, d) = (point(i, j), point(i + 1, j), point(i + 1, j + 1), point(i, j + 1));
            let mid = (a + b + cc + d) * 0.25;
            let n = (mid - c).normalize_or(Vec3::Y);
            let facing = n.dot((eye - mid).normalize_or(Vec3::Y));
            if facing <= 0.0 {
                continue;
            }
            let colour = col(n, facing);
            if i + 1 < rings {
                look.tris.push(Tri { p: [a, b, cc], col: colour });
            }
            if i > 0 {
                look.tris.push(Tri { p: [a, cc, d], col: colour });
            }
        }
    }
}

/// A little bubble: a clear ball with a shine.
pub(crate) fn bubble(look: &mut Look, c: Vec3, r: f32, eye: Vec3, tint: [f32; 3], alpha: f32) {
    if alpha < 0.02 || r < 0.004 {
        return;
    }
    sphere(look, c, r, 3, 6, false, eye, Quat::IDENTITY, &|_, f, n| {
        let shine = (n.y * 0.7 + 0.3).max(0.0).powi(6) * f;
        rgba(mix(tint, [1.0, 1.0, 1.0], shine + (1.0 - f) * 0.3), alpha * (0.35 + 0.5 * (1.0 - f) + shine))
    });
}

/// A shot of another weapon's element, or its charge in Mario's hand.
pub fn shot(look: &mut Look, o: &Orb, eye: &Eye, clock: f32) {
    let el = Element::from_u8(o.element);
    let vis = o.vis.clamp(0.0, 1.0);
    let dist = (o.pos - eye.pos).length().max(0.01);
    let px = o.size * eye.px / dist;
    let charge = o.flags & ORB_CHARGE != 0;
    let level = o.level.min(3);
    let speed = o.vel.length();
    let back = if speed > 0.5 && !charge { -o.vel / speed } else { Vec3::ZERO };
    // (far off: a glow of its colour)
    if px < 4.0 {
        let c = match el {
            Element::Frost => ICE_EDGE,
            Element::Blood => CRIMSON,
            Element::Lightning => THUNDER,
            _ => VENOM,
        };
        glow(look, o.pos, o.size * 1.6, c, 0.8 * vis);
        return;
    }
    let lod = if px < 40.0 { 2 } else { 1 };
    let age = o.age as f32;
    match el {
        Element::Frost => ice_block(look, o, eye.pos, clock, age, level, charge, back, vis),
        Element::Blood => dark_orb(look, o, eye.pos, clock, age, level, charge, back, lod, vis),
        Element::Lightning => spark_orb(look, o, eye.pos, clock, level, charge, lod, vis),
        _ => venom_glob(look, o, eye.pos, clock, age, level, charge, back, lod, vis),
    }
}

/// Lightning's ball (the Star Sword's charge in his hand): a white-hot core shivering, its yellow
/// glow, arcs crackling off it (a new zigzag every couple of ticks); charging, sparks pulled in.
#[allow(clippy::too_many_arguments)]
fn spark_orb(look: &mut Look, o: &Orb, eye: Vec3, clock: f32, level: u8, charge: bool, lod: usize, vis: f32) {
    let r = o.size * 0.32;
    let (rings, slices) = (((4 + level as usize) / lod.max(1)).max(3), ((7 + 2 * level as usize) / lod.max(1)).max(5));
    let t = clock;
    blob(look, o.pos, r, rings, slices, eye, &|n| 1.0 + 0.1 * (n.x * 5.0 + t * 30.0).sin() * (n.y * 4.0 - t * 23.0).cos(), &|_, f| rgba(mix(SPARK, THUNDER, (1.0 - f) * 0.7), (0.85 + 0.15 * f) * vis));
    glow(look, o.pos, o.size * (1.6 + 0.25 * level as f32), THUNDER, (0.4 + 0.1 * level as f32) * vis);
    glow(look, o.pos, o.size * 0.7, SPARK, 0.7 * vis);
    // the arcs: from the core out, zigzagging, each a new shape every couple of ticks
    let beat = (t * 15.0).floor() as i32;
    for i in 0..(3 + level as usize) {
        let mut at = o.pos + spread(i * 7 + beat as usize % 97, 23) * r;
        let way = spread(i * 3 + 11 + beat as usize % 53, 19);
        let reach = o.size * (0.5 + 0.12 * level as f32);
        for k in 0..4 {
            let jag = spread(i * 13 + k * 5 + beat as usize % 89, 29) * reach * 0.35;
            let next = at + way * reach * 0.25 + jag;
            let side = (next - at).cross(eye - at).normalize_or(Vec3::Y);
            let w = o.size * 0.035 * (1.0 - k as f32 * 0.2);
            strip(look, at, next, side, w, w * 0.8, rgba(if k == 0 { SPARK } else { THUNDER }, (0.95 - 0.15 * k as f32) * vis));
            at = next;
        }
    }
    if charge {
        // sparks drawn in to his hand
        for i in 0..6 {
            let k = (t * 1.6 + i as f32 / 6.0).fract();
            let d = spread(i * 4 + 3, 20);
            glow(look, o.pos + d * o.size * (1.5 - 1.2 * k), o.size * 0.14, if i % 2 == 0 { SPARK } else { THUNDER }, 0.9 * k * vis);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn ice_block(look: &mut Look, o: &Orb, eye: Vec3, clock: f32, age: f32, level: u8, charge: bool, back: Vec3, vis: f32) {
    let half = o.size * 0.42;
    // tumbling as it flies; in his hand, turning slowly as it forms
    let axis = Vec3::new(0.6, 1.0, 0.3).normalize();
    let rot = Quat::from_axis_angle(axis, age * if charge { 0.07 } else { 0.24 });
    let light = LIGHT.normalize();
    // the frosted heart first (the clear faces over it)
    cube(look, o.pos, half * 0.55, Quat::from_axis_angle(Vec3::new(-0.4, 1.0, 0.7).normalize(), -age * 0.1), eye, &|_, f| rgba(mix(FROST, [1.0, 1.0, 1.0], 1.0 - f), (0.5 + 0.3 * (1.0 - f)) * vis));
    cube(look, o.pos, half, rot, eye, &|n, f| {
        let lit = 0.55 + 0.45 * n.dot(light).max(0.0);
        let rim = (1.0 - f).powf(1.5);
        rgba(scaled(mix(ICE, ICE_EDGE, 0.2 + rim * 0.8), lit + 0.15 * rim), (0.5 + 0.35 * rim) * vis)
    });
    // its glints, at its corners in turn
    for i in 0..4 {
        let k = [(1.0, 1.0, 1.0), (-1.0, 1.0, -1.0), (1.0, -1.0, -1.0), (-1.0, -1.0, 1.0)][i];
        let at = o.pos + rot * (Vec3::new(k.0, k.1, k.2) * half);
        let tw = ((clock * 7.0 + i as f32 * 1.7).sin() * 0.5 + 0.5).powi(4);
        glow(look, at, o.size * 0.35 * tw, [1.0, 1.0, 1.0], 0.9 * tw * vis);
    }
    // a cold glow round it, brighter charged
    glow(look, o.pos, o.size * (1.5 + 0.2 * level as f32), [0.6, 0.85, 1.0], (0.18 + 0.07 * level as f32) * vis);
    if charge {
        // crystals of ice gathering round his hand
        let n = 4 + level as usize * 2;
        for i in 0..n {
            let a = clock * 2.6 + i as f32 * TAU / n as f32;
            let r = o.size * (0.95 + 0.25 * (clock * 3.0 + i as f32).sin());
            let off = Vec3::new(a.cos() * r, 0.25 * r * (a * 2.0).sin(), a.sin() * r);
            crystal(look, o.pos + off, o.size * 0.22, off.normalize_or(Vec3::Y), clock * 4.0 + i as f32, eye, 0.8 * vis);
        }
        return;
    }
    // snow trailing behind it
    if back != Vec3::ZERO {
        for i in 1..=5 {
            let k = i as f32;
            let wob = Vec3::new((clock * 5.0 + k).sin(), (clock * 4.0 + k * 2.0).cos(), (clock * 6.0 + k * 1.3).sin()) * o.size * 0.15;
            glow(look, o.pos + back * o.size * 0.55 * k + wob, o.size * (0.45 - 0.06 * k), FROST, (0.5 - 0.08 * k) * vis);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn dark_orb(look: &mut Look, o: &Orb, eye: Vec3, clock: f32, age: f32, level: u8, charge: bool, back: Vec3, lod: usize, vis: f32) {
    let r = o.size * 0.5;
    let spin = Quat::from_rotation_y(age * 0.09) * Quat::from_rotation_x(age * 0.05);
    let (rings, slices) = ((5 + level as usize) / lod.max(1), (8 + 2 * level as usize) / lod.max(1));
    let (rings, slices) = (rings.max(4), slices.max(6));
    // its heart: black, with crimson cracks glowing over it, a red rim
    sphere(look, o.pos, r, rings, slices, false, eye, spin, &|n, f, _| {
        let p = fbm(n * 2.6 + Vec3::splat(clock * 0.6));
        let crack = (1.0 - ((p - 0.5).abs() / 0.07).min(1.0)).powi(2);
        let rim = (1.0 - f).powi(2);
        let c = mix(mix(DARK, CRIMSON, rim * 0.9), CRACK, crack * (0.75 + 0.25 * (clock * 6.0).sin()));
        rgba(c, vis)
    });
    // a shell of red haze at its rim
    sphere(look, o.pos, r * 1.28, rings, slices, false, eye, spin, &|_, f, _| rgba(CRIMSON, 0.45 * (1.0 - f).powf(1.6) * vis));
    // two eyes gleaming in front (the way it goes; in his hand, at the camera)
    let fwd = if back != Vec3::ZERO { -back } else { (eye - o.pos).normalize_or(Vec3::Z) };
    let (side, _) = across(o.pos + fwd, o.pos);
    let side = side - fwd * side.dot(fwd);
    let side = side.normalize_or(Vec3::X);
    let up = fwd.cross(side).normalize_or(Vec3::Y);
    let up = if up.y < 0.0 { -up } else { up };
    for s in [-1.0, 1.0] {
        let at = o.pos + fwd * r * 0.9 + side * s * r * 0.32 + up * r * 0.18;
        glow(look, at, r * 0.32, [1.0, 0.85, 0.85], 0.95 * vis);
        glow(look, at, r * 0.6, CRACK, 0.4 * vis);
    }
    // wisps of darkness curling off it, streaming back
    let n = 4 + 2 * level as usize;
    let away = if back != Vec3::ZERO { back } else { Vec3::Y };
    for i in 0..n {
        let flick = noise(Vec3::new(i as f32 * 3.7, clock * 2.0, 1.3));
        let out = (spin * spread(i, n) + away * 0.9).normalize_or(away);
        let base = o.pos + spread(i, n) * r * 0.85;
        cone(look, base, out, r * (0.7 + 0.8 * flick), r * 0.2, rgba([0.12, 0.0, 0.03], 0.8 * vis));
    }
    glow(look, o.pos, o.size * (1.6 + 0.2 * level as f32), CRIMSON, (0.2 + 0.06 * level as f32) * vis);
    if charge {
        // darkness drawn in to his hand
        for i in 0..6 {
            let t = (clock * 1.4 + i as f32 / 6.0).fract();
            let d = spread(i * 3 + 1, 18);
            glow(look, o.pos + d * o.size * (1.6 - 1.3 * t), o.size * 0.25, [0.15, 0.0, 0.04], 0.7 * t * vis);
        }
        return;
    }
    if back != Vec3::ZERO {
        for i in 1..=5 {
            let k = i as f32;
            glow(look, o.pos + back * o.size * 0.5 * k, o.size * (0.5 + 0.1 * k), [0.12, 0.0, 0.03], (0.55 - 0.09 * k) * vis);
            if i % 2 == 1 {
                let wob = Vec3::new((clock * 9.0 + k).sin(), (clock * 7.0 + k).cos(), (clock * 8.0 + k * 2.0).sin()) * o.size * 0.3;
                glow(look, o.pos + back * o.size * 0.45 * k + wob, 0.06, CRACK, 0.8 * vis);
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn venom_glob(look: &mut Look, o: &Orb, eye: Vec3, clock: f32, age: f32, level: u8, charge: bool, back: Vec3, lod: usize, vis: f32) {
    let r = o.size * 0.5;
    let (rings, slices) = (((5 + level as usize) / lod.max(1)).max(4), ((8 + 2 * level as usize) / lod.max(1)).max(6));
    let t = clock;
    let light = LIGHT.normalize();
    blob(
        look,
        o.pos,
        r,
        rings,
        slices,
        eye,
        &|n| 1.0 + 0.12 * (n.y * 3.0 + t * 6.0).sin() * (n.x * 2.0 + n.z * 2.0 + t * 4.0).cos(),
        &|n, f| {
            let swirl = fbm(n * 2.2 + Vec3::new(t * 0.4, -t * 0.3, age * 0.01));
            let c = mix(VENOM, VENOM_DARK, ((swirl - 0.45) * 3.0).clamp(0.0, 1.0));
            let lit = 0.6 + 0.4 * n.dot(light).max(0.0);
            let shine = n.dot(light).max(0.0).powi(12) * f;
            rgba(mix(scaled(c, lit), [1.0, 1.0, 1.0], shine * 0.9), (0.78 + 0.2 * (1.0 - f)) * vis)
        },
    );
    // bubbles on it
    for i in 0..(2 + level as usize) {
        let ph = (t * 0.9 + i as f32 * 0.37).fract();
        let d = spread(i * 5 + 2, 15);
        bubble(look, o.pos + d * r * (0.95 + 0.1 * ph), r * (0.1 + 0.12 * ph), eye, VENOM, (1.0 - ph) * vis);
    }
    glow(look, o.pos, o.size * (1.5 + 0.2 * level as f32), HAZE_GREEN, (0.16 + 0.06 * level as f32) * vis);
    if charge {
        // the goo gathering: drops pulled in to his hand
        for i in 0..5 {
            let k = (t * 1.2 + i as f32 / 5.0).fract();
            let d = spread(i * 4 + 1, 20);
            glow(look, o.pos + d * o.size * (1.4 - 1.1 * k), o.size * 0.18, if i % 2 == 0 { VENOM } else { VENOM_DARK }, 0.8 * k * vis);
        }
        return;
    }
    // drops falling off behind it
    if back != Vec3::ZERO {
        for i in 0..4 {
            let k = (t * 2.0 + i as f32 * 0.25).fract();
            let at = o.pos + back * o.size * (0.4 + 1.2 * k) - Vec3::Y * k * k * 0.6;
            glow(look, at, o.size * 0.22 * (1.0 - 0.5 * k), if i % 2 == 0 { VENOM } else { VENOM_DARK }, 0.8 * (1.0 - k) * vis);
        }
    }
}

/// Another element's burst: the ice shattering, the dark orb's spray, the glob's splash (and a
/// puff of it at his hand as one leaves it: level 0, small).
pub fn burst(look: &mut Look, b: &Blast, eye: &Eye) {
    let el = Element::from_u8(b.element);
    let life = crate::fireball::element_burst_ticks(el, b.level) as f32;
    let t = (b.age as f32 / life).clamp(0.0, 1.0);
    if t >= 1.0 {
        return;
    }
    let vis = b.vis.clamp(0.0, 1.0);
    let s = b.age as f32 / 30.0;
    let size = b.size;
    let seed = seed_of(b.pos) + b.level as i32 * 31;
    let level = b.level.min(3) as f32;
    match el {
        Element::Frost => {
            // a flash of cold, a puff of frost
            if t < 0.3 {
                let e = t / 0.3;
                sphere(look, b.pos, size * (0.4 + 0.8 * e), 4, 7, false, eye.pos, Quat::IDENTITY, &|_, f, _| rgba(FROST, (1.0 - e).powi(2) * 0.7 * (0.4 + 0.6 * f) * vis));
            }
            for i in 0..4 {
                let d = spread(i * 2 + 1, 8);
                glow(look, b.pos + d * size * (0.3 + 1.2 * t), size * (0.8 + 1.4 * t), FROST, 0.45 * (1.0 - t) * vis);
            }
            // the shards: flung out, tumbling, falling
            let n = 6 + 3 * b.level.min(3) as usize;
            for i in 0..n {
                let h = hash(seed, i as i32, 3);
                let dir = (spread(i, n) + Vec3::Y * 0.6).normalize();
                let v = (2.2 + 2.5 * h) * (0.7 + 0.2 * level);
                let p = b.pos + dir * v * s - Vec3::Y * 0.5 * FALL * s * s;
                let rot = Quat::from_axis_angle(spread(i + 7, n + 7), s * (6.0 + 6.0 * h));
                shard(look, p, size * (0.16 + 0.12 * h) * (1.0 - t.powi(3)), rot, eye.pos, (1.0 - t * t) * vis);
            }
            // snow drifting down
            for i in 0..5 {
                let h = hash(seed, i, 9);
                let d = spread(i as usize * 3, 15);
                glow(look, b.pos + d * size * (0.5 + h) - Vec3::Y * t * 0.6, 0.05 + 0.04 * h, [1.0, 1.0, 1.0], 0.8 * (1.0 - t) * vis);
            }
        }
        Element::Blood => {
            // a crimson flash, swelling and fading
            if t < 0.4 {
                let e = t / 0.4;
                sphere(look, b.pos, size * (0.35 + 0.9 * e), 4, 7, false, eye.pos, Quat::IDENTITY, &|_, f, _| rgba(mix(CRACK, CRIMSON, e), (1.0 - e).powi(2) * 0.75 * (0.3 + 0.7 * f) * vis));
            }
            // blood sprayed out, falling
            let n = 8 + 3 * b.level.min(3) as usize;
            for i in 0..n {
                let h = hash(seed, i as i32, 5);
                let dir = (spread(i, n) + Vec3::Y * 0.4).normalize();
                let v = (2.0 + 3.0 * h) * (0.8 + 0.15 * level);
                let p = b.pos + dir * v * s - Vec3::Y * 0.5 * FALL * s * s;
                glow(look, p, 0.07 + 0.07 * h + 0.03 * level, BLOOD, 0.95 * (1.0 - t) * vis);
            }
            // darkness billowing
            for i in 0..4 {
                let d = spread(i * 3 + 2, 12);
                glow(look, b.pos + d * size * (0.2 + 0.9 * t) + Vec3::Y * t * 0.5, size * (0.7 + 1.2 * t), [0.1, 0.0, 0.03], 0.5 * (1.0 - t) * vis);
            }
        }
        Element::Lightning => {
            // a white flash, sparks thrown out and fading
            if t < 0.25 {
                let e = t / 0.25;
                glow(look, b.pos, size * (0.8 + 1.6 * e), SPARK, (1.0 - e) * 0.9 * vis);
            }
            glow(look, b.pos, size * (1.2 + 1.2 * t), THUNDER, 0.45 * (1.0 - t) * vis);
            let n = 8 + 3 * b.level.min(3) as usize;
            for i in 0..n {
                let h = hash(seed, i as i32, 9);
                let p = b.pos + spread(i, n) * size * (0.3 + (2.0 + 2.0 * h) * s);
                glow(look, p, 0.05 + 0.04 * h + 0.02 * level, if i % 3 == 0 { SPARK } else { THUNDER }, (1.0 - t) * vis);
            }
        }
        _ => {
            // a ring of goo splashing out, drops flung up and falling
            let e = t.min(0.6) / 0.6;
            if e < 1.0 {
                let (u, v) = (Vec3::X, Vec3::Z);
                crate::flame::band(&mut look.tris, b.pos, u, v, size * (0.3 + 1.3 * e), size * (0.45 + 1.6 * e), 12, &|a| 1.0 + 0.1 * (a * 5.0).sin(), rgba(VENOM, 0.55 * (1.0 - e) * vis));
            }
            let n = 7 + 3 * b.level.min(3) as usize;
            for i in 0..n {
                let h = hash(seed, i as i32, 7);
                let dir = (spread(i, n) + Vec3::Y * 0.9).normalize();
                let v = (1.6 + 2.0 * h) * (0.8 + 0.15 * level);
                let p = b.pos + dir * v * s - Vec3::Y * 0.5 * FALL * s * s;
                glow(look, p, 0.08 + 0.06 * h + 0.03 * level, if i % 3 == 0 { VENOM_DARK } else { VENOM }, 0.9 * (1.0 - t) * vis);
            }
            for i in 0..3 {
                let ph = (t * 1.5 + i as f32 * 0.3).min(1.0);
                let d = spread(i * 4 + 1, 12);
                bubble(look, b.pos + d * size * 0.6 + Vec3::Y * ph * 0.6, size * 0.12 * (1.0 + ph), eye.pos, VENOM, (1.0 - ph) * vis);
            }
            glow(look, b.pos, size * (1.0 + 1.5 * t), HAZE_GREEN, 0.4 * (1.0 - t) * vis);
        }
    }
}

/// The poison glob's cloud: a haze of green and purple on the ground, puffs swirling slowly in it,
/// bubbles rising and bursting; thickening as it comes, thinning out at its end.
pub fn cloud(look: &mut Look, c: &Cloud, eye: &Eye, clock: f32) {
    let fade = (c.age as f32 / 8.0).min(1.0) * ((c.life.saturating_sub(c.age)) as f32 / 20.0).min(1.0) * c.vis.clamp(0.0, 1.0);
    if fade < 0.01 {
        return;
    }
    let r = c.radius;
    let seed = seed_of(c.pos);
    glow(look, c.pos + Vec3::Y * 0.3, r * 2.3, HAZE_GREEN, 0.2 * fade);
    glow(look, c.pos + Vec3::Y * 0.5, r * 1.6, HAZE_PURPLE, 0.16 * fade);
    let n = 7;
    for i in 0..n {
        let h = hash(seed, i, 11);
        let turn = if i % 2 == 0 { 0.35 } else { -0.28 };
        let a = i as f32 * TAU / n as f32 + clock * turn + h;
        let d = r * (0.35 + 0.45 * h);
        let y = 0.25 + 0.7 * hash(seed, i, 13) + 0.12 * (clock * 0.8 + h * 6.0).sin();
        glow(look, c.pos + Vec3::new(a.cos() * d, y, a.sin() * d), r * (0.8 + 0.3 * h), if i % 2 == 0 { HAZE_GREEN } else { HAZE_PURPLE }, 0.24 * fade);
    }
    for i in 0..4 {
        let h = hash(seed, i, 17);
        let ph = (clock * (0.5 + 0.3 * h) + h).fract();
        let a = h * TAU * 3.0;
        let d = r * 0.7 * hash(seed, i, 19);
        let at = c.pos + Vec3::new(a.cos() * d, 0.1 + ph * 1.1, a.sin() * d);
        bubble(look, at, 0.04 + 0.05 * h + 0.03 * ph, eye.pos, VENOM, (1.0 - ph) * 0.9 * fade);
    }
}

/// A status on an enemy: frostbite's crystals clinging to him, poison's bubbles rising off him, and
/// each one's burst as it goes off (blood loss: its spray).
pub fn aura(look: &mut Look, a: &Aura, eye: &Eye, clock: f32) {
    let el = Element::from_u8(a.element);
    let h = a.height.clamp(0.6, 8.0);
    let rad = a.radius.clamp(0.25, 4.0);
    let chest = a.pos + Vec3::Y * h * 0.55;
    let seed = seed_of(a.pos);
    let burst = (a.age < AURA_LONG).then_some(a.age as f32 / 30.0);
    match el {
        Element::Frost => {
            if a.left > 0.0 {
                // (they grow in, and melt away in the last of it)
                let k = (a.left / 0.15).min(1.0) * burst.map_or(1.0, |s| (s / 0.3).min(1.0));
                for i in 0..7 {
                    let hh = hash(seed, i, 21);
                    let ang = i as f32 * 2.399 + hh;
                    let out = Vec3::new(ang.cos(), 0.0, ang.sin());
                    let at = a.pos + out * rad * 0.9 + Vec3::Y * h * (0.12 + 0.75 * hash(seed, i, 23));
                    crystal(look, at, (0.14 + 0.12 * hh) * k * (h / 2.0).clamp(0.6, 2.0), out + Vec3::Y * 0.8, hh * 6.0, eye.pos, 0.85);
                }
                glow(look, a.pos + Vec3::Y * 0.2, rad * 2.6, FROST, 0.16 * k);
                // a glint now and then
                let tw = ((clock * 3.0 + hash(seed, 1, 1) * 6.0).sin() * 0.5 + 0.5).powi(8);
                glow(look, chest + Vec3::Y * h * 0.2, 0.3 * tw, [1.0, 1.0, 1.0], tw);
            }
            if let Some(s) = burst.filter(|s| *s < 1.0) {
                let t = s;
                sphere(look, chest, rad * (0.8 + 2.2 * t), 4, 8, false, eye.pos, Quat::IDENTITY, &|_, f, _| rgba(FROST, (1.0 - t).powi(2) * 0.55 * (1.0 - f).powf(0.8)));
                crate::flame::band(&mut look.tris, a.pos + Vec3::Y * 0.05, Vec3::X, Vec3::Z, rad * (0.8 + 3.0 * t), rad * (1.1 + 3.4 * t), 16, &|_| 1.0, rgba(ICE_EDGE, 0.5 * (1.0 - t)));
                for i in 0..10 {
                    let hh = hash(seed, i, 25);
                    let dir = (spread(i as usize, 10) + Vec3::Y * 0.5).normalize();
                    let p = chest + dir * (2.5 + 2.5 * hh) * t - Vec3::Y * 0.5 * FALL * t * t;
                    shard(look, p, 0.12 + 0.1 * hh, Quat::from_axis_angle(spread(i as usize + 3, 13), t * 9.0), eye.pos, 1.0 - t);
                }
            }
        }
        Element::Blood => {
            let Some(s) = burst.filter(|s| *s < 1.6) else { return };
            // the spray: up out of him and falling, a crimson flash, darkness; drops off him after
            if s < 0.5 {
                let e = s / 0.5;
                sphere(look, chest, rad * (0.6 + 1.6 * e), 4, 8, false, eye.pos, Quat::IDENTITY, &|_, f, _| rgba(mix(CRACK, CRIMSON, e), (1.0 - e).powi(2) * 0.6 * (0.2 + 0.8 * f)));
            }
            if s < 1.0 {
                for i in 0..18 {
                    let hh = hash(seed, i, 27);
                    let dir = (spread(i as usize, 18) * 0.7 + Vec3::Y * 0.9).normalize();
                    let p = chest + dir * (2.5 + 3.5 * hh) * s - Vec3::Y * 0.5 * FALL * s * s;
                    glow(look, p, 0.08 + 0.1 * hh, BLOOD, (1.0 - s) * 0.95);
                }
                for i in 0..3 {
                    glow(look, chest + spread(i * 4 + 1, 12) * rad * (0.4 + s), rad * (1.2 + 1.5 * s), [0.1, 0.0, 0.03], 0.45 * (1.0 - s));
                }
            }
            for i in 0..4 {
                let ph = ((s * 1.4 + i as f32 * 0.25) % 1.0).min(1.0);
                let ang = i as f32 * 2.1 + hash(seed, i, 29) * 3.0;
                let at = a.pos + Vec3::new(ang.cos(), 0.0, ang.sin()) * rad * 0.7 + Vec3::Y * h * (0.6 - 0.55 * ph);
                glow(look, at, 0.06, BLOOD, (1.0 - ph) * (1.6 - s).min(1.0) * 0.9);
            }
        }
        Element::Lightning => {
            // sparks crackling about him, a flicker of yellow light
            let k = if a.left > 0.0 { (a.left / 0.1).min(1.0) } else { 0.0 };
            let flash = burst.filter(|s| *s < 0.5).map_or(0.0, |s| 1.0 - s / 0.5);
            let beat = (clock * 12.0).floor() as i32;
            for i in 0..6 {
                let hh = hash(seed + beat, i, 41);
                let ang = hh * TAU * 3.0 + i as f32;
                let at = a.pos + Vec3::new(ang.cos(), 0.0, ang.sin()) * rad * (0.5 + 0.5 * hh) + Vec3::Y * h * (0.15 + 0.8 * hash(seed + beat, i, 43));
                glow(look, at, 0.06 + 0.06 * hh, if i % 2 == 0 { SPARK } else { THUNDER }, (0.85 * k).max(flash));
            }
            glow(look, chest, rad * (2.0 + 2.0 * flash), THUNDER, (0.1 * k).max(0.5 * flash));
        }
        _ => {
            if a.left > 0.0 {
                // bubbles rising off him, a haze about him
                let k = (a.left / 0.1).min(1.0);
                for i in 0..5 {
                    let hh = hash(seed, i, 31);
                    let ph = (clock * (0.45 + 0.2 * hh) + hh).fract();
                    let ang = hh * TAU * 2.0 + i as f32;
                    let at = a.pos + Vec3::new(ang.cos(), 0.0, ang.sin()) * rad * (0.6 + 0.4 * hh) + Vec3::Y * h * (0.2 + 0.9 * ph);
                    bubble(look, at, 0.05 + 0.05 * hh + 0.04 * ph, eye.pos, if i % 2 == 0 { VENOM } else { VENOM_DARK }, (1.0 - ph) * 0.85 * k);
                }
                glow(look, chest, rad * 2.4, HAZE_PURPLE, 0.12 * k);
                glow(look, a.pos + Vec3::Y * 0.3, rad * 2.0, HAZE_GREEN, 0.12 * k);
            }
            if let Some(s) = burst.filter(|s| *s < 0.8) {
                let t = s / 0.8;
                for i in 0..10 {
                    let d = spread(i, 10);
                    bubble(look, chest + d * rad * (0.5 + 1.2 * t), 0.07 + 0.05 * hash(seed, i as i32, 33), eye.pos, if i % 2 == 0 { VENOM } else { VENOM_DARK }, (1.0 - t) * 0.9);
                }
                glow(look, chest, rad * (1.5 + 2.5 * t), HAZE_GREEN, 0.4 * (1.0 - t));
            }
        }
    }
}

/// A mote of a weapon's element: an ember rising, a snowflake of ice turning, a wisp of darkness,
/// a little bubble bursting at its end.
pub fn mote(look: &mut Look, m: &Mote, eye: &Eye, clock: f32) {
    let t = m.t.clamp(0.0, 1.0);
    let fade = (1.0 - t) * (t * 6.0).min(1.0);
    match Element::from_u8(m.element) {
        Element::Fire => look.sprites.push(Sprite { pos: m.pos, size: m.size * (1.0 - 0.4 * t), frame: ((t * 8.0) as usize + (m.pos.x * 10.0) as usize) % 8, tint: [1.0, 0.75 - 0.3 * t, 0.3, 0.9 * fade] }),
        Element::Frost => {
            crystal(look, m.pos, m.size, Vec3::new((clock * 2.0 + m.pos.x).sin(), 1.0, (clock * 2.0 + m.pos.z).cos()), clock * 3.0 + m.pos.y * 9.0, eye.pos, 0.85 * fade);
            glow(look, m.pos, m.size * 2.2, FROST, 0.35 * fade);
        }
        Element::Blood => {
            glow(look, m.pos, m.size * (2.0 + 2.0 * t), [0.12, 0.0, 0.03], 0.55 * fade);
            glow(look, m.pos, m.size * 0.6, CRACK, 0.8 * fade);
        }
        Element::Poison => bubble(look, m.pos, m.size * (0.6 + 0.4 * t), eye.pos, if (m.pos.x * 7.0) as i32 % 2 == 0 { VENOM } else { VENOM_DARK }, 0.9 * fade),
        Element::Lightning => {
            // a crackle: a white-hot spark that flickers in a yellow glow
            let flick = 0.6 + 0.4 * ((clock * 41.0 + m.pos.x * 13.0).sin() * 0.5 + 0.5);
            glow(look, m.pos, m.size * 2.4, THUNDER, 0.45 * fade * flick);
            glow(look, m.pos, m.size * 0.7, [1.0, 1.0, 0.95], 0.9 * fade * flick);
        }
    }
}

/// A flat strip from `a` to `b`, `w` wide each side, turned to the eye (`side` across it).
fn strip(look: &mut Look, a: Vec3, b: Vec3, side: Vec3, wa: f32, wb: f32, col: [f32; 4]) {
    let (a0, a1, b0, b1) = (a - side * wa, a + side * wa, b - side * wb, b + side * wb);
    look.tris.push(Tri { p: [a0, a1, b1], col });
    look.tris.push(Tri { p: [a0, b1, b0], col });
}

/// A straight tube from `from` along `dir` (`len` long) in `segs` pieces of `sides` faces, its
/// radius `radius(t)` along it (0-1) and its faces turned `twist` round it, only the ones turned
/// to the eye; each face coloured by `col(t, lit, rim)`: how much it faces the light (0-1) and how
/// edge-on it is to the eye (0-1, its rim).
#[allow(clippy::too_many_arguments)]
fn lit_tube(look: &mut Look, from: Vec3, dir: Vec3, len: f32, segs: usize, sides: usize, twist: f32, eye: Vec3, radius: &dyn Fn(f32) -> f32, col: &dyn Fn(f32, f32, f32) -> [f32; 4]) {
    let u = dir.any_orthonormal_vector();
    let v = dir.cross(u);
    let light = LIGHT.normalize();
    for k in 0..segs {
        let (t0, t1) = (k as f32 / segs as f32, (k + 1) as f32 / segs as f32);
        let (c0, c1) = (from + dir * (len * t0), from + dir * (len * t1));
        let (r0, r1) = (radius(t0), radius(t1));
        for j in 0..sides {
            let (a0, a1) = (twist + TAU * j as f32 / sides as f32, twist + TAU * (j + 1) as f32 / sides as f32);
            let n0 = u * a0.cos() + v * a0.sin();
            let n1 = u * a1.cos() + v * a1.sin();
            let n = (n0 + n1).normalize_or(n0);
            let mid = (c0 + c1) * 0.5 + n * (r0 + r1) * 0.5;
            let to_eye = (eye - mid).normalize_or(Vec3::Y);
            let facing = n.dot(to_eye);
            if facing <= 0.0 {
                continue;
            }
            let lit = (n.dot(light) * 0.5 + 0.5).clamp(0.0, 1.0);
            let c = col((t0 + t1) * 0.5, lit, 1.0 - facing);
            let (p00, p01, p10, p11) = (c0 + n0 * r0, c0 + n1 * r0, c1 + n0 * r1, c1 + n1 * r1);
            look.tris.push(Tri { p: [p00, p10, p11], col: c });
            look.tris.push(Tri { p: [p00, p11, p01], col: c });
        }
    }
}

/// The dark beam (beam.rs), in 3D: a black core inside a crimson tube shaded by the light, a
/// haze round both brightest at its rim, three strands of darkness twisting round it, rings of
/// red rushing down it, a churning ball where it strikes and one at his hands; the Abyss beam
/// wider, its haze purple, dark motes drawn in along it.
pub fn beam(look: &mut Look, b: &Beam, eye: &Eye, clock: f32) {
    let axis = b.to - b.from;
    let len = axis.length();
    if len < 0.05 || !b.from.is_finite() || !b.to.is_finite() {
        return;
    }
    let dir = axis / len;
    let abyss = b.kind == 1;
    // (it swells in, holds, thins out at the end)
    let fade = (b.t / 0.08).min(1.0) * ((1.0 - b.t) / 0.12).clamp(0.0, 1.0).max(0.25);
    let r = b.radius * (0.6 + 0.4 * fade);
    let segs = ((len / 1.2).ceil() as usize).clamp(4, 18);
    // (rippling down it; a tip at his hands, full past a metre)
    let wob = |t: f32| 1.0 + 0.12 * (t * len * 2.2 - clock * 14.0).sin() + 0.06 * (t * len * 5.3 + clock * 9.0).sin();
    let open = |t: f32| (t * len / 0.9).clamp(0.25, 1.0);
    let haze = if abyss { HAZE_PURPLE } else { CRIMSON };
    lit_tube(look, b.from, dir, len, segs, 8, clock * 2.0, eye.pos, &|t| r * 1.9 * wob(t) * open(t), &|_, _, rim| rgba(haze, (0.06 + 0.22 * rim) * fade));
    lit_tube(look, b.from, dir, len, segs, 10, -clock * 3.0, eye.pos, &|t| r * wob(t) * open(t), &|_, lit, rim| rgba(mix(BLOOD, CRACK, lit * 0.8 + rim * 0.3), (0.5 + 0.3 * rim) * fade));
    lit_tube(look, b.from, dir, len, segs, 6, clock * 5.0, eye.pos, &|t| r * 0.45 * wob(t) * open(t), &|_, lit, _| rgba(scaled(DARK, 0.6 + 0.8 * lit), 0.95 * fade));
    // the strands: darkness twisting round it (each a thin tube along a helix)
    let u = dir.any_orthonormal_vector();
    let v = dir.cross(u);
    let steps = ((len / 0.35).ceil() as usize).clamp(8, 60);
    for strand in 0..3 {
        let phase = strand as f32 * TAU / 3.0 + clock * if abyss { 7.0 } else { 5.0 };
        let pts: Vec<Vec3> = (0..=steps)
            .map(|k| {
                let t = k as f32 / steps as f32;
                let a = phase + t * len * 1.6;
                b.from + dir * (len * t) + (u * a.cos() + v * a.sin()) * r * 1.3 * open(t)
            })
            .collect();
        crate::flame::tube(look, &pts, 4, eye.pos, &|_| r * 0.11, &|_| rgba(if strand == 0 { CRACK } else { CRIMSON }, 0.75 * fade));
    }
    // the rings rushing down it
    for k in 0..3 {
        let ph = (clock * 2.6 + k as f32 / 3.0).fract();
        let at = b.from + dir * (len * ph);
        let rr = r * (1.4 + 0.4 * (1.0 - ph)) * open(ph);
        crate::flame::band(&mut look.tris, at, u, v, rr * 0.75, rr, 14, &|_| 1.0, rgba(mix(CRACK, CRIMSON, ph), 0.5 * (1.0 - ph) * fade));
    }
    // where it strikes: a ball of it churning, shaded; at his hands a smaller one
    for (c, size, spin) in [(b.to, r * 2.1, clock * 4.0), (b.from, r * 1.3, -clock * 3.0)] {
        sphere(look, c, size * (1.0 + 0.1 * (clock * 17.0).sin()), 5, 9, false, eye.pos, Quat::from_axis_angle(dir, spin), &|n, f, _| {
            let lit = (n.dot(LIGHT.normalize()) * 0.5 + 0.5).clamp(0.0, 1.0);
            rgba(mix(DARK, CRACK, lit * 0.7 * f), (0.55 + 0.35 * f) * fade)
        });
    }
    glow(look, b.from, r * 4.5, CRIMSON, 0.45 * fade);
    glow(look, b.to, r * 5.0, CRIMSON, 0.4 * fade);
    // (the Abyss beam's dark motes drawn in toward it)
    if abyss {
        for k in 0..10 {
            let h = hash(k, 3, 7);
            let ph = (clock * (0.9 + 0.5 * h) + h).fract();
            let around = Quat::from_axis_angle(dir, h * TAU) * u;
            glow(look, b.from + axis * ph + around * r * (2.6 - 2.2 * ph), r * 0.5, if k % 2 == 0 { CRIMSON } else { DARK }, 0.6 * fade);
        }
    }
}

/// A bolt of the Star Sword's lightning (bolt.rs), in 3D: a white-hot core inside a bright tube
/// of blue-white light, a violet haze round it brightest at its rim, zigzagging from the sky down
/// to where it strikes, with forks off it (and forks off those); it strikes twice (a new shape the
/// second time, as real lightning re-strikes) and flickers out; a ball of light where it lands and
/// a glow up in the sky where it came from.
pub fn bolt(look: &mut Look, b: &crate::fx::Bolt, eye: &Eye) {
    let t = b.t.clamp(0.0, 1.0);
    if t >= 1.0 || !b.from.is_finite() || !b.to.is_finite() {
        return;
    }
    // (struck, dimmed, struck again, then flickering out)
    let (bright, second) = match t {
        t if t < 0.22 => (1.0, false),
        t if t < 0.34 => (0.35, false),
        t if t < 0.55 => (0.95, true),
        t => ((1.0 - t) / 0.45 * if ((t * 40.0) as u32) % 2 == 0 { 1.0 } else { 0.55 }, true),
    };
    if bright <= 0.02 {
        return;
    }
    let seed = b.seed as u32 + if second { 7919 } else { 0 };
    let len = b.from.distance(b.to);
    let w = b.width.max(0.05);
    let main = crate::bolt::jag(b.from, b.to, seed, 12, 0.07);
    let mut paths: Vec<(Vec<Vec3>, f32)> = vec![(main.clone(), 1.0)];
    // (forks off its upper two thirds, and a smaller fork off each)
    let dir = (b.to - b.from).normalize_or(Vec3::NEG_Y);
    for (k, at) in [2usize, 4, 7].into_iter().enumerate() {
        let start = main[at.min(main.len() - 1)];
        let out = Quat::from_axis_angle(dir, (seed as f32 * 0.37 + k as f32 * 2.1) % TAU) * dir.any_orthonormal_vector();
        let end = start + (dir * 0.55 + out * 0.5).normalize() * len * (0.24 - 0.04 * k as f32);
        let fork = crate::bolt::jag(start, end, seed * 3 + k as u32, 5, 0.12);
        let mid = fork[fork.len() / 2];
        let out2 = Quat::from_axis_angle(dir, 1.3) * out;
        let twig = crate::bolt::jag(mid, mid + (dir * 0.6 + out2 * 0.5).normalize() * len * 0.08, seed * 7 + k as u32, 3, 0.15);
        paths.push((fork, 0.5));
        paths.push((twig, 0.28));
    }
    for (path, share) in &paths {
        let ww = w * share;
        // the haze, the bright tube, the white-hot core
        for (r, sides, col) in [
            (ww * 2.4, 6, rgba([0.62, 0.55, 1.0], 0.13 * bright)),
            (ww * 1.0, 6, rgba([0.75, 0.88, 1.0], 0.5 * bright)),
            (ww * 0.38, 5, rgba([1.0, 1.0, 1.0], (0.98 * bright).min(1.0))),
        ] {
            crate::flame::tube(look, path, sides, eye.pos, &|_| r, &|_| col);
        }
        // (a bloom along it)
        for p in path.iter().step_by(3) {
            glow(look, *p, ww * 4.0, [0.7, 0.8, 1.0], 0.22 * bright);
        }
    }
    // where it lands: a ball of light; up in the sky, where it came from, a glow
    sphere(look, b.to, w * 2.2 * (1.0 + 0.3 * (1.0 - t)), 4, 8, false, eye.pos, Quat::IDENTITY, &|_, f, _| rgba(mix(THUNDER, SPARK, f), (0.4 + 0.5 * f) * bright));
    glow(look, b.to, w * 9.0, SPARK, 0.5 * bright);
    glow(look, b.from, w * 14.0, [0.75, 0.8, 1.0], 0.25 * bright);
}

/// A carpet of poison (carpet.rs): a fan of see-through green and purple over the ground, darker
/// at its heart, bubbles rising from it; the swamp deeper, with a haze over it.
pub fn carpet(look: &mut Look, c: &Carpet, eye: &Eye, clock: f32) {
    if c.radius < 0.05 || !c.center.is_finite() {
        return;
    }
    // (it soaks in at the end; it spreads out at the start by its radius)
    let fade = ((1.0 - c.t) / 0.15).clamp(0.0, 1.0);
    if fade < 0.01 {
        return;
    }
    let ground = c.center + Vec3::Y * 0.04;
    let full = c.half >= std::f32::consts::PI - 1e-3;
    let span = if full { TAU } else { c.half * 2.0 };
    let n = ((span / 0.26).ceil() as usize).clamp(6, 28);
    let at = |a: f32, r: f32| ground + Vec3::new(a.sin() * r, 0.0, a.cos() * r);
    let start = if full { 0.0 } else { c.yaw - c.half };
    let (outer, inner) = if c.swamp { (mix(VENOM, VENOM_DARK, 0.35), VENOM_DARK) } else { (VENOM, mix(VENOM, VENOM_DARK, 0.6)) };
    for i in 0..n {
        let (a0, a1) = (start + span * i as f32 / n as f32, start + span * (i + 1) as f32 / n as f32);
        // (its edge a little ragged)
        let rag = |a: f32| 1.0 - 0.08 * (a * 5.0 + clock * 0.6).sin().abs();
        look.under.push(Tri { p: [ground, at(a0, c.radius * rag(a0)), at(a1, c.radius * rag(a1))], col: rgba(outer, (if c.swamp { 0.42 } else { 0.32 }) * fade) });
        look.under.push(Tri { p: [ground, at(a0, c.radius * 0.6), at(a1, c.radius * 0.6)], col: rgba(inner, 0.28 * fade) });
    }
    // (bubbles rising, more over the swamp)
    let seed = seed_of(c.center);
    let bubbles = if c.swamp { 14 } else { 4 + (c.radius as i32).min(6) };
    for i in 0..bubbles {
        let h = hash(seed, i, 23);
        let ph = (clock * (0.6 + 0.4 * h) + h).fract();
        let a = start + span * hash(seed, i, 29);
        let p = at(a, c.radius * 0.9 * hash(seed, i, 31).sqrt()) + Vec3::Y * (ph * 0.5);
        bubble(look, p, 0.04 + 0.06 * h, eye.pos, if i % 3 == 0 { VENOM_DARK } else { VENOM }, (1.0 - ph) * 0.8 * fade);
    }
    if c.swamp {
        for i in 0..6 {
            let h = hash(seed, i, 37);
            let a = i as f32 * TAU / 6.0 + clock * 0.15 * if i % 2 == 0 { 1.0 } else { -1.0 };
            let p = at(a, c.radius * (0.3 + 0.5 * h)) + Vec3::Y * (0.5 + 0.3 * h);
            glow(look, p, c.radius * 0.5, if i % 2 == 0 { HAZE_GREEN } else { HAZE_PURPLE }, 0.14 * fade);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_beam_and_the_carpets_draw_finite_faces() {
        for (kind, t) in [(0u8, 0.0f32), (0, 0.5), (1, 0.97)] {
            let mut look = Look::default();
            beam(&mut look, &Beam { from: Vec3::new(0.0, 1.0, 0.0), to: Vec3::new(2.0, 1.5, 15.0), radius: 0.5, t, kind }, &eye(), 2.0);
            assert!(!look.tris.is_empty());
            assert!(look.tris.iter().all(|f| f.p.iter().all(|p| p.is_finite()) && f.col.iter().all(|c| c.is_finite())));
        }
        // (seen straight along it: still finite)
        let mut look = Look::default();
        beam(&mut look, &Beam { from: Vec3::new(0.0, 2.0, -9.0), to: Vec3::new(0.0, 2.0, 5.0), radius: 0.5, t: 0.5, kind: 0 }, &eye(), 1.0);
        assert!(look.tris.iter().all(|f| f.p.iter().all(|p| p.is_finite())));
        for (half, swamp) in [(1.0f32, false), (std::f32::consts::PI, true)] {
            let mut look = Look::default();
            carpet(&mut look, &Carpet { center: Vec3::ZERO, radius: 4.0, yaw: 0.5, half, t: 0.4, swamp }, &eye(), 3.0);
            assert!(!look.under.is_empty());
            assert!(look.under.iter().all(|f| f.p.iter().all(|p| p.is_finite()) && f.col[3] < 0.9));
        }
    }

    /// How far round its axis (from `from` along `dir`) the faces' corners spread (degrees): a
    /// strip turned to the camera keeps them in one plane (0 or 180 apart), a tube all round.
    fn spread_round(look: &Look, from: Vec3, dir: Vec3) -> f32 {
        let u = dir.any_orthonormal_vector();
        let v = dir.cross(u);
        let mut angles: Vec<f32> = look
            .tris
            .iter()
            .flat_map(|t| t.p)
            .filter_map(|p| {
                let off = (p - from) - dir * (p - from).dot(dir);
                (off.length() > 0.05).then(|| off.dot(v).atan2(off.dot(u)).to_degrees().rem_euclid(180.0))
            })
            .collect();
        // (the tenths of a half turn its corners lie in: a strip one or two, a tube most)
        angles.sort_by(f32::total_cmp);
        let mut bins: Vec<usize> = angles.iter().map(|a| (a / 10.0) as usize).collect();
        bins.dedup();
        bins.len() as f32 * 10.0
    }

    /// The dark beam and the bolts are 3D: their faces go all round them, not one strip facing the
    /// camera (the user: "no soy muy pro 2D").
    #[test]
    fn the_beam_and_the_bolts_are_round() {
        let mut look = Look::default();
        let (from, to) = (Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, 1.0, 15.0));
        beam(&mut look, &Beam { from, to, radius: 0.5, t: 0.5, kind: 0 }, &eye(), 2.0);
        assert!(spread_round(&look, from, Vec3::Z) >= 30.0, "beam: {}", spread_round(&look, from, Vec3::Z));
        let mut look = Look::default();
        let (from, to) = (Vec3::new(0.0, 22.0, 6.0), Vec3::new(0.0, 0.0, 6.0));
        bolt(&mut look, &crate::fx::Bolt { from, to, seed: 5, t: 0.1, width: 0.3 }, &eye());
        assert!(!look.tris.is_empty() && look.tris.iter().all(|f| f.p.iter().all(|p| p.is_finite())));
        assert!(spread_round(&look, from, Vec3::NEG_Y) >= 30.0, "bolt: {}", spread_round(&look, from, Vec3::NEG_Y));
        // (struck twice, then gone)
        let drawn = |t: f32| {
            let mut l = Look::default();
            bolt(&mut l, &crate::fx::Bolt { from, to, seed: 5, t, width: 0.3 }, &eye());
            l.tris.len()
        };
        assert!(drawn(0.45) > 0 && drawn(0.999) == 0 || drawn(0.999) < drawn(0.1));
    }

    fn eye() -> Eye {
        Eye { pos: Vec3::new(0.0, 2.0, -10.0), px: 900.0, screen: 1080.0 }
    }

    #[test]
    fn every_element_draws_finite_faces() {
        for element in 1..=3u8 {
            for level in 0..=3u8 {
                for flags in [0, ORB_CHARGE] {
                    let mut look = Look::default();
                    let o = Orb { pos: Vec3::new(0.0, 2.0, 0.0), vel: Vec3::Z * 15.0, size: 0.4 + 0.25 * level as f32, level, age: 9, flags, ground: None, vis: 1.0, element };
                    shot(&mut look, &o, &eye(), 1.5);
                    assert!(!look.tris.is_empty(), "element {element} level {level} flags {flags}");
                    assert!(look.tris.iter().all(|t| t.p.iter().all(|p| p.is_finite()) && t.col.iter().all(|c| c.is_finite())));
                    assert!(look.sprites.iter().all(|s| s.pos.is_finite() && s.size.is_finite()));
                }
                for age in [0, 5, 15, 30] {
                    let mut look = Look::default();
                    let b = Blast { pos: Vec3::new(0.0, 1.0, 0.0), level, age, size: 0.8, ground: None, flags: 0, vis: 1.0, element };
                    burst(&mut look, &b, &eye());
                    assert!(look.tris.iter().all(|t| t.p.iter().all(|p| p.is_finite())));
                }
            }
            for age in [0, 10, 40, AURA_LONG] {
                let mut look = Look::default();
                aura(&mut look, &Aura { pos: Vec3::ZERO, height: 2.0, radius: 0.5, element, age, left: 0.6 }, &eye(), 2.0);
                assert!(look.tris.iter().all(|t| t.p.iter().all(|p| p.is_finite())));
                mote(&mut look, &Mote { pos: Vec3::Y, element, t: 0.5, size: 0.1 }, &eye(), 2.0);
            }
        }
        let mut look = Look::default();
        cloud(&mut look, &Cloud { pos: Vec3::ZERO, age: 30, life: 90, radius: 2.0, vis: 1.0 }, &eye(), 3.0);
        assert!(!look.sprites.is_empty());
    }

    /// The sword's charge in his hand is lightning's own (it was the venom glob: every element but
    /// fire, frost and blood fell to it), near and far.
    #[test]
    fn lightnings_charge_is_its_own_not_the_venom_glob() {
        let near = |c: [f32; 4], k: [f32; 3]| (0..3).all(|i| (c[i] - k[i]).abs() < 0.08);
        for level in 0..=3u8 {
            for (eye_at, flags) in [(eye().pos, ORB_CHARGE), (eye().pos, 0), (Vec3::new(0.0, 2.0, -500.0), ORB_CHARGE)] {
                let mut look = Look::default();
                let o = Orb { pos: Vec3::new(0.0, 2.0, 0.0), vel: Vec3::ZERO, size: 0.4 + 0.2 * level as f32, level, age: 9, flags, ground: None, vis: 1.0, element: Element::Lightning as u8 };
                shot(&mut look, &o, &Eye { pos: eye_at, ..eye() }, 1.5);
                let cols: Vec<[f32; 4]> = look.tris.iter().map(|t| t.col).chain(look.sprites.iter().map(|s| s.tint)).collect();
                assert!(!cols.is_empty(), "level {level}: nothing drawn");
                assert!(look.tris.iter().all(|t| t.p.iter().all(|p| p.is_finite()) && t.col.iter().all(|c| c.is_finite())));
                assert!(!cols.iter().any(|&c| [VENOM, VENOM_DARK, HAZE_GREEN, HAZE_PURPLE].iter().any(|&k| near(c, k))), "level {level}: poison's colours");
                assert!(cols.iter().any(|&c| near(c, THUNDER) || near(c, SPARK)), "level {level}: no lightning colour");
            }
            // (its burst as it leaves his hand, and its mark on an enemy: lightning's too)
            for age in [0, 4, 10] {
                let mut look = Look::default();
                burst(&mut look, &Blast { pos: Vec3::new(0.0, 1.0, 0.0), level, age, size: 0.8, ground: None, flags: 0, vis: 1.0, element: Element::Lightning as u8 }, &eye());
                aura(&mut look, &Aura { pos: Vec3::ZERO, height: 2.0, radius: 0.5, element: Element::Lightning as u8, age, left: 0.6 }, &eye(), 2.0);
                let cols: Vec<[f32; 4]> = look.tris.iter().map(|t| t.col).chain(look.sprites.iter().map(|s| s.tint)).collect();
                assert!(!cols.is_empty() && !cols.iter().any(|&c| [VENOM, VENOM_DARK, HAZE_GREEN, HAZE_PURPLE].iter().any(|&k| near(c, k))), "level {level} age {age}: poison's colours");
            }
        }
    }

    #[test]
    fn far_off_a_shot_is_a_glow() {
        let mut look = Look::default();
        let o = Orb { pos: Vec3::new(0.0, 2.0, 0.0), vel: Vec3::Z, size: 0.5, level: 0, age: 3, flags: 0, ground: None, vis: 1.0, element: 2 };
        shot(&mut look, &o, &Eye { pos: Vec3::new(0.0, 2.0, -500.0), ..eye() }, 1.0);
        assert!(look.tris.is_empty() && look.sprites.len() == 1);
    }
}
