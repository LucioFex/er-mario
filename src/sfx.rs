//! The mod's own sounds (v4 Part 10), synthesized here: the Star Sword's swing, its hit and its
//! heavy hit (a bright cut over a deep thud), a thunderclap, the hook's gas, the dark beam's hit.
//! The sword's can be recordings instead (the user, 2026-10-24: the synthesized ones sounded like a
//! little bell, and quiet): WAV files in `sounds/` in the mod's folder (`sword_swing_*.wav`,
//! `sword_swing_heavy_*.wav`, `sword_hit_*.wav`, `sword_hit_heavy_*.wav`; one picked at random
//! each time), never in the repository; a hit's recording goes over the synthesized thud. Each
//! sound is made once as it's asked for (mono at RATE) and played by audio.rs's stream, mixed with
//! SM64's where Mario is; never twice the same (a seed shifts its pitch and grain a little).

use std::f32::consts::TAU;
use std::sync::{Mutex, OnceLock};
use std::sync::atomic::{AtomicU32, Ordering};

pub const RATE: f32 = 32_000.0;
/// at most this many playing at once (the oldest let go)
const VOICES: usize = 12;
/// the sword's sounds this much louder than asked (they were far under SM64's own), at most full
const SWORD_GAIN: f32 = 1.8;
const THUNDER_GAIN: f32 = 2.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sfx {
    /// a blade's swing through the air, by weight (0 light .. 2 heavy)
    Swing(u8),
    /// the blade striking: a bright cut over a thud, by weight
    Hit(u8),
    /// a bolt striking (true: a big one, its rumble longer)
    Thunder(bool),
    /// a burst of the hook's gas
    Gas,
    /// the dark beam burning into someone
    BeamHit,
    /// the weapon imbued (imbue.rs, element.rs's order): the "pium", a bright sweep up with the
    /// element's grain over it
    Imbue(u8),
    /// an imbued blow landing: the element's own accent over the blow (a flame's whoosh, ice
    /// cracking, a wet dark thud, bubbles popping, a zap)
    ImbueHit(u8),
    /// the imbue running out: a soft sweep down, fizzing
    ImbueEnd,
}

/// A script move's sound (script.rs `sounds`) that's one of these, not SM64's: the tag in its top
/// bits, the kind and weight under it (lib.rs plays it here and gives SM64 none).
const TAG: u32 = 0xE5F0_0000;
pub const SWING_LIGHT: u32 = TAG | 0x10;
pub const SWING: u32 = TAG | 0x11;
pub const SWING_HEAVY: u32 = TAG | 0x12;

/// The sound a script move's `id` stands for, if it's one of these.
pub fn from_script(id: u32) -> Option<Sfx> {
    if id & 0xFFF0_0000 != TAG {
        return None;
    }
    match id & 0xFF {
        w @ 0x10..=0x12 => Some(Sfx::Swing((w - 0x10) as u8)),
        _ => None,
    }
}

/// A little noise of its own (xorshift).
struct Noise(u32);

impl Noise {
    fn next(&mut self) -> f32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        (x as f32 / u32::MAX as f32) * 2.0 - 1.0
    }
}

/// A state-variable filter (the trapezoidal kind: steady at any frequency): its low and band
/// passes.
#[derive(Default)]
struct Svf {
    ic1: f32,
    ic2: f32,
}

impl Svf {
    /// One sample through it at `freq` (Hz), damped `q` (0.5 sharp .. 2 broad): (low, band).
    fn step(&mut self, x: f32, freq: f32, q: f32) -> (f32, f32) {
        let g = (std::f32::consts::PI * (freq / RATE).clamp(1e-4, 0.49)).tan();
        let a1 = 1.0 / (1.0 + g * (g + q));
        let (a2, a3) = (g * a1, g * g * a1);
        let v3 = x - self.ic2;
        let v1 = a1 * self.ic1 + a2 * v3;
        let v2 = self.ic2 + a2 * self.ic1 + a3 * v3;
        self.ic1 = 2.0 * v1 - self.ic1;
        self.ic2 = 2.0 * v2 - self.ic2;
        (v2, v1)
    }
}

