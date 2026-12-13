//! How an imbued weapon looks (imbue.rs), all in 3D and low-poly like flame.rs's fireballs, drawn
//! every frame between the SM64 ticks' anchors (the weapon drawn the same way, a tick behind):
//! - the fists, fire: tongues of flame licking off each fist (swept back as it moves), a white-hot
//!   heart, embers rising, a ribbon of flame behind a fist that's flying
//! - the Star Sword, lightning: a white-blue core all along the blade in a halo, three arcs
//!   crackling up and down it at once (new ones twenty times a second), sparks leaping off it, now
//!   and then an arc down to the ground
//! - the hammer, frost: its head sealed in a massive block of clear ice (frosted heart, bright
//!   edges), crystals jutting off its corners, frost spilling off it, snow falling round it
//! - the Chain Chomp, blood: a rim of crimson round it, tongues of black-red flame off it, blood
//!   dripping, its chain's links glowing, a dark smear behind it
//! - the boomerang, poison: a haze of green round each one, venom dripping off, bubbles rising, a
//!   toxic trail behind the flying ones
//! - the flash ("pium"): a shell of the element bursting off him, a pillar of light, a ring on the
//!   ground, the element's own spray (flames, crystals, darkness, bubbles, bolts)
//! - a blow's accent: the element bursting where it landed

use std::f32::consts::TAU;

use glam::{Quat, Vec3};

use crate::element::Element;
use crate::flame::{band, cone, hash, rgba, sphere, tube, Eye, Look, Sprite, Tri, FRAME_GLOW};
use crate::imbue::{Accent, Anchors, Flash, Snap, ACCENT_SECS, FLASH_SECS};

/// the palettes: the hot, the mid and the deep of each element (element.rs's order)
const HOT: [[f32; 3]; 5] = [[1.0, 0.95, 0.6], [0.92, 0.98, 1.0], [1.0, 0.3, 0.3], [0.8, 1.0, 0.45], [0.92, 0.97, 1.0]];
const MID: [[f32; 3]; 5] = [[1.0, 0.55, 0.12], [0.55, 0.82, 1.0], [0.75, 0.04, 0.1], [0.38, 0.85, 0.18], [0.55, 0.78, 1.0]];
const DEEP: [[f32; 3]; 5] = [[0.85, 0.18, 0.04], [0.25, 0.5, 0.9], [0.18, 0.0, 0.03], [0.42, 0.16, 0.55], [0.3, 0.42, 1.0]];
/// light from above, a little to the side
const LIGHT: Vec3 = Vec3::new(0.3, 0.9, 0.25);
/// gravity on drops and shards (m/s²)
const FALL: f32 = 9.0;

fn mix(a: [f32; 3], b: [f32; 3], k: f32) -> [f32; 3] {
    let k = k.clamp(0.0, 1.0);
    [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k, a[2] + (b[2] - a[2]) * k]
}

fn scaled(c: [f32; 3], k: f32) -> [f32; 3] {
    [c[0] * k, c[1] * k, c[2] * k]
}

