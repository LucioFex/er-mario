//! A blow that lands: Mario holds still for a moment (hit-stop), SM64's hit sound, and a little
//! star burst where it struck (drawn by hud.rs). A blow Mario takes: the same, in red on him, and
//! a red flash at the screen's edges.
//!
//! The combos (moves.rs) add their own: shockwave rings on the ground, stars and coins flying off,
//! the hammer's swing leaving a ribbon, and a puff with sparkles when it comes out. Few at a time:
//! the rings and the stars and coins are capped, the rest fade within a third of a second.

use std::sync::Mutex;
use std::time::Instant;

use glam::Vec3;

use crate::combat::Attack;
use crate::{sm64, worker};

// SM64's sounds
const SOUND_ACTION_HIT: i32 = 0x0444_C081;
const SOUND_HEAVY_LANDING: i32 = 0x0460_8081;
const SOUND_ACTION_HIT_3: i32 = 0x0444_A081;
const SOUND_GENERAL_COIN: i32 = 0x3811_8081;
const SOUND_GENERAL_POUND_WOOD_POST: i32 = 0x3065_C081;
const SOUND_GENERAL_SHORT_STAR: i32 = 0x3016_0091;
const SOUND_ACTION_SPIN: i32 = 0x0437_8081;
const SOUND_GENERAL_SWISH_AIR: i32 = 0x305C_0081;
/// the light blows' hit sounds: one of these, louder or softer each time (one sound on every blow of
/// a string droned); the Chain Chomp's bites clank on its iron
const SOUND_ACTION_PAT_BACK: i32 = 0x043F_8081;
const SOUND_METAL_STEP: i32 = 0x042A_9081;
const SOUND_METAL_BONK: i32 = 0x0442_8081;

/// how long a burst shows (s), and the red flash when Mario is hurt
pub const SPARK_TIME: f32 = 0.22;
pub const HURT_TIME: f32 = 0.4;
/// a hit Mario lands, one he takes
const WHITE: [f32; 4] = [1.0, 1.0, 1.0, 1.0];
const RED: [f32; 4] = [1.0, 0.25, 0.2, 1.0];

/// A star burst to draw: Elden Ring position, when it struck, size (m).
#[derive(Clone, Copy)]
pub struct Spark {
    pub pos: Vec3,
    pub born: Instant,
    pub size: f32,
    pub tint: [f32; 4],
}

static SPARKS: Mutex<Vec<Spark>> = Mutex::new(Vec::new());
static HURT: Mutex<Option<Instant>> = Mutex::new(None);
/// the dash's path (Mario's feet) and the puffs where each dash began
static DASH: Mutex<Vec<(Vec3, Instant)>> = Mutex::new(Vec::new());
static PUFFS: Mutex<Vec<(Vec3, Instant)>> = Mutex::new(Vec::new());
/// how long the dash's streaks and puffs last (s)
const TRAIL_TIME: f32 = 0.3;
const PUFF_TIME: f32 = 0.35;

fn spark(pos: Vec3, size: f32, tint: [f32; 4]) {
    let mut sparks = SPARKS.lock().unwrap_or_else(|e| e.into_inner());
    sparks.retain(|s| s.born.elapsed().as_secs_f32() < SPARK_TIME);
    sparks.push(Spark { pos, born: Instant::now(), size, tint });
}

/// A blow's hold on the world (its hit-stop, SM64 ticks: Mario's move stands still that long, the
/// ticks running on), its burst's size, a heavy thud too; None: no hold, no burst (the shots').
fn feel(attack: Attack) -> Option<(u32, f32, bool)> {
    match attack {
        Attack::Uppercut | Attack::Flurry | Attack::Shell | Attack::GolfDrag => Some((1, 0.8, false)),
        Attack::Meteor | Attack::Palm | Attack::Chain | Attack::AirHit | Attack::Rise => Some((2, 1.0, false)),
        Attack::ChainEnd => Some((5, 1.4, true)),
        // the hammer: every blow stops the world a moment, its heavy ones longer (a titan's); Part
        // 16: half what it was (it made the hammer a wait: "it slows the screen down, it's not fun")
        Attack::HammerAir | Attack::HammerRise | Attack::Pound => Some((2, 1.2, false)),
        Attack::Hammer | Attack::HammerWide => Some((3, 1.4, false)),
        Attack::UppercutTop | Attack::Launch => Some((5, 1.4, true)),
        Attack::Quake => Some((3, 1.5, true)),
        Attack::PalmBurst => Some((4, 1.3, true)),
        Attack::Golf => Some((3, 1.5, true)),
        Attack::HammerSmash | Attack::QuakeBig => Some((4, 1.7, true)),
        Attack::MeteorLand => Some((6, 1.6, true)),
        Attack::FlurryEnd | Attack::Titan => Some((5, 1.9, true)),
        Attack::GroundPound => Some((4, 1.3, true)),
        Attack::Shockwave => Some((3, 1.0, true)),
        // (the giant fireball's burn and Mega's steps: no hold, they come again and again)
        Attack::FireSweep => Some((0, 0.7, false)),
        Attack::Ember => Some((0, 0.5, false)),
        Attack::Trample => Some((1, 0.9, false)),
        // (a short one: bouncing up a boss, it held him in mid-air)
        Attack::Stomp => Some((1, 0.9, false)),
        Attack::Sweep | Attack::Spin => Some((2, 0.9, false)),
        Attack::Dash => Some((2, 0.8, false)),
        Attack::Punch | Attack::Kick => Some((2, 0.8, false)),
        Attack::Rush => Some((2, 0.9, false)),
        Attack::RushKick => Some((5, 1.4, true)),
        // (the closer: a short hold, its flight a moment still)
        Attack::BulletPunch => Some((3, 1.2, false)),
        // the boomerang from afar: no hold for Mario, a short tick of it for the launcher
        Attack::Rang | Attack::RangBig => Some((0, 0.7, false)),
        Attack::Hook => Some((1, 0.6, false)),
        Attack::Tongue => Some((1, 0.7, false)),
        Attack::Egg => Some((1, 0.9, false)),
        Attack::YoshiStomp => Some((3, 1.0, true)),
        Attack::RangUpper => Some((2, 1.1, true)),
        // the Chain Chomp: light blows on many, a heavy crash
        Attack::Chomp | Attack::ChompAir => Some((2, 1.0, false)),
        Attack::ChompSpin => Some((1, 0.8, false)),
        Attack::ChompLaunch => Some((4, 1.3, true)),
        Attack::ChompEnd => Some((5, 1.5, true)),
        // timing: the Mikiri lands hard (its own flash: impact::mikiri), the dash strike a solid one
        Attack::Mikiri => Some((4, 1.3, true)),
        Attack::Bonk => Some((3, 1.1, false)),
        // the trap kit hits on its own, away from Mario: no hold for him
        Attack::Slip => Some((0, 0.9, false)),
        Attack::ShellHit => Some((0, 1.0, false)),
        Attack::Bomb => Some((0, 1.5, true)),
        Attack::Boing => Some((0, 0.7, false)),
        Attack::Rock => Some((1, 1.1, false)),
        Attack::RockSlam => Some((4, 1.5, true)),
        // L2's roll: a bump, the tackle's kick, the wall strike's heavy landing
        Attack::Roll => Some((1, 0.9, false)),
        Attack::RollTackle => Some((2, 1.1, false)),
        Attack::WallKick => Some((4, 1.3, true)),
        // Part 16: the element strikes and arts land heavy, the whirls' hits light; the Special's
        // pulses only spark, its burst a finisher's; Cappy a tap
        Attack::Art(3 | 4 | 9) => Some((1, 1.0, false)),
        Attack::Art(0 | 1 | 10) => Some((3, 1.4, true)),
        Attack::Art(_) => Some((4, 1.6, true)),
        // the dash strikes: the slice's cuts light, the knee and the lunge a solid hit, the ram heavy
        Attack::DashStrike(4) => Some((1, 1.0, false)),
        Attack::DashStrike(2) => Some((4, 1.5, true)),
        Attack::DashStrike(_) => Some((3, 1.3, false)),
        // the L1 parry's counter-slash: a heavy cut's freeze
        Attack::StormParry => Some((4, 1.5, true)),
        // the POW Block's wave: a heavy thud
        Attack::Pow => Some((3, 1.3, true)),
        Attack::Special(_) => Some((0, 0.6, false)),
        Attack::SpecialEnd => Some((5, 1.8, true)),
        Attack::CapHit => Some((1, 0.8, false)),
        Attack::HomeRun => Some((6, 1.5, true)),
        Attack::Bowled => Some((0, 0.9, false)),
        Attack::RideBlow => Some((2, 1.2, false)),
        Attack::RideSmash => Some((4, 1.6, true)),
        Attack::Tether => Some((0, 1.4, true)),
        Attack::SwingKick => Some((4, 1.3, true)),
        // (MAX's own shows: no hold on Mario, maxfin.rs draws them)
        Attack::MaxFlurry => Some((0, 0.8, false)),
        Attack::MaxUpper => Some((0, 1.6, true)),
        Attack::MaxQuake => Some((0, 1.2, true)),
        Attack::MaxCyclone => Some((2, 1.4, true)),
        Attack::MaxStarCut => Some((2, 1.2, true)),
        Attack::RideCrash => Some((5, 1.7, true)),
        Attack::BrosAttack => Some((6, 1.8, true)),
        Attack::Sigil => Some((6, 1.7, true)),
        Attack::SigilTap => Some((1, 0.8, false)),
        Attack::Fire(_) | Attack::Ice(_) | Attack::Dark(_) | Attack::Venom(_) | Attack::VenomCloud | Attack::Frostbite | Attack::Hemorrhage | Attack::PoisonTick => return None,
        // (the shock: a short hold on whoever it jumps to)
        Attack::Shock => Some((3, 1.3, true)),
        Attack::ShockArc(_) => Some((2, 0.9, false)),
        // (the sword's bolts: a crack of a hold; the storm's giant one a heavy one)
        Attack::Bolt(_) | Attack::BoltBlast => Some((2, 1.1, false)),
        Attack::Javelin(_) => Some((3, 1.2, false)),
        Attack::Storm => Some((1, 0.8, false)),
        Attack::StormEnd => Some((8, 1.8, true)),
        // the sword: a short crisp hold on each cut (its pace is quick), its finishers a heavier one
        // (the string's hold: 2 / 2 / 2 / 6, the cut pose held through it; Part 16: the middle cuts
        // no longer climb to 3, for a string that flows)
        Attack::SwordSlash(0) | Attack::SwordWhirl | Attack::SwordSpinJump | Attack::SwordSpin | Attack::SwordHurricane | Attack::SwordCross | Attack::SwordRave(0..=2) => Some((2, 1.0, false)),
        Attack::SwordSlash(1 | 2) => Some((2, 1.1, false)),
        Attack::SwordStab | Attack::SwordFlurry | Attack::SwordBeam => Some((1, 0.7, false)),
        Attack::SwordWave | Attack::SwordWaveJust | Attack::SwordPogo | Attack::SwordDraw | Attack::SwordThrust | Attack::SwordRise | Attack::SwordBreaker => Some((3, 1.2, false)),
        Attack::SwordSlash(_) => Some((6, 1.5, true)),
        Attack::SwordWhirlEnd | Attack::SwordStabEnd | Attack::SwordSpinJumpEnd | Attack::SwordHurricaneEnd | Attack::SwordCrossBurst | Attack::SwordFlurryEnd | Attack::SwordRave(_) | Attack::SwordIai | Attack::SwordLauncher | Attack::SwordGreatSpin(_) => Some((5, 1.4, true)),
        Attack::SwordCleave | Attack::SwordHelm | Attack::SwordHelmRing | Attack::SwordBreakerRing => Some((6, 1.6, true)),
        // the fists' new ones: the jabs a tick (they come every 3), the charged and beat blows heavy
        Attack::FistFlurry => Some((1, 0.7, false)),
        Attack::MeteorPunch | Attack::Dropkick => Some((3, 1.2, false)),
        Attack::FistFlurryEnd | Attack::SuperPunch(0) => Some((5, 1.4, true)),
        Attack::HeavyHook => Some((6, 1.5, true)),
        Attack::SuperPunch(_) => Some((8, 1.7, true)),
        // the hammer's: heavy holds, its small thrown ones a tick; the Chomp's light ones, its toss a
        // solid one; the skim none (from afar)
        Attack::HammerCharge | Attack::Comet => Some((2, 1.3, false)),
        Attack::HammerChargeSlam => Some((4, 1.7, true)),
        Attack::CometRing => Some((6, 1.6, true)),
        Attack::HammerBro => Some((1, 0.9, false)),
        Attack::ChompRush => Some((3, 1.2, false)),
        Attack::Lasso => Some((2, 1.0, false)),
        Attack::Frenzy => Some((1, 0.8, false)),
        Attack::FrenzyEnd => Some((4, 1.3, true)),
        Attack::RangSkim => Some((0, 0.7, false)),
        // the elements' RB moves: the rocket punch lands hard (harder by charge), the dive and its
        // wave a solid one; from afar (the beam's ticks, the Glacier) no hold for Mario
        Attack::IceRocket(level) => Some((3 + level.min(3) as u32, 1.2 + 0.1 * level.min(3) as f32, level >= 2)),
        Attack::IceDive => Some((4, 1.3, false)),
        Attack::FrostWave => Some((3, 1.2, true)),
        Attack::Glacier => Some((0, 1.8, true)),
        Attack::GlacierSpikes => Some((0, 1.5, true)),
        Attack::DarkBeam(_) | Attack::AbyssBeam => Some((0, 0.6, false)),
        Attack::Spray => Some((1, 0.8, false)),
        // the pair finishers' reactions: no hold for Mario (his swap strike has its own), a burst
        Attack::Steam | Attack::Shatter | Attack::BloodBolt | Attack::CorrosiveArc => Some((0, 1.3, false)),
        Attack::Plasma | Attack::Ignition | Attack::Boiling | Attack::CrimsonSpikes => Some((0, 1.6, true)),
        Attack::Hail | Attack::Rot => Some((0, 0.8, false)),
        // the AoT hook's: the strike a heavy hold before the rebound, a glancing hit a light one, the
        // zip-kick a solid one
        Attack::OdmStrike => Some((6, 1.6, true)),
        Attack::OdmGlance => Some((2, 1.0, false)),
        Attack::ZipKick => Some((3, 1.2, false)),
        Attack::StarBlast => Some((8, 1.9, true)),
        Attack::CannonPound => Some((6, 1.8, true)),
        // the kart: a jolt of a hold, the bump a heavy one
        Attack::KartRam => Some((2, 1.2, false)),
        Attack::KartBump => Some((3, 1.4, true)),
        // the Leap Splitter: the cleave a long hold (7) and a camera jolt, the wave it crashes into
        // a solid one; the Star Calibur's thrust a crisp one
        Attack::SwordLeap => Some((7, 1.7, true)),
        Attack::SwordLeapRing => Some((3, 1.2, false)),
        Attack::SwordCalibur => Some((3, 1.2, false)),
        // the Phantom Cut's line a solid hit; the parry a brief one (its clash is starstep.rs's)
        Attack::SwordPhantom => Some((5, 1.5, true)),
        Attack::SwordParry => Some((2, 1.0, false)),
        // the Just Guard's clang a brief one (its clash is guard.rs'); the slam's landing a long
        // hold and a jolt, the harpoon's spike alike, the yank a short one
        Attack::HammerClang => Some((2, 1.0, false)),
        Attack::ChompSlam => Some((6, 1.7, true)),
        Attack::ChompSlamLand => Some((3, 1.2, false)),
        Attack::ChompYank => Some((2, 1.0, false)),
    }
}