fn smooth(k: f32) -> f32 {
    let k = k.clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// The samples of `kind` (mono, RATE), its grain from `seed`.
pub fn render(kind: Sfx, seed: u32) -> Vec<f32> {
    let mut noise = Noise(seed.wrapping_mul(2_654_435_761).max(1));
    // (a few per cent up or down: no two alike)
    let detune = 1.0 + (noise.next() * 0.05);
    let secs = match kind {
        Sfx::Swing(w) => 0.16 + 0.06 * w.min(2) as f32,
        Sfx::Hit(w) => 0.3 + 0.12 * w.min(2) as f32,
        Sfx::Thunder(big) => if big { 2.2 } else { 1.3 },
        Sfx::Gas => 0.32,
        Sfx::BeamHit => 0.12,
        Sfx::Imbue(_) => 0.62,
        Sfx::ImbueHit(_) => 0.26,
        Sfx::ImbueEnd => 0.45,
    };
    let n = (secs * RATE) as usize;
    let mut out = Vec::with_capacity(n);
    let (mut a, mut b) = (Svf::default(), Svf::default());
    let mut brown = 0.0f32;
    let mut rumble = 0.0f32;
    for i in 0..n {
        let t = i as f32 / RATE;
        let k = t / secs;
        let s = match kind {
            Sfx::Swing(w) => {
                // air cut by the blade: noise through a band sweeping up and back down, swelling
                // in and dying away (heavier: lower and longer)
                let w = w.min(2) as f32;
                let peak = 0.38;
                let sweep = if k < peak { k / peak } else { 1.0 - (k - peak) / (1.0 - peak) };
                let freq = (480.0 + (2100.0 - 520.0 * w) * smooth(sweep)) * detune;
                let (_, band) = a.step(noise.next(), freq, 1.1);
                let env = smooth(k / peak) * (1.0 - smooth((k - peak) / (1.0 - peak)));
                let (low, _) = b.step(noise.next(), 220.0, 1.0);
                (band * 1.3 + low * 0.9 * w) * env * 0.55
            }
            Sfx::Hit(w) => {
                // the cut (a burst of bright noise, its band falling) over a deep thud and a click;
                // no ringing tones (they made it a little bell)
                let w = w.min(2) as f32;
                let (_, cut) = a.step(noise.next(), (5200.0 - 2600.0 * (t / 0.08).min(1.0)) * detune, 1.2);
                let cut = cut * (-t / (0.035 + 0.015 * w)).exp() * (1.9 - 0.4 * w);
                let thud_f = 55.0 - 8.0 * w + 85.0 * (-t / 0.045).exp();
                let thud = (TAU * thud_f * t).sin() * (-t / (0.06 * (1.0 + 0.6 * w))).exp() * (0.4 + 0.7 * w);
                let (low, _) = b.step(noise.next(), 700.0, 0.9);
                let body = low * (-t / (0.03 + 0.02 * w)).exp() * (0.6 + 0.5 * w);
                let click = noise.next() * (-t / 0.003).exp() * 0.6;
                cut + thud + body + click
            }
            Sfx::Thunder(big) => {
                // the crack (bright noise, at once), then the rumble rolling on (deep noise, swelling
                // and falling at random)
                let crack = {
                    let (_, band) = a.step(noise.next(), 3200.0, 1.4);
                    band * (-t / 0.03).exp() * 1.4
                };
                brown = (brown + noise.next() * 0.05) * 0.996;
                let (low, _) = b.step(brown, if big { 120.0 } else { 160.0 }, 0.8);
                rumble += (noise.next().abs() - rumble) * 0.0004;
                let swell = smooth(t / 0.08) * (1.0 - smooth(k)) * (0.6 + 1.6 * rumble);
                crack + low * swell * if big { 9.0 } else { 7.0 }
            }
            Sfx::Gas => {
                // a hiss: bright noise, its band drifting down as the burst spends itself
                let (_, band) = a.step(noise.next(), (6200.0 - 2600.0 * k) * detune, 1.6);
                band * smooth(t / 0.012) * (-t / 0.11).exp() * 0.9
            }
            Sfx::BeamHit => {
                // a sizzle with a low pop under it
                let buzz = if (t * 210.0 * detune).fract() < 0.5 { 1.0 } else { -1.0 };
                let (low, _) = a.step(noise.next() * buzz, 2600.0, 1.0);
                let pop = (TAU * 85.0 * t).sin() * (-t / 0.03).exp();
                (low * 0.9 + pop * 0.6) * (1.0 - smooth(k))
            }
            Sfx::Imbue(el) => {
                // the "pium": a tone swept up fast and settling high, a shimmer of noise round it,
                // and under it the element's grain; in quick, out slow
                let f = (380.0 + 1500.0 * smooth(k / 0.35)) * detune;
                brown += TAU * f / RATE;
                let tone = brown.sin() * 0.55 + (brown * 2.0).sin() * 0.18;
                let (_, shimmer) = a.step(noise.next(), f * 2.2, 1.4);
                let grain = imbue_grain(el, t, &mut noise, &mut b, detune);
                let env = smooth(t / 0.025) * (1.0 - smooth((k - 0.25) / 0.75));
                (tone + shimmer * 0.5 + grain * 0.8) * env
            }
            Sfx::ImbueHit(el) => {
                let env = smooth(t / 0.004) * (1.0 - smooth(k));
                imbue_grain(el, t, &mut noise, &mut b, detune) * env * 1.4
            }
            Sfx::ImbueEnd => {
                // a sweep down, the noise thinning to a fizz
                let f = (1300.0 - 900.0 * smooth(k)) * detune;
                brown += TAU * f / RATE;
                let (_, fizz) = a.step(noise.next(), 5200.0 - 2500.0 * k, 1.2);
                (brown.sin() * 0.35 + fizz * 0.6 * (1.0 - k)) * smooth(t / 0.02) * (1.0 - smooth(k))
            }
        };
        out.push(s);
    }
    // (the imbue's: brought up to near full, its volume set where it's played)
    if matches!(kind, Sfx::Imbue(_) | Sfx::ImbueHit(_) | Sfx::ImbueEnd) {
        return loud(out);
    }
    // (never past full scale)
    let peak = out.iter().fold(0.0f32, |m, s| m.max(s.abs()));
    if peak > 0.95 {
        let k = 0.95 / peak;
        out.iter_mut().for_each(|s| *s *= k);
    }
    out
}

/// An element's grain at `t` s into a sound (element.rs's order: fire, frost, blood, poison,
/// lightning): what an imbued blow adds, and what the "pium" carries.
fn imbue_grain(el: u8, t: f32, noise: &mut Noise, f: &mut Svf, detune: f32) -> f32 {
    match el {
        // fire: a whoosh, a band of noise falling, a crackle in it
        0 => {
            let (_, band) = f.step(noise.next(), (1900.0 - 1300.0 * (t / 0.2).min(1.0)) * detune, 1.3);
            let crackle = if noise.next() > 0.93 { noise.next() * 1.6 } else { 0.0 };
            band * 1.4 + crackle * (-t / 0.12).exp()
        }
        // frost: ice cracking, bright and dry, with a short glassy glint (no ringing)
        1 => {
            let (_, crack) = f.step(noise.next(), 6400.0 * detune, 1.6);
            let glint = (TAU * 2600.0 * detune * t).sin() * (-t / 0.025).exp() * 0.5;
            crack * (-t / 0.05).exp() * 1.8 + glint
        }
        // blood: a deep wet thud, the noise under it squelching
        2 => {
            let thud = (TAU * (48.0 + 70.0 * (-t / 0.03).exp()) * t).sin() * (-t / 0.09).exp();
            let (low, _) = f.step(noise.next(), 520.0 + 300.0 * (TAU * 22.0 * t).sin(), 0.9);
            thud * 1.1 + low * 1.4 * (-t / 0.1).exp()
        }
        // poison: bubbles popping, a few blips rising in pitch
        3 => {
            let mut s = 0.0;
            for (i, at) in [0.0f32, 0.045, 0.09, 0.15].iter().enumerate() {
                let u = t - at;
                if u > 0.0 {
                    let fr = (320.0 + 140.0 * i as f32) * detune * (1.0 + 2.5 * u / 0.05);
                    s += (TAU * fr * u).sin() * (-u / 0.03).exp();
                }
            }
            let (_, band) = f.step(noise.next(), 900.0, 1.5);
            s * 0.7 + band * 0.3 * (-t / 0.1).exp()
        }
        // lightning: a zap, a buzz through a band with crackling over it
        _ => {
            let buzz = if (t * 118.0 * detune).fract() < 0.5 { 1.0 } else { -1.0 };
            let (_, band) = f.step(buzz + noise.next() * 0.6, 2300.0, 1.1);
            let crackle = if noise.next() > 0.9 { noise.next() * 1.4 } else { 0.0 };
            (band * 1.2 + crackle) * (-t / 0.11).exp()
        }
    }
}

/// The imbue's hum (imbue.rs): which element's (255 none) and how loud (f32 bits), set by the game
/// thread, synthesized sample by sample by the mixer, gliding to the level asked for.
static DRONE_EL: AtomicU32 = AtomicU32::new(255);
static DRONE_LEVEL: AtomicU32 = AtomicU32::new(0);
/// counted up each time it's set: the hum goes quiet when nobody's set it for a moment (the
/// game paused, a load: imbue.rs's ticks stopped)
static DRONE_GEN: AtomicU32 = AtomicU32::new(0);
/// that moment (samples at RATE)
const DRONE_STALE: u32 = (RATE * 0.3) as u32;

/// The hum of `el` (element.rs's order) at `level` (0-1, soft: the mixer keeps it low), or none.
pub fn drone(el: Option<u8>, level: f32) {
    if let Some(e) = el {
        DRONE_EL.store(e as u32, Ordering::Relaxed);
    }
    DRONE_LEVEL.store(if el.is_some() { level.clamp(0.0, 1.0) } else { 0.0 }.to_bits(), Ordering::Relaxed);
    DRONE_GEN.fetch_add(1, Ordering::Relaxed);
}

/// the hum's loudness at level 1 (under everything: a background), and each element's brought to
/// the same (measured: the_imbue_hums_softly_then_goes_quiet, about 0.018 RMS each)
const DRONE_GAIN: f32 = 0.07;
const DRONE_TRIM: [f32; 5] = [0.19, 1.7, 1.35, 1.5, 0.65];

/// The hum's own state on the audio thread.
struct Drone {
    level: f32,
    phase: f32,
    t: f32,
    noise: Noise,
    a: Svf,
    b: Svf,
    brown: f32,
    pop: f32,
    pop_f: f32,
    stamp: u32,
    since_set: u32,
}

impl Drone {
    fn new() -> Drone {
        Drone { level: 0.0, phase: 0.0, t: 0.0, noise: Noise(0x2545_F491), a: Svf::default(), b: Svf::default(), brown: 0.0, pop: 0.0, pop_f: 400.0, stamp: 0, since_set: 0 }
    }

    /// The next sample at RATE, of what the game thread asked for (quiet once it stops asking).
    fn sample(&mut self) -> f32 {
        let stamp = DRONE_GEN.load(Ordering::Relaxed);
        if stamp != self.stamp {
            self.stamp = stamp;
            self.since_set = 0;
        } else {
            self.since_set = self.since_set.saturating_add(1);
        }
        let want = if self.since_set > DRONE_STALE { 0.0 } else { f32::from_bits(DRONE_LEVEL.load(Ordering::Relaxed)) };
        self.sample_at(DRONE_EL.load(Ordering::Relaxed), want)
    }

    /// The next sample at RATE of element `el`'s hum, gliding to `want`.
    fn sample_at(&mut self, el: u32, want: f32) -> f32 {
        // (in over 0.3 s, out over 0.8 s)
        let rate = if want > self.level { 1.0 / (0.3 * RATE) } else { 1.0 / (0.8 * RATE) };
        self.level += (want - self.level).clamp(-rate, rate);
        if self.level < 1e-4 {
            return 0.0;
        }
        // (its own clock wraps round: every rhythm in it repeats within 100 s, and an f32 that ran
        // on for hours would lose its fractions)
        self.t = (self.t + 1.0 / RATE) % 100.0;
        let t = self.t;
        let n = self.noise.next();
        let s = match el {
            // fire: a low roar of brown noise, crackles popping in it
            0 => {
                self.brown = (self.brown + n * 0.06) * 0.997;
                let (low, _) = self.a.step(self.brown, 380.0, 0.9);
                let crackle = if self.noise.next() > 0.9992 { 1.0 } else { 0.0 };
                self.pop = self.pop * 0.993 + crackle;
                let (_, c) = self.b.step(self.noise.next() * self.pop, 3200.0, 1.4);
                low * 3.0 + c * 0.8
            }
            // frost: a high cold hiss, its shimmer slowly swelling
            1 => {
                let (_, band) = self.a.step(n, 6000.0 + 900.0 * (t * 0.7).sin(), 1.2);
                band * (0.7 + 0.3 * (t * 3.1).sin())
            }
            // blood: a slow heartbeat (two beats) over a dark rumble
            2 => {
                let beat = t % 1.0;
                let pulse = |u: f32| if u > 0.0 { (TAU * 46.0 * u).sin() * (-u / 0.07).exp() } else { 0.0 };
                let (low, _) = self.a.step(n, 160.0, 0.8);
                pulse(beat) + pulse(beat - 0.22) * 0.7 + low * 1.2
            }
            // poison: bubbles now and then, a murmur under them
            3 => {
                if self.noise.next() > 0.99985 {
                    self.pop = 1.0;
                    self.pop_f = 260.0 + 380.0 * (self.noise.next() * 0.5 + 0.5);
                }
                self.pop *= 0.9993;
                self.phase = (self.phase + TAU * self.pop_f * (1.0 + 1.5 * (1.0 - self.pop)) / RATE) % TAU;
                let (low, _) = self.a.step(n, 300.0, 1.0);
                self.phase.sin() * self.pop * 0.9 + low * 1.0
            }
            // lightning: an electric buzz flickering, crackles over it
            _ => {
                self.phase = (self.phase + 100.0 / RATE).fract();
                let saw = self.phase * 2.0 - 1.0;
                let flicker = 0.75 + 0.25 * (t * 37.0).sin() * (t * 5.3).sin();
                let (low, _) = self.a.step(saw, 1100.0, 1.0);
                let crackle = if self.noise.next() > 0.9994 { 1.0 } else { 0.0 };
                self.pop = self.pop * 0.99 + crackle;
                let (_, c) = self.b.step(n * self.pop, 4200.0, 1.3);
                low * flicker * 0.9 + c * 0.9
            }
        };
        s * self.level * DRONE_GAIN * DRONE_TRIM[(el as usize).min(4)]
    }
}

/// Brought up to near full scale (0.95 at its peak).
fn loud(mut out: Vec<f32>) -> Vec<f32> {
    let peak = out.iter().fold(0.0f32, |m, s| m.max(s.abs()));
    if peak > 1e-4 {
        let k = 0.95 / peak;
        out.iter_mut().for_each(|s| *s *= k);
    }
    out
}

/// Reads a WAV file (PCM 8/16/24/32-bit or 32-bit float, any channels and rate): mono at RATE,
/// brought up to near full scale. None if it's no WAV or has no sound.
pub fn read_wav(bytes: &[u8]) -> Option<Vec<f32>> {
    let u16_at = |i: usize| bytes.get(i..i + 2).map(|b| u16::from_le_bytes([b[0], b[1]]));
    let u32_at = |i: usize| bytes.get(i..i + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]));
    if bytes.get(0..4)? != b"RIFF" || bytes.get(8..12)? != b"WAVE" {
        return None;
    }
    let (mut fmt, mut data) = (None, None);
    let mut at = 12;
    while at + 8 <= bytes.len() {
        let (id, len) = (&bytes[at..at + 4], u32_at(at + 4)? as usize);
        let body = at + 8;
        match id {
            b"fmt " => fmt = Some((u16_at(body)?, u16_at(body + 2)?, u32_at(body + 4)?, u16_at(body + 14)?)),
            b"data" => data = Some(&bytes[body..(body + len).min(bytes.len())]),
            _ => {}
        }
        at = body + len + (len & 1);
    }
    let ((format, channels, rate, bits), data) = (fmt?, data?);
    let (channels, width) = (channels.max(1) as usize, (bits as usize).div_ceil(8));
    // (0xFFFE: the extensible header; its samples as its bits say)
    // (0xFFFE, the extensible header: taken as integer PCM, its usual kind)
    let float = format == 3;
    if width == 0 || rate == 0 || !(matches!(format, 1 | 3 | 0xFFFE)) {
        return None;
    }
    let frame = channels * width;
    let sample = |b: &[u8]| -> f32 {
        match (float, width) {
            (true, 4) => f32::from_le_bytes([b[0], b[1], b[2], b[3]]),
            (_, 1) => (b[0] as f32 - 128.0) / 128.0,
            (_, 2) => i16::from_le_bytes([b[0], b[1]]) as f32 / 32768.0,
            (_, 3) => (i32::from_le_bytes([0, b[0], b[1], b[2]]) >> 8) as f32 / 8_388_608.0,
            (_, 4) => i32::from_le_bytes([b[0], b[1], b[2], b[3]]) as f32 / 2_147_483_648.0,
            _ => 0.0,
        }
    };
    let mono: Vec<f32> = data.chunks_exact(frame).map(|f| f.chunks_exact(width).map(sample).sum::<f32>() / channels as f32).collect();
    if mono.len() < 2 {
        return None;
    }
    // (to our rate, straight lines between its samples)
    let step = rate as f32 / RATE;
    let n = ((mono.len() - 1) as f32 / step) as usize;
    let out: Vec<f32> = (0..n)
        .map(|i| {
            let p = i as f32 * step;
            let k = p as usize;
            let f = p - k as f32;
            mono[k] + (mono[(k + 1).min(mono.len() - 1)] - mono[k]) * f
        })
        .filter(|x| x.is_finite())
        .collect();
    (out.iter().any(|x| x.abs() > 1e-4)).then(|| loud(out))
}

