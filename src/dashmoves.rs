//! The dash strikes as data: X out of a dash (B's dash, the hammer's heavy roll, the end of L2's
//! roll), one a weapon (fists, hammer, Chain Chomp, boomerang, in that order; the Star Sword's is
//! its Lightning iai, swordplay.rs). Each carries the dash's speed into the enemy and leaves the string open (X goes
//! on with it, RB its element strike, L1 a swap strike): Devil May Cry's dash attacks. script.rs
//! plays them (MOVES from DASH_STRIKE on); moves.rs picks them.

use crate::combat::Attack;
use crate::moves::{FX_BANG, FX_LAUNCH};
use crate::script::Ease::*;
use crate::script::{k, Approach, Cancel, Clip, Move, Shape, Window, BASE, DASH, JUMP, NEXT, SWAP};

const FIRST_PUNCH: i32 = 0x67;
const SECOND_PUNCH: i32 = 0x68;
const FIRST_PUNCH_FAST: i32 = 0x69;
const SECOND_PUNCH_FAST: i32 = 0x6A;
const AIR_KICK: i32 = 0x4F;
const GENERAL_LAND: i32 = 0x57;

const SWISH: u32 = 0x305C_0081;
const UH: u32 = 0x2405_8081;
const HOO: u32 = 0x241F_8081;
const WAH: u32 = 0x2424_8081;
const HEAVY_LANDING: u32 = 0x0460_8081;
const CHOMP_BITE: u32 = 0x3039_0081;

const fn w(from: u16, to: u16, shape: Shape, attack: Attack, fx: u32) -> Window {
    Window { from, to, shape, attack, fx, ground: false }
}

const fn c(into: u8, from: u16, on_hit: u16) -> Cancel {
    Cancel { into, from, on_hit }
}

const fn clip(from: u16, anim: i32) -> Clip {
    Clip { from, anim, frames: &[] }
}

const FIRST_FRAME: &[crate::script::Key] = &[k(0, 0.0, Linear)];
const fn still(from: u16, anim: i32) -> Clip {
    Clip { from, anim, frames: FIRST_FRAME }
}

/// what a dash strike may be cut into: the string goes on
const CUT: u8 = NEXT | DASH | JUMP | SWAP;

/// Fists: Comet Knee. Out of the dash in one bound, a flying knee into the enemy's chest that pops
/// a small one up for the air string (knee at 4).
const COMET_KNEE: Move = Move {
    name: "Comet Knee",
    len: 22,
    clips: &[still(0, FIRST_PUNCH_FAST), still(2, AIR_KICK), clip(12, GENERAL_LAND)],
    twist: &[k(0, 0.0, Linear), k(3, -15.0, Out), k(8, 10.0, Out), k(14, 0.0, InOut)],
    pitch: &[k(0, 0.0, Linear), k(2, -18.0, Out), k(6, 10.0, Out), k(14, 0.0, InOut)],
    aim: &[0, 2],
    approach: Some(Approach { from: 1, to: 7, max: 3.0, gap: 0.7 }),
    vel_y: &[(2, 14.0)],
    squash: &[k(0, 0.88, Linear), k(3, 1.14, Out), k(8, 1.0, InOut), k(13, 0.9, Out), k(17, 1.0, InOut)],
    dip: &[k(0, 8.0, Linear), k(3, 0.0, Out)],
    reach: &[k(0, 0.2, Linear), k(4, 0.5, Out), k(12, 0.2, InOut)],
    reach_pitch: 20.0,
    windows: &[w(4, 8, Shape::Front { reach: 170.0 }, Attack::DashStrike(0), FX_LAUNCH)],
    cancels: &[c(CUT, 13, 9)],
    sounds: &[(0, HOO, 0.0), (2, SWISH, 0.45)],
    locked: (0, 4),
    ..BASE
};

/// Hammer: Battering Ram. The hammer carried low out of the roll and driven up into the enemy with
/// the dash's weight behind it, its head swelling as it lands (hit at 5).
const BATTERING_RAM: Move = Move {
    name: "Battering Ram",
    len: 26,
    clips: &[still(0, FIRST_PUNCH), clip(3, SECOND_PUNCH), clip(14, GENERAL_LAND)],
    twist: &[k(0, 0.0, Linear), k(3, -20.0, Out), k(7, 10.0, Out), k(16, 0.0, InOut)],
    pitch: &[k(0, 0.0, Linear), k(3, 16.0, Out), k(6, -10.0, Out), k(16, 0.0, InOut)],
    aim: &[0, 3],
    approach: Some(Approach { from: 1, to: 7, max: 3.0, gap: 0.9 }),
    squash: &[k(0, 0.9, Linear), k(3, 0.86, Out), k(6, 1.14, Out), k(16, 1.0, InOut)],
    dip: &[k(0, 10.0, Linear), k(3, 12.0, Out), k(6, 0.0, Out)],
    reach: &[k(0, 0.6, Linear), k(3, 0.9, Out), k(6, 1.0, Out), k(20, 1.0, Linear), k(25, 0.5, InOut)],
    reach_pitch: 30.0,
    blade_yaw: &[k(0, 0.0, Linear)],
    blade_pitch: &[k(0, -20.0, Linear), k(3, -35.0, Out), k(6, 70.0, Out), k(18, 60.0, Linear), k(25, 20.0, InOut)],
    blade_held: (0, 26),
    weapon_scale: &[k(0, 1.0, Linear), k(4, 1.0, Linear), k(6, 1.35, Out), k(16, 1.35, Linear), k(24, 1.0, InOut)],
    windows: &[w(5, 8, Shape::Arc { radius: 210.0, half_deg: 45.0, ahead: 110.0 }, Attack::DashStrike(2), FX_BANG)],
    cancels: &[c(CUT, 15, 11)],
    sounds: &[(0, UH, 0.0), (3, SWISH, 0.45), (6, HEAVY_LANDING, 0.35)],
    locked: (0, 6),
    ..BASE
};