/// One of the Star Sword's cuts (its sound is sfx.rs's).
pub fn sword_blow(attack: Attack) -> bool {
    matches!(
        attack,
        Attack::SwordSlash(_)
            | Attack::SwordCleave
            | Attack::SwordThrust
            | Attack::SwordStab
            | Attack::SwordStabEnd
            | Attack::SwordRise
            | Attack::SwordWave
            | Attack::SwordWaveJust
            | Attack::SwordCross
            | Attack::SwordCrossBurst
            | Attack::SwordLauncher
            | Attack::SwordHelm
            | Attack::SwordHelmRing
            | Attack::SwordIai
            | Attack::SwordFlurry
            | Attack::SwordFlurryEnd
            | Attack::SwordRave(_)
            | Attack::SwordBreaker
            | Attack::SwordBreakerRing
            | Attack::SwordPogo
            | Attack::SwordDraw
            | Attack::SwordLeap
            | Attack::SwordLeapRing
            | Attack::SwordCalibur
            | Attack::SwordPhantom
    )
}

/// How heavy a sword cut sounds (0 light, 2 heavy): by its hit-stop, but the string's light slashes
/// stay light whatever their stop.
fn sword_weight(attack: Attack, stop: u32) -> u8 {
    if matches!(attack, Attack::SwordSlash(0..=2)) {
        0
    } else if stop >= 5 {
        2
    } else if stop >= 3 {
        1
    } else {
        0
    }
}

/// A glint of light at `at` (Star Power's round him, starpower.rs): its colour, its size (m).
pub fn glint(at: Vec3, tint: [f32; 4], size: f32) {
    spark(at, size, tint);
}

/// A blow's hit-stop as it lands now (Mega Mario's held longer), SM64 ticks.
pub fn stop(attack: Attack) -> u32 {
    let stop = feel(attack).map_or(0, |f| f.0);
    if crate::mega::active() {
        stop + stop / 2 + 1
    } else {
        stop
    }
}

/// One blow sweeping through a crowd is felt this many times (its sound, rumble, shake, hit-stop),
/// the rest of those it struck within this long (s) only spark: six thuds in one tick sounded
/// like a glitch.
const FEEDBACK_EACH: u32 = 2;
const FEEDBACK_WINDOW: f32 = 0.05;
static LAST_BLOW: std::sync::Mutex<Option<(u8, std::time::Instant, u32)>> = std::sync::Mutex::new(None);

/// The blow `code` landing `age` s after the last one landed (`prev`: its code, and how many
/// times in a row it's landed): how many times now, and whether this one is felt in full.
fn gate(prev: Option<(u8, u32)>, code: u8, age: f32) -> (u32, bool) {
    let n = match prev {
        Some((c, n)) if c == code && age < FEEDBACK_WINDOW => n + 1,
        _ => 1,
    };
    (n, n <= FEEDBACK_EACH)
}

