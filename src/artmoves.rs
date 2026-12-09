//! The Part 16 moves as data: for each of the five weapons (fists, sword, hammer, Chain Chomp,
//! boomerang, in that order) its element strike (RB in the middle of a combo string: one heavy
//! themed blow that carries on the string), its Weapon Art (L1 held + X: committed, showy, a
//! finisher's weight) and its Special's channel pose (L1 + R1: the pulses are code elsewhere, these
//! only hold the pose, so they have no hit windows). script.rs plays them (MOVES from STRIKE on).

use crate::combat::Attack;
use crate::moves::{FX_BANG, FX_LAUNCH, FX_QUAKE, FX_SLAM};
use crate::script::Ease::*;
use crate::script::{k, Approach, Cancel, Clip, Move, Shape, Window, BASE, DASH, FX_ZAP, JUMP, NEXT, SWAP};
use crate::sfx::SWING_HEAVY;

const FIRST_PUNCH: i32 = 0x67;
const SECOND_PUNCH: i32 = 0x68;
const FIRST_PUNCH_FAST: i32 = 0x69;
const SECOND_PUNCH_FAST: i32 = 0x6A;
const SINGLE_JUMP: i32 = 0x4D;
const AIR_KICK: i32 = 0x4F;
const GENERAL_LAND: i32 = 0x57;
const GRAB_HEAVY_OBJECT: i32 = 0x59;
const HEAVY_THROW: i32 = 0xB9;
const GROUND_POUND: i32 = 0x3D;

/// (SM64's: the soft ones at that volume, the voice at his body)
const SWISH: u32 = 0x305C_0081;
const UH: u32 = 0x2405_8081;
const YAH: u32 = 0x241E_8081;
const HOO: u32 = 0x241F_8081;
const WAH: u32 = 0x2424_8081;
const HEAVY_LANDING: u32 = 0x0460_8081;
const CHOMP_BITE: u32 = 0x3039_0081;
const THUNDER: u32 = 0x300C_8081;

const fn w(from: u16, to: u16, shape: Shape, attack: Attack, fx: u32) -> Window {
    Window { from, to, shape, attack, fx, ground: false }
}