fn ease_out(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

/// 0-1, the same for the same numbers.
fn rnd(a: i32, b: i32) -> f32 {
    hash(a, b, 4_391)
}

/// A way out, round and up a little (`up` 0 level .. 1 straight up), the same for the same seed.
fn way(seed: i32, i: i32, up: f32) -> Vec3 {
    let a = rnd(seed, i) * TAU;
    // (`up` below 0 leans it down the same way: -1 straight down)
    let y = ((rnd(seed, i + 101) * 2.0 - 1.0) * (1.0 - up.abs()) + up).clamp(-1.0, 1.0);
    let r = (1.0 - y * y).max(0.0).sqrt();
    Vec3::new(a.cos() * r, y, a.sin() * r)
}

fn glow(look: &mut Look, pos: Vec3, size: f32, c: [f32; 3], a: f32) {
    if a > 0.01 && size > 0.01 {
        look.sprites.push(Sprite { pos, size, frame: FRAME_GLOW, tint: rgba(c, a.min(1.0)) });
    }
}

fn lerp_anchors(a: &Anchors, b: &Anchors, t: f32) -> Anchors {
    let o = |x: Option<Vec3>, y: Option<Vec3>| match (x, y) {
        (Some(x), Some(y)) if x.distance(y) < 3.0 => Some(x.lerp(y, t)),
        _ => y,
    };
    let mut out = *b;
    out.feet = a.feet.lerp(b.feet, t);
    for k in 0..2 {
        out.hands[k] = a.hands[k].lerp(b.hands[k], t);
        out.hand_rot[k] = a.hand_rot[k].slerp(b.hand_rot[k], t);
    }
    if let (Some(x), Some(y)) = (a.blade, b.blade) {
        out.blade = Some((x.0.lerp(y.0, t), x.1.lerp(y.1, t)));
    }
    if let (Some(x), Some(y)) = (a.hammer, b.hammer) {
        out.hammer = Some((x.0.slerp(y.0, t), x.1 + (y.1 - x.1) * t));
    }
    if let (Some(x), Some(y)) = (a.chomp, b.chomp) {
        out.chomp = (x.0.distance(y.0) < 8.0).then(|| (x.0.lerp(y.0, t), x.1 + (y.1 - x.1) * t)).or(b.chomp);
    }
    for k in 0..out.links.len() {
        out.links[k] = o(a.links[k], b.links[k]);
    }
    for k in 0..out.rangs.len() {
        out.rangs[k] = o(a.rangs[k], b.rangs[k]);
    }
    out
}

/// The log, when what's drawn changes: 0 on but nothing to anchor it to (the sim stopped), 1 on the
/// weapon, 2 on his hands only (the weapon out of sight), 3 off.
fn note(kind: u8, el: Element) {
    use std::sync::atomic::{AtomicU8, Ordering};
    static LAST: AtomicU8 = AtomicU8::new(3);
    if LAST.swap(kind, Ordering::Relaxed) != kind {
        let what = ["on but not drawn (no fresh anchors)", "drawn on the weapon and his hands", "drawn on his hands (the weapon out of sight)", "not drawn (off)"][kind as usize];
        crate::log(format!("imbue look: {} {what}", el.name()));
    }
}

/// Everything of the imbue's to draw now, as seen from `eye`.
pub fn build(look: &mut Look, eye: &Eye, clock: f32) {
    if let Some(s) = crate::imbue::snap() {
        let mut now = lerp_anchors(&s.prev, &s.cur, s.alpha);
        // (a blend out of an animation's snap moves his hands a moment: the look with them,
        // and what the right one holds)
        let [(dl, _), (dr, turn)] = crate::engine_mario::hand_shift();
        let right = now.hands[1];
        now.hands[0] += dl;
        now.hands[1] += dr;
        let held = |p: Vec3| right + dr + turn * (p - right);
        if let Some((g, h)) = now.blade {
            now.blade = Some((held(g), held(h)));
        }
        for r in now.rangs.iter_mut().flatten() {
            if r.distance(right) < 0.3 {
                *r = held(*r);
            }
        }
        match s.el {
            Element::Fire => fists(look, &s, &now, eye.pos, clock, 1.0),
            el => {
                // the weapon's own look where it can be seen, and always the element round his
                // hands too (fainter with the weapon lit): the sword put away in his gauntlet
                // between blows, the Chomp off out of sight, it still shows it's on
                let drawn = match el {
                    Element::Lightning => blade(look, &s, &now, eye.pos, clock),
                    Element::Frost => ice_hammer(look, &s, &now, eye.pos, clock),
                    Element::Blood => chomp(look, &s, &now, eye.pos, clock),
                    _ => rangs(look, &s, &now, eye.pos, clock),
                };
                fists(look, &s, &now, eye.pos, clock, if drawn { 0.55 } else { 1.0 });
                note(if drawn { 1 } else { 2 }, el);
            }
        }
    } else if crate::imbue::on() {
        note(0, crate::element::current());
    }
    let (flashes, accents) = crate::imbue::bursts();
    if !crate::imbue::on() {
        note(3, crate::element::current());
    }
    for f in &flashes {
        flash(look, f, eye.pos, clock);
    }
    for a in &accents {
        accent(look, a, eye.pos);
    }
}

// ---- the weapons ----------------------------------------------------------------------------

/// The fists on fire.
/// The element round his hands: the fists' fire (`k` 1), or any element's (`s.el`) round them with
/// another weapon, fainter (`k` under 1) when the weapon itself is lit.
fn fists(look: &mut Look, s: &Snap, a: &Anchors, eye: Vec3, clock: f32, k: f32) {
    let st = s.strength * k;
    let e = s.el as usize;
    for k in 0..2 {
        let h = a.hands[k];
        // (how it moves: from the trail, a tick apart)
        let vel = match (s.trail.first(), s.trail.get(2)) {
            (Some(n), Some(o)) => (n.hands[k] - o.hands[k]) * 15.0,
            _ => Vec3::ZERO,
        };
        let speed = vel.length();
        let back = if speed > 0.5 { -vel / speed * (speed / 6.0).min(1.0) } else { Vec3::ZERO };
        // the heart, white-hot
        sphere(look, h, 0.095 * st, 3, 6, false, eye, Quat::IDENTITY, &|_, f, _| rgba(mix(MID[e], HOT[e], f), 0.55 * st));
        // the tongues, licking up (swept back as the fist flies)
        for i in 0..7 {
            let fl = 0.5 + 0.5 * (clock * (11.0 + i as f32 * 1.7) + i as f32 * 2.1).sin();
            let out = way(k as i32 * 31 + i, 3, 0.2) * 0.05;
            let axis = (Vec3::Y * 1.0 + out * 6.0 + back * 1.6).normalize_or(Vec3::Y);
            let len = (0.17 + 0.18 * fl + 0.12 * (speed / 8.0).min(1.0)) * st;
            let col = if i % 3 == 0 { mix(HOT[e], MID[e], 0.3) } else { mix(MID[e], DEEP[e], 0.25 * (i % 2) as f32) };
            cone(look, h + out, axis, len, 0.055 * st, rgba(col, 0.8 * st));
        }
        // embers rising off it
        for i in 0..5 {
            let p = (clock * 0.9 + i as f32 * 0.21 + k as f32 * 0.37).fract();
            let swirl = Vec3::new((p * 9.0 + i as f32).sin(), 0.0, (p * 7.0 + i as f32).cos()) * 0.08;
            let at = h + Vec3::Y * p * 0.55 + swirl + back * p * 0.3;
            sphere(look, at, 0.016 * st, 2, 4, false, eye, Quat::IDENTITY, &|_, _, _| rgba(mix(HOT[e], MID[e], p), (1.0 - p) * 0.9 * st));
        }
        // a ribbon of flame behind a flying fist
        if speed > 2.5 && s.trail.len() >= 3 {
            let mut pts = vec![h];
            pts.extend(s.trail.iter().skip(1).take(5).map(|t| t.hands[k]));
            let n = pts.len();
            let fade = ((speed - 2.5) / 5.0).min(1.0);
            tube(look, &pts, 4, eye, &|i| 0.06 * st * (1.0 - i as f32 / n as f32), &|i| rgba(mix(MID[e], DEEP[e], i as f32 / n as f32), 0.55 * fade * st * (1.0 - i as f32 / n as f32)));
        }
        // (the element's own touch round a fist that isn't fire)
        match s.el {
            Element::Lightning => {
                let beat = (clock * 18.0) as i32;
                for i in 0..2 {
                    let seed = beat * 11 + i * 7 + k as i32 * 3;
                    arc(look, h, h + way(seed, 1, 0.2) * (0.18 + 0.12 * rnd(seed, 2)), seed, 0.04, 0.011 * st.max(0.3), eye, HOT[e], 0.95 * st);
                }
            }
            Element::Frost => {
                for i in 0..3 {
                    crate::elemfx::crystal(look, h + way(k as i32 * 5 + i, 9, 0.3) * 0.06, 0.12 * st, way(k as i32 * 5 + i, 9, 0.3), clock + i as f32, eye, 0.85 * st);
                }
            }
            Element::Blood => {
                for i in 0..3 {
                    let p = (clock * 1.4 + i as f32 * 0.33 + k as f32 * 0.5).fract();
                    sphere(look, h - Vec3::Y * 0.5 * FALL * (p * 0.4).powi(2), 0.022 * st, 2, 4, false, eye, Quat::IDENTITY, &|_, _, _| rgba(MID[e], (1.0 - p) * st));
                }
            }
            Element::Poison => {
                for i in 0..2 {
                    let p = (clock * 0.8 + i as f32 * 0.5 + k as f32 * 0.25).fract();
                    crate::elemfx::bubble(look, h + Vec3::Y * p * 0.4 + way(i, 15, 0.0).with_y(0.0) * 0.08, 0.025 * st, eye, MID[e], (1.0 - p) * st);
                }
            }
            Element::Fire => {}
        }
        glow(look, h, 0.6 * st, MID[e], 0.5 * st);
    }
}

/// A jagged arc from `from` to `to`: its kinks jittered by `seed`, `jag` m off the line.
fn arc(look: &mut Look, from: Vec3, to: Vec3, seed: i32, jag: f32, width: f32, eye: Vec3, col: [f32; 3], a: f32) {
    let along = to - from;
    let len = along.length();
    if len < 0.01 {
        return;
    }
    let d = along / len;
    let (u, v) = (d.any_orthonormal_vector(), d.cross(d.any_orthonormal_vector()));
    let n = ((len / 0.12) as usize).clamp(3, 10);
    let pts: Vec<Vec3> = (0..=n)
        .map(|i| {
            let k = i as f32 / n as f32;
            let off = if i == 0 || i == n { Vec3::ZERO } else { (u * (rnd(seed, i as i32) - 0.5) + v * (rnd(seed, i as i32 + 50) - 0.5)) * 2.0 * jag };
            from + along * k + off
        })
        .collect();
    tube(look, &pts, 3, eye, &|_| width, &|_| rgba(col, a));
}

/// The Star Sword crackling.
fn blade(look: &mut Look, s: &Snap, a: &Anchors, eye: Vec3, clock: f32) -> bool {
    let Some((grip, tip)) = a.blade else { return false };
    let st = s.strength;
    let e = Element::Lightning as usize;
    let along = tip - grip;
    if along.length_squared() < 0.01 {
        return false;
    }
    let from = grip + along * 0.12;
    // the core and its halo
    tube(look, &[from, tip], 4, eye, &|_| 0.022 * st, &|_| rgba(HOT[e], 0.75 * st));
    tube(look, &[from, tip], 5, eye, &|_| 0.065 * st, &|_| rgba(MID[e], 0.2 * st));
    // three arcs up and down it, new ones twenty times a second
    let beat = (clock * 20.0) as i32;
    for i in 0..3 {
        let seed = beat * 7 + i * 131;
        let (k0, k1) = (rnd(seed, 1) * 0.5, 0.5 + rnd(seed, 2) * 0.5);
        arc(look, from + (tip - from) * k0, from + (tip - from) * k1, seed, 0.07, 0.013 * st, eye, if i == 0 { HOT[e] } else { MID[e] }, 0.95 * st);
    }
    // sparks leaping off the edge
    for i in 0..4 {
        let seed = beat * 3 + i * 17;
        if rnd(seed, 9) < 0.6 {
            let at = from + (tip - from) * rnd(seed, 3);
            let out = way(seed, 4, 0.1) * (0.15 + 0.25 * rnd(seed, 5));
            arc(look, at, at + out, seed, 0.03, 0.008 * st, eye, HOT[e], 0.9 * st);
        }
    }
    // now and then an arc down to the ground from the tip
    let slow = (clock * 3.0) as i32;
    if rnd(slow, 77) < 0.45 && (clock * 3.0).fract() < 0.35 {
        let ground = Vec3::new(tip.x, a.feet.y, tip.z) + way(slow, 6, 0.0).with_y(0.0) * 0.8;
        if tip.y - ground.y > 0.3 {
            arc(look, tip, ground, beat * 5 + 999, 0.18, 0.016 * st, eye, HOT[e], 0.85 * st);
            glow(look, ground, 0.5 * st, MID[e], 0.6 * st);
        }
    }
    for k in 0..3 {
        glow(look, from + (tip - from) * (0.2 + 0.35 * k as f32), 0.55 * st, MID[e], 0.4 * st);
    }
    true
}

/// A box (half sides `h` along `axes`) of faces, only those turned to the eye.
fn boxed(look: &mut Look, c: Vec3, axes: [Vec3; 3], h: [f32; 3], eye: Vec3, col: &dyn Fn(Vec3, f32) -> [f32; 4]) {
    for f in 0..6 {
        let (i, sign) = (f / 2, if f % 2 == 0 { 1.0 } else { -1.0 });
        let n = axes[i] * sign;
        let fc = c + n * h[i];
        let facing = n.dot((eye - fc).normalize_or(Vec3::Y));
        if facing <= 0.0 {
            continue;
        }
        let (j, k) = ((i + 1) % 3, (i + 2) % 3);
        let (u, v) = (axes[j] * h[j], axes[k] * h[k]);
        let colour = col(n, facing);
        let p = [fc - u - v, fc + u - v, fc + u + v, fc - u + v];
        look.tris.push(Tri { p: [p[0], p[1], p[2]], col: colour });
        look.tris.push(Tri { p: [p[0], p[2], p[3]], col: colour });
    }
}

/// The hammer's head in a block of ice.
fn ice_hammer(look: &mut Look, s: &Snap, a: &Anchors, eye: Vec3, clock: f32) -> bool {
    let (Some((grip, head)), Some((rot, size))) = (a.blade, a.hammer) else { return false };
    let st = s.strength;
    let e = Element::Frost as usize;
    let u = (head - grip).normalize_or(Vec3::Y);
    let side = rot * Vec3::X;
    let v = (side - u * side.dot(u)).try_normalize().unwrap_or_else(|| u.any_orthonormal_vector());
    let w = u.cross(v);
    let sc = size.max(0.3);
    let half = [0.27 * sc, 0.36 * sc, 0.36 * sc];
    let light = LIGHT.normalize();
    // the block: clear ice, its edges bright where it turns from the eye
    boxed(look, head, [u, v, w], half, eye, &|n, f| {
        let lit = 0.65 + 0.35 * n.dot(light).max(0.0);
        rgba(scaled(mix(MID[e], HOT[e], (1.0 - f) * 1.1), lit), (0.34 + 0.4 * (1.0 - f)) * st)
    });
    // its frosted heart
    boxed(look, head, [u, v, w], half.map(|x| x * 0.55), eye, &|_, f| rgba(mix(HOT[e], [1.0; 3], 0.4), 0.22 * f * st));
    // crystals jutting off its corners
    for (i, (sv, sw)) in [(1.0, 1.0), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)].iter().enumerate() {
        for end in [1.0f32, -1.0] {
            let corner = head + u * half[0] * end * 0.8 + v * half[1] * *sv + w * half[2] * *sw;
            let out = (v * *sv + w * *sw + u * end * 0.6).normalize();
            crate::elemfx::crystal(look, corner, (0.16 + 0.05 * (i % 2) as f32) * sc * st, out, i as f32 * 1.3, eye, 0.85 * st);
        }
    }
    // frost spilling off it, snow falling round it
    for i in 0..5 {
        let p = (clock * 0.6 + i as f32 * 0.2).fract();
        let at = head + way(i, 8, -0.2).with_y(0.0) * (0.2 + 0.3 * p) * sc - Vec3::Y * p * 0.7;
        sphere(look, at, (0.09 + 0.12 * p) * sc, 2, 5, false, eye, Quat::IDENTITY, &|_, f, _| rgba(mix(HOT[e], [1.0; 3], 0.5), 0.16 * (1.0 - p) * f * st));
    }
    for i in 0..6 {
        let p = (clock * 0.45 + i as f32 * 0.163).fract();
        let at = head + way(i, 12, 0.0).with_y(0.0) * 0.55 * sc + Vec3::Y * (0.4 - p * 1.4);
        crate::elemfx::shard(look, at, 0.035 * st, Quat::from_rotation_y(clock * 2.0 + i as f32), eye, (1.0 - p) * 0.8 * st);
    }
    glow(look, head, 1.0 * sc * st, MID[e], 0.4 * st);
    true
}