/// Game thread: a blow landed at `at` (the target's chest) from Mario at `from`.
pub fn hit(at: Vec3, from: Vec3, attack: Attack) {
    // the super jump punch knocks coins out (Super Smash Bros.), the finishers stars
    let (coins, stars) = match attack {
        Attack::Uppercut => (2, 0),
        Attack::UppercutTop => (5, 3),
        Attack::FlurryEnd | Attack::Titan => (3, 5),
        _ if attack.finisher() => (0, 3),
        _ => (0, 0),
    };
    if coins > 0 {
        burst(at, coins, Bit::Coin);
    }
    if stars > 0 {
        burst(at, stars, Bit::Star);
    }
    let wood = matches!(attack, Attack::Hammer | Attack::HammerWide | Attack::HammerAir | Attack::HammerRise | Attack::Pound | Attack::Flurry | Attack::GolfDrag);
    // (hit-stop in SM64 ticks, burst size, a heavy thud too)
    let Some((stop, size, heavy)) = feel(attack) else { return };
    // Mega Mario: every blow lands like a heavy one, held longer, a bigger burst
    let mega = crate::mega::active();
    let (stop, size, heavy) = if mega { (self::stop(attack), size * 1.6, true) } else { (stop, size, heavy) };
    // on the near side of the target, a little towards Mario
    spark(at + (from - at).normalize_or_zero() * 0.35, size, WHITE);
    // (the same blow on the third one of a crowd and on: only its spark, `gate`)
    {
        let mut last = LAST_BLOW.lock().unwrap_or_else(|e| e.into_inner());
        let prev = last.map(|(c, t, n)| ((c, n), t.elapsed().as_secs_f32()));
        let (n, full) = gate(prev.map(|p| p.0), attack.code(), prev.map_or(f32::MAX, |p| p.1));
        // (the window runs from the blow's first landing, not its last)
        let since = match *last {
            Some((_, t, _)) if n > 1 => t,
            _ => std::time::Instant::now(),
        };
        *last = Some((attack.code(), since, n));
        if !full {
            return;
        }
    }
    // (the pad feels it: rumble.rs)
    crate::rumble::blow(stop, heavy, attack.finisher());
    // a finisher punches the camera in a little, the heavier the further
    if attack.finisher() {
        crate::lakitu::punch(0.18 + 0.08 * size);
    }
    if heavy {
        crate::lakitu::shake(if mega { size * 0.6 } else { size - 0.6 });
    } else if matches!(attack, Attack::Hammer | Attack::HammerWide | Attack::HammerAir | Attack::HammerRise | Attack::Pound) {
        // (the hammer's every blow has some weight: a soft shake)
        crate::lakitu::shake(0.45);
    }
    let chomp = matches!(attack, Attack::Chomp | Attack::ChompAir | Attack::ChompSpin | Attack::ChompLaunch | Attack::ChompEnd);
    // the Star Sword's cuts ring of steel over a thud (sfx.rs, the mod's own), heavier on the
    // heavier blows, a little camera jolt on each: no SM64 punch sound under them
    let sword = sword_blow(attack);
    if sword {
        let weight = sword_weight(attack, stop);
        crate::sfx::play(crate::sfx::Sfx::Hit(weight), [0.42, 0.52, 0.62][weight as usize]);
        if !heavy {
            crate::lakitu::shake(0.12 + 0.06 * stop as f32);
        }
    }
    let light = !heavy && !matches!(attack, Attack::Hammer | Attack::HammerWide);
    let (pick, loud) = (crate::rand01(), 0.6 + 0.4 * crate::rand01());
    worker::call("impact", move |_| unsafe {
        sm64::sm64_er_hitstop(stop as i32);
        if sword {
            // (the sword's own, above)
        } else if light {
            // (SM64's hit, now and then with a softer thump under it)
            sm64::sm64_play_sound_volume(SOUND_ACTION_HIT, loud);
            if pick < 0.45 {
                sm64::sm64_play_sound_volume(SOUND_ACTION_PAT_BACK, loud * 0.6);
            }
        } else {
            // (a heavy blow's crack, its thud and the wood under it: each a little under full, or
            // the three at once drowned everything else)
            sm64::sm64_play_sound_volume(SOUND_ACTION_HIT, 0.85);
        }
        if chomp {
            sm64::sm64_play_sound_volume(if pick < 0.5 { SOUND_METAL_STEP } else { SOUND_METAL_BONK }, 0.25 + 0.2 * loud);
        }
        if heavy {
            sm64::sm64_play_sound_volume(SOUND_HEAVY_LANDING, 0.7);
        }
        if wood {
            sm64::sm64_play_sound_volume(SOUND_GENERAL_POUND_WOOD_POST, 0.6);
        }
        if coins > 0 {
            sm64::sm64_play_sound_volume(SOUND_GENERAL_COIN, 0.45);
        }
    });
}

/// A shockwave ring on the ground: centre, how wide it gets (m), when, how long (s), colour.
#[derive(Clone, Copy)]
pub struct Ring {
    pub pos: Vec3,
    pub radius: f32,
    pub born: Instant,
    pub life: f32,
    pub tint: [f32; 4],
}

/// What flies off a blow: a star or a coin.
#[derive(Clone, Copy, PartialEq)]
pub enum Bit {
    Star,
    Coin,
}

/// A star or a coin thrown from `pos` at `vel` (m/s), falling.
#[derive(Clone, Copy)]
pub struct Flying {
    pub bit: Bit,
    pub pos: Vec3,
    pub vel: Vec3,
    pub born: Instant,
    pub size: f32,
}

static RINGS: Mutex<Vec<Ring>> = Mutex::new(Vec::new());
static BITS: Mutex<Vec<Flying>> = Mutex::new(Vec::new());
/// the hammer's swing: its head and the middle of its handle, a few ticks back
static SWING: Mutex<Vec<(Vec3, Vec3, Instant)>> = Mutex::new(Vec::new());
/// the Star Sword's cut: its tip and the blade's lower part, a few ticks back
static BLADE: Mutex<Vec<(Vec3, Vec3, Instant)>> = Mutex::new(Vec::new());
const BLADE_TIME: f32 = 0.26;
const MAX_RINGS: usize = 8;
const MAX_BITS: usize = 40;
pub const BIT_TIME: f32 = 0.7;
pub const BIT_GRAVITY: f32 = 14.0;
const SWING_TIME: f32 = 0.16;
const GOLD: [f32; 4] = [1.0, 0.85, 0.35, 1.0];
const DUST: [f32; 4] = [0.9, 0.85, 0.75, 1.0];

fn ring(pos: Vec3, radius: f32, life: f32, tint: [f32; 4]) {
    let mut rings = RINGS.lock().unwrap_or_else(|e| e.into_inner());
    rings.retain(|r| r.born.elapsed().as_secs_f32() < r.life);
    if rings.len() >= MAX_RINGS {
        rings.remove(0);
    }
    rings.push(Ring { pos, radius, born: Instant::now(), life, tint });
}

/// `n` stars or coins flying off `at`, up and out all around.
fn burst(at: Vec3, n: usize, bit: Bit) {
    let mut bits = BITS.lock().unwrap_or_else(|e| e.into_inner());
    bits.retain(|b| b.born.elapsed().as_secs_f32() < BIT_TIME);
    // (a different turn each burst)
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.subsec_nanos());
    let turn = nanos as f32 * 1e-9 * std::f32::consts::TAU;
    for k in 0..n {
        if bits.len() >= MAX_BITS {
            bits.remove(0);
        }
        let a = turn + k as f32 / n as f32 * std::f32::consts::TAU;
        let out = if bit == Bit::Coin { 2.2 } else { 3.5 };
        let vel = Vec3::new(a.cos() * out, if bit == Bit::Coin { 6.5 } else { 4.0 } + (k % 2) as f32, a.sin() * out);
        bits.push(Flying { bit, pos: at, vel, born: Instant::now(), size: if bit == Bit::Coin { 0.35 } else { 0.4 } });
    }
}

fn puffs(at: Vec3, n: usize, spread: f32) {
    let mut puffs = PUFFS.lock().unwrap_or_else(|e| e.into_inner());
    puffs.retain(|(_, t)| t.elapsed().as_secs_f32() < PUFF_TIME);
    for k in 0..n {
        let a = k as f32 / n as f32 * std::f32::consts::TAU;
        puffs.push((at + Vec3::new(a.cos() * spread, 0.15, a.sin() * spread), Instant::now()));
    }
}

/// Game thread: what a combo's move shows this tick (moves::FX_*): around Mario's feet `feet`, or
/// where the hammer's head is `head` (Elden Ring positions).
pub fn combo(fx: u32, feet: Vec3, head: Option<Vec3>) {
    use crate::moves::*;
    // (a blow on the ground: where the head is, at the ground's height)
    let ground = head.map_or(feet, |h| Vec3::new(h.x, feet.y.max(h.y - 0.5).min(h.y), h.z));
    if fx & FX_GROUND != 0 {
        ring(ground + Vec3::Y * 0.05, 1.8, 0.35, DUST);
        puffs(ground, 3, 0.3);
        rubble(ground, 3, 0.6);
    }
    // (a soft shake for each: the hammer's weight is in the hit-stop, the dust and the rubble, not
    // in a camera jolting about)
    if fx & FX_SLAM != 0 {
        crate::lakitu::shake(0.6);
        ring(ground + Vec3::Y * 0.05, 3.0, 0.45, DUST);
        ring(ground + Vec3::Y * 0.1, 1.6, 0.3, WHITE);
        puffs(ground, 5, 0.6);
        rubble(ground, 7, 0.9);
    }
    if fx & FX_QUAKE != 0 {
        ring(ground + Vec3::Y * 0.05, 3.8, 0.5, DUST);
        ring(ground + Vec3::Y * 0.1, 2.2, 0.35, WHITE);
        puffs(ground, 6, 0.8);
        burst(ground + Vec3::Y * 0.3, 4, Bit::Star);
        rubble(ground, 10, 1.1);
    }
    if fx & (FX_QUAKE | FX_METEOR) != 0 {
        crate::lakitu::shake(0.9);
    }
    if fx & FX_GIANT != 0 {
        crate::lakitu::shake(1.4);
        ring(ground + Vec3::Y * 0.05, 6.5, 0.7, DUST);
        ring(ground + Vec3::Y * 0.1, 4.0, 0.5, GOLD);
        puffs(ground, 8, 1.8);
        burst(ground + Vec3::Y * 0.6, 7, Bit::Star);
        rubble(ground, 16, 1.5);
    }
    if fx & FX_METEOR != 0 {
        ring(feet + Vec3::Y * 0.05, 4.0, 0.5, GOLD);
        ring(feet + Vec3::Y * 0.1, 2.4, 0.35, WHITE);
        puffs(feet, 6, 0.9);
        burst(feet + Vec3::Y * 0.3, 5, Bit::Star);
    }
    if fx & FX_SPIN != 0 {
        ring(feet + Vec3::Y * 0.6, 2.2, 0.25, [0.9, 0.95, 1.0, 0.8]);
    }
    if fx & FX_LAUNCH != 0 {
        puffs(feet, 4, 0.35);
    }
    if fx & FX_BANG != 0 {
        puffs(ground, 1, 0.0);
        ring(ground + Vec3::Y * 0.05, 1.0, 0.2, DUST);
    }
    if fx & FX_CHARGE != 0 {
        // charging the slam: light gathering at the head, dust at his feet
        if let Some(h) = head {
            ring(h, 0.9, 0.22, GOLD);
            burst(h, 1, Bit::Star);
        }
        puffs(feet, 2, 0.45);
    }
    if fx & FX_GROW != 0 {
        if let Some(h) = head {
            burst(h, 4, Bit::Star);
        }
    }
}

/// Game thread: an enemy the launcher sent flying (juggle.rs): dust where it left from; hanging up
/// there for Mario, a twinkle now and then; caught by his blow up there, stars.
pub fn launched(feet: Vec3) {
    ring(feet + Vec3::Y * 0.05, 1.6, 0.35, DUST);
    puffs(feet, 4, 0.5);
}

pub fn waiting(at: Vec3) {
    burst(at, 1, Bit::Star);
}

pub fn caught(at: Vec3) {
    burst(at, 4, Bit::Star);
    ring(at, 1.4, 0.25, GOLD);
}

/// Game thread, every SM64 tick a hammer swing hits: its head and handle's middle (the ribbon).
pub fn swing_point(head: Vec3, mid: Vec3) {
    let mut swing = SWING.lock().unwrap_or_else(|e| e.into_inner());
    swing.retain(|(_, _, t)| t.elapsed().as_secs_f32() < SWING_TIME);
    swing.push((head, mid, Instant::now()));
}