/// (only once he's on the ground: a landing's ring)
const fn wg(from: u16, to: u16, shape: Shape, attack: Attack, fx: u32) -> Window {
    Window { from, to, shape, attack, fx, ground: true }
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

/// what a string's blow may be cut into
const STRIKE_CUT: u8 = NEXT | DASH | JUMP | SWAP;
const ART_CUT: u8 = DASH | JUMP | SWAP;

// ---- the element strikes (RB mid-string) -------------------------------------------------------

/// RB in a string, fists: Flame Knuckle. Coiled low, then a stepping uppercut that rises with him
/// off a small hop, the fist on fire (hit at 6).
const FLAME_KNUCKLE: Move = Move {
    name: "Flame Knuckle",
    len: 24,
    clips: &[still(0, FIRST_PUNCH), clip(5, SECOND_PUNCH), clip(15, GENERAL_LAND)],
    twist: &[k(0, 0.0, Linear), k(4, -35.0, Out), k(7, 20.0, Out), k(16, 0.0, InOut)],
    pitch: &[k(0, 0.0, Linear), k(4, 12.0, InOut), k(7, -16.0, Out), k(16, 0.0, InOut)],
    aim: &[0, 4],
    approach: Some(Approach { from: 3, to: 8, max: 1.4, gap: 0.8 }),
    vel_y: &[(5, 13.0)],
    squash: &[k(0, 1.0, Linear), k(4, 0.84, Out), k(7, 1.16, Out), k(13, 1.0, InOut)],
    dip: &[k(0, 0.0, Linear), k(4, 12.0, InOut), k(7, 0.0, Out)],
    reach: &[k(0, 0.3, Linear), k(4, 0.2, Out), k(7, 1.0, Out), k(14, 1.0, Linear), k(21, 0.0, InOut)],
    reach_pitch: 70.0,
    windows: &[w(6, 9, Shape::Front { reach: 160.0 }, Attack::Art(0), 0)],
    cancels: &[c(STRIKE_CUT, 13, 9)],
    sounds: &[(0, UH, 0.4), (5, YAH, 0.0), (6, SWISH, 0.45)],
    fx: &[(6, FX_LAUNCH)],
    locked: (0, 6),
    ..BASE
};

/// RB in a string, sword: Thunder Rush. A dash through the enemy in one horizontal cut, ending
/// past it with the blade out and a crack of lightning behind (cut at 5).
const THUNDER_RUSH: Move = Move {
    name: "Thunder Rush",
    len: 26,
    clips: &[still(0, FIRST_PUNCH), clip(3, SECOND_PUNCH_FAST), clip(14, GENERAL_LAND)],
    twist: &[k(0, 0.0, Linear), k(3, -40.0, Out), k(8, 35.0, Out), k(16, 0.0, InOut)],
    pitch: &[k(0, 0.0, Linear), k(3, 8.0, Out), k(8, 12.0, Linear), k(16, 0.0, InOut)],
    aim: &[0, 3],
    // (through him and on a step past, braking)
    speed: &[k(0, 0.0, Linear), k(9, 0.0, Hold), k(10, 4.0, Linear), k(16, 0.0, Out)],
    approach: Some(Approach { from: 3, to: 9, max: 5.0, gap: 0.3 }),
    squash: &[k(0, 1.0, Linear), k(3, 0.88, Out), k(6, 1.12, Out), k(14, 1.0, InOut)],
    dip: &[k(0, 0.0, Linear), k(3, 8.0, Out), k(6, 0.0, Out)],
    reach: &[k(0, 0.3, Linear), k(3, 0.5, Out), k(5, 1.0, Out), k(18, 1.0, Linear), k(24, 0.3, InOut)],
    blade_yaw: &[k(0, -20.0, Linear), k(3, -80.0, Out), k(8, 80.0, Out), k(18, 40.0, InOut)],
    blade_pitch: &[k(0, 0.0, Linear), k(8, 2.0, Linear), k(18, 10.0, InOut)],
    blade_roll: &[k(0, 90.0, Linear)],
    blade_held: (0, 26),
    windows: &[w(5, 10, Shape::Weapon, Attack::Art(1), 0)],
    cancels: &[c(STRIKE_CUT, 14, 10)],
    sounds: &[(0, UH, 0.0), (3, YAH, 0.0), (4, SWING_HEAVY, 0.5)],
    fx: &[(10, FX_ZAP)],
    locked: (0, 5),
    ..BASE
};

/// RB in a string, hammer: Frost Pillar. Only five ticks of wind-up (the hammer is quick now), a
/// slam ahead with the head swelling to 1.5 as it lands (hit at 7).
const FROST_PILLAR: Move = Move {
    name: "Frost Pillar",
    len: 28,
    clips: &[still(0, FIRST_PUNCH), clip(4, SECOND_PUNCH), clip(14, GENERAL_LAND)],
    twist: &[k(0, 0.0, Linear), k(4, -12.0, Out), k(8, 6.0, Out), k(16, 0.0, InOut)],
    pitch: &[k(0, 0.0, Linear), k(4, -10.0, Out), k(7, 22.0, In), k(18, 0.0, InOut)],
    aim: &[0, 4],
    approach: Some(Approach { from: 2, to: 7, max: 1.6, gap: 1.0 }),
    squash: &[k(0, 1.0, Linear), k(4, 1.08, Out), k(7, 0.84, In), k(16, 1.0, InOut)],
    dip: &[k(0, 0.0, Linear), k(7, 14.0, In), k(20, 0.0, InOut)],
    reach: &[k(0, 0.6, Linear), k(4, 1.0, Out), k(22, 1.0, Linear), k(27, 0.5, InOut)],
    reach_pitch: 40.0,
    blade_yaw: &[k(0, 0.0, Linear)],
    blade_pitch: &[k(0, 30.0, Linear), k(4, 165.0, Out), k(7, -45.0, In), k(20, -40.0, Linear), k(26, 20.0, InOut)],
    blade_held: (0, 28),
    weapon_scale: &[k(0, 1.0, Linear), k(4, 1.0, Linear), k(7, 1.5, In), k(20, 1.5, Linear), k(27, 1.0, InOut)],
    windows: &[wg(7, 9, Shape::Arc { radius: 220.0, half_deg: 50.0, ahead: 120.0 }, Attack::Art(2), FX_BANG)],
    cancels: &[c(STRIKE_CUT, 15, 11)],
    sounds: &[(0, UH, 0.4), (4, SWISH, 0.45), (7, HEAVY_LANDING, 0.4)],
    fx: &[(7, FX_SLAM)],
    locked: (0, 8),
    ..BASE
};

/// RB in a string, Chain Chomp: Blood Whirl. The Chomp swung once all the way round him on its
/// chain, jaws wide (sweeping from tick 5).
const BLOOD_WHIRL: Move = Move {
    name: "Blood Whirl",
    len: 26,
    clips: &[still(0, FIRST_PUNCH), clip(4, SECOND_PUNCH_FAST), clip(16, GENERAL_LAND)],
    twist: &[k(0, 0.0, Linear), k(4, -40.0, Out), k(14, 40.0, InOut), k(20, 0.0, InOut)],
    pitch: &[k(0, 0.0, Linear), k(5, 8.0, Out), k(14, 6.0, Linear), k(20, 0.0, InOut)],
    aim: &[0, 4],
    squash: &[k(0, 1.0, Linear), k(4, 0.9, Out), k(7, 1.1, Out), k(14, 1.0, InOut)],
    dip: &[k(0, 0.0, Linear), k(4, 6.0, Out), k(7, 0.0, Out)],
    reach: &[k(0, 0.4, Linear), k(5, 1.0, Out), k(14, 1.0, Linear), k(22, 0.3, InOut)],
    // (pulled back, then once round: 360 degrees in ten ticks)
    blade_yaw: &[k(0, 0.0, Linear), k(4, 0.0, Linear), k(14, 360.0, Linear), k(22, 360.0, Linear)],
    blade_pitch: &[k(0, 0.0, Linear)],
    blade_held: (0, 26),
    out: &[k(0, 140.0, Linear), k(4, 150.0, Out), k(6, 260.0, Out), k(14, 260.0, Linear), k(20, 140.0, InOut)],
    up: &[k(0, 30.0, Linear), k(6, 60.0, Out), k(14, 60.0, Linear), k(20, 30.0, InOut)],
    bite: &[k(0, 0.0, Linear), k(4, 0.3, Out), k(6, 1.0, Out), k(14, 1.0, Linear), k(18, 0.0, InOut)],
    windows: &[w(5, 14, Shape::Ring { radius: 250.0 }, Attack::Art(3), 0)],
    cancels: &[c(STRIKE_CUT, 16, 12)],
    sounds: &[(0, UH, 0.0), (4, WAH, 0.0), (5, SWISH, 0.45), (9, CHOMP_BITE, 0.3)],
    fx: &[(5, FX_LAUNCH)],
    locked: (0, 5),
    ..BASE
};

/// RB in a string, boomerang: Venom Cyclone. Mario spins twice on the spot, both arms out and
/// the boomerangs sweeping round him (the spin from tick 2).
const VENOM_CYCLONE: Move = Move {
    name: "Venom Cyclone",
    len: 26,
    clips: &[still(0, FIRST_PUNCH_FAST), clip(3, SECOND_PUNCH_FAST)],
    // (two turns: 38 degrees a tick for eighteen ticks)
    turn: &[k(0, 0.0, Linear), k(2, 38.0, Linear), k(19, 38.0, Linear), k(20, 0.0, Linear)],
    pitch: &[k(0, 0.0, Linear), k(3, 6.0, Out), k(19, 6.0, Linear), k(24, 0.0, InOut)],
    aim: &[0],
    squash: &[k(0, 1.0, Linear), k(2, 0.92, Out), k(5, 1.06, Out), k(19, 1.04, Linear), k(24, 1.0, InOut)],
    dip: &[k(0, 0.0, Linear), k(2, 6.0, Out), k(5, 0.0, Out)],
    reach: &[k(0, 0.3, Linear), k(3, 1.0, Out), k(19, 1.0, Linear), k(24, 0.0, InOut)],
    reach_pitch: 0.0,
    windows: &[w(5, 19, Shape::Around { radius: 200.0, ahead: 0.0 }, Attack::Art(4), 0)],
    cancels: &[c(STRIKE_CUT, 18, 14)],
    sounds: &[(0, UH, 0.0), (2, SWISH, 0.4), (3, HOO, 0.0), (10, SWISH, 0.3), (17, SWISH, 0.3)],
    fx: &[(5, FX_LAUNCH)],
    locked: (0, 5),
    ..BASE
};

/// Fists, sword, hammer, Chain Chomp, boomerang.
pub const STRIKES: [Move; 5] = [FLAME_KNUCKLE, THUNDER_RUSH, FROST_PILLAR, BLOOD_WHIRL, VENOM_CYCLONE];

// ---- the Weapon Arts (L1 held + X) -------------------------------------------------------------

/// Fists: Volcano Kick. A hop, then a flaming axe kick coming down on the enemy (kick at 12), and a
/// ring of fire where he lands (it opens only once he's on the ground).
const VOLCANO_KICK: Move = Move {
    name: "Volcano Kick",
    len: 38,
    clips: &[still(0, FIRST_PUNCH), clip(5, SINGLE_JUMP), still(12, AIR_KICK), clip(24, GENERAL_LAND)],
    twist: &[k(0, 0.0, Linear), k(5, 20.0, Out), k(12, -10.0, Out), k(26, 0.0, InOut)],
    pitch: &[k(0, 0.0, Linear), k(5, -14.0, InOut), k(10, -22.0, Out), k(13, 30.0, In), k(17, 24.0, Linear), k(28, 0.0, InOut)],
    aim: &[0, 5, 11],
    approach: Some(Approach { from: 6, to: 14, max: 3.5, gap: 1.0 }),
    // (the hop, then driven down)
    vel_y: &[(6, 30.0), (13, -26.0)],
    squash: &[k(0, 1.0, Linear), k(5, 0.84, Out), k(7, 1.14, Out), k(13, 1.1, Linear), k(16, 0.82, Out), k(24, 1.0, InOut)],
    dip: &[k(0, 0.0, Linear), k(5, 12.0, Out), k(7, 0.0, Out), k(16, 10.0, Out), k(26, 0.0, InOut)],
    reach: &[k(0, 0.2, Linear), k(12, 0.3, Out), k(14, 1.0, Out), k(26, 0.5, InOut), k(34, 0.0, InOut)],
    reach_pitch: -40.0,
    windows: &[
        w(13, 17, Shape::Front { reach: 170.0 }, Attack::Art(5), FX_LAUNCH),
        wg(15, 24, Shape::Around { radius: 300.0, ahead: 0.0 }, Attack::Art(10), FX_BANG),
    ],
    cancels: &[c(ART_CUT, 28, 22)],
    sounds: &[(0, UH, 0.0), (6, HOO, 0.0), (7, SWISH, 0.3), (13, WAH, 0.0), (14, SWISH, 0.5), (16, HEAVY_LANDING, 0.45)],
    fx: &[(6, FX_LAUNCH)],
    locked: (0, 14),
    ..BASE
};

/// Sword: Lightning Lance. A deep coil, then a flat thrust shooting him up to 9 m through everyone
/// on the line, a crack of lightning at its end (lance out from tick 10).
const LIGHTNING_LANCE: Move = Move {
    name: "Lightning Lance",
    len: 36,
    clips: &[
        Clip { from: 0, anim: FIRST_PUNCH, frames: &[k(0, 0.0, Linear), k(8, 1.0, In)] },
        Clip { from: 8, anim: 0x88, frames: &[k(8, 0.0, Linear), k(12, 5.0, Out), k(18, 6.0, Linear)] },
        Clip { from: 19, anim: 0x5A, frames: &[k(19, 0.0, Linear), k(35, 14.0, Out)] },
    ],
    twist: &[k(0, 0.0, Linear), k(8, -40.0, InOut), k(10, 0.0, Out)],
    pitch: &[k(0, 0.0, Linear), k(8, -10.0, InOut), k(11, 6.0, Out), k(19, 4.0, Linear), k(26, 0.0, InOut)],
    aim: &[0, 8],
    speed: &[k(0, 0.0, Linear), k(18, 0.0, Linear), k(19, 2.0, Linear), k(23, 0.0, Out)],
    approach: Some(Approach { from: 8, to: 18, max: 9.0, gap: 0.8 }),
    vel_y: &[(8, 10.0)],
    squash: &[k(0, 1.0, Linear), k(8, 0.8, InOut), k(10, 1.18, Out), k(17, 1.0, InOut), k(19, 0.88, Out), k(26, 1.0, InOut)],
    dip: &[k(0, 0.0, Linear), k(8, 6.0, InOut), k(10, 0.0, Out), k(19, 2.7, Out), k(26, 0.0, InOut)],
    reach: &[k(0, 0.3, Linear), k(8, 0.1, InOut), k(11, 1.0, Out), k(26, 1.0, Linear), k(34, 0.4, InOut)],
    blade_yaw: &[k(0, -15.0, Linear), k(8, -25.0, InOut), k(11, 0.0, Out), k(26, 0.0, Linear), k(34, -15.0, InOut)],
    blade_pitch: &[k(0, -15.0, Linear), k(8, -12.0, InOut), k(11, -4.0, Out), k(26, -4.0, Linear), k(34, -19.0, InOut)],
    blade_roll: &[k(0, 90.0, Linear)],
    blade_held: (0, 36),
    windows: &[w(10, 19, Shape::Weapon, Attack::Art(6), 0)],
    cancels: &[c(ART_CUT, 28, 20)],
    sounds: &[(0, UH, 0.0), (8, YAH, 0.0), (9, SWING_HEAVY, 0.55)],
    fx: &[(8, FX_LAUNCH), (19, FX_ZAP)],
    locked: (0, 9),
    ..BASE
};

/// Hammer: Avalanche. The hammer grown to twice its size, swung all the way round him once (the
/// ring), then hauled overhead and slammed ahead (slam at 29).
const AVALANCHE: Move = Move {
    name: "Avalanche",
    len: 50,
    clips: &[still(0, FIRST_PUNCH), clip(8, SECOND_PUNCH), still(22, FIRST_PUNCH), clip(26, SECOND_PUNCH), clip(36, GENERAL_LAND)],
    twist: &[k(0, 0.0, Linear), k(8, -50.0, Out), k(20, 40.0, InOut), k(26, -10.0, Out), k(30, 10.0, Out), k(38, 0.0, InOut)],
    pitch: &[k(0, 0.0, Linear), k(8, -8.0, Out), k(20, 4.0, InOut), k(25, -12.0, Out), k(29, 24.0, In), k(40, 0.0, InOut)],
    aim: &[0, 22],
    approach: Some(Approach { from: 24, to: 29, max: 2.0, gap: 1.2 }),
    squash: &[k(0, 1.0, Linear), k(8, 0.88, Out), k(12, 1.1, Out), k(20, 1.0, InOut), k(25, 1.08, Out), k(29, 0.82, In), k(40, 1.0, InOut)],
    dip: &[k(0, 0.0, Linear), k(8, 12.0, Out), k(12, 2.0, Out), k(24, 0.0, Out), k(29, 16.0, In), k(42, 0.0, InOut)],
    reach: &[k(0, 0.6, Linear), k(8, 1.0, Out), k(42, 1.0, Linear), k(49, 0.5, InOut)],
    reach_pitch: 30.0,
    // (cocked to his side, once round him level, then up over his head and down in front)
    blade_yaw: &[k(0, -20.0, Linear), k(8, -20.0, Linear), k(20, 340.0, InOut), k(24, 360.0, Out)],
    blade_pitch: &[k(0, 30.0, Linear), k(8, 5.0, Out), k(20, 5.0, Linear), k(25, 165.0, Out), k(29, -45.0, In), k(42, -40.0, Linear), k(48, 20.0, InOut)],
    blade_held: (0, 50),
    weapon_scale: &[k(0, 1.0, Linear), k(6, 2.0, Out), k(42, 2.0, Linear), k(49, 1.0, InOut)],
    windows: &[
        w(10, 20, Shape::Ring { radius: 300.0 }, Attack::Art(7), FX_QUAKE),
        w(29, 31, Shape::Arc { radius: 260.0, half_deg: 55.0, ahead: 140.0 }, Attack::Art(7), FX_BANG),
    ],
    cancels: &[c(ART_CUT, 40, 34)],
    sounds: &[(0, UH, 0.5), (8, WAH, 0.0), (10, SWISH, 0.5), (16, SWISH, 0.4), (26, HOO, 0.0), (29, HEAVY_LANDING, 0.5)],
    fx: &[(6, crate::moves::FX_GROW), (29, FX_SLAM)],
    locked: (0, 22),
    ..BASE
};

/// Chain Chomp: Wrecking Ball. The Chomp hauled up over his head on its chain, then brought down in
/// one vertical arc onto the ground 5 m ahead (a line before it, the bang at 16).
const WRECKING_BALL: Move = Move {
    name: "Wrecking Ball",
    len: 40,
    clips: &[clip(0, GRAB_HEAVY_OBJECT), clip(10, HEAVY_THROW), clip(22, GENERAL_LAND)],
    twist: &[k(0, 0.0, Linear), k(8, 10.0, Out), k(16, -8.0, Out), k(26, 0.0, InOut)],
    pitch: &[k(0, 0.0, Linear), k(4, -8.0, Out), k(9, -22.0, InOut), k(13, 6.0, In), k(17, 28.0, Out), k(28, 6.0, InOut), k(36, 0.0, InOut)],
    aim: &[0, 9],
    squash: &[k(0, 1.0, Linear), k(9, 1.1, Out), k(16, 0.86, Out), k(26, 1.0, InOut)],
    dip: &[k(0, 0.0, Linear), k(16, 10.0, Out), k(28, 0.0, InOut)],
    reach: &[k(0, 0.8, Linear), k(4, 1.0, Out), k(26, 1.0, Linear), k(36, 0.4, InOut)],
    reach_pitch: 90.0,
    blade_yaw: &[k(0, 0.0, Linear)],
    blade_pitch: &[k(0, 0.0, Linear)],
    blade_held: (0, 40),
    // (up and back over his head, flung ahead and down, out to 5 m, resting there a moment)
    out: &[k(0, 150.0, Linear), k(8, 60.0, Out), k(10, 60.0, Linear), k(13, 300.0, In), k(16, 500.0, Out), k(26, 500.0, Linear), k(36, 150.0, InOut)],
    up: &[k(0, 60.0, Linear), k(8, 360.0, Out), k(10, 380.0, Linear), k(13, 200.0, In), k(16, 0.0, In), k(26, 0.0, Linear), k(36, 60.0, InOut)],
    bite: &[k(0, 0.0, Linear), k(8, 1.0, Out), k(15, 1.0, Linear), k(17, 0.0, In), k(26, 0.0, Linear), k(34, 0.2, InOut)],
    windows: &[
        w(12, 15, Shape::Front { reach: 400.0 }, Attack::Art(8), 0),
        w(16, 19, Shape::Arc { radius: 200.0, half_deg: 30.0, ahead: 450.0 }, Attack::Art(8), FX_BANG),
    ],
    cancels: &[c(ART_CUT, 28, 22)],
    sounds: &[(0, HOO, 0.0), (4, CHOMP_BITE, 0.3), (10, SWISH, 0.4), (13, SWISH, 0.5), (16, HEAVY_LANDING, 0.5)],
    fx: &[(16, FX_SLAM)],
    locked: (0, 18),
    ..BASE
};

/// Boomerang: Twin Fang. Two crossing cuts with a boomerang in each hand (at 5 and 10), then a
/// back-flip kick that launches the enemy as he springs away from it (kick at 18).
const TWIN_FANG: Move = Move {
    name: "Twin Fang",
    len: 40,
    clips: &[still(0, FIRST_PUNCH_FAST), clip(2, SECOND_PUNCH_FAST), still(8, FIRST_PUNCH_FAST), clip(9, SECOND_PUNCH_FAST), still(15, AIR_KICK), clip(26, GENERAL_LAND)],
    twist: &[k(0, 0.0, Linear), k(2, -40.0, Out), k(5, 40.0, Out), k(8, 40.0, Linear), k(10, -40.0, Out), k(14, 0.0, InOut)],
    pitch: &[k(0, 0.0, Linear), k(4, 6.0, Out), k(14, 4.0, Linear), k(17, -26.0, InOut), k(22, -10.0, Linear), k(30, 0.0, InOut)],
    aim: &[0, 2, 9],
    approach: Some(Approach { from: 2, to: 6, max: 1.4, gap: 0.8 }),
    // (the flip: up and away from them)
    speed: &[k(0, 0.0, Linear), k(17, 0.0, Hold), k(19, -4.0, Out), k(28, 0.0, InOut)],
    vel_y: &[(17, 18.0)],
    squash: &[k(0, 1.0, Linear), k(2, 0.9, Out), k(5, 1.08, Out), k(9, 0.92, Out), k(11, 1.08, Out), k(16, 0.84, Out), k(18, 1.16, Out), k(28, 1.0, InOut)],
    dip: &[k(0, 0.0, Linear), k(2, 6.0, Out), k(5, 0.0, Out), k(9, 6.0, Out), k(11, 0.0, Out), k(16, 12.0, Out), k(18, 0.0, Out)],
    reach: &[k(0, 0.4, Linear), k(5, 1.0, Out), k(8, 0.4, In), k(10, 1.0, Out), k(15, 0.3, InOut), k(18, 0.8, Out), k(36, 0.0, InOut)],
    reach_pitch: 0.0,
    windows: &[
        w(5, 7, Shape::Front { reach: 170.0 }, Attack::Art(9), 0),
        w(10, 12, Shape::Front { reach: 170.0 }, Attack::Art(9), 0),
        w(18, 22, Shape::Front { reach: 170.0 }, Attack::Art(9), FX_LAUNCH),
    ],
    cancels: &[c(ART_CUT, 30, 24)],
    sounds: &[(0, UH, 0.0), (2, SWISH, 0.4), (3, YAH, 0.0), (9, SWISH, 0.4), (16, HOO, 0.0), (17, SWISH, 0.45)],
    fx: &[(17, FX_LAUNCH)],
    locked: (0, 14),
    ..BASE
};

/// Fists, sword, hammer, Chain Chomp, boomerang.
pub const ARTS: [Move; 5] = [VOLCANO_KICK, LIGHTNING_LANCE, AVALANCHE, WRECKING_BALL, TWIN_FANG];

// ---- the Specials' channel poses (L1 + R1) -----------------------------------------------------
// 105 ticks (3.5 s; the game ends them sooner itself), locked and untouchable throughout, no hit
// windows (the pulses are code elsewhere), cut only by a dash or a jump at the very end.

const CHANNEL_CUT: Cancel = Cancel { into: DASH | JUMP, from: 104, on_hit: 104 };

/// Fists: Inferno Nova. Crouched, both arms thrown wide and up, the whole body pulsing as the
/// fire gathers.
const INFERNO_NOVA: Move = Move {
    name: "Inferno Nova",
    len: 105,
    clips: &[still(0, FIRST_PUNCH)],
    // (lifted off the ground by the fire, floating there, turning slowly in its vortex)
    vel_y: &[(0, 24.0)],
    hold: (5, 105),
    turn: &[k(0, 0.0, Linear), k(10, 7.0, InOut), k(105, 7.0, Linear)],
    twist: &[k(0, 0.0, InOut), k(16, 6.0, InOut), k(32, -6.0, InOut), k(48, 6.0, InOut), k(64, -6.0, InOut), k(80, 6.0, InOut), k(96, -6.0, InOut), k(105, 0.0, InOut)],
    pitch: &[k(0, 0.0, Linear), k(10, -10.0, Out), k(105, -10.0, Linear)],
    squash: &[k(0, 1.0, InOut), k(8, 0.9, InOut), k(16, 1.1, InOut), k(24, 0.9, InOut), k(32, 1.1, InOut), k(40, 0.9, InOut), k(48, 1.1, InOut), k(56, 0.9, InOut), k(64, 1.1, InOut), k(72, 0.9, InOut), k(80, 1.1, InOut), k(88, 0.9, InOut), k(96, 1.1, InOut), k(104, 0.9, InOut), k(105, 1.0, InOut)],
    dip: &[k(0, 0.0, InOut), k(8, 14.0, InOut), k(16, 9.0, InOut), k(24, 14.0, InOut), k(32, 9.0, InOut), k(40, 14.0, InOut), k(48, 9.0, InOut), k(56, 14.0, InOut), k(64, 9.0, InOut), k(72, 14.0, InOut), k(80, 9.0, InOut), k(88, 14.0, InOut), k(96, 9.0, InOut), k(104, 14.0, InOut), k(105, 12.0, InOut)],
    reach: &[k(0, 0.4, Linear), k(8, 1.0, Out), k(105, 1.0, Linear)],
    reach_pitch: 65.0,
    cancels: &[CHANNEL_CUT],
    sounds: &[(0, SWISH, 0.25), (20, SWISH, 0.25), (40, SWISH, 0.25), (60, SWISH, 0.25), (80, SWISH, 0.25), (100, SWISH, 0.25)],
    locked: (0, 105),
    invulnerable: (0, 105),
    ..BASE
};

/// Sword: Storm Crown. The blade held straight up over his head, trembling with the storm.
const STORM_CROWN: Move = Move {
    name: "Storm Crown",
    len: 105,
    clips: &[still(0, FIRST_PUNCH)],
    // (risen into the storm, the blade up to its cloud)
    vel_y: &[(0, 20.0)],
    hold: (4, 105),
    twist: &[k(0, 0.0, InOut), k(4, 3.0, InOut), k(8, -3.0, InOut), k(12, 0.0, InOut), k(16, 3.0, InOut), k(20, -3.0, InOut), k(24, 0.0, InOut), k(28, 3.0, InOut), k(32, -3.0, InOut), k(36, 0.0, InOut), k(40, 3.0, InOut), k(44, -3.0, InOut), k(48, 0.0, InOut), k(52, 3.0, InOut), k(56, -3.0, InOut), k(60, 0.0, InOut), k(64, 3.0, InOut), k(68, -3.0, InOut), k(72, 0.0, InOut), k(76, 3.0, InOut), k(80, -3.0, InOut), k(84, 0.0, InOut), k(88, 3.0, InOut), k(92, -3.0, InOut), k(96, 0.0, InOut), k(100, 3.0, InOut), k(104, -3.0, InOut), k(105, 0.0, InOut)],
    pitch: &[k(0, 0.0, Linear), k(10, -6.0, Out), k(105, -6.0, Linear)],
    squash: &[k(0, 1.0, Linear), k(10, 1.06, Out), k(105, 1.06, Linear)],
    reach: &[k(0, 0.3, Linear), k(8, 1.0, Out), k(105, 1.0, Linear)],
    reach_pitch: 85.0,
    blade_yaw: &[k(0, 0.0, Linear)],
    blade_pitch: &[k(0, 20.0, Linear), k(8, 92.0, Out), k(105, 92.0, Linear)],
    blade_held: (0, 105),
    cancels: &[CHANNEL_CUT],
    sounds: &[(0, SWISH, 0.25), (20, SWISH, 0.25), (40, SWISH, 0.25), (60, SWISH, 0.25), (80, SWISH, 0.25), (100, SWISH, 0.25)],
    locked: (0, 105),
    invulnerable: (0, 105),
    ..BASE
};

/// Hammer: Glacial Quake. The hammer, grown to 1.6, heaved overhead and slammed down again and
/// again, every fifteen ticks, a dip into each slam.
const GLACIAL_QUAKE: Move = Move {
    name: "Glacial Quake",
    len: 105,
    clips: &[still(0, FIRST_PUNCH)],
    pitch: &[k(0, 0.0, Linear), k(9, -8.0, Out), k(15, 14.0, In), k(24, -8.0, Out), k(30, 14.0, In), k(39, -8.0, Out), k(45, 14.0, In), k(54, -8.0, Out), k(60, 14.0, In), k(69, -8.0, Out), k(75, 14.0, In), k(84, -8.0, Out), k(90, 14.0, In), k(99, -8.0, Out), k(105, 14.0, In)],
    squash: &[k(0, 1.0, Linear), k(9, 1.08, Out), k(15, 0.86, In), k(24, 1.08, Out), k(30, 0.86, In), k(39, 1.08, Out), k(45, 0.86, In), k(54, 1.08, Out), k(60, 0.86, In), k(69, 1.08, Out), k(75, 0.86, In), k(84, 1.08, Out), k(90, 0.86, In), k(99, 1.08, Out), k(105, 0.86, In)],
    dip: &[k(0, 14.0, Linear), k(9, 0.0, Out), k(15, 14.0, In), k(24, 0.0, Out), k(30, 14.0, In), k(39, 0.0, Out), k(45, 14.0, In), k(54, 0.0, Out), k(60, 14.0, In), k(69, 0.0, Out), k(75, 14.0, In), k(84, 0.0, Out), k(90, 14.0, In), k(99, 0.0, Out), k(105, 14.0, In)],
    reach: &[k(0, 0.6, Linear), k(6, 1.0, Out), k(105, 1.0, Linear)],
    reach_pitch: 50.0,
    blade_yaw: &[k(0, 0.0, Linear)],
    blade_pitch: &[k(0, -20.0, Linear), k(9, 120.0, Out), k(15, -20.0, In), k(24, 120.0, Out), k(30, -20.0, In), k(39, 120.0, Out), k(45, -20.0, In), k(54, 120.0, Out), k(60, -20.0, In), k(69, 120.0, Out), k(75, -20.0, In), k(84, 120.0, Out), k(90, -20.0, In), k(99, 120.0, Out), k(105, -20.0, In), k(105, -20.0, In)],
    blade_held: (0, 105),
    weapon_scale: &[k(0, 1.0, Linear), k(8, 1.6, Out), k(105, 1.6, Linear)],
    cancels: &[CHANNEL_CUT],
    sounds: &[(0, SWISH, 0.3), (15, SWISH, 0.3), (30, SWISH, 0.3), (45, SWISH, 0.3), (60, SWISH, 0.3), (75, SWISH, 0.3), (90, SWISH, 0.3)],
    locked: (0, 105),
    invulnerable: (0, 105),
    ..BASE
};

/// Chain Chomp: Cyclone of Chaos. Mario spinning without stopping, the Chomp flung out to the
/// side on its chain, snapping.
const CYCLONE_OF_CHAOS: Move = Move {
    name: "Cyclone of Chaos",
    len: 105,
    clips: &[still(0, FIRST_PUNCH)],
    turn: &[k(0, 30.0, Linear), k(105, 30.0, Linear)],
    pitch: &[k(0, 0.0, Linear), k(8, 6.0, Out), k(105, 6.0, Linear)],
    squash: &[k(0, 1.0, Linear), k(8, 0.94, Out), k(24, 1.05, InOut), k(48, 0.94, InOut), k(72, 1.05, InOut), k(96, 0.94, InOut), k(105, 1.0, InOut)],
    reach: &[k(0, 0.3, Linear), k(8, 0.9, Out), k(105, 0.9, Linear)],
    reach_pitch: 10.0,
    blade_yaw: &[k(0, 90.0, Linear)],
    blade_pitch: &[k(0, 0.0, Linear)],
    blade_held: (0, 105),
    out: &[k(0, 140.0, Linear), k(10, 280.0, Out), k(105, 280.0, Linear)],
    up: &[k(0, 30.0, Linear), k(10, 60.0, Out), k(105, 60.0, Linear)],
    bite: &[k(0, 1.0, InOut), k(8, 0.0, InOut), k(16, 1.0, InOut), k(24, 0.0, InOut), k(32, 1.0, InOut), k(40, 0.0, InOut), k(48, 1.0, InOut), k(56, 0.0, InOut), k(64, 1.0, InOut), k(72, 0.0, InOut), k(80, 1.0, InOut), k(88, 0.0, InOut), k(96, 1.0, InOut), k(104, 0.0, InOut), k(105, 0.0, InOut)],
    cancels: &[CHANNEL_CUT],
    sounds: &[(0, SWISH, 0.3), (15, SWISH, 0.3), (30, SWISH, 0.3), (45, SWISH, 0.3), (60, SWISH, 0.3), (75, SWISH, 0.3), (90, SWISH, 0.3)],
    locked: (0, 105),
    invulnerable: (0, 105),
    ..BASE
};

/// Boomerang: Toxic Tempest. Mario turning slowly on the spot, both arms out as the boomerangs'
/// storm builds.
const TOXIC_TEMPEST: Move = Move {
    name: "Toxic Tempest",
    len: 105,
    clips: &[still(0, FIRST_PUNCH_FAST)],
    turn: &[k(0, 15.0, Linear), k(105, 15.0, Linear)],
    pitch: &[k(0, 0.0, Linear), k(8, 4.0, Out), k(105, 4.0, Linear)],
    squash: &[k(0, 1.0, Linear), k(8, 0.94, Out), k(26, 1.05, InOut), k(52, 0.94, InOut), k(78, 1.05, InOut), k(105, 1.0, InOut)],
    dip: &[k(0, 0.0, Linear), k(8, 5.0, Out), k(105, 5.0, Linear)],
    reach: &[k(0, 0.4, Linear), k(8, 1.0, Out), k(105, 1.0, Linear)],
    reach_pitch: 0.0,
    cancels: &[CHANNEL_CUT],
    sounds: &[(0, SWISH, 0.25), (20, SWISH, 0.25), (40, SWISH, 0.25), (60, SWISH, 0.25), (80, SWISH, 0.25), (100, SWISH, 0.25)],
    locked: (0, 105),
    invulnerable: (0, 105),
    ..BASE
};

// ---- the Specials' releases (their end: specials.rs RELEASE_AT is each one's impact) -----------
// Untouchable throughout, cut only once it's down (a dash or a jump).

const fn release_cut(from: u16) -> Cancel {
    Cancel { into: DASH | JUMP, from, on_hit: from }
}

/// Fists: Inferno Nova's dive. From the air, fists first into the ground (impact at 5).
const NOVA_DIVE: Move = Move {
    name: "Inferno Nova (release)",
    len: 30,
    clips: &[clip(0, GROUND_POUND), clip(6, GENERAL_LAND)],
    vel_y: &[(0, -45.0)],
    pitch: &[k(0, -10.0, Linear), k(4, 28.0, In), k(12, 10.0, Out), k(26, 0.0, InOut)],
    squash: &[k(0, 1.0, Linear), k(4, 1.22, In), k(6, 0.7, Out), k(16, 1.0, InOut)],
    dip: &[k(0, 0.0, Linear), k(5, 18.0, In), k(22, 0.0, InOut)],
    reach: &[k(0, 1.0, Linear), k(8, 1.0, Linear), k(24, 0.2, InOut)],
    reach_pitch: -55.0,
    cancels: &[release_cut(22)],
    sounds: &[(0, WAH, 0.0), (5, HEAVY_LANDING, 0.6)],
    fx: &[(5, FX_SLAM)],
    locked: (0, 22),
    invulnerable: (0, 30),
    ..BASE
};

/// Sword: Storm Crown's judgement. The blade up in the storm, then down in one cut to the ground as
/// he drops with it (the cut lands at 8, the sky's bolt on him).
const CROWN_CUT: Move = Move {
    name: "Storm Crown (release)",
    len: 32,
    clips: &[still(0, FIRST_PUNCH), clip(7, SECOND_PUNCH), clip(12, GENERAL_LAND)],
    vel_y: &[(4, -40.0)],
    pitch: &[k(0, -6.0, Linear), k(5, -14.0, Out), k(9, 26.0, In), k(20, 8.0, Out), k(30, 0.0, InOut)],
    squash: &[k(0, 1.06, Linear), k(5, 1.16, Out), k(9, 0.78, In), k(20, 1.0, InOut)],
    dip: &[k(0, 0.0, Linear), k(9, 16.0, In), k(26, 0.0, InOut)],
    reach: &[k(0, 1.0, Linear), k(26, 1.0, Linear), k(31, 0.4, InOut)],
    reach_pitch: 40.0,
    blade_yaw: &[k(0, 0.0, Linear)],
    blade_pitch: &[k(0, 92.0, Linear), k(5, 112.0, Out), k(9, -35.0, In), k(24, -35.0, Linear), k(31, -15.0, InOut)],
    blade_held: (0, 32),
    cancels: &[release_cut(24)],
    sounds: &[(0, HOO, 0.0), (6, SWING_HEAVY, 0.55), (8, THUNDER, 0.3)],
    fx: &[(8, FX_ZAP)],
    locked: (0, 24),
    invulnerable: (0, 32),
    ..BASE
};

/// Hammer: Glacial Quake's last blow. A hop with the hammer grown huge, hauled overhead and brought
/// down with everything (slam at 13).
const QUAKE_SLAM: Move = Move {
    name: "Glacial Quake (release)",
    len: 36,
    clips: &[still(0, FIRST_PUNCH), clip(9, SECOND_PUNCH), clip(14, GENERAL_LAND)],
    vel_y: &[(2, 18.0)],
    pitch: &[k(0, 0.0, Linear), k(9, -12.0, Out), k(13, 26.0, In), k(28, 0.0, InOut)],
    squash: &[k(0, 0.9, Linear), k(3, 1.12, Out), k(9, 1.1, Linear), k(13, 0.78, In), k(24, 1.0, InOut)],
    dip: &[k(0, 10.0, Linear), k(3, 0.0, Out), k(13, 18.0, In), k(30, 0.0, InOut)],
    reach: &[k(0, 1.0, Linear), k(30, 1.0, Linear), k(35, 0.5, InOut)],
    reach_pitch: 50.0,
    blade_yaw: &[k(0, 0.0, Linear)],
    blade_pitch: &[k(0, -20.0, Linear), k(9, 150.0, Out), k(13, -45.0, In), k(30, -40.0, Linear), k(35, 20.0, InOut)],
    blade_held: (0, 36),
    weapon_scale: &[k(0, 1.6, Linear), k(8, 2.5, Out), k(28, 2.5, Linear), k(35, 1.0, InOut)],
    cancels: &[release_cut(28)],
    sounds: &[(0, WAH, 0.0), (9, SWISH, 0.5), (13, HEAVY_LANDING, 0.6)],
    fx: &[(13, FX_QUAKE)],
    locked: (0, 28),
    invulnerable: (0, 36),
    ..BASE
};

/// Chain Chomp: Cyclone of Chaos's crash. A last whirl swinging it high, then the Chomp hurled
/// down in front of him (the crash at 14).
const CYCLONE_CRASH: Move = Move {
    name: "Cyclone of Chaos (release)",
    len: 34,
    clips: &[still(0, FIRST_PUNCH), clip(12, HEAVY_THROW), clip(22, GENERAL_LAND)],
    turn: &[k(0, 40.0, Linear), k(10, 40.0, Linear), k(12, 0.0, Out)],
    pitch: &[k(0, 6.0, Linear), k(10, -12.0, Out), k(14, 22.0, In), k(28, 0.0, InOut)],
    squash: &[k(0, 1.0, Linear), k(10, 1.1, Out), k(14, 0.84, In), k(24, 1.0, InOut)],
    dip: &[k(0, 0.0, Linear), k(14, 12.0, In), k(28, 0.0, InOut)],
    reach: &[k(0, 0.9, Linear), k(28, 1.0, Linear), k(33, 0.4, InOut)],
    reach_pitch: 60.0,
    blade_yaw: &[k(0, 90.0, Linear), k(10, 90.0, Linear), k(14, 0.0, Out)],
    blade_pitch: &[k(0, 0.0, Linear)],
    blade_held: (0, 34),
    out: &[k(0, 280.0, Linear), k(10, 320.0, Out), k(14, 520.0, Out), k(26, 520.0, Linear), k(33, 150.0, InOut)],
    up: &[k(0, 60.0, Linear), k(8, 280.0, Out), k(14, 0.0, In), k(26, 0.0, Linear), k(33, 60.0, InOut)],
    bite: &[k(0, 1.0, Linear), k(12, 1.0, Linear), k(14, 0.0, In), k(30, 0.2, InOut)],
    cancels: &[release_cut(26)],
    sounds: &[(0, HOO, 0.0), (6, CHOMP_BITE, 0.4), (12, SWISH, 0.5), (14, HEAVY_LANDING, 0.6)],
    fx: &[(14, FX_SLAM)],
    locked: (0, 26),
    invulnerable: (0, 34),
    ..BASE
};

/// Boomerang: Toxic Tempest's burst. Curled in, then flung open, arms wide, popping up off the
/// ground as the storm breaks (at 5).
const TEMPEST_BURST: Move = Move {
    name: "Toxic Tempest (release)",
    len: 28,
    clips: &[still(0, FIRST_PUNCH_FAST), clip(4, SECOND_PUNCH_FAST), clip(16, GENERAL_LAND)],
    turn: &[k(0, 40.0, Linear), k(8, 0.0, Out)],
    vel_y: &[(4, 20.0)],
    pitch: &[k(0, 10.0, Linear), k(4, -16.0, Out), k(18, 0.0, InOut)],
    squash: &[k(0, 0.82, Linear), k(4, 1.22, Out), k(12, 1.0, InOut)],
    dip: &[k(0, 12.0, Linear), k(4, 0.0, Out)],
    reach: &[k(0, 0.2, Linear), k(4, 1.0, Out), k(20, 1.0, Linear), k(27, 0.3, InOut)],
    reach_pitch: 35.0,
    cancels: &[release_cut(20)],
    sounds: &[(0, UH, 0.0), (4, YAH, 0.0), (5, SWISH, 0.5)],
    fx: &[(5, FX_BANG)],
    locked: (0, 20),
    invulnerable: (0, 28),
    ..BASE
};

/// Fists, sword, hammer, Chain Chomp, boomerang.
pub const RELEASES: [Move; 5] = [NOVA_DIVE, CROWN_CUT, QUAKE_SLAM, CYCLONE_CRASH, TEMPEST_BURST];

/// Fists, sword, hammer, Chain Chomp, boomerang.
pub const SPECIALS: [Move; 5] = [INFERNO_NOVA, STORM_CROWN, GLACIAL_QUAKE, CYCLONE_OF_CHAOS, TOXIC_TEMPEST];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_strikes_are_quick_and_cancel_into_the_string() {
        for m in STRIKES {
            assert!((18..=30).contains(&m.len), "{}", m.name);
            assert!(m.windows.first().is_some_and(|w| w.from <= 8), "{}", m.name);
            assert!(m.cancels.iter().any(|c| c.into & NEXT != 0 && c.from.min(c.on_hit) <= 14), "{}", m.name);
        }
    }

    #[test]
    fn the_releases_land_where_specials_burst_and_stay_untouchable() {
        // (specials.rs RELEASE_AT: the ticks their impacts land on)
        for (m, at) in RELEASES.iter().zip([5u16, 8, 13, 14, 5]) {
            assert!(m.windows.is_empty(), "{}", m.name);
            assert_eq!(m.invulnerable, (0, m.len), "{}", m.name);
            assert!(at + 6 < m.len && m.locked.1 > at, "{}", m.name);
            assert!(m.fx.iter().any(|f| f.0 == at), "{}", m.name);
        }
    }

    #[test]
    fn the_specials_only_hold_a_pose() {
        for m in SPECIALS {
            assert_eq!(m.len, 105);
            assert!(m.windows.is_empty() && m.approach.is_none(), "{}", m.name);
            assert_eq!((m.locked, m.invulnerable), ((0, 105), (0, 105)), "{}", m.name);
        }
    }
}