/// The Chain Chomp bleeding darkness.
fn chomp(look: &mut Look, s: &Snap, a: &Anchors, eye: Vec3, clock: f32) -> bool {
    let Some((ball, size)) = a.chomp else { return false };
    let st = s.strength;
    let e = Element::Blood as usize;
    let r = 0.36 * size.max(0.3);
    let vel = match (s.trail.first().and_then(|t| t.chomp), s.trail.get(2).and_then(|t| t.chomp)) {
        (Some(n), Some(o)) => (n.0 - o.0) * 15.0,
        _ => Vec3::ZERO,
    };
    let speed = vel.length();
    let back = if speed > 0.5 { -vel / speed * (speed / 10.0).min(1.0) } else { Vec3::ZERO };
    // a rim of crimson round it (the eye's edge of it)
    sphere(look, ball, r * 1.15, 4, 8, false, eye, Quat::IDENTITY, &|_, f, _| rgba(mix(MID[e], DEEP[e], f), (1.0 - f).powi(2) * 0.75 * st));
    // tongues of black-red flame off it
    for i in 0..9 {
        let n = way(i, 21, 0.25);
        let fl = 0.5 + 0.5 * (clock * (8.0 + i as f32) + i as f32 * 1.9).sin();
        let axis = (n * 0.6 + Vec3::Y * 0.7 + back * 1.4).normalize_or(Vec3::Y);
        let col = if i % 2 == 0 { DEEP[e] } else { mix(MID[e], DEEP[e], 0.4) };
        cone(look, ball + n * r * 0.9, axis, (0.22 + 0.22 * fl) * r / 0.36 * st, 0.07 * st, rgba(col, 0.72 * st));
    }
    // blood dripping off it
    for i in 0..6 {
        let p = (clock * 1.3 + i as f32 * 0.17).fract();
        let start = ball + way(i, 33, -0.5) * r * 0.85;
        let drop = 0.5 * FALL * (p * 0.45).powi(2);
        let at = start - Vec3::Y * drop + back * p * 0.4;
        sphere(look, at, 0.028 * st, 2, 4, false, eye, Quat::IDENTITY, &|_, f, _| rgba(mix(MID[e], HOT[e], f * 0.3), (1.0 - p) * 0.95 * st));
    }
    // the chain's links glowing
    for l in a.links.iter().flatten() {
        sphere(look, *l, 0.05 * st, 2, 5, false, eye, Quat::IDENTITY, &|_, f, _| rgba(mix(MID[e], HOT[e], f), 0.6 * st));
        glow(look, *l, 0.22 * st, MID[e], 0.4 * st);
    }
    // a dark smear behind it
    if speed > 3.0 && s.trail.len() >= 3 {
        let mut pts = vec![ball];
        pts.extend(s.trail.iter().skip(1).take(5).filter_map(|t| t.chomp.map(|c| c.0)));
        let n = pts.len();
        if n >= 3 {
            tube(look, &pts, 5, eye, &|i| r * 0.7 * (1.0 - i as f32 / n as f32), &|i| rgba(mix(DEEP[e], MID[e], 0.3), 0.45 * st * (1.0 - i as f32 / n as f32)));
        }
    }
    glow(look, ball, r * 4.0 * st, MID[e], 0.45 * st);
    true
}