/// A cap goes on or comes off (caps.rs): a puff all over Mario (it hides the model swap), a ring
/// in the cap's colour (silver, gold, blue; white back to his own), sparkles. `feet`: Elden Ring.
pub fn cap_change(feet: Vec3, cap: Option<u8>) {
    let tint = match cap {
        Some(crate::caps::METAL) => [0.8, 0.85, 0.95, 1.0],
        Some(crate::caps::WING) => GOLD,
        Some(_) => [0.45, 0.6, 1.0, 1.0],
        None => WHITE,
    };
    for up in [0.0, 0.45, 0.9] {
        puffs(feet + Vec3::Y * up, 4, 0.35);
    }
    ring(feet + Vec3::Y * 0.7, 1.6, 0.35, tint);
    ring(feet + Vec3::Y * 0.05, 2.2, 0.45, tint);
    burst(feet + Vec3::Y * 1.0, 5, Bit::Star);
    if cap.is_none() {
        worker::call("cap off", |_| unsafe { sm64::sm64_play_sound_volume(SOUND_GENERAL_SWISH_AIR, 0.5) });
    }
}

/// A Yoshi egg bursting (ride.rs): shell bits (puffs), a green ring, a star or two.
pub fn egg_burst(at: Vec3) {
    puffs(at, 4, 0.35);
    ring(at, 1.1, 0.25, [0.45, 0.95, 0.35, 0.9]);
    burst(at, 2, Bit::Star);
}

/// Mario's fireball from Yoshi's saddle going out (ride.rs): an orange ring, a puff, a twinkle.
pub fn fire_pop(at: Vec3) {
    ring(at, 0.9, 0.22, [1.0, 0.55, 0.15, 0.9]);
    puffs(at, 2, 0.3);
    burst(at, 1, Bit::Star);
}

/// Mario's ailments (status.rs): a puff of the poison's colour round him; blood loss's red burst;
/// frostbite's icy rings and a cold flash; a lick of flame off him while he burns.
pub fn status_puff(at: Vec3, tint: [f32; 3]) {
    let c = [tint[0], tint[1], tint[2], 0.8];
    ring(at, 0.5, 0.35, c);
    spark(at + Vec3::new(crate::rand01() - 0.5, crate::rand01() * 0.4, crate::rand01() - 0.5) * 0.5, 0.45, c);
}

pub fn bleed(at: Vec3) {
    spark(at, 1.4, RED);
    ring(at, 1.2, 0.3, RED);
    burst(at, 3, Bit::Star);
    flash([1.0, 0.1, 0.1], 0.3, 0.35);
}

pub fn frost(feet: Vec3) {
    const ICE: [f32; 4] = [0.6, 0.85, 1.0, 1.0];
    ring(feet + Vec3::Y * 0.1, 1.6, 0.6, ICE);
    ring(feet + Vec3::Y * 0.9, 1.0, 0.5, WHITE);
    spark(feet + Vec3::Y * 0.9, 1.2, ICE);
    flash([0.5, 0.75, 1.0], 0.3, 0.5);
}

/// A blow of a weapon's element (element.rs): a spark of its colour on him, `k` its size (bigger
/// where it tells).
pub fn element_spark(at: Vec3, tint: [f32; 3], k: f32) {
    let off = Vec3::new(crate::rand01() - 0.5, crate::rand01() * 0.4, crate::rand01() - 0.5) * 0.4;
    spark(at + off, 0.25 + 0.55 * k, [tint[0], tint[1], tint[2], 0.45 + 0.45 * k]);
}

/// The Star Sword's crack of lightning on the ground (its moves' FX_ZAP; bolt.rs draws the bolt):
/// a pale gold ring, sparks.
pub fn zap(at: Vec3) {
    ring(at + Vec3::Y * 0.05, 2.0, 0.3, [1.0, 0.95, 0.55, 0.9]);
    for _ in 0..3 {
        element_spark(at + Vec3::Y * 0.3, [1.0, 0.95, 0.6], 1.0);
    }
}

/// A gleam running down the sword (a charge's JUST moment, the quick draw): white sparks at its
/// tip, a small ring of light.
pub fn gleam(tip: Vec3) {
    for _ in 0..2 {
        element_spark(tip, [1.0, 1.0, 0.85], 1.6);
    }
    ring(tip, 0.5, 0.2, [1.0, 1.0, 0.9, 0.9]);
}

pub fn flame_lick(at: Vec3) {
    spark(at, 0.5, [1.0, 0.5 + crate::rand01() * 0.3, 0.15, 0.9]);
}

/// Yoshi's stomp landing (ride.rs): a wide ring of dust, a green one, puffs all round.
pub fn yoshi_stomp(feet: Vec3) {
    ring(feet + Vec3::Y * 0.05, 4.5, 0.45, DUST);
    ring(feet + Vec3::Y * 0.3, 3.0, 0.35, [0.45, 0.95, 0.35, 0.9]);
    puffs(feet, 8, 1.6);
    burst(feet + Vec3::Y * 0.6, 4, Bit::Star);
}

/// The hook caught something (hook.rs): a little gold ring and a twinkle where it bit.
pub fn hook_latch(at: Vec3) {
    ring(at, 0.9, 0.25, GOLD);
    burst(at, 3, Bit::Star);
}

/// A projectile turned back (parry.rs): a blue-white ring, a flash of stars where it was.
pub fn parry(at: Vec3) {
    crate::rumble::tick(true);
    ring(at, 1.8, 0.3, [0.55, 0.85, 1.0, 0.95]);
    ring(at, 1.0, 0.22, WHITE);
    burst(at, 5, Bit::Star);
}

/// The Mega Mushroom (mega.rs): a burst of puffs all over him, golden rings, stars, as he grows
/// (`grow`) or shrinks back. `feet`: Elden Ring.
pub fn mega_change(feet: Vec3, grow: bool) {
    crate::rumble::rumble(if grow { 0.8 } else { 0.3 });
    let k = if grow { crate::mega::SIZE * 0.75 } else { 1.8 };
    for up in [0.0, 0.8, 1.6, 2.6] {
        puffs(feet + Vec3::Y * up * k * 0.5, 5, 0.5 * k);
    }
    ring(feet + Vec3::Y * 0.05, 2.5 * k, 0.55, GOLD);
    ring(feet + Vec3::Y * 1.0 * k, 1.6 * k, 0.4, WHITE);
    burst(feet + Vec3::Y * 1.2 * k, 8, Bit::Star);
    flash([1.0, 0.95, 0.8], if grow { 0.22 } else { 0.12 }, 0.35);
}

/// The giant fireball's explosion (fireball.rs), reaching `reach` m: rings of fire on the ground
/// and in the air, smoke, a hot flash.
pub fn fire_blast(at: Vec3, reach: f32) {
    const FIRE: [f32; 4] = [1.0, 0.5, 0.15, 1.0];
    ring(at + Vec3::Y * 0.1, reach, 0.6, FIRE);
    ring(at + Vec3::Y * 1.2, reach * 0.7, 0.45, GOLD);
    puffs(at, 10, reach * 0.4);
    burst(at + Vec3::Y * 1.0, 5, Bit::Star);
    flash([1.0, 0.55, 0.2], 0.35, 0.45);
}

/// The 20 s fireball's (the sun's) explosion, reaching `reach` m: rings of fire rolling out on the
/// ground one inside the other, a ring of gold up high, a wall of smoke, a white-hot flash.
pub fn sun_blast(at: Vec3, reach: f32) {
    const FIRE: [f32; 4] = [1.0, 0.5, 0.15, 1.0];
    const LAVA: [f32; 4] = [0.9, 0.2, 0.05, 1.0];
    ring(at + Vec3::Y * 0.1, reach, 0.9, FIRE);
    ring(at + Vec3::Y * 0.1, reach * 0.6, 0.7, LAVA);
    ring(at + Vec3::Y * 0.4, reach * 1.2, 1.1, LAVA);
    ring(at + Vec3::Y * 2.0, reach * 0.8, 0.6, GOLD);
    ring(at + Vec3::Y * 4.0, reach * 0.5, 0.5, WHITE);
    puffs(at, 16, reach * 0.45);
    puffs(at, 12, reach * 0.8);
    burst(at + Vec3::Y * 1.5, 9, Bit::Star);
    flash([1.0, 0.85, 0.6], 0.7, 0.8);
}

/// Mega Mario's step (or landing, `heavy`): dust around his feet, a ring of it.
pub fn mega_step(feet: Vec3, heavy: bool) {
    let k = crate::mega::SIZE * 0.75;
    if heavy {
        ring(feet + Vec3::Y * 0.05, 3.0 * k, 0.5, DUST);
        puffs(feet, 8, 0.9 * k);
    } else {
        ring(feet + Vec3::Y * 0.05, 1.2 * k, 0.3, DUST);
        puffs(feet, 3, 0.45 * k);
    }
}

/// A perfect dodge (dodge.rs): a ring, a glint and stars on Mario, nothing over the screen. `feet`: Elden Ring.
pub fn perfect_dodge(feet: Vec3) {
    crate::rumble::tick(false);
    // (all on Mario, nothing over the screen: a thin ring at his waist, a glint, a few stars)
    ring(feet + Vec3::Y * 0.9, 1.1, 0.28, [0.55, 0.8, 1.0, 0.8]);
    spark(feet + Vec3::Y * 0.9, 1.2, [0.6, 0.85, 1.0, 0.8]);
    burst(feet + Vec3::Y * 1.0, 3, Bit::Star);
}

/// The Star Step's parry (starstep.rs): the blades clash at `at` (Elden Ring): a white-gold flash,
/// a ring, stars, a small camera jolt and the heavy hit bank, louder than a hit but not harsh.
pub fn clash(at: Vec3) {
    crate::rumble::tick(true);
    spark(at, 1.7, WHITE);
    spark(at, 1.0, GOLD);
    ring(at, 1.3, 0.28, GOLD);
    burst(at, 5, Bit::Star);
    crate::lakitu::shake(0.35);
    crate::sfx::play(crate::sfx::Sfx::Hit(2), 0.7);
}

/// The hammer's guard takes a blow (guard.rs): a small white flash and star, a soft clang.
pub fn block_spark(at: Vec3) {
    crate::rumble::pulse(0.35, 0.4, 0.09);
    spark(at, 0.9, WHITE);
    burst(at, 2, Bit::Star);
    crate::sfx::play(crate::sfx::Sfx::Hit(1), 0.4);
}