/// The sword's recordings in sounds/ (empty: synthesized), read once.
struct Bank {
    swing: Vec<Vec<f32>>,
    swing_heavy: Vec<Vec<f32>>,
    hit: Vec<Vec<f32>>,
    hit_heavy: Vec<Vec<f32>>,
}

fn bank() -> &'static Bank {
    static BANK: OnceLock<Bank> = OnceLock::new();
    BANK.get_or_init(|| {
        let mut b = Bank { swing: Vec::new(), swing_heavy: Vec::new(), hit: Vec::new(), hit_heavy: Vec::new() };
        let dir = crate::paths::mod_dir().join("sounds");
        let mut names: Vec<_> = std::fs::read_dir(&dir).map(|d| d.flatten().map(|e| e.path()).collect()).unwrap_or_default();
        names.sort();
        for path in names {
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or_default().to_ascii_lowercase();
            if !name.ends_with(".wav") {
                continue;
            }
            let into = if name.starts_with("sword_swing_heavy") {
                &mut b.swing_heavy
            } else if name.starts_with("sword_swing") {
                &mut b.swing
            } else if name.starts_with("sword_hit_heavy") {
                &mut b.hit_heavy
            } else if name.starts_with("sword_hit") {
                &mut b.hit
            } else {
                continue;
            };
            match std::fs::read(&path).ok().and_then(|bytes| read_wav(&bytes)) {
                Some(s) => into.push(s),
                None => crate::log(format!("sfx: {name} is no WAV we can read")),
            }
        }
        let count = b.swing.len() + b.swing_heavy.len() + b.hit.len() + b.hit_heavy.len();
        crate::log(format!("sfx: {count} sword recordings from {} ({} swings, {} heavy, {} hits, {} heavy)", dir.display(), b.swing.len(), b.swing_heavy.len(), b.hit.len(), b.hit_heavy.len()));
        b
    })
}

