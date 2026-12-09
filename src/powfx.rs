//! How the POW Block looks (pow.rs), all in 3D like specialfx.rs (faces sorted in with the
//! fireballs' by hud.rs's draw_fire): a blue cube with a bevelled rim whose sides read P O W in
//! white (the letters are cells of the face itself, not drawn over it, so the sort can't lose
//! them), popping in over his head with an overshoot, squashing and bouncing when the fist hits it
//! and shrinking away; a wall of shock rolling out over the ground to the wave's reach with a flat
//! ring of light under it and dust at its foot.

use std::f32::consts::{PI, TAU};

use glam::Vec3;

use crate::flame::{band, hash, rgba, Eye, Look, Sprite, Tri, FRAME_GLOW};
use crate::pow::{Snap, HANG, REACH};

/// the block pops in this long (s); its hit squash; it holds before shrinking away, and shrinks
const POP_SECS: f32 = 0.17;
const SQUASH_SECS: f32 = 0.12;
const HOLD_SECS: f32 = 0.45;
const SHRINK_SECS: f32 = 0.25;
/// the wave rolls out in this long (s)
const WAVE_SECS: f32 = 0.55;
/// the block's half side at its full size (m)
const HALF: f32 = 0.34;

const PANEL: [f32; 3] = [0.13, 0.36, 0.95];
const RIM_LIGHT: [f32; 3] = [0.5, 0.72, 1.0];
const RIM_DARK: [f32; 3] = [0.05, 0.15, 0.6];
const LETTER: [f32; 3] = [1.0, 1.0, 0.96];
const LIGHT: Vec3 = Vec3::new(-0.35, 0.8, 0.45);

/// P, O and W, five cells wide and five high (a # is a lit cell)
const LETTERS: [[&str; 5]; 3] = [
    ["####.", "#...#", "####.", "#....", "#...."],
    [".###.", "#...#", "#...#", "#...#", ".###."],
    ["#...#", "#...#", "#.#.#", "##.##", "#...#"],
];
/// the letters' band is this many cells wide (a margin, P, a gap, O, a gap, W, a margin) and high
const COLS: usize = 19;
const ROWS: usize = 5;

fn ease_out(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

/// 0 to 1 with an overshoot on the way (a pop).
fn back(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0) - 1.0;
    let s = 1.70158;
    t * t * ((s + 1.0) * t + s) + 1.0
}

fn scaled(c: [f32; 3], k: f32) -> [f32; 3] {
    [c[0] * k, c[1] * k, c[2] * k]
}

fn glow(look: &mut Look, pos: Vec3, size: f32, c: [f32; 3], a: f32) {
    if a > 0.01 && size > 0.01 {
        look.sprites.push(Sprite { pos, size, frame: FRAME_GLOW, tint: rgba(c, a.min(1.0)) });
    }
}

/// How big the block is, how squashed (x and z, y) and how far up it jumped, `t` s after the hit.
pub fn after_hit(t: f32) -> (f32, f32, f32, f32) {
    // (hit: flattened at once and sprung back, wobbling out; hopped up off the punch)
    let q = if t < SQUASH_SECS {
        (t / SQUASH_SECS * PI * 0.5).sin()
    } else {
        let u = t - SQUASH_SECS;
        (-u * 9.0).exp() * (u * 26.0).cos()
    };
    let hop = 0.5 * (t * 9.0).sin().abs() * (-t * 4.5).exp();
    let shrink = 1.0 - ease_out((t - HOLD_SECS) / SHRINK_SECS);
    (shrink, 1.0 + 0.28 * q, 1.0 - 0.38 * q, hop)
}

/// Everything of ours now (render thread), into `look`.
pub fn build(look: &mut Look, eye: &Eye, clock: f32) {
    let Some(s) = crate::pow::snap() else { return };
    let _ = clock;
    let age = s.since.elapsed().as_secs_f32();
    let hit = s.hit.map(|t| t.elapsed().as_secs_f32());
    block(look, &s, age, hit, eye.pos);
    if let Some(t) = hit {
        if t < WAVE_SECS + 0.1 {
            wave(look, &s, t / WAVE_SECS);
        }
    }
}

/// The block over his head (or, once hit, where it hopped).
fn block(look: &mut Look, s: &Snap, age: f32, hit: Option<f32>, eye: Vec3) {
    let full = HALF * s.size;
    let (k, sxz, sy, hop) = match hit {
        Some(t) => after_hit(t),
        None => (back(age / POP_SECS), 1.0, 1.0, 0.0),
    };
    if k <= 0.01 {
        return;
    }
    let half = Vec3::new(full * k * sxz, full * k * sy, full * k * sxz);
    // (hung where his fist reaches: its underside HANG over his feet; squashed it keeps its underside)
    let c = s.feet + Vec3::Y * (HANG + half.y + hop);
    cube(look, c, half, s.yaw, eye);
    if let Some(t) = hit {
        // (the flash of the hit: a halo swelling and gone)
        let f = (1.0 - t / 0.22).max(0.0);
        glow(look, c, 0.8 + 3.0 * (1.0 - f), [1.0, 1.0, 0.85], f * 0.8);
        glow(look, c, 0.5 + 1.8 * (1.0 - f), [0.5, 0.75, 1.0], f * 0.6);
    }
}