/// The hammer's guard breaks (guard.rs): a red-white flash and ring in front of him, a jolt, the
/// heavy hit bank.
pub fn guard_break(at: Vec3) {
    crate::rumble::rumble(0.4);
    spark(at, 1.5, WHITE);
    ring(at, 1.2, 0.3, [1.0, 0.35, 0.25, 0.9]);
    burst(at, 4, Bit::Star);
    crate::lakitu::shake(0.4);
    crate::sfx::play(crate::sfx::Sfx::Hit(2), 0.6);
}

/// The Phantom Cut's vanish: a line of star sparkles from where Mario was to where he is (a
/// afterimage), a ring where he left.
pub fn phantom_streak(from: Vec3, to: Vec3) {
    const N: usize = 8;
    for i in 0..=N {
        let p = from.lerp(to, i as f32 / N as f32);
        spark(p, 0.35, [0.7, 0.85, 1.0, 0.9]);
        if i % 2 == 0 {
            burst(p, 1, Bit::Star);
        }
    }
    ring(from, 1.0, 0.25, [0.6, 0.8, 1.0, 0.8]);
    worker::call("phantom streak", |_| unsafe { sm64::sm64_play_sound_volume(SOUND_GENERAL_SHORT_STAR, 0.3) });
}

/// The Phantom Cut's line flashing across the enemy at `at` (its chest, Elden Ring), a slash
/// slanting `slant` (a unit vector across it), then the burst.
pub fn phantom_cut(at: Vec3, slant: Vec3) {
    for i in -4i32..=4 {
        spark(at + slant * (i as f32 * 0.22), 0.5 - 0.04 * i.abs() as f32, WHITE);
    }
    spark(at, 1.5, GOLD);
    ring(at, 1.4, 0.3, GOLD);
    burst(at, 6, Bit::Star);
    crate::lakitu::shake(0.3);
}

/// The Star Trick's blink: stars where he left and where he lands (Elden Ring).
pub fn blink(from: Vec3, to: Vec3) {
    burst(from, 3, Bit::Star);
    ring(from, 0.9, 0.22, [0.7, 0.85, 1.0, 0.8]);
    burst(to, 4, Bit::Star);
    spark(to, 1.0, GOLD);
    ring(to, 1.2, 0.3, GOLD);
    worker::call("star trick", |_| unsafe { sm64::sm64_play_sound_volume(SOUND_GENERAL_SHORT_STAR, 0.4) });
}

/// The action command (timing.rs): a gold burst on the blow, a quick ring, a few stars; a "GREAT!"
/// bigger, with a little flash. `at`: the enemy's chest (Elden Ring).
pub fn nice(at: Vec3, great: bool) {
    spark(at, if great { 1.5 } else { 1.1 }, GOLD);
    ring(at, if great { 1.6 } else { 1.0 }, 0.25, GOLD);
    burst(at, if great { 4 } else { 2 }, Bit::Star);
    if great {
        flash([1.0, 0.8, 0.35], 0.12, 0.25);
    }
}

/// The Mikiri (timing.rs): Mario landed on the attacker's head. A white-blue flash, a ring at
/// his feet up there, stars. `at`: where he stomped (Elden Ring).
pub fn mikiri(at: Vec3) {
    flash([0.7, 0.85, 1.0], 0.3, 0.35);
    spark(at, 1.6, WHITE);
    ring(at, 1.4, 0.3, [0.75, 0.9, 1.0, 1.0]);
    ring(at - Vec3::Y * 0.3, 2.4, 0.45, WHITE);
    burst(at, 5, Bit::Star);
    crate::lakitu::shake(0.6);
}

/// The trap kit (traps.rs): a thing comes out of Mario's hand, a sparkle and a puff.
pub fn kit_out(at: Vec3) {
    puffs(at, 2, 0.15);
    burst(at + Vec3::Y * 0.1, 1, Bit::Star);
}

/// The portable cannon (cannon.rs) up out of the ground at his feet: dust and a ring.
pub fn cannon_up(feet: Vec3) {
    ring(feet + Vec3::Y * 0.05, 1.6, 0.35, DUST);
    puffs(feet + Vec3::Y * 0.2, 6, 0.8);
}

/// The cannon's shot out of its mouth (`way` out of it): smoke, a flash of white, a shake.
pub fn cannon_fire(mouth: Vec3, way: Vec3) {
    spark(mouth, 1.4, WHITE);
    ring(mouth, 1.0, 0.25, WHITE);
    puffs(mouth + way * 0.3, 6, 0.5);
    crate::lakitu::shake(0.6);
}

/// Shot into a wall: SM64's stars off it, dust.
pub fn cannon_wall(at: Vec3) {
    burst(at, 5, Bit::Star);
    puffs(at, 3, 0.3);
}

/// The cannon's pound coming down: a gold ring out to its shockwave's reach, dust, stars, a shake.
pub fn cannon_pound(feet: Vec3) {
    flash([1.0, 0.85, 0.5], 0.18, 0.3);
    ring(feet + Vec3::Y * 0.1, crate::cannon::POUND_REACH, 0.5, GOLD);
    ring(feet + Vec3::Y * 0.1, 3.0, 0.35, DUST);
    puffs(feet + Vec3::Y * 0.3, 12, 1.6);
    burst(feet + Vec3::Y * 0.6, 6, Bit::Star);
    crate::lakitu::shake(1.2);
}

/// The kart (karting.rs): up where he stands, a ring of dust, a puff and stars.
pub fn kart_in(feet: Vec3) {
    ring(feet + Vec3::Y * 0.05, 1.8, 0.35, DUST);
    puffs(feet + Vec3::Y * 0.3, 6, 0.8);
    burst(feet + Vec3::Y * 0.8, 3, Bit::Star);
}

/// The kart's coins knocked out of it by a blow.
pub fn kart_coins(at: Vec3, n: usize) {
    burst(at + Vec3::Y * 0.8, n.max(1), Bit::Coin);
}

/// A spark off the kart's drift (its charge's colour), its size (m).
pub fn kart_spark(at: Vec3, tint: [f32; 3], size: f32) {
    spark(at, size, [tint[0], tint[1], tint[2], 1.0]);
}

/// Dust off its tyres.
pub fn kart_dust(at: Vec3) {
    puffs(at + Vec3::Y * 0.05, 1, 0.15);
}

/// A trap's thing gone (its time up): a puff of smoke.
pub fn poof(at: Vec3) {
    puffs(at, 4, 0.3);
}

/// A trap's thing landing, a shell off a wall: a little dust.
pub fn thud_small(at: Vec3) {
    puffs(at + Vec3::Y * 0.05, 2, 0.2);
}

/// Someone slipped on a banana: dust where they fell, stars over them.
pub fn slip(feet: Vec3) {
    puffs(feet + Vec3::Y * 0.1, 5, 0.5);
    ring(feet + Vec3::Y * 0.05, 1.2, 0.3, DUST);
    burst(feet + Vec3::Y * 1.2, 3, Bit::Star);
}

/// A shell's last hit: it bursts into bits (its colour's ring).
pub fn shell_break(at: Vec3, red: bool) {
    let tint = if red { [1.0, 0.3, 0.25, 1.0] } else { [0.4, 1.0, 0.45, 1.0] };
    ring(at, 1.0, 0.3, tint);
    puffs(at, 4, 0.35);
    burst(at, 4, Bit::Star);
}

/// The spring: a ring off its top.
pub fn boing(top: Vec3) {
    ring(top, 0.9, 0.25, WHITE);
    puffs(top, 2, 0.2);
}

/// A MAX finisher goes off: a golden flash, a burst, rings.
pub fn max_burst(at: Vec3) {
    flash([1.0, 0.75, 0.25], 0.32, 0.4);
    crate::lakitu::punch(0.45);
    spark(at, 2.4, GOLD);
    ring(at, 2.0, 0.3, GOLD);
    burst(at, 6, Bit::Star);
    crate::lakitu::shake(1.0);
}

/// One of the MAX flurry's phantom blows (the last: bigger).
pub fn max_blow(at: Vec3, last: bool) {
    spark(at, if last { 2.0 } else { 1.0 }, if last { GOLD } else { WHITE });
    if last {
        ring(at, 1.6, 0.3, GOLD);
        burst(at, 4, Bit::Star);
    }
}

/// A step of the MAX hammer's cross quake.
pub fn max_quake(at: Vec3) {
    ring(at + Vec3::Y * 0.05, 1.7, 0.4, GOLD);
    puffs(at, 4, 0.7);
    burst(at + Vec3::Y * 0.3, 1, Bit::Star);
}

/// The MAX Chomp cyclone's ring of fire.
pub fn max_cyclone(feet: Vec3) {
    let fire = [1.0, 0.45, 0.12, 1.0];
    ring(feet + Vec3::Y * 0.1, 6.5, 0.5, fire);
    ring(feet + Vec3::Y * 0.6, 4.5, 0.4, GOLD);
    ring(feet + Vec3::Y * 1.2, 2.5, 0.3, fire);
    puffs(feet, 10, 2.2);
    burst(feet + Vec3::Y * 1.0, 6, Bit::Star);
}

/// The MAX finisher is ready: now and then a twinkle at Mario's weapon hand.
pub fn max_glow(hand: Vec3) {
    burst(hand, 1, Bit::Star);
    spark(hand, 0.5, GOLD);
}

/// The tether's crash: two enemies into each other, a ring, stars, the camera shaken.
pub fn tether(at: Vec3) {
    spark(at, 2.0, WHITE);
    ring(at, 1.8, 0.3, [0.6, 0.85, 1.0, 1.0]);
    ring(at - Vec3::Y * 0.9, 2.6, 0.4, DUST);
    puffs(at - Vec3::Y * 0.8, 5, 0.6);
    burst(at, 5, Bit::Star);
    crate::lakitu::shake(0.9);
}

/// The Bob-omb's blast: a fiery flash, wide rings, smoke, stars, the camera shaken.
pub fn bomb(at: Vec3) {
    flash([1.0, 0.65, 0.3], 0.3, 0.35);
    spark(at, 2.6, [1.0, 0.7, 0.3, 1.0]);
    ring(at - Vec3::Y * 0.2, 3.6, 0.45, [1.0, 0.6, 0.25, 1.0]);
    ring(at, 2.2, 0.3, WHITE);
    puffs(at, 10, 1.4);
    burst(at, 6, Bit::Star);
    crate::lakitu::shake(1.2);
}