/// One of `set` by `seed`, falling back on `or` (the light ones for the heavy, and back).
fn pick<'a>(set: &'a [Vec<f32>], or: &'a [Vec<f32>], seed: u32) -> Option<&'a Vec<f32>> {
    let from = if set.is_empty() { or } else { set };
    (!from.is_empty()).then(|| &from[(seed >> 8) as usize % from.len()])
}

/// `top` laid over `under` from the start, brought up to near full scale.
fn layered(under: Vec<f32>, top: &[f32], top_share: f32) -> Vec<f32> {
    let mut out = under;
    if out.len() < top.len() {
        out.resize(top.len(), 0.0);
    }
    for (o, t) in out.iter_mut().zip(top) {
        *o = *o * (1.0 - top_share * 0.5) + t * top_share;
    }
    loud(out)
}

/// What `kind` sounds like this time (`seed`): the sword's recordings if there are some.
fn sound_of(kind: Sfx, seed: u32) -> Vec<f32> {
    let b = bank();
    match kind {
        Sfx::Swing(w) => {
            let (set, or) = if w >= 2 { (&b.swing_heavy, &b.swing) } else { (&b.swing, &b.swing_heavy) };
            pick(set, or, seed).cloned().unwrap_or_else(|| render(kind, seed))
        }
        Sfx::Hit(w) => {
            let (set, or) = if w >= 2 { (&b.hit_heavy, &b.hit) } else { (&b.hit, &b.hit_heavy) };
            match pick(set, or, seed) {
                // (the recording's cut over our thud: the blow felt as well as heard)
                Some(rec) => layered(render(kind, seed), rec, 0.75),
                None => render(kind, seed),
            }
        }
        _ => render(kind, seed),
    }
}

