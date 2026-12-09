//! How the weapons' Specials look (specials.rs, L1 + R1), all in 3D like flame.rs's fireballs
//! (faces sorted in with them by hud.rs's draw_fire):
//! - while he gathers it: its element round him (a vortex of flame tongues; rings of lightning and
//!   arcs crackling, its storm cloud over him; a ring of ice crystals and snow; a tornado of
//!   darkness; a whirl of poison bubbles), bigger with each level, and the reach of its bursts
//!   marked on the ground as a ring of its colour
//! - each B: a flare of it swelling off him
//! - each burst: a wall of its element rolling out to that ring (flames along it, ice spikes, dark
//!   thorns, bubbles; the sword's bolts fall from its cloud, specials.rs)
//! - its finale: a dome of it swelling over the reach, a pillar of light, two shock walls rolling
//!   out, the ground scorched, and the weapon's own (a crown of fire, arcs racing over the ground,
//!   giant ice spikes and flying shards, cracks of blood and thorns, geysers of poison)

use std::f32::consts::{PI, TAU};

use glam::{Quat, Vec3};

use crate::flame::{band, cone, hash, rgba, sphere, tube, Eye, Look, Sprite, FRAME_GLOW};
use crate::specials::{Snap, FINALE_SECS};

const FIRE: usize = 0;
const STORM: usize = 1;
const ICE: usize = 2;
const DARK: usize = 3;

/// each one's colours (fists' fire, the sword's lightning, the hammer's ice, the Chomp's blood and
/// darkness, the boomerang's poison): its white-hot heart, its own, its deep one
const CORE: [[f32; 3]; 5] = [[1.0, 0.92, 0.55], [1.0, 1.0, 0.88], [0.92, 0.98, 1.0], [1.0, 0.35, 0.4], [0.85, 1.0, 0.5]];
const MID: [[f32; 3]; 5] = [[1.0, 0.42, 0.08], [1.0, 0.86, 0.3], [0.5, 0.82, 1.0], [0.72, 0.04, 0.12], [0.4, 0.85, 0.18]];
const DEEP: [[f32; 3]; 5] = [[0.55, 0.06, 0.02], [0.3, 0.5, 1.0], [0.18, 0.38, 0.85], [0.07, 0.0, 0.03], [0.45, 0.16, 0.6]];

/// a burst's wave rolls out in this long (s); a B's flare
const WAVE_SECS: f32 = 0.5;
const FLARE_SECS: f32 = 0.35;

fn mix(a: [f32; 3], b: [f32; 3], k: f32) -> [f32; 3] {
    let k = k.clamp(0.0, 1.0);
    [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k, a[2] + (b[2] - a[2]) * k]
}