/// The Bros. Jump (co-op): off the partner's head, a puff and a ring there, SM64's bounce.
pub fn bros_jump(head: Vec3) {
    ring(head, 0.8, 0.25, WHITE);
    puffs(head, 3, 0.25);
    burst(head + Vec3::Y * 0.2, 2, Bit::Star);
    worker::call("bros jump", |_| unsafe {
        sm64::sm64_play_sound_global(SOUND_BOUNCE_OFF_OBJECT);
        sm64::sm64_play_sound_global(SOUND_YAHOO);
    });
}
const SOUND_BOUNCE_OFF_OBJECT: i32 = 0x0459_B081;
const SOUND_YAHOO: i32 = 0x2404_8081;

/// Co-op: a downed partner back on their feet (revive.rs): a green ring on the ground, a gold one
/// round them, a fountain of stars and a puff (the 1-UP plays with it). `feet`: Elden Ring.
pub fn one_up(feet: Vec3) {
    ring(feet + Vec3::Y * 0.1, 1.6, 0.45, [0.45, 1.0, 0.5, 1.0]);
    ring(feet + Vec3::Y * 0.9, 1.0, 0.3, GOLD);
    burst(feet + Vec3::Y * 0.8, 8, Bit::Star);
    puffs(feet + Vec3::Y * 0.2, 4, 0.4);
}

/// The brothers' colours (co-op): Mario's red, Luigi's green.
pub const MARIO_RED: [f32; 4] = [1.0, 0.3, 0.25, 1.0];
pub const LUIGI_GREEN: [f32; 4] = [0.35, 0.95, 0.4, 1.0];

/// Co-op: the Bros. Attack's leap off the partner's head (brosattack.rs): rings in both brothers'
/// colours round the head, a flash of stars. `head`: Elden Ring.
pub fn bros_leap(head: Vec3) {
    ring(head, 1.1, 0.3, MARIO_RED);
    ring(head + Vec3::Y * 0.1, 0.8, 0.3, LUIGI_GREEN);
    burst(head + Vec3::Y * 0.3, 4, Bit::Star);
    puffs(head, 4, 0.3);
}

/// Co-op: the Bros. Attack comes down on the enemy (at its chest, `at`): a white flash, a big
/// spark, wide rings red and green, stars and dust all round, a hard shake.
pub fn bros_attack(at: Vec3, feet: Vec3) {
    flash([1.0, 0.95, 0.85], 0.35, 0.4);
    crate::lakitu::punch(0.5);
    spark(at, 3.0, WHITE);
    ring(feet + Vec3::Y * 0.1, 4.2, 0.55, MARIO_RED);
    ring(feet + Vec3::Y * 0.2, 3.0, 0.45, LUIGI_GREEN);
    ring(at, 2.2, 0.3, GOLD);
    burst(at, 8, Bit::Star);
    puffs(feet + Vec3::Y * 0.2, 10, 1.6);
    crate::lakitu::shake(1.3);
}

/// Co-op: the boss is down and both are there (the star dance): a gold ring and a green or red one
/// round the player's feet, a fountain of stars. `feet`: Elden Ring.
pub fn celebrate(feet: Vec3, luigi: bool) {
    ring(feet + Vec3::Y * 0.1, 2.2, 0.6, GOLD);
    ring(feet + Vec3::Y * 0.15, 1.4, 0.5, if luigi { LUIGI_GREEN } else { MARIO_RED });
    burst(feet + Vec3::Y * 1.0, 8, Bit::Star);
    burst(feet + Vec3::Y * 1.4, 4, Bit::Coin);
}

/// Co-op: a trail of stars from the reviver to the revived (chest to chest), sparks along it.
pub fn star_trail(from: Vec3, to: Vec3) {
    let steps = ((to - from).length() / 0.35).clamp(2.0, 10.0) as usize;
    for k in 0..=steps {
        let p = from.lerp(to, k as f32 / steps as f32) + Vec3::Y * (0.4 * (k as f32 / steps as f32 * std::f32::consts::PI).sin());
        spark(p, 0.5 + 0.4 * (k % 2) as f32, if k % 2 == 0 { GOLD } else { WHITE });
    }
    burst(to, 4, Bit::Star);
}

/// Co-op: the partner back by our side after a long time apart: a soft ring and a couple of stars
/// at their feet.
pub fn reunion(feet: Vec3, luigi: bool) {
    ring(feet + Vec3::Y * 0.1, 1.3, 0.45, if luigi { LUIGI_GREEN } else { MARIO_RED });
    burst(feet + Vec3::Y * 1.0, 3, Bit::Star);
}

/// Co-op: Mario warps to the partner (leash.rs): a puff of smoke, a ring and a few stars where he
/// leaves and where he lands. `feet`: Elden Ring.
pub fn warp_puff(feet: Vec3) {
    puffs(feet + Vec3::Y * 0.3, 6, 0.5);
    ring(feet + Vec3::Y * 0.1, 1.2, 0.3, WHITE);
    burst(feet + Vec3::Y * 0.6, 3, Bit::Star);
}

/// A weapon switched in the middle of a fight (moves.rs's swap strike): a golden ring round Mario
/// and a flash of stars at his chest. `feet`: Elden Ring.
pub fn swap(feet: Vec3) {
    ring(feet + Vec3::Y * 0.8, 1.3, 0.22, GOLD);
    ring(feet + Vec3::Y * 0.1, 1.8, 0.3, GOLD);
    burst(feet + Vec3::Y * 0.9, 3, Bit::Star);
}

/// L1: the hammer pops out (or away) in Mario's hand: a puff, sparkles, SM64's sparkle and whoosh.
pub fn summon(hand: Vec3, out: bool) {
    puffs(hand - Vec3::Y * 0.15, 3, 0.2);
    if out {
        burst(hand, 4, Bit::Star);
    }
    worker::call("hammer", move |_| unsafe {
        sm64::sm64_play_sound_volume(if out { SOUND_GENERAL_SHORT_STAR } else { SOUND_GENERAL_SWISH_AIR }, 0.5);
        sm64::sm64_play_sound_volume(SOUND_ACTION_SPIN, 0.45);
    });
}

/// The rings to draw, with how far along each is (0-1).
pub fn rings() -> Vec<(Ring, f32)> {
    let rings = RINGS.lock().unwrap_or_else(|e| e.into_inner());
    rings.iter().map(|r| (*r, r.born.elapsed().as_secs_f32() / r.life)).filter(|(_, t)| *t < 1.0).collect()
}

/// The stars and coins to draw: where each is now, its size, how far along (0-1), its age (s).
pub fn bits() -> Vec<(Bit, Vec3, f32, f32, f32)> {
    let bits = BITS.lock().unwrap_or_else(|e| e.into_inner());
    bits.iter()
        .filter_map(|b| {
            let age = b.born.elapsed().as_secs_f32();
            let pos = b.pos + b.vel * age - Vec3::Y * (0.5 * BIT_GRAVITY * age * age);
            (age < BIT_TIME).then_some((b.bit, pos, b.size, age / BIT_TIME, age))
        })
        .collect()
}

/// The Chain Chomp's swing (Kratos' Blades of Chaos): a ribbon of fire behind its body, longer
/// lived than the hammer's, and sparks thrown off its chain. Game thread, every tick it hits:
/// its body and a point on the chain near it, and the chain's ends (hand, body).
static CHOMP_TRAIL: Mutex<Vec<(Vec3, Vec3, Instant)>> = Mutex::new(Vec::new());
pub const CHOMP_TRAIL_TIME: f32 = 0.3;
/// sparks flying: from, velocity (m/s), when
static FLYING_SPARKS: Mutex<Vec<(Vec3, Vec3, Instant)>> = Mutex::new(Vec::new());
const FLYING_SPARK_TIME: f32 = 0.35;
const FLYING_SPARK_GRAVITY: f32 = 9.0;

pub fn chomp_point(head: Vec3, mid: Vec3, hand: Vec3) {
    let mut trail = CHOMP_TRAIL.lock().unwrap_or_else(|e| e.into_inner());
    trail.retain(|(.., t)| t.elapsed().as_secs_f32() < CHOMP_TRAIL_TIME);
    trail.push((head, mid, Instant::now()));
    drop(trail);
    // (two or three sparks off the taut chain, each tick, flying out sideways)
    let mut sparks = FLYING_SPARKS.lock().unwrap_or_else(|e| e.into_inner());
    sparks.retain(|(.., t)| t.elapsed().as_secs_f32() < FLYING_SPARK_TIME);
    let along = head - hand;
    for _ in 0..(2 + (crate::rand01() * 2.0) as usize) {
        let at = hand + along * (0.25 + 0.75 * crate::rand01());
        let side = Vec3::new(crate::rand01() - 0.5, crate::rand01() * 0.8, crate::rand01() - 0.5).normalize_or(Vec3::Y);
        sparks.push((at, side * (3.0 + 4.0 * crate::rand01()), Instant::now()));
    }
}

/// The Chomp's fire ribbon, oldest first: body, chain point, how faded (0-1).
pub fn chomp_trail() -> Vec<(Vec3, Vec3, f32)> {
    let trail = CHOMP_TRAIL.lock().unwrap_or_else(|e| e.into_inner());
    trail.iter().map(|(h, m, t)| (*h, *m, t.elapsed().as_secs_f32() / CHOMP_TRAIL_TIME)).filter(|(.., t)| *t < 1.0).collect()
}

/// The sparks flying: where each is, where it was a moment ago (a streak), how far along (0-1).
pub fn flying_sparks() -> Vec<(Vec3, Vec3, f32)> {
    let sparks = FLYING_SPARKS.lock().unwrap_or_else(|e| e.into_inner());
    sparks
        .iter()
        .filter_map(|(p, v, t)| {
            let age = t.elapsed().as_secs_f32();
            let at = |a: f32| *p + *v * a - Vec3::Y * (0.5 * FLYING_SPARK_GRAVITY * a * a);
            (age < FLYING_SPARK_TIME).then(|| (at(age), at((age - 0.03).max(0.0)), age / FLYING_SPARK_TIME))
        })
        .collect()
}