/// Chain Chomp: Chomp Lunge. The Chomp flung out ahead of the dash at the end of its chain, jaws
/// wide, snapping shut on the enemy (bite at 5) and reeled back in.
const CHOMP_LUNGE: Move = Move {
    name: "Chomp Lunge",
    len: 24,
    clips: &[still(0, FIRST_PUNCH), clip(3, SECOND_PUNCH_FAST), clip(14, GENERAL_LAND)],
    twist: &[k(0, 0.0, Linear), k(3, -25.0, Out), k(7, 15.0, Out), k(16, 0.0, InOut)],
    pitch: &[k(0, 0.0, Linear), k(4, 10.0, Out), k(16, 0.0, InOut)],
    aim: &[0, 3],
    approach: Some(Approach { from: 1, to: 6, max: 2.4, gap: 1.2 }),
    squash: &[k(0, 0.9, Linear), k(4, 1.08, Out), k(14, 1.0, InOut)],
    dip: &[k(0, 6.0, Linear), k(4, 0.0, Out)],
    reach: &[k(0, 0.4, Linear), k(4, 1.0, Out), k(14, 1.0, Linear), k(22, 0.3, InOut)],
    blade_yaw: &[k(0, 0.0, Linear)],
    blade_pitch: &[k(0, 0.0, Linear)],
    blade_held: (0, 24),
    out: &[k(0, 140.0, Linear), k(3, 170.0, Out), k(6, 380.0, Out), k(12, 380.0, Linear), k(19, 140.0, InOut)],
    up: &[k(0, 40.0, Linear), k(6, 70.0, Out), k(12, 70.0, Linear), k(19, 40.0, InOut)],
    bite: &[k(0, 0.0, Linear), k(4, 1.0, Out), k(7, 0.0, In), k(12, 0.2, Linear), k(18, 0.0, InOut)],
    windows: &[w(5, 9, Shape::Weapon, Attack::DashStrike(3), 0)],
    cancels: &[c(CUT, 14, 10)],
    sounds: &[(0, WAH, 0.0), (4, SWISH, 0.4), (7, CHOMP_BITE, 0.35)],
    locked: (0, 5),
    ..BASE
};

/// Boomerang: Twin Slice. Both boomerangs held like blades, two quick spins carried on by the dash,
/// cutting all round him twice.
const TWIN_SLICE: Move = Move {
    name: "Twin Slice",
    len: 22,
    clips: &[still(0, FIRST_PUNCH_FAST), clip(2, SECOND_PUNCH_FAST)],
    // (two turns: 45 degrees a tick for sixteen ticks)
    turn: &[k(0, 0.0, Linear), k(2, 45.0, Linear), k(17, 45.0, Linear), k(18, 0.0, Linear)],
    pitch: &[k(0, 0.0, Linear), k(3, 8.0, Out), k(17, 8.0, Linear), k(21, 0.0, InOut)],
    aim: &[0],
    approach: Some(Approach { from: 1, to: 8, max: 2.6, gap: 0.6 }),
    squash: &[k(0, 0.9, Linear), k(3, 1.06, Out), k(17, 1.04, Linear), k(21, 1.0, InOut)],
    dip: &[k(0, 6.0, Linear), k(3, 0.0, Out)],
    reach: &[k(0, 0.3, Linear), k(3, 1.0, Out), k(17, 1.0, Linear), k(21, 0.0, InOut)],
    windows: &[
        w(3, 9, Shape::Around { radius: 190.0, ahead: 60.0 }, Attack::DashStrike(4), 0),
        w(10, 16, Shape::Around { radius: 190.0, ahead: 60.0 }, Attack::DashStrike(4), 0),
    ],
    cancels: &[c(CUT, 16, 12)],
    sounds: &[(0, HOO, 0.0), (2, SWISH, 0.4), (9, SWISH, 0.3)],
    locked: (0, 4),
    ..BASE
};

/// Fists, hammer, Chain Chomp, boomerang (the sword's is its Lightning iai, swordplay.rs).
pub const STRIKES: [Move; 4] = [COMET_KNEE, BATTERING_RAM, CHOMP_LUNGE, TWIN_SLICE];

/// The dash strike of weapon `w` (weapons.rs), its move id; the sword has none of these.
pub fn id_of(w: u8) -> Option<u16> {
    use crate::weapons::{CHOMP, FISTS, HAMMER, RANG};
    let i = match w {
        FISTS => 0,
        HAMMER => 1,
        CHOMP => 2,
        RANG => 3,
        _ => return None,
    };
    Some(crate::script::DASH_STRIKE + i)
}