/// The boomerangs dripping venom.
fn rangs(look: &mut Look, s: &Snap, a: &Anchors, eye: Vec3, clock: f32) -> bool {
    let st = s.strength;
    let e = Element::Poison as usize;
    let mut any = false;
    for (k, r) in a.rangs.iter().enumerate() {
        let Some(p) = *r else { continue };
        any = true;
        let k = k as i32;
        // the haze round it, wobbling
        sphere(look, p, 0.3 * st, 3, 7, false, eye, Quat::from_rotation_y(clock * 1.7), &|n, f, _| {
            let wob = 0.5 + 0.5 * (n.x * 5.0 + clock * 3.0).sin();
            rgba(mix(MID[e], DEEP[e], wob * 0.6), (1.0 - f).powi(2) * 0.55 * st)
        });
        // venom dripping off it
        for i in 0..4 {
            let q = (clock * 1.5 + i as f32 * 0.25 + k as f32 * 0.13).fract();
            let at = p + way(k * 9 + i, 41, -0.3).with_y(0.0) * 0.15 - Vec3::Y * 0.5 * FALL * (q * 0.4).powi(2);
            sphere(look, at, 0.026 * st, 2, 4, false, eye, Quat::IDENTITY, &|_, f, _| rgba(mix(MID[e], HOT[e], f * 0.4), (1.0 - q) * 0.9 * st));
        }
        // bubbles rising
        for i in 0..3 {
            let q = (clock * 0.8 + i as f32 * 0.33 + k as f32 * 0.21).fract();
            let at = p + way(k * 7 + i, 43, 0.0).with_y(0.0) * 0.2 + Vec3::Y * q * 0.5;
            crate::elemfx::bubble(look, at, (0.025 + 0.02 * q) * st, eye, MID[e], (1.0 - q) * 0.9 * st);
        }
        // a toxic trail behind it as it flies
        let mut pts = vec![p];
        pts.extend(s.trail.iter().skip(1).take(6).filter_map(|t| t.rangs[k as usize]));
        let moved = pts.len() >= 3 && pts[0].distance(pts[2]) > 0.3;
        if moved {
            let n = pts.len();
            tube(look, &pts, 4, eye, &|i| 0.12 * st * (1.0 - i as f32 / n as f32), &|i| rgba(mix(MID[e], DEEP[e], i as f32 / n as f32), 0.45 * st * (1.0 - i as f32 / n as f32)));
        }
        glow(look, p, 0.6 * st, MID[e], 0.45 * st);
    }
    any
}