/// Sounds asked for, waiting for the audio thread to take them (samples, volume).
static QUEUE: Mutex<Vec<(Vec<f32>, f32)>> = Mutex::new(Vec::new());
static SEED: AtomicU32 = AtomicU32::new(0x9E37);

/// Plays `kind` at `volume` (0-1) where Mario is.
pub fn play(kind: Sfx, volume: f32) {
    let seed = SEED.fetch_add(0x6F4F_2A31, Ordering::Relaxed);
    let samples = sound_of(kind, seed);
    let volume = match kind {
        Sfx::Swing(_) | Sfx::Hit(_) => volume * SWORD_GAIN,
        // (the thunder too: far under SM64's own, the user said)
        Sfx::Thunder(_) => volume * THUNDER_GAIN,
        _ => volume,
    };
    let mut q = QUEUE.lock().unwrap_or_else(|e| e.into_inner());
    if q.len() < VOICES {
        q.push((samples, volume.clamp(0.0, 1.0)));
    }
}

/// The audio thread's side: the sounds playing.
pub struct Mixer {
    voices: Vec<(Vec<f32>, f32, f32)>,
    drone: Drone,
    /// (the hum made at RATE, read at the device's rate: where in it, the last two samples)
    drone_pos: f32,
    drone_last: (f32, f32),
}