/// The cube: its four sides (P O W on them) and its top, only the faces turned to the eye.
fn cube(look: &mut Look, c: Vec3, half: Vec3, yaw: f32, eye: Vec3) {
    let ex = Vec3::new(yaw.cos(), 0.0, yaw.sin());
    let ez = Vec3::new(-yaw.sin(), 0.0, yaw.cos());
    // (outward axes: +x, +z, -x, -z, each with its half length)
    let out = [(ex, half.x), (ez, half.z), (-ex, half.x), (-ez, half.z)];
    for (n, h) in out {
        let fc = c + n * h;
        // (right, as he'd see it looking at the face from outside; the other axis's length across)
        let across = if n.dot(ex).abs() > 0.5 { half.z } else { half.x };
        let r = (-n).cross(Vec3::Y).normalize_or_zero() * across;
        face(look, fc, r, Vec3::Y * half.y, n, eye, true);
    }
    face(look, c + Vec3::Y * half.y, ex * half.x, ez * half.z, Vec3::Y, eye, false);
}

/// A face centred `fc` with `r` and `u` its half-extents right and up, outward `n`: a bevelled rim,
/// its panel, and (`letters`) P O W cut into the panel as cells. Non-overlapping pieces only.
fn face(look: &mut Look, fc: Vec3, r: Vec3, u: Vec3, n: Vec3, eye: Vec3, letters: bool) {
    if n.dot((eye - fc).normalize_or(Vec3::Y)) <= 0.0 {
        return;
    }
    let lit = 0.62 + 0.38 * n.dot(LIGHT.normalize()).max(0.0);
    let at = |x: f32, y: f32| fc + r * x + u * y;
    let mut quad = |x0: f32, y0: f32, x1: f32, y1: f32, col: [f32; 3]| {
        let col = rgba(col, 1.0);
        let (a, b, cc, d) = (at(x0, y0), at(x1, y0), at(x1, y1), at(x0, y1));
        look.tris.push(Tri { p: [a, b, cc], col });
        look.tris.push(Tri { p: [a, cc, d], col });
    };
    let f = 0.15;
    let (lo, hi) = (-1.0 + f, 1.0 - f);
    // (the bevel: lit along the top and left, shaded along the bottom and right)
    quad(-1.0, hi, 1.0, 1.0, scaled(RIM_LIGHT, lit));
    quad(-1.0, -1.0, 1.0, lo, scaled(RIM_DARK, lit));
    quad(-1.0, lo, lo, hi, scaled(RIM_LIGHT, lit * 0.9));
    quad(hi, lo, 1.0, hi, scaled(RIM_DARK, lit * 1.1));
    let panel = scaled(PANEL, lit);
    if !letters {
        quad(lo, lo, hi, hi, panel);
        return;
    }
    let cell = (hi - lo) / COLS as f32;
    let band_h = cell * ROWS as f32;
    let (y_top, y_bot) = (band_h * 0.5, -band_h * 0.5);
    quad(lo, y_top, hi, hi, panel);
    quad(lo, lo, hi, y_bot, panel);
    let white = scaled(LETTER, 0.88 + 0.12 * lit);
    for row in 0..ROWS {
        let y1 = y_top - row as f32 * cell;
        for col in 0..COLS {
            let x0 = lo + col as f32 * cell;
            quad(x0, y1 - cell, x0 + cell, y1, if lit_cell(row, col) { white } else { panel });
        }
    }
}

/// Whether the cell at `row`, `col` of the letters' band is lit: P in columns 1-5, O in 7-11, W in
/// 13-17.
pub fn lit_cell(row: usize, col: usize) -> bool {
    if row >= ROWS || col == 0 || col > 17 {
        return false;
    }
    let (letter, within) = ((col - 1) / 6, (col - 1) % 6);
    within < 5 && LETTERS[letter][row].as_bytes()[within] == b'#'
}