// ---- the flash and the blows ------------------------------------------------------------------

/// The "pium": the element bursting off him.
fn flash(look: &mut Look, f: &Flash, eye: Vec3, clock: f32) {
    let t = (f.since.elapsed().as_secs_f32() / if f.big { FLASH_SECS } else { FLASH_SECS * 0.6 }).clamp(0.0, 1.0);
    if t >= 1.0 {
        return;
    }
    let e = f.el as usize;
    let big = if f.big { 1.0 } else { 0.5 };
    let c = f.at + Vec3::Y * 0.9;
    let r = ease_out(t) * 2.6 * big;
    let a = (1.0 - t).powi(2);
    // the shell, bright at its rim
    sphere(look, c, r.max(0.05), 5, 10, false, eye, Quat::IDENTITY, &|_, fc, _| rgba(mix(HOT[e], MID[e], fc), a * (0.15 + 0.55 * (1.0 - fc))));
    // a ring on the ground, and a second one chasing it
    band(&mut look.under, f.at + Vec3::Y * 0.05, Vec3::X, Vec3::Z, r * 0.8, r * 1.05, 32, &|_| 1.0, rgba(MID[e], a * 0.6));
    band(&mut look.under, f.at + Vec3::Y * 0.05, Vec3::X, Vec3::Z, r * 0.45, r * 0.55, 24, &|_| 1.0, rgba(HOT[e], a * 0.5));
    // a pillar of light
    if f.big {
        let h = 4.5 * ease_out(t * 1.6);
        tube(look, &[f.at, f.at + Vec3::Y * h], 6, eye, &|k| 0.3 * (1.0 - t) * if k == 0 { 1.0 } else { 0.4 }, &|_| rgba(HOT[e], a * 0.55));
    }
    // the element's own spray
    let n = if f.big { 12 } else { 6 };
    // (the same spray every frame of it: seeded by where it is)
    let seed = (f.at.x * 10.0) as i32 ^ (f.at.z * 10.0) as i32;
    for i in 0..n {
        let d = way(seed + 7, i, 0.15);
        let out = c + d * r * 0.75;
        match f.el {
            Element::Fire => cone(look, out, (d + Vec3::Y * 0.6).normalize(), 0.5 * big * (1.0 - t), 0.09 * big, rgba(mix(MID[e], HOT[e], (i % 3) as f32 * 0.3), a * 0.85)),
            Element::Frost => crate::elemfx::crystal(look, out, 0.35 * big * (1.0 - t * 0.6), d, i as f32, eye, a * 0.9),
            Element::Blood => cone(look, out, (d + Vec3::Y * 0.4).normalize(), 0.55 * big * (1.0 - t), 0.1 * big, rgba(if i % 2 == 0 { DEEP[e] } else { MID[e] }, a * 0.85)),
            Element::Poison => crate::elemfx::bubble(look, out + Vec3::Y * t * 0.8, 0.12 * big * (1.0 - t * 0.5), eye, MID[e], a),
            Element::Lightning => arc(look, c, out, (clock * 20.0) as i32 + i, 0.15 * big, 0.02 * big, eye, if i % 2 == 0 { HOT[e] } else { MID[e] }, a),
        }
    }
    glow(look, c, (1.5 + 3.0 * t) * big, MID[e], a * 0.7);
}