impl Mixer {
    pub fn new() -> Mixer {
        Mixer { voices: Vec::new(), drone: Drone::new(), drone_pos: 0.0, drone_last: (0.0, 0.0) }
    }

    /// Before a buffer: what's been asked for since (not waiting if the game thread holds it).
    pub fn take(&mut self) {
        if let Ok(mut q) = QUEUE.try_lock() {
            for (samples, volume) in q.drain(..) {
                if self.voices.len() >= VOICES {
                    self.voices.remove(0);
                }
                self.voices.push((samples, 0.0, volume));
            }
        }
    }

    /// The next output sample at the device's `rate`.
    pub fn sample(&mut self, rate: f32) -> f32 {
        let step = RATE / rate;
        // the imbue's hum (made at RATE, read at the device's)
        self.drone_pos += step;
        while self.drone_pos >= 1.0 {
            self.drone_pos -= 1.0;
            self.drone_last = (self.drone_last.1, self.drone.sample());
        }
        let hum = self.drone_last.0 + (self.drone_last.1 - self.drone_last.0) * self.drone_pos;
        if self.voices.is_empty() {
            return hum;
        }
        let mut sum = hum;
        for (samples, pos, volume) in &mut self.voices {
            let i = *pos as usize;
            if let (Some(&a), Some(&b)) = (samples.get(i), samples.get(i + 1)) {
                sum += (a + (b - a) * pos.fract()) * *volume;
            }
            *pos += step;
        }
        self.voices.retain(|(samples, pos, _)| (*pos as usize) + 1 < samples.len());
        // (many at once, a storm, a cut on five: limited softly, not clipped)
        sum.tanh()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Sfx; 20] = [
        Sfx::Swing(0), Sfx::Swing(2), Sfx::Hit(0), Sfx::Hit(1), Sfx::Hit(2), Sfx::Thunder(false), Sfx::Thunder(true), Sfx::Gas, Sfx::BeamHit,
        Sfx::Imbue(0), Sfx::Imbue(1), Sfx::Imbue(2), Sfx::Imbue(3), Sfx::Imbue(4),
        Sfx::ImbueHit(0), Sfx::ImbueHit(1), Sfx::ImbueHit(2), Sfx::ImbueHit(3), Sfx::ImbueHit(4), Sfx::ImbueEnd,
    ];