fn ease_out(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

/// The way round at angle `a` (radians), level.
fn dir(a: f32) -> Vec3 {
    Vec3::new(a.cos(), 0.0, a.sin())
}

/// 0-1, the same for the same numbers.
fn rnd(a: i32, b: i32) -> f32 {
    hash(a, b, 7_919)
}

fn glow(look: &mut Look, pos: Vec3, size: f32, c: [f32; 3], a: f32) {
    if a > 0.01 && size > 0.01 {
        look.sprites.push(Sprite { pos, size, frame: FRAME_GLOW, tint: rgba(c, a.min(1.0)) });
    }
}

/// A wall round `c` (radius `r`, `h` tall, its top flaring out a little): its lower half `a` see-
/// through, its upper fainter.
fn wall(look: &mut Look, c: Vec3, r: f32, h: f32, n: usize, col: [f32; 3], a: f32) {
    if a < 0.01 || r < 0.05 {
        return;
    }
    let (lo, hi) = (rgba(col, a), rgba(col, a * 0.4));
    for k in 0..n {
        let (a0, a1) = (TAU * k as f32 / n as f32, TAU * (k + 1) as f32 / n as f32);
        let (p0, p1) = (c + dir(a0) * r, c + dir(a1) * r);
        let (q0, q1) = (p0 + Vec3::Y * h * 0.45, p1 + Vec3::Y * h * 0.45);
        let (t0, t1) = (c + dir(a0) * r * 1.06 + Vec3::Y * h, c + dir(a1) * r * 1.06 + Vec3::Y * h);
        look.tris.push(crate::flame::Tri { p: [p0, p1, q1], col: lo });
        look.tris.push(crate::flame::Tri { p: [p0, q1, q0], col: lo });
        look.tris.push(crate::flame::Tri { p: [q0, q1, t1], col: hi });
        look.tris.push(crate::flame::Tri { p: [q0, t1, t0], col: hi });
    }
}

/// A ring on the ground (`r0` to `r1`; 0: a disc), under everything else.
fn floor(look: &mut Look, c: Vec3, r0: f32, r1: f32, n: usize, col: [f32; 3], a: f32) {
    if a > 0.01 && r1 > 0.05 {
        band(&mut look.under, c + Vec3::Y * 0.05, Vec3::X, Vec3::Z, r0.max(0.0), r1, n, &|_| 1.0, rgba(col, a.min(1.0)));
    }
}

/// A crackle of lightning (a thin zigzag tube) from `from` to `to`.
fn arc(look: &mut Look, from: Vec3, to: Vec3, seed: u32, width: f32, eye: Vec3, col: [f32; 3], a: f32) {
    if a < 0.02 {
        return;
    }
    let pts = crate::bolt::jag(from, to, seed, 7, 0.16);
    tube(look, &pts, 3, eye, &|_| width, &|_| rgba(col, a));
}

/// Everything of ours now (render thread), into `look`.
pub fn build(look: &mut Look, eye: &Eye, clock: f32) {
    let Some(s) = crate::specials::snap() else { return };
    let base = Vec3::new(s.feet.x, s.ground, s.feet.z);
    if s.channel {
        channel(look, &s, base, eye, clock);
    }
    if let Some(at) = s.level_at {
        let a = at.elapsed().as_secs_f32();
        if a < FLARE_SECS {
            flare(look, &s, base, a / FLARE_SECS, eye);
        }
    }
    for (n, p) in s.pulses.iter().enumerate() {
        if let Some(p) = p {
            let a = p.elapsed().as_secs_f32();
            if a < WAVE_SECS {
                wave(look, &s, base, a / WAVE_SECS, n as f32 * 0.9 + s.slot as f32, eye, clock);
            }
        }
    }
    if let Some((at, c, reach)) = s.finale {
        let a = at.elapsed().as_secs_f32();
        if a < FINALE_SECS {
            finale(look, s.slot, c, reach, a, eye, clock);
        }
    }
}

/// While he gathers it.
fn channel(look: &mut Look, s: &Snap, base: Vec3, eye: &Eye, clock: f32) {
    let i = s.slot;
    let age = s.since.elapsed().as_secs_f32();
    let g = ease_out(age / 0.45);
    let lv = s.level as f32;
    let p = 0.75 + 0.12 * lv;
    let chest = s.feet + Vec3::Y * 0.9;
    // the reach of its bursts on the ground: a ring of its colour breathing, a thin one inside
    // turning, a glow under him
    let breathe = 0.5 + 0.5 * (clock * 5.0).sin();
    floor(look, base, s.reach - 0.22, s.reach, 56, MID[i], (0.35 + 0.2 * breathe) * g);
    band(&mut look.under, base + Vec3::Y * 0.05, Vec3::X, Vec3::Z, s.reach * 0.62 - 0.07, s.reach * 0.62, 40, &|a| 1.0 + 0.05 * (a * 6.0 + clock * 3.0).sin(), rgba(CORE[i], 0.28 * g));
    floor(look, base, 0.0, 1.7 * p, 24, MID[i], 0.25 * g);
    glow(look, chest, 1.5 * p, CORE[i], 0.35 * g);
    match i {
        FIRE => {
            // a vortex of flame tongues climbing round him, licking up off his feet
            let n = 16 + 4 * s.level as usize;
            let height = 2.4 + 0.35 * lv;
            for k in 0..n {
                let u = (k as f32 / n as f32 + clock * 0.8).fract();
                let ang = k as f32 * 2.399 + clock * 4.5 + u * 2.5;
                let r = (1.15 - 0.55 * u) * p;
                let at = base + dir(ang) * r + Vec3::Y * (u * height * g);
                let tangent = Vec3::new(-ang.sin(), 0.0, ang.cos());
                let fade = (1.0 - u) * (u * 6.0).min(1.0);
                let col = mix(mix(CORE[FIRE], MID[FIRE], u * 1.6), DEEP[FIRE], (u - 0.6).max(0.0) * 2.0);
                cone(look, at, (Vec3::Y + tangent * 0.7).normalize(), (0.75 - 0.4 * u) * p, 0.13 * p, rgba(col, 0.85 * fade * g));
            }
            for k in 0..12 {
                let a = TAU * k as f32 / 12.0 + clock * 1.5;
                let flick = rnd(k, (clock * 14.0) as i32);
                cone(look, base + dir(a) * 1.25 * p, Vec3::Y, (0.45 + 0.6 * flick) * p, 0.17, rgba(mix(MID[FIRE], CORE[FIRE], flick), 0.8 * g));
            }
            for k in 0..6 {
                let u = (k as f32 / 6.0 + clock * 0.6).fract();
                glow(look, base + dir(k as f32 * 2.1 + clock) * 0.7 + Vec3::Y * u * 3.2, 0.5, MID[FIRE], 0.6 * (1.0 - u) * g);
            }
        }
        STORM => {
            // rings of lightning spinning round him, arcs crackling off him and down from the cloud
            for j in 0..3 {
                let q = Quat::from_rotation_y(clock * (1.6 + j as f32 * 0.9)) * Quat::from_rotation_x(0.5 + j as f32 * 0.55);
                let r = (0.95 + 0.3 * j as f32) * p * g;
                band(&mut look.tris, chest, q * Vec3::X, q * Vec3::Z, r - 0.06, r, 36, &|_| 1.0, rgba(MID[STORM], 0.65 * g));
            }
            let beat = (clock * 12.0) as u32;
            for j in 0..(3 + s.level as u32) {
                let seed = beat.wrapping_mul(31).wrapping_add(j * 7);
                let out = (Vec3::new(rnd(seed as i32, 1) - 0.5, rnd(seed as i32, 2) - 0.3, rnd(seed as i32, 3) - 0.5)).normalize_or(Vec3::X);
                arc(look, chest + out * 0.3, chest + out * 1.5 * p, seed, 0.025, eye.pos, CORE[STORM], 0.9 * g);
            }
            // (power pouring down into the raised blade)
            if (clock * 7.0).fract() < 0.5 {
                arc(look, base + Vec3::Y * (7.5 + lv * 0.4), s.feet + Vec3::Y * 2.0, beat, 0.05, eye.pos, CORE[STORM], 0.8 * g);
                glow(look, s.feet + Vec3::Y * 2.0, 1.2, CORE[STORM], 0.6 * g);
            }
        }
        ICE => {
            // a ring of ice crystals grown up round him, snow whirling up
            let n = 8 + 2 * s.level as usize;
            for k in 0..n {
                let a = TAU * k as f32 / n as f32 + clock * 0.4;
                let size = (0.55 + 0.1 * lv) * p * g * (0.8 + 0.4 * rnd(k as i32, 11));
                crate::elemfx::crystal(look, base + dir(a) * 1.3 * p + Vec3::Y * size * 0.25, size, Vec3::Y + dir(a) * 0.35, a * 3.0, eye.pos, 0.85);
            }
            for k in 0..16 {
                let u = (k as f32 * 0.37 + clock * 0.3).fract();
                let a = k as f32 * 2.4 + clock * 2.2;
                let at = base + dir(a) * (0.8 + 1.0 * u) * p + Vec3::Y * (0.3 + 2.2 * u);
                let rot = Quat::from_rotation_y(clock * 3.0 + k as f32) * Quat::from_rotation_x(clock * 2.0);
                crate::elemfx::shard(look, at, 0.1, rot, eye.pos, 0.85 * (1.0 - u) * g);
            }
            floor(look, base, 0.0, 2.2 * p, 24, CORE[ICE], 0.2 * g);
        }
        DARK => {
            // a tornado of darkness, crimson running through it
            for j in 0..3 {
                let pts: Vec<Vec3> = (0..18)
                    .map(|m| {
                        let u = m as f32 / 17.0;
                        let a = j as f32 * TAU / 3.0 + clock * 7.0 - u * 5.0;
                        base + dir(a) * (0.5 + 1.8 * u) * p + Vec3::Y * (u * 3.2 * p * g)
                    })
                    .collect();
                tube(look, &pts, 4, eye.pos, &|m| 0.05 + 0.12 * m as f32 / 17.0, &|m| {
                    let red = ((m as f32 * 0.6 - clock * 8.0 + j as f32).sin() * 0.5 + 0.5).powi(2);
                    rgba(mix(DEEP[DARK], MID[DARK], red), 0.78 * g)
                });
            }
            for k in 0..5 {
                let u = (k as f32 / 5.0 + clock * 0.5).fract();
                glow(look, base + dir(clock * 7.0 + k as f32 * 1.3) * (0.6 + 1.6 * u) + Vec3::Y * u * 3.0, 0.6, MID[DARK], 0.5 * (1.0 - u) * g);
            }
        }
        _ => {
            // a whirl of poison bubbles climbing round him, a haze about it
            let n = 18 + 4 * s.level as usize;
            for k in 0..n {
                let u = (k as f32 * 0.61 + clock * 0.35).fract();
                let a = k as f32 * 2.399 + clock * 2.6;
                let at = base + dir(a) * (0.9 + 0.8 * u) * p + Vec3::Y * (0.2 + 2.6 * u);
                let tint = if k % 3 == 0 { DEEP[4] } else { MID[4] };
                crate::elemfx::bubble(look, at, 0.09 + 0.12 * rnd(k as i32, 5), eye.pos, tint, 0.85 * (1.0 - u) * g);
            }
            for k in 0..4 {
                let a = TAU * k as f32 / 4.0 + clock * 0.8;
                glow(look, base + dir(a) * 1.3 + Vec3::Y * 0.6, 2.0, if k % 2 == 0 { MID[4] } else { DEEP[4] }, 0.25 * g);
            }
            floor(look, base, 0.0, s.reach * 0.6, 32, MID[4], 0.18 * g);
        }
    }
}

/// A B grew it (`e` 0-1 through its flare): a shell of it swelling off him, a ring on the ground.
fn flare(look: &mut Look, s: &Snap, base: Vec3, e: f32, eye: &Eye) {
    let i = s.slot;
    let a = (1.0 - e).powi(2);
    let r = 0.5 + 1.9 * ease_out(e) * (0.8 + 0.1 * s.level as f32);
    sphere(look, s.feet + Vec3::Y * 0.9, r, 5, 10, false, eye.pos, Quat::IDENTITY, &|_, f, _| rgba(mix(CORE[i], MID[i], f), a * 0.5 * (0.25 + 0.75 * (1.0 - f))));
    floor(look, base, (0.2 + 2.6 * e) - 0.3, 0.2 + 2.6 * e, 32, CORE[i], 0.6 * a);
}

/// A burst (`e` 0-1 through its wave): a wall of it rolling out to its reach, the weapon's own
/// along it.
fn wave(look: &mut Look, s: &Snap, base: Vec3, e: f32, turn: f32, eye: &Eye, clock: f32) {
    let i = s.slot;
    let r = 0.6 + (s.reach - 0.6) * ease_out(e);
    let fade = (1.0 - e).powf(1.5);
    let h = (0.9 + 0.1 * s.level as f32) * (1.0 - 0.4 * e);
    wall(look, base, r, h, 40, MID[i], 0.55 * fade);
    floor(look, base, r - 0.5, r, 40, CORE[i], 0.5 * fade);
    let rise = (PI * (e * 1.3).min(1.0)).sin();
    match i {
        FIRE => {
            for k in 0..16 {
                let a = turn + TAU * k as f32 / 16.0;
                cone(look, base + dir(a) * r, Vec3::Y, (1.0 + 0.6 * rnd(k, 1)) * (1.0 - e), 0.18, rgba(mix(CORE[FIRE], MID[FIRE], e), 0.85 * fade));
            }
        }
        STORM => {
            for k in 0..8 {
                let a = turn + TAU * k as f32 / 8.0;
                let (from, to) = (base + dir(a) * r + Vec3::Y * h, base + dir(a + 0.4) * r + Vec3::Y * 0.1);
                arc(look, from, to, (clock * 20.0) as u32 + k as u32, 0.03, eye.pos, CORE[STORM], 0.9 * fade);
            }
        }
        ICE => {
            for k in 0..12 {
                let a = turn + TAU * k as f32 / 12.0;
                let size = 1.1 * rise * (0.7 + 0.5 * rnd(k, 2));
                if size > 0.05 {
                    crate::elemfx::crystal(look, base + dir(a) * r + Vec3::Y * size * 0.2, size, Vec3::Y + dir(a) * 0.4, a * 5.0, eye.pos, 0.85);
                }
            }
        }
        DARK => {
            for k in 0..14 {
                let a = turn + TAU * k as f32 / 14.0;
                let col = if k % 2 == 0 { DEEP[DARK] } else { MID[DARK] };
                cone(look, base + dir(a) * r, (Vec3::Y + dir(a) * 0.5).normalize(), 1.3 * rise, 0.16, rgba(col, 0.9 * fade));
            }
        }
        _ => {
            for k in 0..14 {
                let a = turn + TAU * k as f32 / 14.0;
                crate::elemfx::bubble(look, base + dir(a) * r + Vec3::Y * (0.2 + 1.2 * e), 0.15 + 0.1 * rnd(k, 3), eye.pos, MID[4], 0.8 * fade);
            }
        }
    }
}

/// Its finale, `a` seconds in, round `c` (on the ground) out to `reach`.
fn finale(look: &mut Look, i: usize, c: Vec3, reach: f32, a: f32, eye: &Eye, clock: f32) {
    let e = a / FINALE_SECS;
    let rest = 1.0 - e;
    // a dome of it swelling over the reach, its rim brighter
    if a < 0.7 {
        let d = a / 0.7;
        let r = reach * 0.85 * ease_out(a / 0.35);
        sphere(look, c, r.max(0.3), 7, 14, true, eye.pos, Quat::from_rotation_y(a * 2.0), &|_, f, _| rgba(mix(CORE[i], MID[i], f), (1.0 - d).powi(2) * 0.55 * (0.25 + 0.75 * (1.0 - f))));
    }
    // a pillar of light up off him
    if a < 0.6 {
        let d = a / 0.6;
        let w = 0.9 * (1.2 - d);
        tube(look, &[c, c + Vec3::Y * 5.0, c + Vec3::Y * 14.0], 8, eye.pos, &|k| w * [1.0, 0.75, 0.3][k], &|_| rgba(CORE[i], (1.0 - d) * 0.7));
        glow(look, c + Vec3::Y * 1.0, 2.0 + 5.0 * (1.0 - d), CORE[i], 0.6 * (1.0 - d));
    }
    // two shock walls rolling out past the reach
    for (delay, k) in [(0.0, 1.25), (0.14, 1.0)] {
        let t = (a - delay) / 0.6;
        if (0.0..1.0).contains(&t) {
            let r = reach * k * ease_out(t);
            let f = (1.0 - t).powf(1.4);
            wall(look, c, r.max(0.3), 2.2 * (1.0 - 0.5 * t), 48, MID[i], 0.6 * f);
            floor(look, c, r - 1.0, r, 48, CORE[i], 0.55 * f);
        }
    }
    // the ground it scorched
    floor(look, c, 0.0, reach, 40, DEEP[i], 0.45 * rest);
    match i {
        FIRE => {
            // a crown of fire, embers rising
            let ring = reach * 0.6 * ease_out(a / 0.25);
            for k in 0..28 {
                let ang = TAU * k as f32 / 28.0;
                let len = (2.2 + 1.2 * rnd(k, 8)) * rest.powf(0.7);
                cone(look, c + dir(ang) * ring, Vec3::Y, len, 0.3, rgba(mix(CORE[FIRE], MID[FIRE], e * 1.5), 0.85 * rest));
            }
            for k in 0..16 {
                let at = c + dir(k as f32 * 2.399) * reach * 0.5 * rnd(k, 9) + Vec3::Y * a * 4.0 * (0.5 + rnd(k, 10));
                glow(look, at, 0.5, MID[FIRE], rest);
            }
        }
        STORM => {
            // arcs racing out over the ground
            let beat = (clock * 12.0) as u32;
            for k in 0..8 {
                let ang = TAU * k as f32 / 8.0 + k as f32 * 0.3;
                let to = c + dir(ang) * reach * ease_out(a / 0.4) + Vec3::Y * 0.1;
                arc(look, c + Vec3::Y * 0.2, to, beat * 13 + k as u32, 0.045, eye.pos, CORE[STORM], rest);
            }
        }
        ICE => {
            // giant ice spikes bursting up in two rings, shards flying
            let grown = ease_out(a / 0.15) * (1.0 - ((a - 1.0) / 0.5).clamp(0.0, 1.0));
            for k in 0..14 {
                let ang = TAU * k as f32 / 14.0 + (k % 2) as f32 * 0.2;
                let at = c + dir(ang) * reach * (0.35 + 0.3 * (k % 2) as f32);
                let size = 2.6 * grown * (0.75 + 0.5 * rnd(k, 12));
                if size > 0.05 {
                    crate::elemfx::crystal(look, at + Vec3::Y * size * 0.2, size, Vec3::Y + dir(ang) * 0.3, ang * 4.0, eye.pos, 0.9);
                }
            }
            for k in 0..20 {
                let out = (dir(k as f32 * 2.399) + Vec3::Y * (0.6 + rnd(k, 13))).normalize();
                let at = c + Vec3::Y + out * a * 8.0 - Vec3::Y * 4.9 * a * a;
                let rot = Quat::from_rotation_y(a * 9.0 + k as f32) * Quat::from_rotation_x(a * 7.0);
                crate::elemfx::shard(look, at, 0.25, rot, eye.pos, 0.9 * rest);
            }
        }
        DARK => {
            // cracks of blood racing out over the ground, a sphere of darkness caving in, thorns
            let run = reach * ease_out(a / 0.3);
            for k in 0..10 {
                let ang = TAU * k as f32 / 10.0 + rnd(k, 14) * 0.4;
                let (d, side) = (dir(ang), dir(ang + PI * 0.5) * 0.12);
                let (p0, p1) = (c + Vec3::Y * 0.06, c + d * run + Vec3::Y * 0.06);
                let col = rgba(MID[DARK], 0.85 * rest);
                look.under.push(crate::flame::Tri { p: [p0 - side, p1, p0 + side], col });
            }
            if a < 0.18 {
                let r = 2.6 * (1.0 - a / 0.18) + 0.2;
                sphere(look, c + Vec3::Y * 1.0, r, 5, 10, false, eye.pos, Quat::IDENTITY, &|_, f, _| rgba(mix(DEEP[DARK], MID[DARK], 1.0 - f), 0.8));
            }
            let ring = reach * 0.5 * ease_out(a / 0.2);
            for k in 0..18 {
                let ang = TAU * k as f32 / 18.0;
                let col = if k % 2 == 0 { DEEP[DARK] } else { MID[DARK] };
                cone(look, c + dir(ang) * ring, (Vec3::Y + dir(ang) * 0.6).normalize(), 2.0 * rest.powf(0.6), 0.22, rgba(col, 0.9 * rest));
            }
        }
        _ => {
            // geysers of poison, bubbles climbing them, a haze
            let up = (PI * (a / 0.8).min(1.0)).sin();
            for k in 0..8 {
                let ang = TAU * k as f32 / 8.0;
                let at = c + dir(ang) * reach * 0.55;
                cone(look, at, Vec3::Y, 3.2 * up, 0.45, rgba(MID[4], 0.75 * rest));
                for b in 0..3 {
                    let u = (b as f32 / 3.0 + a * 1.2).fract();
                    crate::elemfx::bubble(look, at + dir(ang + b as f32 * 2.1) * 0.3 + Vec3::Y * u * 3.0 * up, 0.2, eye.pos, if b == 0 { DEEP[4] } else { MID[4] }, 0.8 * rest * (1.0 - u));
                }
                glow(look, at + Vec3::Y * 1.2, 2.6, if k % 2 == 0 { MID[4] } else { DEEP[4] }, 0.3 * rest);
            }
        }
    }
}