/// A blow's accent where it landed.
fn accent(look: &mut Look, x: &Accent, eye: Vec3) {
    let age = x.since.elapsed().as_secs_f32();
    let t = (age / ACCENT_SECS).clamp(0.0, 1.0);
    if t >= 1.0 {
        return;
    }
    let e = x.el as usize;
    let a = 1.0 - t;
    let seed = x.seed as i32 & 0x7fff;
    match x.el {
        Element::Fire => {
            sphere(look, x.at, 0.15 + 0.35 * ease_out(t), 3, 7, false, eye, Quat::IDENTITY, &|_, f, _| rgba(mix(HOT[e], MID[e], 1.0 - f), a * a * 0.6));
            for i in 0..8 {
                let d = way(seed, i, 0.2);
                cone(look, x.at + d * 0.1, d, 0.55 * ease_out(t * 2.0) * a, 0.07, rgba(mix(MID[e], DEEP[e], (i % 2) as f32 * 0.5), a * 0.85));
            }
        }
        Element::Frost => {
            for i in 0..7 {
                let d = way(seed, i, 0.3);
                let at = x.at + d * 2.2 * age - Vec3::Y * 0.5 * FALL * age * age;
                crate::elemfx::shard(look, at, 0.07, Quat::from_rotation_arc(Vec3::Y, d) * Quat::from_rotation_y(age * 9.0), eye, a);
            }
            for i in 0..3 {
                crate::elemfx::crystal(look, x.at, 0.4 * (1.0 - t), way(seed + 3, i, 0.5), i as f32, eye, a * 0.8);
            }
        }
        Element::Blood => {
            for i in 0..10 {
                let d = way(seed, i, 0.25);
                let at = x.at + d * 2.6 * age - Vec3::Y * 0.5 * FALL * age * age;
                sphere(look, at, 0.04, 2, 4, false, eye, Quat::IDENTITY, &|_, f, _| rgba(mix(MID[e], HOT[e], f * 0.3), a));
            }
            band(&mut look.under, x.ground + Vec3::Y * 0.04, Vec3::X, Vec3::Z, 0.3 + 0.8 * ease_out(t), 0.45 + 1.0 * ease_out(t), 16, &|_| 1.0, rgba(DEEP[e], a * 0.6));
        }
        Element::Poison => {
            sphere(look, x.at, 0.2 + 0.4 * ease_out(t), 3, 7, false, eye, Quat::IDENTITY, &|_, f, _| rgba(mix(MID[e], DEEP[e], f), (1.0 - f) * a * 0.6));
            for i in 0..8 {
                let d = way(seed, i, 0.35);
                let at = x.at + d * 1.8 * age - Vec3::Y * 0.5 * FALL * age * age;
                sphere(look, at, 0.035, 2, 4, false, eye, Quat::IDENTITY, &|_, _, _| rgba(MID[e], a));
            }
            for i in 0..4 {
                crate::elemfx::bubble(look, x.at + way(seed + 5, i, 0.0).with_y(0.0) * 0.3 + Vec3::Y * age * 1.2, 0.05, eye, MID[e], a);
            }
        }
        Element::Lightning => {
            sphere(look, x.at, 0.1 + 0.25 * ease_out(t * 2.0), 3, 6, false, eye, Quat::IDENTITY, &|_, f, _| rgba(HOT[e], f * a * a));
            for i in 0..6 {
                let d = way(seed, i, 0.0);
                arc(look, x.at, x.at + d * (0.6 + 0.6 * t), seed + i * 13 + (age * 20.0) as i32, 0.08, 0.014, eye, if i % 2 == 0 { HOT[e] } else { MID[e] }, a);
            }
        }
    }
    glow(look, x.at, 0.9, MID[e], a * 0.45);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ways_out_are_unit_and_lean_up_when_asked() {
        for i in 0..50 {
            let d = way(3, i, 0.6);
            assert!((d.length() - 1.0).abs() < 1e-3);
            assert!(d.y >= 0.2 - 1e-3, "{d}");
            let down = way(5, i, -0.5);
            assert!((down.length() - 1.0).abs() < 1e-3 && down.y <= 1e-3, "{down}");
        }
    }

    #[test]
    fn a_box_shows_at_most_three_faces() {
        let mut look = Look::default();
        boxed(&mut look, Vec3::ZERO, [Vec3::X, Vec3::Y, Vec3::Z], [1.0; 3], Vec3::new(5.0, 4.0, 3.0), &|_, _| [1.0; 4]);
        assert_eq!(look.tris.len(), 6);
    }
}