    fn rms(s: &[f32]) -> f32 {
        (s.iter().map(|x| x * x).sum::<f32>() / s.len().max(1) as f32).sqrt()
    }

    /// Each one sounds, never clips, and dies away by its end.
    #[test]
    fn every_sound_sounds_and_dies_away() {
        for kind in ALL {
            let s = render(kind, 7);
            assert!(s.len() > 1000 && s.iter().all(|x| x.is_finite()), "{kind:?}");
            let peak = s.iter().fold(0.0f32, |m, x| m.max(x.abs()));
            assert!(peak > 0.05 && peak <= 0.951, "{kind:?}: peak {peak}");
            let tail = &s[s.len() * 95 / 100..];
            assert!(rms(tail) < rms(&s) * 0.35, "{kind:?}: still loud at its end ({} of {})", rms(tail), rms(&s));
        }
    }

    /// A heavy hit is deeper than a light one (more of it under 200 Hz).
    #[test]
    fn a_heavy_hit_is_deeper() {
        let low = |s: &[f32]| {
            let mut f = Svf::default();
            let lows: Vec<f32> = s.iter().map(|&x| f.step(x, 200.0, 1.0).0).collect();
            rms(&lows) / rms(s)
        };
        assert!(low(&render(Sfx::Hit(2), 3)) > low(&render(Sfx::Hit(0), 3)) * 1.2);
        assert!(low(&render(Sfx::Swing(2), 3)) > low(&render(Sfx::Swing(0), 3)));
    }

    /// A little WAV file of `samples` (16-bit or float), `channels`, at `rate`.
    fn wav(samples: &[f32], channels: u16, rate: u32, float: bool) -> Vec<u8> {
        let bytes = if float { 4 } else { 2 };
        let data = (samples.len() * bytes) as u32;
        let mut w = Vec::new();
        w.extend_from_slice(b"RIFF");
        w.extend_from_slice(&(36 + data).to_le_bytes());
        w.extend_from_slice(b"WAVEfmt ");
        w.extend_from_slice(&16u32.to_le_bytes());
        w.extend_from_slice(&(if float { 3u16 } else { 1u16 }).to_le_bytes());
        w.extend_from_slice(&channels.to_le_bytes());
        w.extend_from_slice(&rate.to_le_bytes());
        w.extend_from_slice(&(rate * channels as u32 * bytes as u32).to_le_bytes());
        w.extend_from_slice(&(channels * bytes as u16).to_le_bytes());
        w.extend_from_slice(&(bytes as u16 * 8).to_le_bytes());
        w.extend_from_slice(b"data");
        w.extend_from_slice(&data.to_le_bytes());
        for &x in samples {
            if float {
                w.extend_from_slice(&x.to_le_bytes());
            } else {
                w.extend_from_slice(&((x * 32767.0) as i16).to_le_bytes());
            }
        }
        w
    }

    /// A recording (sounds/ in the mod's folder) is read whatever its rate and channels: mono at
    /// RATE, brought up to near full scale (the user: the sword was far quieter than the rest).
    #[test]
    fn a_wav_is_read_at_our_rate_loud() {
        // (0.1 s of a 440 Hz tone, quiet, stereo at 44.1 kHz)
        let n = 4410;
        let tone: Vec<f32> = (0..n).flat_map(|i| {
            let x = 0.2 * (TAU * 440.0 * i as f32 / 44_100.0).sin();
            [x, x]
        }).collect();
        for float in [false, true] {
            let got = read_wav(&wav(&tone, 2, 44_100, float)).expect("read");
            assert!((got.len() as f32 - 0.1 * RATE).abs() < 40.0, "{}", got.len());
            let peak = got.iter().fold(0.0f32, |m, x| m.max(x.abs()));
            assert!(peak > 0.85 && peak <= 0.951, "{peak}");
        }
        assert!(read_wav(b"not a wav").is_none());
        assert!(read_wav(&wav(&[], 1, 32_000, false)).is_none());
    }