/// The hammer's ribbon, oldest first: head, handle's middle, how faded (0-1).
pub fn swing_trail() -> Vec<(Vec3, Vec3, f32)> {
    let swing = SWING.lock().unwrap_or_else(|e| e.into_inner());
    swing.iter().map(|(h, m, t)| (*h, *m, t.elapsed().as_secs_f32() / SWING_TIME)).filter(|(.., t)| *t < 1.0).collect()
}

/// Game thread: the Star Sword cutting this tick (its tip, its blade low by the guard; Elden Ring
/// positions): a point of its ribbon.
pub fn blade_point(tip: Vec3, low: Vec3) {
    let mut blade = BLADE.lock().unwrap_or_else(|e| e.into_inner());
    blade.retain(|(_, _, t)| t.elapsed().as_secs_f32() < BLADE_TIME);
    blade.push((tip, low, Instant::now()));
}

/// Game thread: a finisher's cut (Part 12): two stars off the sword's tip.
pub fn blade_stars(tip: Vec3) {
    burst(tip, 2, Bit::Star);
}

/// Game thread: the stars on the blade spent by a heavy cut (Part 12.5): a gold burst at `at` (bigger
/// by `n`), stars flying off it, a soft zing (quiet: it comes with every heavy cut after a NICE!).
pub fn star_spend(at: Vec3, n: u8) {
    spark(at, 0.9 + 0.3 * n as f32, GOLD);
    burst(at, 2 + 2 * n as usize, Bit::Star);
    worker::call("star spend", move |_| unsafe {
        sm64::sm64_play_sound_volume(SOUND_GENERAL_SHORT_STAR, 0.2);
    });
}

/// Game thread: a lit star twinkling on the blade at `at` (Elden Ring position): one small gold glint.
pub fn star_glint(at: Vec3) {
    spark(at, 0.16, GOLD);
}

/// The sword's ribbon, oldest first: tip, low on the blade, how faded (0-1).
pub fn blade_trail() -> Vec<(Vec3, Vec3, f32)> {
    let blade = BLADE.lock().unwrap_or_else(|e| e.into_inner());
    blade.iter().map(|(h, m, t)| (*h, *m, t.elapsed().as_secs_f32() / BLADE_TIME)).filter(|(.., t)| *t < 1.0).collect()
}

/// Enemies flying through the air (juggle.rs): their streaks, by enemy (points and when).
static STREAKS: Mutex<Vec<(u64, Vec3, Instant)>> = Mutex::new(Vec::new());
const STREAK_TIME: f32 = 0.25;

/// Game thread: an enemy `key` flying fast is at `at` (its chest).
pub fn enemy_streak(key: u64, at: Vec3) {
    let mut s = STREAKS.lock().unwrap_or_else(|e| e.into_inner());
    s.retain(|(_, _, t)| t.elapsed().as_secs_f32() < STREAK_TIME);
    if s.len() < 120 {
        s.push((key, at, Instant::now()));
    }
}

/// The streaks to draw, each enemy's points oldest first, with how faded (0-1).
pub fn enemy_streaks() -> Vec<Vec<(Vec3, f32)>> {
    let s = STREAKS.lock().unwrap_or_else(|e| e.into_inner());
    let mut by: Vec<(u64, Vec<(Vec3, f32)>)> = Vec::new();
    for (k, p, t) in s.iter() {
        let f = t.elapsed().as_secs_f32() / STREAK_TIME;
        if f >= 1.0 {
            continue;
        }
        match by.iter_mut().find(|(key, _)| key == k) {
            Some((_, v)) => v.push((*p, f)),
            None => by.push((*k, vec![(*p, f)])),
        }
    }
    by.into_iter().map(|(_, v)| v).collect()
}

/// Game thread: Mario, blown away, smacked into a wall (blown.rs): stars all round, a red spark,
/// a ring of dust on the wall.
pub fn splat(at: Vec3) {
    spark(at, 1.6, GOLD);
    spark(at, 0.9, RED);
    burst(at, 6, Bit::Star);
    ring(at, 1.3, 0.3, DUST);
    puffs(at - Vec3::Y * 0.5, 3, 0.4);
}

/// Game thread: an enemy came down hard after a juggle, at its feet `at`: dust, a ring, a thud.
pub fn thud(at: Vec3) {
    ring(at + Vec3::Y * 0.05, 2.2, 0.4, DUST);
    puffs(at, 5, 0.6);
    crate::lakitu::shake(0.5);
    worker::call("thud", |_| unsafe { sm64::sm64_play_sound_volume(SOUND_HEAVY_LANDING, 0.6) });
}

/// The screen's flash: when, its colour, how strong at first (0-1), how long (s).
static FLASH: Mutex<Option<(Instant, [f32; 3], f32, f32)>> = Mutex::new(None);

/// A flash over the screen (a star finish's gold), fading.
pub fn flash(tint: [f32; 3], strength: f32, life: f32) {
    let mut f = FLASH.lock().unwrap_or_else(|e| e.into_inner());
    // (a weaker one doesn't cut a stronger one short: the storm's big bolt and its thunder's)
    let now = f.map_or(0.0, |(t, _, s, life)| {
        let p = t.elapsed().as_secs_f32() / life;
        if p >= 1.0 { 0.0 } else { s * (1.0 - p) * (1.0 - p) }
    });
    if strength >= now {
        *f = Some((Instant::now(), tint, strength, life));
    }
}

/// The screen's flash now: its colour and strength (0 when there's none).
pub fn screen_flash() -> ([f32; 3], f32) {
    let f = *FLASH.lock().unwrap_or_else(|e| e.into_inner());
    f.map_or(([1.0; 3], 0.0), |(t, tint, s, life)| {
        let p = t.elapsed().as_secs_f32() / life;
        (tint, if p >= 1.0 { 0.0 } else { s * (1.0 - p) * (1.0 - p) })
    })
}

/// Game thread: a star finish (style.rs, a finisher from the S rank up) at `at`: a golden flash,
/// rings, stars and coins everywhere, more from each rank up.
pub fn star_finish(at: Vec3, rank: usize) {
    let more = rank.saturating_sub(4);
    crate::lakitu::punch(0.35);
    flash([1.0, 0.85, 0.4], 0.28 + 0.06 * more as f32, 0.45);
    crate::lakitu::shake(1.4);
    let ground = at - Vec3::Y * 0.8;
    ring(ground, 5.0 + more as f32, 0.6, GOLD);
    ring(at, 2.6, 0.4, WHITE);
    ring(at, 1.6 + more as f32 * 0.5, 0.3, GOLD);
    burst(at, 6 + 2 * more, Bit::Star);
    burst(at, 4 + 2 * more, Bit::Coin);
    puffs(ground, 6, 1.0);
    worker::call("star finish", |_| unsafe {
        sm64::sm64_er_hitstop(4);
        sm64::sm64_play_sound_volume(SOUND_GENERAL_COIN, 0.45);
    });
}

/// Game thread: an enemy's blow hurt Mario, his chest at `at`.
pub fn hurt(at: Vec3) {
    spark(at, 1.1, RED);
    *HURT.lock().unwrap_or_else(|e| e.into_inner()) = Some(Instant::now());
    worker::call("hurt", |_| unsafe {
        sm64::sm64_er_hitstop(3);
        sm64::sm64_play_sound_global(SOUND_ACTION_HIT_3);
    });
}

/// The red flash at the screen's edges: how strong now (0-1).
pub fn hurt_flash() -> f32 {
    let t = HURT.lock().unwrap_or_else(|e| e.into_inner()).map_or(1.0, |t| t.elapsed().as_secs_f32() / HURT_TIME);
    (1.0 - t).max(0.0)
}

/// Game thread, every SM64 tick: Mario's feet while he dashes (`start` on its first tick).
pub fn dash_point(at: Vec3, start: bool) {
    let mut dash = DASH.lock().unwrap_or_else(|e| e.into_inner());
    dash.retain(|(_, t)| t.elapsed().as_secs_f32() < TRAIL_TIME);
    // (a new dash isn't joined to the last one)
    if start {
        dash.clear();
        let mut puffs = PUFFS.lock().unwrap_or_else(|e| e.into_inner());
        puffs.retain(|(_, t)| t.elapsed().as_secs_f32() < PUFF_TIME);
        for k in 0..3 {
            puffs.push((at + Vec3::Y * (0.15 + 0.2 * k as f32), Instant::now()));
        }
    }
    dash.push((at, Instant::now()));
}

/// SM64's actions a landing or a skid shows in (decomp sm64.h)
const ACT_FLAG_AIR: u32 = 0x800;
const ACT_GROUND_POUND_LAND: u32 = 0x0080_023C;
const ACT_TURNING_AROUND: u32 = 0x0000_0443;
const ACT_BRAKING: u32 = 0x0400_0445;
const ACT_DIVE_SLIDE: u32 = 0x0088_0456;
const ACT_LONG_JUMP_LAND: u32 = 0x0000_0479;
const ACT_TRIPLE_JUMP_LAND: u32 = 0x0400_0478;
const ACT_HARD_BACKWARD_GROUND_KB: u32 = 0x0002_0460;
/// a fall this fast (SM64 units a frame, down) lands with a puff; this fast, with all of it
const LAND_SOFT: f32 = 38.0;
const LAND_HARD: f32 = 70.0;
/// a skid's puffs, every this many ticks, at this speed or more (SM64 units a frame)
const SKID_EVERY: u32 = 3;
const SKID_SPEED: f32 = 14.0;

/// How hard a landing from `was_action` (falling `was_vy` a frame) into `now_action` is, 0..1:
/// None, no landing to show (still in the air, on the ground already, a soft one).
pub fn landing_weight(was_action: u32, was_vy: f32, now_action: u32) -> Option<f32> {
    if was_action & ACT_FLAG_AIR == 0 || now_action & ACT_FLAG_AIR != 0 {
        return None;
    }
    let heavy_land = matches!(now_action, ACT_GROUND_POUND_LAND | ACT_LONG_JUMP_LAND | ACT_TRIPLE_JUMP_LAND);
    let fall = -was_vy;
    if !heavy_land && fall < LAND_SOFT {
        return None;
    }
    let k = ((fall - LAND_SOFT) / (LAND_HARD - LAND_SOFT)).clamp(0.0, 1.0);
    Some(if now_action == ACT_GROUND_POUND_LAND { k.max(0.8) } else if heavy_land { k.max(0.35) } else { k * 0.8 + 0.1 })
}