/// The wave at `p` (0-1 of its way out): a wall of shock rolling out over the ground, a second
/// fainter one behind it, a flat ring of light under them and dust at the foot.
fn wave(look: &mut Look, s: &Snap, p: f32) {
    let c = s.feet;
    let e = ease_out(p);
    let fade = (1.0 - p).clamp(0.0, 1.0);
    if fade <= 0.0 {
        return;
    }
    let r = 0.5 + (REACH - 0.5) * e;
    wall(look, c, r, 0.95 - 0.55 * p, 56, [0.78, 0.9, 1.0], 0.5 * fade);
    wall(look, c, r * 0.8, 0.6 - 0.35 * p, 48, [0.4, 0.62, 1.0], 0.34 * fade);
    band(&mut look.under, c + Vec3::Y * 0.05, Vec3::X, Vec3::Z, (r - 1.1).max(0.0), r, 56, &|_| 1.0, rgba([0.8, 0.9, 1.0], 0.3 * fade));
    // (dust kicked up along the foot of the wall)
    let seed = (c.x * 3.0) as i32;
    for i in 0..22 {
        let a = TAU * i as f32 / 22.0 + hash(i, seed, 11) * 0.3;
        let rr = r * (0.92 + 0.12 * hash(i, seed, 23));
        let at = c + Vec3::new(a.cos(), 0.0, a.sin()) * rr + Vec3::Y * (0.2 + 0.5 * e * hash(i, seed, 31));
        glow(look, at, 0.9 + 1.3 * e, [0.85, 0.8, 0.68], 0.3 * fade);
    }
}

/// A wall round `c` (radius `r`, `h` tall, its height wobbling round it): its lower half `a` see-
/// through, its upper fainter.
fn wall(look: &mut Look, c: Vec3, r: f32, h: f32, n: usize, col: [f32; 3], a: f32) {
    if a < 0.01 || r < 0.05 {
        return;
    }
    let (lo, hi) = (rgba(col, a), rgba(col, a * 0.4));
    let seed = (c.z * 3.0) as i32;
    let dir = |k: usize| {
        let t = TAU * k as f32 / n as f32;
        Vec3::new(t.cos(), 0.0, t.sin())
    };
    let tall = |k: usize| h * (0.75 + 0.5 * hash(k as i32 % n as i32, seed, 5));
    for k in 0..n {
        let (d0, d1) = (dir(k), dir(k + 1));
        let (h0, h1) = (tall(k), tall(k + 1));
        let (p0, p1) = (c + d0 * r, c + d1 * r);
        let (q0, q1) = (p0 + Vec3::Y * h0 * 0.45, p1 + Vec3::Y * h1 * 0.45);
        let (t0, t1) = (c + d0 * r * 1.05 + Vec3::Y * h0, c + d1 * r * 1.05 + Vec3::Y * h1);
        look.tris.push(Tri { p: [p0, p1, q1], col: lo });
        look.tris.push(Tri { p: [p0, q1, q0], col: lo });
        look.tris.push(Tri { p: [q0, q1, t1], col: hi });
        look.tris.push(Tri { p: [q0, t1, t0], col: hi });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_letters_sit_inside_the_band_and_show_all_three() {
        let lit: Vec<(usize, usize)> = (0..ROWS).flat_map(|r| (0..COLS).map(move |c| (r, c))).filter(|&(r, c)| lit_cell(r, c)).collect();
        assert!(lit.iter().all(|&(_, c)| (1..=17).contains(&c)));
        // (the gaps between the letters and the margins are dark)
        for r in 0..ROWS {
            assert!(!lit_cell(r, 0) && !lit_cell(r, 6) && !lit_cell(r, 12) && !lit_cell(r, 18));
        }
        for (l, from) in [1usize, 7, 13].into_iter().enumerate() {
            assert!((0..ROWS).any(|r| (from..from + 5).any(|c| lit_cell(r, c))), "letter {l}");
        }
        // (P's bowl closed and its leg open; W's belly in the middle)
        assert!(lit_cell(0, 1) && lit_cell(2, 4) && !lit_cell(4, 4) && lit_cell(4, 1));
        assert!(lit_cell(2, 15) && !lit_cell(2, 14));
    }

    #[test]
    fn the_block_pops_in_squashes_and_is_gone() {
        assert!(back(0.0).abs() < 1e-4 && (back(1.0) - 1.0).abs() < 1e-4);
        // (an overshoot on the way in)
        assert!(back(0.7) > 1.0);
        let (k, sxz, sy, _) = after_hit(0.0);
        assert_eq!((k, sxz, sy), (1.0, 1.0, 1.0));
        // (flattest as the squash ends: wide and low)
        let (_, sxz, sy, _) = after_hit(SQUASH_SECS);
        assert!(sxz > 1.2 && sy < 0.7);
        assert_eq!(after_hit(HOLD_SECS - 0.01).0, 1.0);
        assert!(after_hit(HOLD_SECS + SHRINK_SECS + 0.01).0 <= 0.001);
    }
}