    /// The sword's hit is a cut and a thud, not a bell (the user: "una campanita"): no long ring of
    /// steady tones; its energy dies within a quarter second.
    #[test]
    fn the_sword_hit_is_no_bell() {
        for w in 0..3u8 {
            let s = render(Sfx::Hit(w), 5);
            let q = (0.25 * RATE) as usize;
            let (early, late) = (rms(&s[..q.min(s.len())]), rms(&s[q.min(s.len())..]));
            assert!(late < early * 0.2, "weight {w}: it rings on ({late} after {early})");
        }
    }

    /// A move's tag is this module's sound, SM64's own ids aren't.
    #[test]
    fn script_tags_are_ours() {
        assert_eq!(from_script(SWING_HEAVY), Some(Sfx::Swing(2)));
        assert_eq!(from_script(SWING_LIGHT), Some(Sfx::Swing(0)));
        assert_eq!(from_script(0x305C_0081), None);
        assert_eq!(from_script(0x2405_8081), None);
    }

    /// Never twice the same: another seed, another grain.
    #[test]
    fn no_two_hits_alike() {
        assert_ne!(render(Sfx::Hit(1), 1), render(Sfx::Hit(1), 2));
    }

    /// (to listen to them: ER_SFX_OUT=<folder>, test.ps1 -Ignored -Filter write_the_sounds)
    #[test]
    #[ignore]
    fn write_the_sounds() {
        let Ok(dir) = std::env::var("ER_SFX_OUT") else { return };
        let names = ["swing_light", "swing_heavy", "hit_light", "hit", "hit_heavy", "thunder", "thunder_big", "gas", "beam_hit"];
        for (kind, name) in ALL.iter().zip(names) {
            let samples = render(*kind, 11);
            let mut wav = Vec::new();
            let data = (samples.len() * 2) as u32;
            wav.extend_from_slice(b"RIFF");
            wav.extend_from_slice(&(36 + data).to_le_bytes());
            wav.extend_from_slice(b"WAVEfmt ");
            wav.extend_from_slice(&16u32.to_le_bytes());
            wav.extend_from_slice(&1u16.to_le_bytes());
            wav.extend_from_slice(&1u16.to_le_bytes());
            wav.extend_from_slice(&(RATE as u32).to_le_bytes());
            wav.extend_from_slice(&(RATE as u32 * 2).to_le_bytes());
            wav.extend_from_slice(&2u16.to_le_bytes());
            wav.extend_from_slice(&16u16.to_le_bytes());
            wav.extend_from_slice(b"data");
            wav.extend_from_slice(&data.to_le_bytes());
            for x in samples {
                wav.extend_from_slice(&((x.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
            }
            std::fs::write(format!("{dir}/{name}.wav"), wav).unwrap();
        }
    }

    /// Each element's hum sounds, soft (a background under everything), and dies away when it's off.
    #[test]
    fn the_imbue_hums_softly_then_goes_quiet() {
        for el in 0..5u8 {
            let mut d = Drone::new();
            let s: Vec<f32> = (0..(RATE * 2.0) as usize).map(|_| d.sample_at(el as u32, 1.0)).collect();
            let r = rms(&s[s.len() / 2..]);
            let peak = s.iter().fold(0.0f32, |m, x| m.max(x.abs()));
            eprintln!("hum {el}: rms {r:.4} peak {peak:.3}");
            assert!(s.iter().all(|x| x.is_finite()));
            if std::env::var("HUM_MEASURE").is_ok() {
                continue;
            }
            assert!(r > 0.012 && r < 0.025 && peak < 0.15, "hum {el}: rms {r} peak {peak}");
            let tail: Vec<f32> = (0..RATE as usize).map(|_| d.sample_at(el as u32, 0.0)).collect();
            assert!(rms(&tail[tail.len() - 1000..]) < 1e-4, "hum {el} still on");
        }
    }

    /// The mixer plays what's queued at the device's rate, and lets it go once it's over.
    #[test]
    fn the_mixer_plays_and_lets_go() {
        let mut m = Mixer::new();
        m.voices.push((render(Sfx::BeamHit, 1), 0.0, 1.0));
        let n = (0.12 * 48_000.0) as usize + 10;
        let heard: f32 = (0..n).map(|_| m.sample(48_000.0).abs()).sum();
        assert!(heard > 1.0);
        assert!(m.voices.is_empty(), "still playing");
    }
}