/// Game thread, every SM64 tick: Mario's feet `feet` (Elden Ring) going from `was` to `now`
/// (action, and vertical speed before / forward speed now, SM64 units a frame): dust where he
/// lands hard, where he skids or slides on his belly, where a knockback drops him; the pad thuds
/// with a landing.
pub fn footwork(feet: Vec3, was: (u32, f32), now: (u32, f32), tick: u32) {
    if let Some(k) = landing_weight(was.0, was.1, now.0) {
        puffs(feet, 4 + (k * 4.0) as usize, 0.3 + 0.35 * k);
        crate::rumble::land(k);
        return;
    }
    let skid = matches!(now.0, ACT_TURNING_AROUND | ACT_BRAKING | ACT_DIVE_SLIDE) && now.1.abs() >= SKID_SPEED;
    if skid && tick % SKID_EVERY == 0 {
        // (a puff behind his heels)
        let mut puffs = PUFFS.lock().unwrap_or_else(|e| e.into_inner());
        puffs.retain(|(_, t)| t.elapsed().as_secs_f32() < PUFF_TIME);
        if puffs.len() < 24 {
            puffs.push((feet + Vec3::Y * 0.08, Instant::now()));
        }
    }
    if now.0 == ACT_HARD_BACKWARD_GROUND_KB && was.0 != now.0 {
        puffs(feet, 5, 0.4);
    }
}

/// The dash's path to draw, oldest first, with how faded each point is (0-1).
pub fn dash_trail() -> Vec<(Vec3, f32)> {
    let dash = DASH.lock().unwrap_or_else(|e| e.into_inner());
    dash.iter().map(|(p, t)| (*p, t.elapsed().as_secs_f32() / TRAIL_TIME)).filter(|(_, t)| *t < 1.0).collect()
}

/// The puffs to draw, with how far along each is (0-1).
pub fn dash_puffs() -> Vec<(Vec3, f32)> {
    let puffs = PUFFS.lock().unwrap_or_else(|e| e.into_inner());
    puffs.iter().map(|(p, t)| (*p, t.elapsed().as_secs_f32() / PUFF_TIME)).filter(|(_, t)| *t < 1.0).collect()
}

/// The bursts to draw now, with how far along each is (0-1).
pub fn sparks() -> Vec<(Spark, f32)> {
    let sparks = SPARKS.lock().unwrap_or_else(|e| e.into_inner());
    sparks
        .iter()
        .filter_map(|s| {
            let t = s.born.elapsed().as_secs_f32() / SPARK_TIME;
            (t < 1.0).then_some((*s, t))
        })
        .collect()
}

pub fn clear() {
    SPARKS.lock().unwrap_or_else(|e| e.into_inner()).clear();
    RINGS.lock().unwrap_or_else(|e| e.into_inner()).clear();
    BITS.lock().unwrap_or_else(|e| e.into_inner()).clear();
    SWING.lock().unwrap_or_else(|e| e.into_inner()).clear();
    BLADE.lock().unwrap_or_else(|e| e.into_inner()).clear();
    CHOMP_TRAIL.lock().unwrap_or_else(|e| e.into_inner()).clear();
    FLYING_SPARKS.lock().unwrap_or_else(|e| e.into_inner()).clear();
    RUBBLE.lock().unwrap_or_else(|e| e.into_inner()).clear();
    *HURT.lock().unwrap_or_else(|e| e.into_inner()) = None;
    *FLASH.lock().unwrap_or_else(|e| e.into_inner()) = None;
    STREAKS.lock().unwrap_or_else(|e| e.into_inner()).clear();
}

/// Rubble: chunks of the ground a heavy blow throws up (real 3D, drawn by flame.rs with the
/// fireballs' faces): where from, how fast (m/s), when, how big (m), the ground's height under it,
/// the axis it tumbles about and how fast (rad/s), a seed for its shape.
#[derive(Clone, Copy)]
struct Chunk {
    from: Vec3,
    vel: Vec3,
    born: Instant,
    size: f32,
    ground: f32,
    axis: Vec3,
    spin: f32,
    seed: u32,
}

static RUBBLE: Mutex<Vec<Chunk>> = Mutex::new(Vec::new());
const MAX_RUBBLE: usize = 48;
/// how long a chunk lasts (s, the last share of it shrinking away), how hard it falls (m/s²)
pub const RUBBLE_TIME: f32 = 1.5;
const RUBBLE_GRAVITY: f32 = 18.0;

/// `n` chunks of the ground thrown up and out all around `at` (the ground), harder and bigger with
/// `power` (1: a slam's).
fn rubble(at: Vec3, n: usize, power: f32) {
    let mut chunks = RUBBLE.lock().unwrap_or_else(|e| e.into_inner());
    chunks.retain(|c| c.born.elapsed().as_secs_f32() < RUBBLE_TIME);
    let turn = crate::rand01() * std::f32::consts::TAU;
    for k in 0..n {
        if chunks.len() >= MAX_RUBBLE {
            chunks.remove(0);
        }
        let a = turn + (k as f32 + 0.5 * crate::rand01()) / n as f32 * std::f32::consts::TAU;
        let out = (1.5 + 3.0 * crate::rand01()) * power;
        let up = (3.5 + 4.5 * crate::rand01()) * power.sqrt();
        let dir = Vec3::new(a.cos(), 0.0, a.sin());
        let axis = Vec3::new(crate::rand01() - 0.5, crate::rand01() - 0.5, crate::rand01() - 0.5).normalize_or(Vec3::X);
        chunks.push(Chunk {
            from: at + dir * (0.2 + 0.3 * crate::rand01()) * power + Vec3::Y * 0.05,
            vel: dir * out + Vec3::Y * up,
            born: Instant::now(),
            size: (0.07 + 0.11 * crate::rand01()) * power.sqrt(),
            ground: at.y,
            axis,
            spin: 6.0 + 10.0 * crate::rand01(),
            seed: (crate::rand01() * 65535.0) as u32,
        });
    }
}

/// The rubble to draw: where each chunk is now, how it's turned, its size, its shape's seed.
pub fn rubble_chunks() -> Vec<crate::fx::Rock> {
    let chunks = RUBBLE.lock().unwrap_or_else(|e| e.into_inner());
    chunks
        .iter()
        .filter_map(|c| {
            let age = c.born.elapsed().as_secs_f32();
            if age >= RUBBLE_TIME {
                return None;
            }
            // (falling until it meets the ground it came from, then lying there)
            let landed = {
                let (a, b, cc) = (0.5 * RUBBLE_GRAVITY, -c.vel.y, c.ground - c.from.y);
                let disc = b * b - 4.0 * a * cc;
                if disc > 0.0 { (-b + disc.sqrt()) / (2.0 * a) } else { 0.0 }
            };
            let t = age.min(landed.max(0.0));
            let pos = c.from + c.vel * t - Vec3::Y * (0.5 * RUBBLE_GRAVITY * t * t);
            let pos = Vec3::new(pos.x, pos.y.max(c.ground + c.size * 0.3), pos.z);
            let rot = glam::Quat::from_axis_angle(c.axis, c.spin * t);
            // (shrinking away over its last third)
            let fade = ((RUBBLE_TIME - age) / (RUBBLE_TIME * 0.33)).clamp(0.0, 1.0);
            Some(crate::fx::Rock { pos, rot, size: c.size * fade, seed: c.seed })
        })
        .collect()
}

/// An enemy bounced off a wall in the air (juggle.rs): a small ring of dust and a soft thud.
pub fn air_bounce(at: Vec3) {
    ring(at, 1.0, 0.25, DUST);
    puffs(at, 3, 0.3);
    worker::call("air_bounce", |_| unsafe { sm64::sm64_play_sound_volume(SOUND_HEAVY_LANDING, 0.25) });
}

/// A flying enemy knocked into another (air billiards): a few stars and a soft knock.
pub fn air_clack(at: Vec3) {
    burst(at, 3, Bit::Star);
    puffs(at - Vec3::Y * 0.6, 2, 0.2);
    worker::call("air_clack", |_| unsafe { sm64::sm64_play_sound_volume(SOUND_HEAVY_LANDING, 0.2) });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The string's hit-stop: 2 / 2 / 2 / 6 ticks (the chop heavy), and the
    /// first light cuts stay light for the sound (weight by stop, see `hit`).
    #[test]
    fn the_strings_hit_stop_climbs() {
        let stops: Vec<u32> = (0..4).map(|i| feel(Attack::SwordSlash(i)).unwrap().0).collect();
        assert_eq!(stops, [2, 2, 2, 6]);
        assert!(feel(Attack::SwordSlash(3)).unwrap().2, "the chop shakes the camera");
        assert!(!feel(Attack::SwordSlash(1)).unwrap().2);
    }

    #[test]
    fn a_blow_through_a_crowd_is_felt_twice() {
        assert_eq!(gate(None, 5, 0.0), (1, true));
        assert_eq!(gate(Some((5, 1)), 5, 0.01), (2, true));
        assert_eq!(gate(Some((5, 2)), 5, 0.02), (3, false));
        // (another blow, or the same one later: felt again)
        assert_eq!(gate(Some((5, 4)), 6, 0.01), (1, true));
        assert_eq!(gate(Some((5, 4)), 5, 0.2), (1, true));
    }

    #[test]
    fn the_light_slashes_sound_light_and_the_chop_heavy() {
        for i in 0..3 {
            assert_eq!(sword_weight(Attack::SwordSlash(i), feel(Attack::SwordSlash(i)).unwrap().0), 0, "slash {i}");
        }
        assert_eq!(sword_weight(Attack::SwordSlash(3), feel(Attack::SwordSlash(3)).unwrap().0), 2);
    }
}

#[cfg(test)]
mod landing_tests {
    use super::landing_weight;

    #[test]
    fn only_a_hard_landing_shows() {
        const JUMP: u32 = 0x0300_0880;
        const JUMP_LAND: u32 = 0x0400_0470;
        // a hop lands softly: nothing
        assert_eq!(landing_weight(JUMP, -20.0, JUMP_LAND), None);
        // still in the air, or already on the ground: nothing
        assert_eq!(landing_weight(JUMP, -75.0, JUMP), None);
        assert_eq!(landing_weight(JUMP_LAND, -75.0, JUMP_LAND), None);
        // a long fall: all of it
        assert!(landing_weight(JUMP, -75.0, JUMP_LAND).unwrap() > 0.85);
        // a ground pound always thuds
        assert!(landing_weight(0x0080_08A9, -5.0, 0x0080_023C).unwrap() >= 0.8);
    }
}
