//! Mario's extra moves on the pad: B dashes (a quick lunge where the stick points, out of harm's
//! way, libsm64's ACT_ER_DASH and ACT_ER_AIR_DASH) and Y does a special move that depends on
//! what he's doing:
//! - standing or walking: SM64's breakdance sweep, hitting all around him
//! - running: a slide kick, closing in
//! - right after a punch (X, the combo): a ground pound slam, its shockwave hits everyone around
//! - in the air: a twirl that lifts him a little and hits all around (once per jump)
//! And X's combo has a second form (Devil May Cry's pause combo): punch, punch, let the second
//! punch end, then X again within a beat: a rush of two quick jabs and a flying kick that hit
//! harder (libsm64's ACT_ER_RUSH).
//!
//! The combos (libsm64's er_moves.c), the reward for a longer string of buttons:
//! - X, X, Y: the super jump punch (Super Smash Bros.), and X in it: the meteor dive
//! - X, X, Y also lifts small enemies (juggle.rs): X in the air goes on with an air string, Y ends
//!   it with the meteor dive (Devil May Cry's launcher, air rave and helm breaker)
//! - Y, X (X in the sweep): the Fire Palm (Smash Bros.' forward smash)
//! - B, Y (Y in the dash): the Koopa shell, rolling into everyone
//! - X past the combo's kick: the string goes on, a spinning backfist, two kicks, a whirlwind kick
//! L1 takes the next weapon (weapons.rs; held, back to the fists), and changes it all:
//! - the hammer (hammer.rs): X swings it (two side swings and an overhead smash), Y slams it (held:
//!   charged, in the air: the plunge), X, Y the launcher, X, X, Y the Donkey Kong flurry and Y, X
//!   (X after the slam) the Golf Swing. Its X string is five swings long.
//! - the boomerang (boomerang.rs): X throws one (three in the air at once at most), Y three in a
//!   fan, held the big one, X, X, Y the launcher; in the air X and Y throw too, each holding him up
//! - the Chain Chomp (chomp.rs): X lashes, sweeps, crashes it down; Y the cyclone, X, Y the bite
//!   that tosses them up; in the air X swings it round him, Y crashes down with it
//! Mixing them (Devil May Cry's weapon switching, God of War's): L1 in the middle of a string, or
//! right after a blow, switches on the spot and opens with the new weapon's swap strike, the string
//! going on: the hammer's overhead smash, the Chomp's wide sweep, the boomerangs' fan, the fists'
//! rush; in the air its air blow (a couple a jump, more with an enemy up there).

use crate::sm64;

pub const ACT_ER_DASH: u32 = 0x0002_047B;
pub const ACT_ER_AIR_DASH: u32 = 0x0002_08B9;
const ACT_ER_RUSH: u32 = 0x0080_038A;
const ACT_ER_UPPERCUT: u32 = 0x0080_08BA;
const ACT_ER_METEOR: u32 = 0x0080_08BB;
const ACT_ER_HAMMER_AIR: u32 = 0x0080_08BC;
const ACT_ER_HAMMER: u32 = 0x0080_038B;
const ACT_ER_HAMMER_SLAM: u32 = 0x0080_038C;
const ACT_ER_HAMMER_FLURRY: u32 = 0x0080_038D;
const ACT_ER_HAMMER_GOLF: u32 = 0x0080_038E;
const ACT_ER_FIRE_PALM: u32 = 0x0080_038F;
const ACT_ER_METEOR_LAND: u32 = 0x0080_0393;
const ACT_ER_CHAIN: u32 = 0x0080_0394;
const ACT_ER_SHELL: u32 = 0x0080_0395;
const ACT_ER_HAMMER_LAUNCH: u32 = 0x0080_0396;
const ACT_ER_AIR_COMBO: u32 = 0x0080_08BF;
pub const ACT_ER_THROW: u32 = 0x0080_0397;
const ACT_ER_CHOMP: u32 = 0x0080_0398;
const ACT_ER_CHOMP_SPIN: u32 = 0x0080_0399;
pub const ACT_ER_AIR_THROW: u32 = 0x0080_0890;
/// the boomerang's glide (er_moves.c, glide.rs): in the air, no blows of its own
pub const ACT_ER_GLIDE: u32 = 0x0000_089F;
const ACT_ER_CHOMP_AIR: u32 = 0x0080_0891;
/// the throws (er_moves.c ER_THROW_*): the boomerang's, then the fireball's by charge level
pub const THROW_STORM: u32 = 1;
pub const THROW_UPPER: u32 = 2;
pub const THROW_BIG: u32 = 3;
pub const THROW_FIRE: u32 = 4;
/// the hook's (hook.rs), and the pull along its line to what it caught
pub const THROW_HOOK: u32 = 8;
/// the trap kit's (traps.rs): a banana tossed, a shell kicked, a Bob-omb lobbed, a spring set down
pub const THROW_BANANA: u32 = 9;
pub const THROW_SHELL: u32 = 10;
pub const THROW_BOMB: u32 = 11;
pub const THROW_SPRING: u32 = 12;
pub const ACT_ER_ZIP: u32 = 0x0080_0892;
/// timing (timing.rs): the Mikiri stomp, the dash strike
pub const ACT_ER_MIKIRI: u32 = 0x0082_0893;
pub const ACT_ER_BONK: u32 = 0x0080_039A;
/// the dash's slide to a stop with the stick at rest (not invulnerable)
pub const ACT_ER_DASH_END: u32 = 0x0000_047D;
/// the hook's (hook.rs): the home run, the kick off the rope (colossus.rs) or the line (odm.rs)
pub const ACT_ER_HOME_RUN: u32 = 0x0080_039B;
pub const ACT_ER_SWING_KICK: u32 = 0x0080_0896;
/// forward + Y: the leap at an enemy into the weapon's dive (er_moves.c act_er_leap)
const ACT_ER_LEAP: u32 = 0x0080_0897;
/// X + A together: the weapon's rising blow, up into the air with whoever it catches (er_moves.c
/// act_er_rise)
pub const ACT_ER_RISE: u32 = 0x0080_089D;
/// the combos' moves
const COMBO_ACTIONS: [u32; 26] = [
    ACT_ER_UPPERCUT, ACT_ER_METEOR, ACT_ER_HAMMER_AIR, ACT_ER_HAMMER, ACT_ER_HAMMER_SLAM, ACT_ER_HAMMER_FLURRY, ACT_ER_HAMMER_GOLF,
    ACT_ER_FIRE_PALM, ACT_ER_METEOR_LAND, ACT_ER_CHAIN, ACT_ER_SHELL, ACT_ER_AIR_COMBO, ACT_ER_HAMMER_LAUNCH, ACT_ER_THROW, ACT_ER_CHOMP,
    ACT_ER_CHOMP_SPIN, ACT_ER_AIR_THROW, ACT_ER_CHOMP_AIR, ACT_ER_MIKIRI, ACT_ER_BONK, ACT_ER_HOME_RUN,
    ACT_ER_SWING_KICK, ACT_ER_LEAP, ACT_ER_RISE, crate::roll::ACT_ER_ROLL, crate::roll::ACT_ER_WALL_STRIKE,
];
/// L1 held this long (ticks): no weapon switch on letting it go (Part 16: the guard is what holding
/// means now; it was back to the fists)
const L1_HOLD: u32 = 12;
/// a switch this soon (ticks) after a blow is a swap strike; at most one this often; in the air at
/// most this many a jump (more with an enemy up there)
const SWAP_AFTER: u32 = 14;
const SWAP_COOLDOWN: u32 = 15;
const AIR_SWAPS: u32 = 2;
const AIR_SWAPS_JUGGLE: u32 = 4;
/// swap strikes in one string at most (each staggers: back to back they'd stunlock); the string is
/// over after this many ticks without a blow
const STRING_SWAPS: u32 = 2;
const STRING_OVER: u32 = 30;
/// the weapons' own moves: in the middle of one, L1 switches with a swap strike, or waits for it to
/// end (the move would go on with the wrong weapon in hand); the air string isn't one: it goes on
/// with whatever is in hand (er_moves.c er_air_attack)
/// One of the hammer's own actions (er_moves.c): its blows play at the momentum's pace (lib.rs).
pub fn hammer_action(action: u32) -> bool {
    matches!(action, ACT_ER_HAMMER | ACT_ER_HAMMER_SLAM | ACT_ER_HAMMER_FLURRY | ACT_ER_HAMMER_GOLF | ACT_ER_HAMMER_LAUNCH | ACT_ER_HAMMER_AIR)
}

const WEAPON_ACTIONS: [u32; 11] = [
    ACT_ER_HAMMER, ACT_ER_HAMMER_SLAM, ACT_ER_HAMMER_FLURRY, ACT_ER_HAMMER_GOLF, ACT_ER_HAMMER_LAUNCH, ACT_ER_HAMMER_AIR, ACT_ER_THROW, ACT_ER_AIR_THROW,
    ACT_ER_CHOMP, ACT_ER_CHOMP_SPIN, ACT_ER_CHOMP_AIR,
];
/// a switch that waited for a weapon's move to end is dropped after this many ticks
const PENDING_TICKS: u32 = 45;
pub const ACT_IDLE: u32 = 0x0C40_0201;
const ACT_WALKING: u32 = 0x0400_0440;
/// (SM64's, soft: the charge beginning, a level of it reached)
const SOUND_CHARGE_BEGIN: i32 = 0x305C_0081;
const SOUND_CHARGE_UP: i32 = 0x3016_0091;
/// SM64's first punch (a string's first blow): its wind-up and its follow-through
const ANIM_FIRST_PUNCH: i32 = 0x67;
const ANIM_FIRST_PUNCH_FAST: i32 = 0x69;
/// SM64's breakdance (the sweep)
const ANIM_BREAKDANCE: i32 = 0x71;
/// X this soon (ticks) after the sweep or the hammer's slam ended: the Fire Palm, the Golf Swing;
/// Y this soon after a string of punches or swings (plus Y's own wait): the super jump punch, the
/// flurry
const COMBO_WINDOW: u32 = 12;
/// an X pressed early for Y, X (during Y's wait, the sweep, the slam's wind-up) still counts this
/// long (ticks)
const X_BUFFER: u32 = 24;
/// the slam's blow, on its timer (er_moves.c ER_SLAM_IMPACT)
const SLAM_IMPACT: i32 = 13;
/// X and A this close together (ticks): the rising blow, not SM64's jump kick
const CHORD: u32 = 2;
/// a Y kept through a hammer string's locked swings this long at most (ticks: a queued swing
/// begins before the last one frees him, so the lock can last two swings)
const Y_BUFFER: u32 = 60;
const ACT_JUMP: u32 = 0x0300_0880;
const ACT_PUNCHING: u32 = 0x0080_0380;
const ACT_MOVE_PUNCHING: u32 = 0x0080_0457;
const ACT_SLIDE_KICK: u32 = 0x0180_08AA;
const ACT_GROUND_POUND: u32 = 0x0080_08A9;
const ACT_TWIRLING: u32 = 0x1080_08A4;
pub const ACT_FREEFALL: u32 = 0x0100_088C;
const ACT_DOUBLE_JUMP: u32 = 0x0300_0881;
const ACT_TRIPLE_JUMP: u32 = 0x0100_0882;
const ACT_SIDE_FLIP: u32 = 0x0100_0887;
/// SM64's punch sequence step for the breakdance sweep (crouch sliding + B)
const BREAKDANCE: u32 = 9;
/// SM64's animation: the combo's kick
const ANIM_GROUND_KICK: i32 = 0x66;
/// A press too soon in a scripted move is kept this long (ticks) for when it can cut it.
const SCRIPT_BUFFER: u32 = 12;

/// A press kept (`buffer`: its button and tick) is still wanted at `tick`.
fn still_held(buffer: Option<(u8, u32)>, tick: u32) -> Option<(u8, u32)> {
    buffer.filter(|(_, at)| tick.wrapping_sub(*at) <= SCRIPT_BUFFER)
}
/// the pause combo: the third X this long (ticks) after the second, a beat instead of a quick
/// press (it used to count from the second punch's end, a timing hard to find)
const PAUSE_MIN: u32 = 10;
const PAUSE_MAX: u32 = 36;
/// a string's X presses keep counting this long after it ended (beyond the combo window)
const CHAIN_GRACE: u32 = 4;

const ACT_FLAG_STATIONARY: u32 = 0x200;
const ACT_FLAG_MOVING: u32 = 0x400;
const ACT_FLAG_AIR: u32 = 0x800;
const ACT_FLAG_INVULNERABLE: u32 = 0x0002_0000;
/// swimming, on a pole, hanging, intangible: no moves there
const ACT_NO_MOVES: u32 = 0x2000 | 0x0010_0000 | 0x0020_0000 | 0x1000;
const ACT_GROUP_MASK: u32 = 0x1C0;
const ACT_GROUP_CUTSCENE: u32 = 0x100;

/// air dashes in a jump at most (one, more in an air combo)
const AIR_DASHES: u32 = 3;
/// ticks between two of Mega Mario's slams
const MEGA_SLAM_COOLDOWN: u32 = 75;
/// ticks between two dashes
const DASH_COOLDOWN: u32 = 12;
/// the Chomp's slams this far apart (ticks): its flight and a breath
const SLAM_COOLDOWN: u32 = 14;
/// the stick this far toward or away from where he faces (cos) is "forward" / "back"; the back +
/// X launcher only from about standing (a run turning round shouldn't launch)
const LEAN: f32 = 0.6;
const LEAN_SLOW: f32 = 14.0;
/// the freeflow: a blow at most this long ago (ticks) and B is a leap to the next enemy
const FLOW_AFTER: u32 = 24;
/// the dash's follow-ups (X the dash strike, Y the launcher, RB the element strike): from this many
/// ticks into it (its first ticks are the dodge) to this many after it
const POST_FROM: u32 = 3;
const POST_AFTER: u32 = 10;
/// X this soon (ticks) after the dash ended: the dash strike, at most this often (as er_moves.c's
/// ER_BONK_EVERY)
const BONK_AFTER: u32 = 4;
const BONK_EVERY: u32 = 36;
/// running speed from which Y slide kicks
const RUN_SPEED: f32 = 24.0;
/// the twirl's upward pop, and how long it lasts before he just falls (ticks)
const TWIRL_POP: f32 = 30.0;
const TWIRL_TICKS: u32 = 24;

/// What a combo's move hits on a tick (libsm64's er_moves.c ErHit), measured by combat.rs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hit {
    Hammer,
    HammerSmash,
    SmashWave,
    Quake,
    Flurry,
    FlurryEnd,
    GolfDrag,
    Golf,
    HammerAir,
    Uppercut,
    UppercutTop,
    Meteor,
    MeteorLand,
    Palm,
    PalmBurst,
    Chain,
    ChainEnd,
    Shell,
    Air,
    Launch,
    Chomp,
    ChompSpin,
    ChompEnd,
    ChompAir,
    ChompLaunch,
    Mikiri,
    Bonk,
    Rock,
    RockSlam,
    HomeRun,
    SwingKick,
    HammerWide,
    QuakeBig,
    Titan,
    Pound,
    Rise,
    HammerRise,
    /// L2's roll (roll.rs): rolling into them, the tackle out of it, the wall kick strike
    Roll,
    Tackle,
    WallKick,
}

impl Hit {
    pub fn from(v: i32) -> Option<Hit> {
        use Hit::*;
        [
            Hammer, HammerSmash, SmashWave, Quake, Flurry, FlurryEnd, GolfDrag, Golf, HammerAir, Uppercut, UppercutTop, Meteor, MeteorLand, Palm, PalmBurst, Chain,
            ChainEnd, Shell, Air, Launch, Chomp, ChompSpin, ChompEnd, ChompAir, ChompLaunch, Mikiri, Bonk, Rock, RockSlam, HomeRun, SwingKick,
            HammerWide, QuakeBig, Titan, Pound, Rise, HammerRise, Roll, Tackle, WallKick,
        ]
            .get((v as usize).wrapping_sub(1))
            .copied()
    }
}

/// What a combo's move shows on a tick (er_moves.c ER_FX_*, impact.rs)
pub const FX_GROUND: u32 = 0x01;
pub const FX_QUAKE: u32 = 0x02;
pub const FX_GIANT: u32 = 0x04;
pub const FX_METEOR: u32 = 0x08;
pub const FX_SPIN: u32 = 0x10;
pub const FX_LAUNCH: u32 = 0x20;
pub const FX_BANG: u32 = 0x40;
pub const FX_GROW: u32 = 0x80;
pub const FX_CHARGE: u32 = 0x100;
/// a heavy hammer blow into the ground: a ring, dust, rubble
pub const FX_SLAM: u32 = 0x400;

/// The fists' string at step `step` (1 the first punch): SM64's punches and kick (its punch
/// sequence's actionArg: 0 the first punch, 3 the second, 6 the kick), then the long string.
fn fists_step(step: u32) -> Option<Request> {
    Some(match step {
        0 | 1 => Request::Action(ACT_PUNCHING, 0),
        2 => Request::Action(ACT_PUNCHING, 3),
        3 => Request::Action(ACT_PUNCHING, 6),
        _ => Request::Action(ACT_ER_CHAIN, 0),
    })
}

/// er_moves.c's hammer swings and Chomp blows in a string (their actionArg: the last is the
/// string's end, it goes on there)
const HAMMER_SWINGS: u32 = 3;
const CHOMP_BLOWS: u32 = 3;

/// The Dodge Offset's blow (Bayonetta's): `done` blows of the weapon's string so far, its next one
/// (`rangs`: a boomerang in hand to throw).
pub fn offset_step(weapon: u8, done: u32, rangs: bool) -> Option<Request> {
    use crate::weapons::{CHOMP, FISTS, HAMMER, RANG, SWORD};
    match weapon {
        FISTS => fists_step(done + 1),
        HAMMER => Some(Request::Action(ACT_ER_HAMMER, done.min(HAMMER_SWINGS - 1))),
        CHOMP => Some(Request::Action(ACT_ER_CHOMP, done.min(CHOMP_BLOWS - 1))),
        SWORD => {
            // (its four: past the finisher it starts over)
            let step = if done <= (crate::script::SW_S4 - crate::script::SW_S1) as u32 { done as u16 } else { 0 };
            Some(Request::Script { id: crate::script::SW_S1 + step, air: false, yaw: None })
        }
        RANG if rangs => Some(Request::Action(ACT_ER_THROW, 0)),
        _ => None,
    }
}

/// One of the combos' moves (combat.rs leaves their hits to `Hit`).
pub fn combo(action: u32) -> bool {
    COMBO_ACTIONS.contains(&action)
}

/// The meteor dive and the Koopa shell leave a streak like the dash's (impact.rs).
pub fn streaking(action: u32) -> bool {
    action == ACT_ER_METEOR || action == ACT_ER_SHELL
}

/// What to do to Mario before the next SM64 tick (in the worker, lib.rs).
#[derive(Clone, Copy, Debug)]
pub enum Request {
    Action(u32, u32),
    /// the twirl: the action and an upward pop (keeping his horizontal speed)
    Twirl([f32; 3]),
    /// the Mikiri (timing.rs): onto this head (SM64 units); whether it starts now or only moves
    Mikiri([f32; 3], bool),
    /// a bounce off something (the Bros. Jump off the partner's head): a double jump at this
    /// velocity (SM64 units per tick)
    Bounce([f32; 3]),
    /// off the spring (traps.rs): a triple jump's flip at this velocity
    Spring([f32; 3]),
    /// the Bros. Attack's leap (brosattack.rs): a triple jump's flip (a side flip with the wing cap
    /// on: no flying off; neither cuts its rise short when A isn't held) this fast up and forward
    /// (SM64 units per tick), facing `yaw` (SM64's radians)
    Leap { up: f32, forward: f32, yaw: f32, flip: bool },
    /// the freeflow: a leap to (x, y, z) (SM64 units), just off another enemy's body, popping up in
    /// front of it (er_moves.c's zip, as the hook's)
    Flow([f32; 3]),
    /// a scripted move (script.rs MOVES), on the ground or in the air, turned to `yaw` (SM64's
    /// radians: the enemy the stick was read against) as it starts
    Script { id: u16, air: bool, yaw: Option<f32> },
    /// the Star Sword's B (starstep.rs): the short step, or the air Trick; lib.rs decides what it
    /// comes to (a parry, the Phantom Cut, a blink) and otherwise it is the dash
    StarStep { air: bool },
    /// the Chain Chomp's B (chompslam.rs): lib.rs picks the enemy and what comes of it (a slam, a
    /// yank, the harpoon) and otherwise it is the dash
    Slam { air: bool },
    /// the boomerang's glide (er_moves.c's ACT_ER_GLIDE; the tick's speeds are glide_params')
    Glide,
}

impl Request {
    /// Worker thread.
    pub fn apply(self, id: i32) {
        unsafe {
            match self {
                Request::Action(action, arg) => sm64::sm64_set_mario_action_arg(id, action, arg),
                Request::Twirl(v) => {
                    sm64::sm64_set_mario_action(id, ACT_TWIRLING);
                    sm64::sm64_set_mario_velocity(id, v[0], if crate::mega::active() { TWIRL_POP * 0.62 } else { TWIRL_POP }, v[2]);
                }
                Request::Mikiri([x, y, z], start) => sm64::sm64_er_mikiri(id, x, y, z, start as i32),
                Request::Bounce(v) => {
                    sm64::sm64_set_mario_action(id, ACT_DOUBLE_JUMP);
                    sm64::sm64_set_mario_velocity(id, v[0], v[1], v[2]);
                }
                Request::Flow([x, y, z]) => sm64::sm64_er_zip(id, x, y, z, 0, 1),
                Request::Slam { .. } => {}
                Request::Glide => sm64::sm64_set_mario_action(id, ACT_ER_GLIDE),
                Request::StarStep { air } => sm64::sm64_set_mario_action_arg(id, if air { ACT_ER_AIR_DASH } else { ACT_ER_DASH }, if air { 0 } else { crate::starstep::STEP_ARG }),
                Request::Script { id: move_id, air, yaw } => {
                    sm64::sm64_set_mario_action_arg(id, if air { crate::script::ACT_ER_SCRIPT_AIR } else { crate::script::ACT_ER_SCRIPT }, move_id as u32);
                    if let Some(yaw) = yaw {
                        sm64::sm64_set_mario_faceangle(id, yaw);
                    }
                }
                Request::Spring(v) => {
                    sm64::sm64_set_mario_action(id, ACT_TRIPLE_JUMP);
                    sm64::sm64_set_mario_velocity(id, v[0], v[1], v[2]);
                }
                Request::Leap { up, forward, yaw, flip } => {
                    sm64::sm64_set_mario_action(id, if flip { ACT_TRIPLE_JUMP } else { ACT_SIDE_FLIP });
                    sm64::sm64_set_mario_faceangle(id, yaw);
                    sm64::sm64_set_mario_forward_velocity(id, forward);
                    sm64::sm64_set_mario_velocity(id, forward * yaw.sin(), up, forward * yaw.cos());
                }
            }
        }
    }
}

pub struct Moves {
    b_held: bool,
    y_held: bool,
    x_held: bool,
    /// in the combo's kick, and when it last ended (X then: the string goes on)
    in_kick: bool,
    kick_end: Option<u32>,
    /// the second X of a string (the pause combo counts from it), the dash, the air string
    x2_at: Option<u32>,
    dash_seen: Option<u32>,
    air_seen: Option<u32>,
    dash_ready: u32,
    /// used up in this jump (back once he's on the ground; with an enemy up there an air blow
    /// gives the air dash back, a few times a jump: dash in between blows)
    air_dashed: bool,
    air_dashes: u32,
    /// Star Tricks (the sword's air B) this airtime
    star_tricks: u8,
    air_spun: bool,
    twirl_since: Option<u32>,
    /// L1 went down at this tick (None: up), and it's been held past a tap
    lb_since: Option<u32>,
    lb_long: bool,
    /// Part 16: the guard is L1's (raised as it went down), L1 is down now, and L1 was used for
    /// something else while held (a Weapon Art: no switch on letting go)
    lb_guard: bool,
    lb_down: bool,
    lb_used: bool,
    /// the RB element strike was used in this string (once a string)
    strike_used: bool,
    /// out of a dash (B's, the Star Step, the heavy roll, L2's roll): when it began and was last
    /// seen, and whether its follow-up (X, Y or RB) was used
    post_start: Option<u32>,
    post_seen: Option<u32>,
    post_used: bool,
    /// the weapon in hand (weapons.rs)
    pub weapon: u8,
    /// in the sweep, and when it (and the hammer's slam) last ended
    in_sweep: bool,
    sweep_end: Option<u32>,
    slam_end: Option<u32>,
    /// X presses in the current string of punches or swings, and when it was last going
    x_chain: u32,
    chain_seen: Option<u32>,
    /// an X pressed after Y, kept for Y, X
    x_buffer: Option<u32>,
    /// Mega Mario's next slam
    mega_slam_ready: u32,
    /// the last tick he was throwing a blow; a swap strike to start (the weapon, when), the next
    /// one allowed, and those in this jump
    attack_seen: Option<u32>,
    swap: Option<(u8, u32)>,
    swap_ready: u32,
    air_swaps: u32,
    string_swaps: u32,
    /// a switch waiting for a weapon's move to end (the weapon, since when)
    pending: Option<(u8, u32)>,
    /// in the dash strike (for its log line), and when the next one may come
    bonk_seen: bool,
    bonk_ready: u32,
    /// a Y pressed in a hammer swing's wind-up, kept until it lands
    y_buffer: Option<u32>,
    /// when A and X last went down (X + A: the rising blow)
    a_at: Option<u32>,
    x_at: Option<u32>,
    /// the stick and buttons of the last moments, read as fighting-game inputs (combo.rs)
    grammar: crate::combo::Grammar,
    /// the Dodge Offset: X held through a dash keeps the string's step (combo.rs)
    offset: crate::combo::Offset,
    /// X held: the charge while he walks (charge.rs); its weapon, ticks held and level now
    charge: crate::charge::Charge,
    charging: Option<(u8, u32, u8)>,
    /// the scripted move playing (script.rs): lib.rs works out its frames
    pub script: crate::script::Player,
    /// X, Y or B pressed while the scripted move couldn't be cut yet: taken when it can (no press
    /// lost to the last ticks of a move)
    script_buffer: Option<(u8, u32)>,
    /// a move asked for from elsewhere (the sword's cast, fireball.rs), and when
    queued: Option<(Request, u32)>,
    /// the Star Sword (swordplay.rs): its move playing last tick, the last one that ended and when
    /// (the pause strings' beat counts from there), its pogo bounces left in this jump, L2 held
    sword_was: Option<u16>,
    sword_ended: Option<(u16, u32)>,
    pogos: u8,
    z_held: bool,
    /// a sword move asked for with no data for it (said once in the log)
    sword_missing: bool,
    /// Aerial Raves begun in this jump (each holds him up a while)
    raves: u8,
    /// the Star Calibur was used in this jump (once an airtime)
    calibur_used: bool,
    /// the gap to the enemy in front of him (swordplay::foe_gap), set by lib.rs each tick
    pub foe_ahead: Option<f32>,
    /// the scripted move playing as moves were last read (by its start's count), and since when
    play_was: Option<u32>,
    play_since: u32,
    /// in the string's first punch last tick, and when it ended with no second (the heavy hook's
    /// beat counts from there)
    first_was: bool,
    first_end: Option<u32>,
    /// the Chain Chomp's bite (X, Y; back + X) began at this tick (the frenzy comes out of it)
    bite_at: Option<u32>,
    /// the fists' air blows (meteor punch, dropkick) begun in this jump: each holds him up a moment
    fist_air: u8,
    /// a swap strike just started (the weapon taken), and the string's pair finisher used
    swapped: Option<u8>,
    mixed: bool,
    /// the hammer's guard and the stick's raw push (0..1: `stick` below is read against the enemy)
    guard: crate::guard::Guard,
    raw_stick: f32,
    /// the boomerang's glide
    glide: crate::glide::Glide,
    /// the Chomp's slam string, and the next slam allowed
    slams: crate::chompslam::Slams,
    slam_ready: u32,
}

/// the sword's pogo bounces a jump (Link's down-thrust)
const POGOS: u8 = 3;
/// the fists' air blows a jump (more with an enemy juggled up there)
const FIST_AIR: u8 = 2;
const FIST_AIR_JUGGLE: u8 = 3;
/// Aerial Raves a jump: one, a few with an enemy up there with him (they hold him up: no flying
/// about the field on X alone)
const RAVES: u8 = 1;
const RAVES_JUGGLE: u8 = 3;

/// The dash's invulnerability: enemy blows go through him (lib.rs).
pub fn dodging(action: u32) -> bool {
    action == ACT_ER_DASH || action == ACT_ER_AIR_DASH
}

/// What B does with the weapon in hand (Part 12.6): its own move, the dash by default.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum BKind {
    Dash,
    /// the Star Sword's Star Step on foot, Star Trick in the air (starstep.rs)
    Star,
    /// the hammer's guard with the stick still, the heavy roll with it pushed (guard.rs); the
    /// dash in the air
    Guard,
    /// the boomerang's glide in the air (glide.rs); the dash on foot
    Glide,
    /// the Chain Chomp's slam (chompslam.rs); not on B any more (the user, 2026-10-26: the Chomp's B
    /// is the fists' dash again), kept for a later use
    #[allow(dead_code)]
    Slam,
}

pub fn b_kind(weapon: u8) -> BKind {
    match weapon {
        crate::weapons::SWORD => BKind::Star,
        crate::weapons::HAMMER => BKind::Guard,
        crate::weapons::RANG => BKind::Glide,
        // (the Chain Chomp: the dash, as the fists')
        _ => BKind::Dash,
    }
}

/// On his feet and free for the hammer's guard: standing or walking, not in a move of his own.
fn guard_stance(a: u32) -> bool {
    a & (ACT_FLAG_AIR | ACT_FLAG_INVULNERABLE | ACT_NO_MOVES) == 0
        && a & (ACT_FLAG_STATIONARY | ACT_FLAG_MOVING) != 0
        && a & ACT_GROUP_MASK != ACT_GROUP_CUTSCENE
        && !combo(a)
        && !crate::script::is_script(a)
}

/// Enemy blows go through him: the dash, the Mikiri's somersault over the blow.
pub fn untouchable(action: u32) -> bool {
    dodging(action) || action == ACT_ER_MIKIRI || crate::starstep::veiled()
}

/// On his feet and free to counter (the Mikiri, timing.rs): not in the air, not hurt or in a
/// cutscene, not swimming or hanging.
pub fn can_counter(action: u32) -> bool {
    action & (ACT_FLAG_INVULNERABLE | ACT_NO_MOVES | ACT_FLAG_AIR) == 0
        && action & ACT_GROUP_MASK != ACT_GROUP_CUTSCENE
        && action & (ACT_FLAG_STATIONARY | ACT_FLAG_MOVING) != 0
}

impl Moves {
    pub fn new() -> Self {
        Moves {
            b_held: false,
            y_held: false,
            x_held: false,
            in_kick: false,
            kick_end: None,
            x2_at: None,
            dash_seen: None,
            air_seen: None,
            dash_ready: 0,
            air_dashed: false,
            air_dashes: 0,
            star_tricks: 0,
            air_spun: false,
            twirl_since: None,
            lb_since: None,
            lb_long: false,
            lb_guard: false,
            lb_down: false,
            lb_used: false,
            strike_used: false,
            post_start: None,
            post_seen: None,
            post_used: false,
            weapon: crate::weapons::FISTS,
            in_sweep: false,
            sweep_end: None,
            slam_end: None,
            x_chain: 0,
            chain_seen: None,
            x_buffer: None,
            mega_slam_ready: 0,
            attack_seen: None,
            swap: None,
            swap_ready: 0,
            air_swaps: 0,
            string_swaps: 0,
            pending: None,
            bonk_seen: false,
            bonk_ready: 0,
            y_buffer: None,
            a_at: None,
            x_at: None,
            grammar: Default::default(),
            offset: Default::default(),
            charge: Default::default(),
            charging: None,
            script: Default::default(),
            script_buffer: None,
            queued: None,
            sword_was: None,
            sword_ended: None,
            pogos: POGOS,
            z_held: false,
            sword_missing: false,
            raves: 0,
            calibur_used: false,
            foe_ahead: None,
            play_was: None,
            play_since: 0,
            first_was: false,
            first_end: None,
            bite_at: None,
            fist_air: 0,
            swapped: None,
            mixed: false,
            guard: Default::default(),
            raw_stick: 0.0,
            glide: Default::default(),
            slams: Default::default(),
            slam_ready: 0,
        }
    }

    /// A move asked for from elsewhere (the sword's cast): it goes in on the next tick.
    /// B with the sword (everything allowed already): the Star Step on foot, a Star Trick in the
    /// air (TRICKS an airtime; lib.rs makes it a parry, the Phantom Cut, a blink or the plain dash).
    fn star_press(&mut self, air: bool, x: bool, step: u32, tick: u32, from: &str) -> Option<Request> {
        if air {
            if self.star_tricks >= crate::starstep::TRICKS {
                return None;
            }
            self.star_tricks += 1;
            crate::log(format!("moves: star trick {from}").trim_end());
            return Some(Request::StarStep { air: true });
        }
        self.offset.dash_started(x, step, tick);
        crate::log(format!("moves: star step {from}").trim_end());
        Some(Request::StarStep { air: false })
    }

    /// The stick's raw push (0..1), read before the tick: the hammer's B is a guard when it is
    /// still, a roll when it is not.
    pub fn set_raw_stick(&mut self, push: f32) {
        self.raw_stick = push;
    }

    /// The hammer's guard is up (he walks at a third of his pace, lib.rs).
    pub fn guarding(&self) -> bool {
        self.guard.up()
    }

    /// A blow met the guard since it went up (lib.rs: its pose shows at once).
    pub fn guard_touched(&self) -> bool {
        self.guard.up() && self.guard.touched()
    }

    /// Ticks the guard has been up.
    pub fn guard_age(&self, tick: u32) -> Option<u32> {
        self.guard.age(tick)
    }

    /// The guard parried a blow (lib.rs): L1 let go after it takes no weapon (the counter-slash
    /// drops the guard, so the release no longer sees it touched).
    pub fn parried(&mut self) {
        self.lb_used = true;
    }

    /// A blow lands (lib.rs): what the guard makes of it.
    pub fn guard_judge(&mut self, tick: u32, procced: bool, at: Option<(bool, bool)>) -> crate::guard::Verdict {
        self.guard.judge_source(tick, procced, at)
    }

    /// The glide's rule for this tick, if he is gliding: from his last state (SM64 units a tick),
    /// the stick's push and how far it points off his facing (degrees, + left). In metres a second
    /// (glide::step); the time out ends it.
    pub fn glide_params(&mut self, state: &sm64::SM64MarioState, stick: f32, off_deg: f32, tick: u32) -> Option<crate::glide::Params> {
        let age = self.glide.age(tick)?;
        let k = 30.0 * crate::scale();
        let p = crate::glide::step(state.velocity[1] * k, state.forward_velocity * k, age, stick, off_deg);
        if p.done {
            self.glide.end();
        }
        Some(p)
    }

    /// An enemy step or the hook: the glide is his again.
    pub fn glide_back(&mut self) {
        self.glide.give_back();
    }

    /// The Chomp's B really started something (lib.rs found the enemy): a slam or a yank counts in
    /// the string (a yank also waits), the next B waits a breath either way.
    pub fn slam_started(&mut self, tick: u32, plan: crate::chompslam::Plan) {
        match plan {
            crate::chompslam::Plan::Slam => self.slams.used(tick),
            crate::chompslam::Plan::Yank => self.slams.yanked(tick),
            _ => {}
        }
        self.slam_ready = tick + SLAM_COOLDOWN;
    }

    /// A yank may start now.
    pub fn yank_ok(&self, tick: u32) -> bool {
        self.slams.can_yank(tick)
    }

    /// Dead or reset: the weapons' B moves start over.
    pub fn clear_b(&mut self) {
        self.guard.clear();
        self.glide.clear();
        self.slams.clear();
    }

    /// The Chomp's B found nothing to bite: the dash, as any weapon's.
    pub fn slam_fallback(&mut self, air: bool, tick: u32) -> Option<Request> {
        if air {
            if self.air_dashed {
                return None;
            }
            self.air_dashed = true;
            self.air_dashes += 1;
            self.dash_ready = tick + DASH_COOLDOWN;
            return Some(Request::Action(ACT_ER_AIR_DASH, 0));
        }
        self.dash_ready = tick + DASH_COOLDOWN;
        Some(Request::Action(ACT_ER_DASH, 0))
    }

    pub fn queue(&mut self, r: Request, tick: u32) {
        self.queued = Some((r, tick));
    }

    /// A swap strike started since the last call (the weapon it took), and this string's pair
    /// finisher isn't used yet (reaction.rs): it is now.
    pub fn take_mix(&mut self) -> Option<u8> {
        let w = self.swapped.take()?;
        (!self.mixed).then_some(w)
    }

    /// The pair finisher went off: none more in this string.
    pub fn mixed(&mut self) {
        self.mixed = true;
    }

    /// A swap strike is coming (the switch came in the middle of a fight).
    pub fn swapping(&self) -> bool {
        self.swap.is_some()
    }

    /// The hammer is out.
    pub fn hammer(&self) -> bool {
        self.weapon == crate::weapons::HAMMER
    }

    /// Game thread, every SM64 tick: L1 held now, whether Mario may change hands (no menu, not
    /// riding or holding anyone). A tap takes the next weapon, held a moment the fists: the new one
    /// when it changes.
    pub fn switch_weapon(&mut self, lb: bool, allowed: bool, action: u32, tick: u32) -> Option<u8> {
        self.lb_down = lb;
        // Part 16: L1 is the guard, every weapon's: up at once as it goes down (on his feet, free);
        // a tap with nothing blocked is the switch (or the swap strike) as ever, held it guards
        let next = match (lb, self.lb_since) {
            (true, None) => {
                self.lb_since = Some(tick);
                self.lb_long = false;
                self.lb_used = false;
                if allowed && guard_stance(action) && !crate::mega::active() && !self.guard.up() && self.guard.press(tick, 0.0) == crate::guard::Press::Guard {
                    self.lb_guard = true;
                    crate::log("guard: up (L1)");
                }
                None
            }
            (true, Some(t)) if !self.lb_long && tick.wrapping_sub(t) >= L1_HOLD => {
                self.lb_long = true;
                None
            }
            (false, Some(_)) => {
                self.lb_since = None;
                let touched = self.lb_guard && self.guard.touched();
                if self.lb_guard {
                    self.lb_guard = false;
                    self.guard.release(tick);
                }
                (!self.lb_long && !self.lb_used && !touched).then_some(crate::weapons::next(self.weapon))
            }
            _ => None,
        };
        // (a scripted move: only in its swap window)
        let script_busy = crate::script::is_script(action) && self.script.cancel() & crate::script::SWAP == 0;
        let busy = WEAPON_ACTIONS.contains(&action) || script_busy;
        // (one that waited: now that the move is over)
        let next = match next {
            Some(w) => Some(w),
            None => match self.pending {
                Some((_, at)) if tick.wrapping_sub(at) > PENDING_TICKS => {
                    self.pending = None;
                    None
                }
                Some((w, _)) if !busy => {
                    self.pending = None;
                    Some(w)
                }
                _ => None,
            },
        };
        let next = next.filter(|_| allowed)?;
        // in the middle of a fight: the new weapon comes in swinging; in the middle of one of the
        // weapons' moves, only that way, or it waits for the move to end
        let fighting = combo(action) || crate::script::is_script(action) || self.attack_seen.is_some_and(|t| tick.wrapping_sub(t) <= SWAP_AFTER);
        let swap = fighting && !script_busy && self.can_swap(next, action, tick);
        if busy && !swap {
            self.pending = Some((next, tick));
            return None;
        }
        self.pending = None;
        self.weapon = next;
        // (a beat after the old weapon's blow isn't the new one's)
        self.first_end = None;
        crate::weapons::set(next);
        if swap {
            self.swap = Some((next, tick));
        }
        Some(next)
    }

    /// X held, charging (charge.rs): the weapon (weapons.rs; the sword's SWORD), ticks held, level
    /// (lib.rs slows his walk and holds the weapon up meanwhile).
    pub fn charging(&self) -> Option<(u8, u32, u8)> {
        self.charging
    }

    /// L1 was the chord's (lib.rs, starpower.rs: the special, the STAR BLAST): its press is no
    /// weapon switch, the guard down.
    pub fn cancel_lb(&mut self) {
        self.lb_since = None;
        if self.lb_guard {
            self.lb_guard = false;
            self.guard.release(0);
        }
    }

    /// RB pressed (lib.rs, Part 16): in a string, once a string, the weapon's element strike
    /// (artmoves.rs STRIKES) as its next blow rather than a fireball; None: RB is the fireball's.
    pub fn strike(&mut self, action: u32, tick: u32) -> Option<Request> {
        let in_string = self.attack_seen.is_some_and(|t| tick.wrapping_sub(t) <= FLOW_AFTER);
        // (out of a dash too, its follow-up: the dash itself is invulnerable)
        let post = self.post_ready(action, tick);
        if !(post || in_string && !self.strike_used) || crate::mega::active() || action & ACT_NO_MOVES != 0 || action & ACT_FLAG_INVULNERABLE != 0 && !post {
            return None;
        }
        if post {
            self.post_used = true;
            self.attack_seen = Some(tick);
        }
        // (a scripted move: only where it may go on to the next)
        if crate::script::is_script(action) && self.script.cancel() & crate::script::NEXT == 0 {
            return None;
        }
        self.strike_used = true;
        let id = crate::script::STRIKE + crate::specials::slot(self.weapon);
        crate::log(format!("moves: RB element strike ({})", crate::script::MOVES[id as usize].name));
        Some(Request::Script { id, air: action & ACT_FLAG_AIR != 0, yaw: None })
    }

    /// A tick in a dash (B's, the Star Step, the heavy roll, its slide to a stop, L2's roll): a new
    /// one (not seen the tick before) gives the follow-up back.
    fn note_dash(&mut self, action: u32, tick: u32) {
        if dodging(action) || action == ACT_ER_DASH_END || action == crate::roll::ACT_ER_ROLL {
            if self.post_seen.is_none_or(|t| tick.wrapping_sub(t) > 1) {
                self.post_start = Some(tick);
                self.post_used = false;
            }
            self.post_seen = Some(tick);
        }
    }

    /// The dash's follow-up may come now (`action`: SM64's): on foot, from POST_FROM ticks into a dash
    /// to POST_AFTER after it, not yet used (L2's roll only once it's over: in it X is the tackle).
    fn post_ready(&self, action: u32, tick: u32) -> bool {
        !self.post_used
            && action != crate::roll::ACT_ER_ROLL
            && action & ACT_FLAG_AIR == 0
            && self.post_seen.is_some_and(|t| tick.wrapping_sub(t) <= POST_AFTER)
            && self.post_start.is_some_and(|t| tick.wrapping_sub(t) >= POST_FROM)
    }

    /// Blows of the string so far (the Dodge Offset's step): the Star Sword's by its string's move
    /// playing or just ended, the others' by the X presses counted.
    fn string_done(&self, tick: u32) -> u32 {
        use crate::script::{SW_S1, SW_S4};
        if self.weapon != crate::weapons::SWORD {
            return self.x_chain;
        }
        let ended = self.sword_ended.filter(|(_, at)| tick.wrapping_sub(*at) <= STRING_OVER).map(|(id, _)| id);
        self.sword_was.or(ended).filter(|id| (SW_S1..=SW_S4).contains(id)).map_or(0, |id| (id - SW_S1 + 1) as u32)
    }

    /// The weapon in hand's new moves (weaponplay.rs), as a request: `x` pressed now, `closer` back,
    /// forward + X, `next`: the scripted move playing (if any) can be cut now, `first_ago`: ticks
    /// since the string's first blow ended alone.
    #[allow(clippy::too_many_arguments)]
    fn weapon_move(&mut self, x: bool, closer: bool, air: bool, a: u32, script_on: bool, next: bool, first_ago: Option<u32>, tick: u32) -> Option<Request> {
        use crate::combo::X;
        let playing = self.script.active().filter(|_| script_on);
        let playing_for = tick.wrapping_sub(self.play_since);
        // (the presses since the move playing began, or the bite: the press that began it isn't a
        // mash)
        let bite_ago = self.bite_at.map(|t| tick.wrapping_sub(t));
        let since = if playing.is_some() { Some(playing_for) } else { bite_ago };
        let mash_window = since.map_or(crate::weaponplay::MASH_WINDOW, |s| crate::weaponplay::MASH_WINDOW.min(s));
        let input = crate::weaponplay::Input {
            x,
            x_held: self.grammar.held(X),
            x_released: self.grammar.released(X),
            back_forward: closer,
            dir: Some(self.grammar.dir()),
            mash: self.grammar.mash(X, mash_window),
        };
        let state = crate::weaponplay::State {
            air,
            playing: playing.map(|id| (id, next)),
            landed: self.script.has_landed(),
            dashing: dodging(a),
            dashed: if dodging(a) { Some(0) } else { self.dash_seen.map(|t| tick.wrapping_sub(t)) },
            first_blow_ended: first_ago,
            mega: crate::mega::active(),
            air_string: a == ACT_ER_AIR_COMBO || a == ACT_ER_UPPERCUT || crate::juggle::active(),
            bite_ago,
            rangs: crate::boomerang::ready(),
        };
        let id = crate::weaponplay::choose(self.weapon, &input, &state)?;
        let m = crate::script::MOVES.get(id as usize)?;
        // (the fists' air blows hold him up a moment each: a couple a jump, a few more with an enemy
        // up there; not hovering on X alone)
        if matches!(id, crate::script::METEOR_PUNCH | crate::script::FIST_DROPKICK) {
            let most = if crate::juggle::active() { FIST_AIR_JUGGLE } else { FIST_AIR };
            if self.fist_air >= most {
                return None;
            }
            self.fist_air += 1;
        }
        self.script_buffer = None;
        self.attack_seen = Some(tick);
        self.chain_seen = Some(tick);
        // (a string's heavy end: the next X starts it over)
        if matches!(id, crate::script::HEAVY_HOOK | crate::script::FIST_FLURRY) {
            self.x_chain = 0;
        }
        self.first_end = None;
        if id == crate::script::CHOMP_FRENZY {
            self.bite_at = None;
        }
        let name = crate::weapons::NAMES.get(self.weapon as usize).copied().unwrap_or("?");
        crate::log(format!("moves: {name}, {}", m.name));
        Some(Request::Script { id, air: m.air, yaw: None })
    }

    /// The weapon's string, from its first blow (out of a scripted move's NEXT window).
    fn string_opener(&self, air: bool) -> Option<Request> {
        use crate::weapons::{CHOMP, FISTS, HAMMER, RANG};
        let rangs = crate::boomerang::ready() > 0;
        let (action, arg) = match (self.weapon, air) {
            (FISTS, false) => return fists_step(self.x_chain.max(1) + 1),
            (FISTS, true) => (ACT_ER_AIR_COMBO, 0),
            (HAMMER, false) => (ACT_ER_HAMMER, 0),
            (HAMMER, true) => (ACT_ER_HAMMER_AIR, 0),
            (CHOMP, false) => (ACT_ER_CHOMP, 0),
            (CHOMP, true) => (ACT_ER_CHOMP_AIR, 0),
            (RANG, false) if rangs => (ACT_ER_THROW, 0),
            (RANG, true) if rangs => (ACT_ER_AIR_THROW, 0),
            _ => return None,
        };
        Some(Request::Action(action, arg))
    }

    /// A swap strike with weapon `w` can start now, out of `action`.
    fn can_swap(&self, w: u8, action: u32, tick: u32) -> bool {
        use crate::weapons::{FISTS, RANG};
        let air = action & ACT_FLAG_AIR != 0;
        let air_left = self.air_swaps < if crate::juggle::active() { AIR_SWAPS_JUGGLE } else { AIR_SWAPS };
        // (juggling up there, the air's allowance is the string's too)
        let string_cap = if air && crate::juggle::active() { AIR_SWAPS_JUGGLE } else { STRING_SWAPS };
        tick >= self.swap_ready
            && self.string_swaps < string_cap
            && action & (ACT_FLAG_INVULNERABLE | ACT_NO_MOVES) == 0
            && (!air || air_left)
            && (w != RANG || crate::boomerang::ready() > 0)
            && (w != FISTS || !crate::mega::active())
    }

    /// Game thread, every SM64 tick: B, Y and X held now, A just pressed, whether Mario may use them (not holding
    /// an enemy, not on Yoshi, no menu), whether the game is busy with an interaction (a door, a
    /// grace, a menu: no Y move then), his last state, whether the Star Sword is in his hand, L2
    /// held (without the hook or R3 with it). The move to start, if any.
    #[allow(clippy::too_many_arguments)]
    pub fn tick(
        &mut self,
        b: bool,
        y: bool,
        x: bool,
        a_pressed: bool,
        a_held: bool,
        allowed: bool,
        interacting: bool,
        state: &sm64::SM64MarioState,
        move_timer: i32,
        locked: bool,
        lean: f32,
        stick: (f32, f32),
        flow: Option<[f32; 3]>,
        sword_in_hand: bool,
        z: bool,
        tick: u32,
    ) -> Option<Request> {
        let a = state.action;
        {
            use crate::combo::{A, B, X, Y};
            let buttons = if x { X } else { 0 } | if y { Y } else { 0 } | if b { B } else { 0 } | if a_held || a_pressed { A } else { 0 };
            self.grammar.push(tick, stick.0, stick.1, buttons);
        }
        let z_pressed = !std::mem::replace(&mut self.z_held, z) && z;
        // the sword's move that was playing ended: the pause strings' beat counts from there
        let sword_now = self.script.active().filter(|&id| crate::script::is_sword(id) && crate::script::is_script(a));
        if let Some(was) = self.sword_was.filter(|&w| Some(w) != sword_now) {
            self.sword_ended = Some((was, tick));
        }
        self.sword_was = sword_now;
        // (any scripted move playing, the sword's RB ones too: when it began)
        let playing_now = self.script.active().filter(|_| crate::script::is_script(a));
        let play_now = playing_now.map(|_| self.script.starts());
        if play_now != self.play_was {
            self.play_was = play_now;
            self.play_since = tick;
            if let Some(n) = play_now {
                crate::swordplay::set_move(n);
            }
        }
        if a & ACT_FLAG_AIR == 0 {
            self.pogos = POGOS;
            self.raves = 0;
            self.calibur_used = false;
            self.fist_air = 0;
        }
        let sword = sword_in_hand && !crate::mega::active();
        // (a move asked for from elsewhere: first, a few ticks at most, waiting while moves aren't
        // allowed)
        if let Some((r, at)) = self.queued.take() {
            if tick.wrapping_sub(at) <= 3 {
                if allowed {
                    return Some(r);
                }
                self.queued = Some((r, at));
            }
        }
        // (the held state is kept on every tick: behind `b &&` it was only on presses, so it stayed
        // "held" for good after the first one)
        let b_pressed = !std::mem::replace(&mut self.b_held, b) && b;
        let y_pressed = !std::mem::replace(&mut self.y_held, y) && y;
        let x_pressed = !std::mem::replace(&mut self.x_held, x) && x;
        // (Y is Mario's alone: the game's interact moved to D-pad down, lib.rs; no waiting for it)
        let y_pressed = y_pressed && !interacting;
        // Y in a hammer swing's wind-up waits for it to land (the swing can't be cut short), then
        // goes on as the combo's Y
        let y_pressed = if y_pressed && locked && a == ACT_ER_HAMMER {
            self.y_buffer = Some(tick);
            false
        } else {
            y_pressed || (!locked && a == ACT_ER_HAMMER && self.y_buffer.take().is_some_and(|t| tick.wrapping_sub(t) <= Y_BUFFER))
        };
        if a != ACT_ER_HAMMER {
            self.y_buffer = None;
        }
        if y_pressed {
            self.x_buffer = None;
        }
        // X after Y: kept for Y, X (and away from SM64 while Y still waits)
        if x_pressed && allowed && (self.in_sweep || a == ACT_ER_HAMMER_SLAM) {
            self.x_buffer = Some(tick);
        }
        let punching = a == ACT_PUNCHING || a == ACT_MOVE_PUNCHING;
        let air = a & ACT_FLAG_AIR != 0;
        // the guard stays up while L1 is held (it raised it), or B on his feet with the hammer
        let holding = (self.lb_guard && self.lb_down) || (b && self.weapon == crate::weapons::HAMMER && !sword_in_hand);
        if self.guard.up() && (!holding || !guard_stance(a) || crate::mega::active()) {
            self.guard.release(tick);
            self.lb_guard = false;
        }
        // (the string's over: the RB strike is there again)
        if !self.attack_seen.is_some_and(|t| tick.wrapping_sub(t) <= FLOW_AFTER) {
            self.strike_used = false;
        }
        // L1 + X (or Y: either attack button): the Weapon Art (artmoves.rs ARTS), out of the guard
        if (x_pressed || y_pressed) && self.lb_guard && self.lb_down && allowed && !locked && !crate::mega::active() && a & ACT_FLAG_AIR == 0 {
            self.lb_used = true;
            self.lb_guard = false;
            self.guard.release(tick);
            let id = crate::script::ART + crate::specials::slot(self.weapon);
            crate::log(format!("moves: Weapon Art ({})", crate::script::MOVES[id as usize].name));
            self.attack_seen = Some(tick);
            return Some(Request::Script { id, air: false, yaw: None });
        }
        // the boomerang's glide: the ground, an enemy step or the hook give it back; it is over
        // when the action isn't its own any more; X throws from the air
        if !air {
            self.glide.landed();
        }
        if a == ACT_ER_ZIP {
            self.glide.give_back();
        }
        if self.glide.age(tick).is_some_and(|age| age >= 3) && a != ACT_ER_GLIDE {
            self.glide.end();
        }
        if a == ACT_ER_GLIDE && self.weapon != crate::weapons::RANG {
            self.glide.end();
            crate::log("rang: glide ends (another weapon in hand)");
            return Some(Request::Action(ACT_FREEFALL, 0));
        }
        if a == ACT_ER_GLIDE && x_pressed && allowed && self.weapon == crate::weapons::RANG && crate::boomerang::ready() > 0 {
            self.glide.end();
            crate::log("rang: glide ends in a throw (X)");
            return Some(Request::Action(ACT_ER_AIR_THROW, 0));
        }
        // the string's first blow over with no second (a second X in it goes on with the string):
        // a beat from now, X is the fists' heavy hook, the hammer's volley, the boomerang's pincer
        let in_string_move = match self.weapon {
            crate::weapons::FISTS => punching,
            crate::weapons::HAMMER => a == ACT_ER_HAMMER,
            crate::weapons::RANG => a == ACT_ER_THROW,
            _ => false,
        };
        // (SM64's first punch: its wind-up and its follow-through, before a second X turns it into
        // the second punch)
        let first_now = in_string_move && (self.weapon != crate::weapons::FISTS || matches!(state.anim_id, ANIM_FIRST_PUNCH | ANIM_FIRST_PUNCH_FAST));
        // (only into a stand or a walk: cut short into a dash, a jump, a blow on him or another
        // move, there's no beat)
        let settled = a & (ACT_FLAG_STATIONARY | ACT_FLAG_MOVING) != 0
            && a & (ACT_FLAG_AIR | ACT_FLAG_INVULNERABLE | ACT_NO_MOVES) == 0
            && !dodging(a)
            && !combo(a)
            && !crate::script::is_script(a);
        if std::mem::replace(&mut self.first_was, first_now) && !in_string_move && settled && self.x_chain == 1 {
            self.first_end = Some(tick);
        }
        let first_ago = self.first_end.map(|t| tick.wrapping_sub(t));
        if x_pressed || in_string_move || !settled {
            self.first_end = None;
        }
        // on his feet and free to move (not knocked down or back, in a cutscene, in water, on a
        // ledge), or in the dash
        let on_foot = allowed
            && a & ACT_GROUP_MASK != ACT_GROUP_CUTSCENE
            && ((a & (ACT_FLAG_INVULNERABLE | ACT_NO_MOVES) == 0 && a & (ACT_FLAG_STATIONARY | ACT_FLAG_MOVING) != 0) || dodging(a));
        let closer = x_pressed && self.grammar.back_forward(crate::combo::X);
        // the Dodge Offset (Bayonetta's): X held through a dash, the string's step is kept for the
        // next X (not for a press that's another move's: the closer, X + A)
        self.offset.tick(x, dodging(a), tick);
        let offset_x = x_pressed && !closer && !a_pressed && on_foot && !dodging(a) && !air;
        if let Some(step) = self.offset.take(offset_x, tick).filter(|_| !crate::mega::active()) {
            if let Some(r) = offset_step(self.weapon, step, crate::boomerang::ready() > 0) {
                self.x_chain = step + 1;
                self.chain_seen = Some(tick);
                self.attack_seen = Some(tick);
                let name = crate::weapons::NAMES.get(self.weapon as usize).copied().unwrap_or("?");
                crate::log(format!("moves: Dodge Offset, {name} string goes on at step {}", step + 1));
                return Some(r);
            }
        }
        // out of a dash (B's dash, the Star Step, the heavy roll, the end of L2's roll): X the
        // weapon's dash strike (dashmoves.rs; the sword's iai), Y its launcher (the fists' Koopa shell, below), RB
        // its element strike (strike()); one a dash, each opening the string
        self.note_dash(a, tick);
        if (x_pressed || y_pressed) && self.post_ready(a, tick) && allowed && !locked && !closer && !crate::mega::active() && !crate::script::is_script(a) {
            use crate::weapons::{CHOMP, FISTS, HAMMER, RANG, SWORD};
            // (the sword's X is its Lightning iai, swordplay.rs: left to it)
            let req = if x_pressed {
                crate::dashmoves::id_of(self.weapon).map(|id| (Request::Script { id, air: false, yaw: None }, crate::script::named(id)))
            } else {
                match self.weapon {
                    SWORD => Some((Request::Script { id: crate::script::SW_LAUNCHER, air: false, yaw: None }, "the sword's launcher")),
                    HAMMER => Some((Request::Action(ACT_ER_HAMMER_LAUNCH, 0), "the hammer launcher")),
                    CHOMP => {
                        self.bite_at = Some(tick);
                        Some((Request::Action(ACT_ER_CHOMP, 3), "the Chomp bite"))
                    }
                    RANG if crate::boomerang::ready() > 0 => Some((Request::Action(ACT_ER_THROW, THROW_UPPER), "the boomerang launcher")),
                    // (the fists: the Koopa shell, below)
                    FISTS | _ => None,
                }
            };
            if let Some((r, name)) = req {
                self.post_used = true;
                self.dash_seen = None;
                self.x_chain = 1;
                self.chain_seen = Some(tick);
                self.attack_seen = Some(tick);
                crate::log(format!("moves: out of the dash, {name} ({})", if x_pressed { "X" } else { "Y" }));
                return Some(r);
            }
        }
        // a scripted move (script.rs) playing: only what its cancel windows open now cuts it short
        // (sooner once one of its blows landed: no dead time after a hit)
        let script_on = crate::script::is_script(a);
        let cancel = if script_on { self.script.cancel() } else { crate::script::ALL };
        let open = |bit: u8| cancel & bit != 0;
        // (X, Y or B too soon in a move: kept a moment for when it can be cut; X as pressed too, for
        // the sword's mashing)
        let x_raw = x_pressed;
        let (x_pressed, b_pressed, y_pressed) = if script_on {
            use crate::script::{DASH, NEXT};
            if x_pressed && !open(NEXT) {
                self.script_buffer = Some((crate::combo::X, tick));
            } else if y_pressed && !open(NEXT) {
                self.script_buffer = Some((crate::combo::Y, tick));
            } else if b_pressed && !open(DASH) {
                self.script_buffer = Some((crate::combo::B, tick));
            }
            let held = still_held(self.script_buffer, tick);
            let take = |bit: u8, need: u8| held.is_some_and(|(b, _)| b == bit) && open(need);
            let (bx, by, bb) = (take(crate::combo::X, NEXT), take(crate::combo::Y, NEXT), take(crate::combo::B, DASH));
            if bx || by || bb {
                self.script_buffer = None;
            }
            (x_pressed && open(NEXT) || bx, b_pressed && open(DASH) || bb, y_pressed && open(NEXT) || by)
        } else {
            self.script_buffer = None;
            (x_pressed, b_pressed, y_pressed)
        };
        // X held (every weapon but the boomerang): a charge while he walks, let go a quick blow that
        // closes in, the weapon's own (charge.rs); the blow the press began is cut short as it
        // begins (out of a scripted move, once it can be cut)
        {
            use crate::charge::Step;
            use crate::combo::X;
            let weapon = if sword { crate::weapons::SWORD } else { self.weapon };
            let charges = weapon != crate::weapons::RANG && !crate::mega::active();
            // (not X held from before a dash: that's the Dodge Offset's, kept for the next X)
            let held = self.grammar.held(X);
            let since_dash = self.dash_seen.map(|t| tick.wrapping_sub(t));
            let can = charges && allowed && on_foot && !air && !dodging(a) && since_dash.is_none_or(|d| held <= d) && (!script_on || open(crate::script::NEXT));
            let cancel = a_pressed || b_pressed || y_pressed || !allowed || air || !on_foot;
            match self.charge.step(held, self.grammar.released(X), can, cancel) {
                Step::Begin => {
                    self.charging = Some((weapon, crate::charge::FROM, 0));
                    self.x_chain = 0;
                    self.script_buffer = None;
                    crate::log(format!("moves: {} charging (X held)", crate::weapons::NAMES.get(weapon as usize).copied().unwrap_or("?")));
                    crate::worker::call("charge sound", |_| unsafe { sm64::sm64_play_sound_volume(SOUND_CHARGE_BEGIN, 0.25) });
                    let walking = stick.0 * stick.0 + stick.1 * stick.1 > 0.04;
                    return Some(Request::Action(if walking { ACT_WALKING } else { ACT_IDLE }, 0));
                }
                Step::Charging { level, held, up } => {
                    self.charging = Some((weapon, held, level));
                    if up {
                        let full = level >= 2;
                        crate::worker::call("charge sound", move |_| unsafe { sm64::sm64_play_sound_volume(SOUND_CHARGE_UP, if full { 0.22 } else { 0.15 }) });
                    }
                    return None;
                }
                Step::Release { level, just } => {
                    self.charging = None;
                    if let Some(id) = crate::charge::release_move(weapon, level, just) {
                        self.attack_seen = Some(tick);
                        self.chain_seen = Some(tick);
                        let name = crate::weapons::NAMES.get(weapon as usize).copied().unwrap_or("?");
                        crate::log(format!("moves: {name}, {} (the charge let go at level {level}{})", crate::script::named(id), if just { ", JUST" } else { "" }));
                        return Some(Request::Script { id, air: false, yaw: None });
                    }
                }
                Step::Cancel => {
                    self.charging = None;
                    crate::log("moves: the charge called off");
                }
                Step::Idle => self.charging = None,
            }
        }
        if script_on {
            if a_pressed && open(crate::script::JUMP) && !air && allowed {
                crate::log("moves: jump out of the move");
                return Some(Request::Action(ACT_JUMP, 0));
            }
            // the dash out of it (its own: the rest of the moves wait for NEXT)
            if b_pressed && tick >= self.dash_ready && !locked && !crate::mega::active() && allowed {
                // (the Chomp's slam again, back the other way; the boomerang's glide, out of a throw in the air)
                match b_kind(if sword { crate::weapons::SWORD } else { self.weapon }) {
                    BKind::Slam if tick >= self.slam_ready && self.slams.can(tick) => return Some(Request::Slam { air }),
                    BKind::Glide if air && a != ACT_ER_GLIDE && self.glide.ready(true, crate::boomerang::ready()) => {
                        self.glide.start(tick);
                        crate::log("rang: glide out of the move");
                        return Some(Request::Glide);
                    }
                    _ => {}
                }
                self.dash_ready = tick + DASH_COOLDOWN;
                if b_kind(if sword { crate::weapons::SWORD } else { self.weapon }) == BKind::Star {
                    return self.star_press(air, x, self.string_done(tick), tick, "out of the move");
                }
                if air {
                    if self.air_dashed {
                        return None;
                    }
                    self.air_dashed = true;
                    self.air_dashes += 1;
                    crate::log("moves: air dash out of the move");
                    return Some(Request::Action(ACT_ER_AIR_DASH, 0));
                }
                self.offset.dash_started(x, self.string_done(tick), tick);
                // (the hammer's with the stick pushed: the heavy roll)
                if b_kind(self.weapon) == BKind::Guard && !sword && self.raw_stick >= crate::guard::NEUTRAL {
                    crate::log("hammer: heavy roll out of the move");
                    return Some(Request::Action(ACT_ER_DASH, crate::guard::ROLL_ARG));
                }
                crate::log("moves: dash out of the move");
                return Some(Request::Action(ACT_ER_DASH, 0));
            }
            // the weapon's own scripted moves read their own windows (a charge let go, mashing as
            // the Bullet Bill punch lands)
            if !sword && allowed {
                if let Some(r) = self.weapon_move(x_pressed || x_raw, closer, air, a, true, open(crate::script::NEXT), first_ago, tick) {
                    return Some(r);
                }
            }
            if x_pressed && open(crate::script::NEXT) && allowed && !closer && !sword {
                if let Some(r) = self.string_opener(air) {
                    self.x_chain = self.x_chain.max(1) + 1;
                    self.chain_seen = Some(tick);
                    self.attack_seen = Some(tick);
                    crate::log("moves: the string goes on out of the move");
                    return Some(r);
                }
            }
            // (a swap in its window: the swap strike below; the sword reads its own moves' windows:
            // a charge let go, mashing in the thrust)
            if !open(crate::script::NEXT) && !(self.swap.is_some() && open(crate::script::SWAP)) && !sword {
                return None;
            }
        }
        // back, forward + X with the fists: the Bullet Bill punch (Devil May Cry's Stinger), the
        // gap closer (a string's first blow: X then goes on with it); out of the dash too
        let closer_from = !combo(a) || punching || matches!(a, ACT_ER_CHAIN | ACT_ER_RUSH) || script_on;
        if closer && on_foot && !air && !locked && closer_from && self.weapon == crate::weapons::FISTS && !crate::mega::active() {
            self.x_chain = 1;
            self.chain_seen = Some(tick);
            self.attack_seen = Some(tick);
            crate::log("moves: Bullet Bill punch (back, forward + X)");
            let id = crate::script::BULLET_PUNCH;
            return Some(Request::Script { id, air: crate::script::MOVES[id as usize].air, yaw: None });
        }
        // the sweep and the hammer's slam: when they end, the beat for the next button of a combo
        // starts
        let ended = |now: bool, was: &mut bool, end: &mut Option<u32>| {
            if now {
                *end = None;
            } else if *was {
                *end = Some(tick);
            }
            *was = now;
        };
        ended(a == ACT_MOVE_PUNCHING && state.anim_id == ANIM_BREAKDANCE, &mut self.in_sweep, &mut self.sweep_end);
        ended(punching && state.anim_id == ANIM_GROUND_KICK, &mut self.in_kick, &mut self.kick_end);
        if dodging(a) {
            self.dash_seen = Some(tick);
        }
        if a == ACT_ER_UPPERCUT || a == ACT_ER_AIR_COMBO {
            self.air_seen = Some(tick);
        }
        if a == ACT_ER_HAMMER_SLAM {
            self.slam_end = Some(tick);
        }
        let recent = |end: Option<u32>| end.is_some_and(|t| tick.wrapping_sub(t) <= COMBO_WINDOW);
        // the string of punches or swings: its X presses, counted until it has been over a while
        let chain_window = |end: Option<u32>| end.is_some_and(|t| tick.wrapping_sub(t) <= COMBO_WINDOW + CHAIN_GRACE);
        let in_chain = a == ACT_ER_HAMMER
            || a == ACT_ER_CHAIN
            || a == ACT_ER_RUSH
            || a == ACT_ER_THROW
            || a == ACT_ER_CHOMP
            || (punching && state.anim_id != ANIM_BREAKDANCE);
        let fists = self.weapon == crate::weapons::FISTS;
        // the pause combo: punch, punch, a beat, X
        let mut pause = false;
        if x_pressed {
            pause = self.x_chain == 2 && self.x2_at.is_some_and(|t| (PAUSE_MIN..=PAUSE_MAX).contains(&tick.wrapping_sub(t)));
            self.x_chain = if in_chain || chain_window(self.chain_seen) || pause { self.x_chain + 1 } else { 1 };
            if self.x_chain == 2 {
                self.x2_at = Some(tick);
            }
        }
        if in_chain {
            self.chain_seen = Some(tick);
        }
        let x_twice = self.x_chain >= 2 && (in_chain || chain_window(self.chain_seen));
        let x_late = self.x_buffer.is_some_and(|t| tick.wrapping_sub(t) <= X_BUFFER);
        if !air {
            self.air_dashed = false;
            self.air_dashes = 0;
            self.star_tricks = 0;
            self.air_spun = false;
        }
        let air_blow = matches!(a, ACT_ER_AIR_COMBO | ACT_ER_HAMMER_AIR | ACT_ER_CHOMP_AIR | ACT_ER_AIR_THROW);
        if air_blow && self.air_dashed && self.air_dashes < AIR_DASHES && crate::juggle::active() {
            self.air_dashed = false;
        }
        // the twirl lasts a moment, then he falls
        if a == ACT_TWIRLING {
            let since = *self.twirl_since.get_or_insert(tick);
            if tick.wrapping_sub(since) >= TWIRL_TICKS {
                self.twirl_since = None;
                return Some(Request::Action(ACT_FREEFALL, 0));
            }
        } else {
            self.twirl_since = None;
        }
        let free = allowed && a & (ACT_FLAG_INVULNERABLE | ACT_NO_MOVES) == 0 && a & ACT_GROUP_MASK != ACT_GROUP_CUTSCENE;
        let ground = free && a & (ACT_FLAG_STATIONARY | ACT_FLAG_MOVING) != 0;
        let in_air = free && air && a != ACT_GROUND_POUND;
        if !air {
            self.air_swaps = 0;
        }
        // X + A together: the weapon's rising blow (God of War's, Devil May Cry's launcher with a
        // jump), from standing, a string or the jump A just began (SM64 took the A first); not in
        // a hammer blow's wind-up (it can't be left), not for Mega Mario (SM64's jump kick)
        if a_pressed {
            self.a_at = Some(tick);
        }
        if x_pressed {
            self.x_at = Some(tick);
        }
        if let (Some(at_a), Some(at_x)) = (self.a_at, self.x_at) {
            let together = at_a.max(at_x) == tick && at_a.abs_diff(at_x) <= CHORD;
            let jump_begun = in_air && a == ACT_JUMP && tick.wrapping_sub(at_a) <= CHORD;
            // (X first: the swing it began a tick or two ago gives way)
            let just_began = move_timer <= CHORD as i32 + 1 && tick.wrapping_sub(at_x) <= CHORD;
            if together && (ground || jump_begun) && (!locked || just_began) && !crate::mega::active() && !sword {
                self.a_at = None;
                self.x_at = None;
                self.x_chain = 0;
                crate::log("moves: rising blow (X + A)");
                return Some(Request::Action(ACT_ER_RISE, self.weapon as u32));
            }
        }
        if self.attack_seen.is_none_or(|t| tick.wrapping_sub(t) > STRING_OVER) {
            self.string_swaps = 0;
            self.mixed = false;
        }
        // a blow going on (the combos' moves, SM64's punches and kicks, the air string)
        if combo(a) || script_on || punching || a == ACT_ER_RUSH || a == ACT_GROUND_POUND || a == ACT_SLIDE_KICK || a == ACT_TWIRLING || a == 0x0180_08A9 || a == 0x0180_08AE {
            self.attack_seen = Some(tick);
        }
        // the swap strike: the weapon just taken opens with its own blow, the string going on
        if let Some((w, at)) = self.swap.take().filter(|(_, at)| tick.wrapping_sub(*at) <= 3) {
            use crate::weapons::{CHOMP, FISTS, HAMMER, RANG, SWORD};
            let rangs = crate::boomerang::ready() > 0;
            let mega = crate::mega::active();
            let air_left = self.air_swaps < if crate::juggle::active() { AIR_SWAPS_JUGGLE } else { AIR_SWAPS };
            // the Star Sword's: the quick draw (Mortal Draw), an iai slash in front, a spin slash in
            // the air
            if w == SWORD && (ground || in_air && air_left) {
                let id = if ground { crate::script::SW_DRAW } else { crate::script::SW_DRAW_AIR };
                if let Some(m) = crate::script::MOVES.get(id as usize) {
                    self.swap_ready = tick + SWAP_COOLDOWN;
                    self.string_swaps += 1;
                    if air {
                        self.air_swaps += 1;
                    }
                    self.x_chain = 1;
                    self.chain_seen = Some(tick);
                    self.swapped = Some(w);
                    crate::style::swap();
                    crate::log(format!("moves: swap strike, {}", m.name));
                    return Some(Request::Script { id, air: m.air, yaw: None });
                }
            }
            let strike = if ground {
                match w {
                    HAMMER => Some((ACT_ER_HAMMER, 2, "hammer smash")),
                    CHOMP => Some((ACT_ER_CHOMP, 1, "Chomp sweep")),
                    RANG if rangs => Some((ACT_ER_THROW, THROW_STORM, "boomerang fan")),
                    FISTS if !mega => Some((ACT_ER_RUSH, 0, "rush")),
                    _ => None,
                }
            } else if in_air && air_left {
                match w {
                    HAMMER => Some((ACT_ER_HAMMER_AIR, 0, "hammer whirl")),
                    CHOMP => Some((ACT_ER_CHOMP_AIR, 0, "Chomp swing")),
                    RANG if rangs => Some((ACT_ER_AIR_THROW, THROW_STORM, "boomerang fan")),
                    FISTS if !mega => Some((ACT_ER_AIR_COMBO, 0, "air string")),
                    _ => None,
                }
            } else {
                None
            };
            if strike.is_none() && WEAPON_ACTIONS.contains(&a) {
                // (it couldn't start after all: the old weapon's move ends, it isn't in hand)
                let _ = at;
                return Some(Request::Action(if air { ACT_FREEFALL } else { ACT_IDLE }, 0));
            }
            if let Some((action, arg, name)) = strike {
                self.swap_ready = tick + SWAP_COOLDOWN;
                self.string_swaps += 1;
                if air {
                    self.air_swaps += 1;
                }
                // (the string goes on: its next X is the new weapon's next blow)
                self.x_chain = 1;
                self.chain_seen = Some(tick);
                self.swapped = Some(w);
                crate::style::swap();
                crate::log(format!("moves: swap strike, {name}"));
                return Some(Request::Action(action, arg));
            }
        }
        // the freeflow (Arkham's): B toward another enemy in the middle of a string, a leap to it, the
        // string going on (its blows keep counting, lib.rs found the one the stick points at)
        let in_string = self.attack_seen.is_some_and(|t| tick.wrapping_sub(t) <= FLOW_AFTER);
        if b_pressed && in_string && !locked && !crate::mega::active() && a & (ACT_FLAG_INVULNERABLE | ACT_NO_MOVES) == 0 {
            if let Some(to) = flow {
                self.dash_ready = tick + DASH_COOLDOWN;
                self.chain_seen = Some(tick);
                crate::style::flow();
                crate::log("moves: freeflow (B to another enemy)");
                return Some(Request::Flow(to));
            }
        }
        // B with the hammer, the boomerang or the Chomp (Part 12.6b): the guard with the stick still,
        // the glide in the air, the slam; the roll is the dash below
        if b_pressed && !locked && !crate::mega::active() && !sword {
            match b_kind(self.weapon) {
                BKind::Guard if ground && guard_stance(a) && self.raw_stick < crate::guard::NEUTRAL => {
                    if self.guard.press(tick, self.raw_stick) == crate::guard::Press::Guard {
                        crate::log("hammer: guard up");
                    }
                    return None;
                }
                BKind::Glide if in_air && a != ACT_ER_GLIDE && self.glide.ready(true, crate::boomerang::ready()) => {
                    self.glide.start(tick);
                    crate::log("rang: glide");
                    return Some(Request::Glide);
                }
                BKind::Slam if (ground || in_air) && tick >= self.slam_ready && self.slams.can(tick) => {
                    return Some(Request::Slam { air: !ground });
                }
                _ => {}
            }
        }
        // (no dashes for Mega Mario: too fast for a giant's collision, mario_step.c)
        // (not in a hammer blow's wind-up and impact: it's committed)
        if b_pressed && tick >= self.dash_ready && !locked && !crate::mega::active() {
            let step = if in_string { self.string_done(tick) } else { 0 };
            if (ground || in_air) && b_kind(if sword { crate::weapons::SWORD } else { self.weapon }) == BKind::Star {
                self.dash_ready = tick + DASH_COOLDOWN;
                return self.star_press(!ground, x, step, tick, "");
            }
            if ground {
                self.dash_ready = tick + DASH_COOLDOWN;
                self.offset.dash_started(x, step, tick);
                // (the hammer's with the stick pushed: the heavy roll)
                if b_kind(self.weapon) == BKind::Guard && self.raw_stick >= crate::guard::NEUTRAL {
                    crate::log("hammer: heavy roll");
                    return Some(Request::Action(ACT_ER_DASH, crate::guard::ROLL_ARG));
                }
                crate::log("moves: dash");
                return Some(Request::Action(ACT_ER_DASH, 0));
            }
            if in_air && !self.air_dashed {
                self.air_dashed = true;
                self.air_dashes += 1;
                self.dash_ready = tick + DASH_COOLDOWN;
                crate::log("moves: air dash");
                return Some(Request::Action(ACT_ER_AIR_DASH, 0));
            }
        }
        // the other weapons' scripted moves (weaponplay.rs): out of a standstill, a run, a punch, a
        // jump, the air string or a weapon's own string (the Chomp's frenzy out of its bite)
        let from_string = matches!(a, ACT_ER_AIR_COMBO | ACT_ER_UPPERCUT | ACT_ER_HAMMER | ACT_ER_HAMMER_AIR | ACT_ER_CHOMP | ACT_ER_CHOMP_AIR | ACT_ER_THROW | ACT_ER_AIR_THROW);
        if !sword && !script_on && allowed && !locked && (ground || in_air) && (!combo(a) || from_string) {
            if let Some(r) = self.weapon_move(x_pressed, closer, air, a, false, true, first_ago, tick) {
                return Some(r);
            }
        }
        // the Star Sword in hand: X, Y and LT in the air are its moves alone (swordplay.rs)
        if sword {
            // (not out of er_moves.c's own moves: the hook's home run and pole swing, the Mikiri;
            // the swing kick off the pole takes an air blow as it does with the other weapons)
            let c_move = combo(a) && !(a == ACT_ER_SWING_KICK && move_timer >= 8);
            if !(allowed && (ground || in_air || dodging(a))) || c_move {
                return None;
            }
            use crate::combo::{A, X};
            // (A then X a tick or two apart: the jump A began is the launcher's, not an aerial)
            let jump_begun = a == ACT_JUMP && self.a_at.is_some_and(|t| tick.wrapping_sub(t) <= CHORD);
            // (the playing move's own presses: the stabs count the mashing since the thrust began)
            let playing_for = tick.wrapping_sub(self.play_since);
            let mash_window = if playing_now.is_some() { crate::swordplay::MASH_WINDOW.min(playing_for) } else { crate::swordplay::MASH_WINDOW };
            let input = crate::swordplay::Input {
                // (as pressed too: mashing in the thrust while it can't be cut yet)
                x: x_pressed || x_raw,
                y: y_pressed,
                lt: z_pressed,
                back_forward: closer,
                chord_xa: self.grammar.chord(X, A, CHORD) && (x_pressed || a_pressed),
                dir: Some(self.grammar.dir()),
                mash: self.grammar.mash(X, mash_window),
            };
            let sword_state = crate::swordplay::State {
                // (only the chord's jump: A then Y or LT is an air move, he's up already)
                air: air && !(jump_begun && input.chord_xa),
                // (the sword's RB moves too: X before the bolt is let go would lose the cast)
                playing: playing_now.map(|id| (id, open(crate::script::NEXT))),
                playing_for,
                landed: self.script.has_landed(),
                ended: self.sword_ended.map(|(id, at)| (id, tick.wrapping_sub(at))),
                dashed: if dodging(a) { Some(0) } else { self.dash_seen.map(|t| tick.wrapping_sub(t)) },
                // (a perfect dodge's counter gives one Flurry Rush)
                countering: crate::dodge::flurry_ready(),
                pogos: self.pogos,
                calibur_used: self.calibur_used,
                foe: self.foe_ahead,
            };
            let id = crate::swordplay::choose(&input, &sword_state)?;
            let Some(m) = crate::script::MOVES.get(id as usize) else {
                if !std::mem::replace(&mut self.sword_missing, true) {
                    crate::log(format!("moves: the sword's move {id} has no data"));
                }
                return None;
            };
            if id == crate::script::SW_POGO {
                self.pogos = self.pogos.saturating_sub(1);
            }
            if id == crate::script::SW_CALIBUR {
                self.calibur_used = true;
            }
            if id == crate::script::SW_FLURRY {
                crate::dodge::spend_flurry();
            }
            if id == crate::script::SW_RAVE {
                let most = if crate::juggle::active() { RAVES_JUGGLE } else { RAVES };
                if self.raves >= most {
                    return None;
                }
                self.raves += 1;
            }
            self.script_buffer = None;
            self.attack_seen = Some(tick);
            self.chain_seen = Some(tick);
            crate::log(format!("moves: sword, {}", m.name));
            return Some(Request::Script { id, air: m.air, yaw: None });
        }
        // the directional moves (Devil May Cry's): back + X the launcher, whatever's in hand; forward
        // + Y the leap at an enemy into the weapon's dive (running, the fists keep the slide kick)
        {
            use crate::weapons::{CHOMP, FISTS, HAMMER, RANG};
            let slow = state.forward_velocity < LEAN_SLOW;
            let stringy = !combo(a) || matches!(a, ACT_ER_HAMMER | ACT_ER_CHOMP | ACT_ER_THROW | ACT_ER_CHAIN) || punching;
            if x_pressed && ground && lean < -LEAN && slow && stringy && !locked && !crate::mega::active() {
                let launcher = match self.weapon {
                    FISTS => Some((ACT_ER_UPPERCUT, 0, "super jump punch")),
                    HAMMER => Some((ACT_ER_HAMMER_LAUNCH, 0, "hammer launcher")),
                    CHOMP => Some((ACT_ER_CHOMP, 3, "Chomp bite")),
                    RANG if crate::boomerang::ready() > 0 => Some((ACT_ER_THROW, THROW_UPPER, "boomerang launcher")),
                    _ => None,
                };
                if let Some((action, arg, name)) = launcher {
                    self.x_chain = 0;
                    if action == ACT_ER_CHOMP {
                        self.bite_at = Some(tick);
                    }
                    crate::log(format!("moves: back + X, the {name}"));
                    return Some(Request::Action(action, arg));
                }
            }
            if y_pressed && ground && lean > LEAN && state.forward_velocity < RUN_SPEED && !combo(a) && !punching && !crate::mega::active() {
                let arg = match self.weapon {
                    HAMMER => 1,
                    RANG => 2,
                    CHOMP => 3,
                    _ => 0,
                };
                self.x_chain = 0;
                crate::log("moves: forward + Y, the leap");
                return Some(Request::Action(ACT_ER_LEAP, arg));
            }
        }
        // X just after the dash: the dash strike (Hades'; er_moves.c takes an X in its last ticks too)
        if x_pressed && ground && !crate::mega::active() && tick >= self.bonk_ready && self.dash_seen.is_some_and(|t| tick.wrapping_sub(t) <= BONK_AFTER) {
            self.dash_seen = None;
            crate::log("moves: dash bonk (X after the dash)");
            return Some(Request::Action(ACT_ER_BONK, 0));
        }
        if a == ACT_ER_BONK && !std::mem::replace(&mut self.bonk_seen, true) {
            self.bonk_ready = tick + BONK_EVERY;
            crate::log("moves: dash bonk (X at the dash's end)");
        } else if a != ACT_ER_BONK {
            self.bonk_seen = false;
        }
        // Y, X: the Fire Palm out of the sweep (a step and a two-palm push, a cone of fire); with the hammer, the Golf Swing out of the slam (once
        // its blow has landed): the hammer ripped out of the ground in a low drive
        // where the stick points
        if x_late && ground && fists && (self.in_sweep || recent(self.sweep_end)) {
            self.sweep_end = None;
            self.x_buffer = None;
            crate::log("moves: Fire Palm (Y, X)");
            return Some(Request::Action(ACT_ER_FIRE_PALM, 0));
        }
        let after_slam = if a == ACT_ER_HAMMER_SLAM { move_timer > SLAM_IMPACT } else { recent(self.slam_end) };
        if x_late && ground && self.hammer() && after_slam {
            self.slam_end = None;
            self.x_buffer = None;
            crate::log("moves: Golf Swing (hammer Y, X)");
            return Some(Request::Action(ACT_ER_HAMMER_GOLF, 0));
        }
        if pause && ground && fists {
            crate::log("moves: rush (pause combo)");
            return Some(Request::Action(ACT_ER_RUSH, 0));
        }
        // X past the combo's kick: the string goes on (er_moves.c chains the rest)
        if x_pressed && ground && fists && (self.in_kick || recent(self.kick_end)) {
            self.kick_end = None;
            crate::log("moves: long string (X past the kick)");
            return Some(Request::Action(ACT_ER_CHAIN, 0));
        }
        // B, Y: the Koopa shell out of the dash (invulnerable then: not `ground`)
        let dashing = self.dash_seen.is_some_and(|t| tick.wrapping_sub(t) <= 6);
        if y_pressed && allowed && !air && dashing && !crate::mega::active() {
            self.dash_seen = None;
            crate::log("moves: Koopa shell (B, Y)");
            return Some(Request::Action(ACT_ER_SHELL, 0));
        }
        let x_once = self.x_chain == 1 && (in_chain || chain_window(self.chain_seen));
        // the boomerang: X, X, Y the launcher, Y three in a fan (held: the big one, er_moves.c tells
        // them apart); in the air three in a fan
        if y_pressed && self.weapon == crate::weapons::RANG {
            if crate::boomerang::ready() == 0 {
                return None;
            }
            if ground && (!combo(a) || a == ACT_ER_THROW) {
                let (kind, name) = if x_twice { (THROW_UPPER, "boomerang launcher (X, X, Y)") } else { (THROW_BIG, "boomerang Y") };
                self.x_chain = 0;
                crate::log(format!("moves: {name}"));
                return Some(Request::Action(ACT_ER_THROW, kind));
            }
            if in_air && (!self.air_spun || crate::juggle::active()) && a != ACT_ER_AIR_THROW {
                self.air_spun = true;
                crate::log("moves: boomerang fan in the air");
                return Some(Request::Action(ACT_ER_AIR_THROW, THROW_STORM));
            }
            return None;
        }
        // the Chain Chomp: X, Y the bite, Y the cyclone; in the air the crash
        if y_pressed && self.weapon == crate::weapons::CHOMP {
            if ground && (!combo(a) || a == ACT_ER_CHOMP) {
                let (action, arg, name) =
                    if x_once || x_twice { (ACT_ER_CHOMP, 3, "Chomp bite (X, Y)") } else { (ACT_ER_CHOMP_SPIN, 0, "Chomp cyclone") };
                self.x_chain = 0;
                if arg == 3 {
                    self.bite_at = Some(tick);
                }
                crate::log(format!("moves: {name}"));
                return Some(Request::Action(action, arg));
            }
            if in_air && (!self.air_spun || crate::juggle::active()) && a != ACT_ER_CHOMP_AIR {
                self.air_spun = true;
                crate::log("moves: Chomp crash");
                return Some(Request::Action(ACT_ER_CHOMP_AIR, 1));
            }
            return None;
        }
        if y_pressed && self.hammer() {
            // (not out of the hammer's other moves, but out of its swings)
            if ground && (!combo(a) || a == ACT_ER_HAMMER) {
                // X, X, Y: the flurry; X, Y: the launcher; otherwise the slam
                let (action, name) = if x_twice {
                    (ACT_ER_HAMMER_FLURRY, "Donkey Kong flurry (hammer X, X, Y)")
                } else if x_once {
                    (ACT_ER_HAMMER_LAUNCH, "launcher (hammer X, Y)")
                } else {
                    (ACT_ER_HAMMER_SLAM, "hammer slam")
                };
                self.x_chain = 0;
                crate::log(format!("moves: {name}"));
                return Some(Request::Action(action, 0));
            }
            // (with an enemy up there the plunge brings it down: no once-a-jump limit)
            if in_air && (!self.air_spun || crate::juggle::active()) && a != ACT_ER_HAMMER_AIR {
                self.air_spun = true;
                crate::log("moves: hammer plunge");
                return Some(Request::Action(ACT_ER_HAMMER_AIR, 1));
            }
            return None;
        }
        if y_pressed {
            // X, X, Y: the super jump punch out of the second punch
            if ground && x_twice && !crate::mega::active() {
                self.x_chain = 0;
                crate::log("moves: super jump punch (X, X, Y)");
                return Some(Request::Action(ACT_ER_UPPERCUT, 0));
            }
            // (not out of the combos' other moves)
            if ground && combo(a) && a != ACT_ER_CHAIN {
                return None;
            }
            // Mega Mario: a two-fisted slam that shakes everything around (held: charged)
            if ground && crate::mega::active() {
                // (a moment between two: twenty seconds of them back to back flattened everything)
                if tick < self.mega_slam_ready {
                    return None;
                }
                self.mega_slam_ready = tick + MEGA_SLAM_COOLDOWN;
                crate::log("moves: Mega slam");
                return Some(Request::Action(ACT_ER_HAMMER_SLAM, 0));
            }
            if ground {
                let (request, name) = if punching || a == ACT_ER_RUSH {
                    (Request::Action(ACT_GROUND_POUND, 0), "slam")
                } else if state.forward_velocity >= RUN_SPEED {
                    (Request::Action(ACT_SLIDE_KICK, 0), "slide kick")
                } else {
                    // (the moving punch's: the standing one stops at a touch of the stick)
                    (Request::Action(ACT_MOVE_PUNCHING, BREAKDANCE), "sweep")
                };
                crate::log(format!("moves: {name}"));
                return Some(request);
            }
            // the air string's end (or the super jump punch's): the meteor dive, bringing the
            // enemies up there down with him
            let air_string = a == ACT_ER_UPPERCUT || a == ACT_ER_AIR_COMBO || self.air_seen.is_some_and(|t| tick.wrapping_sub(t) <= COMBO_WINDOW);
            if in_air && (air_string || crate::juggle::active()) && a != ACT_ER_METEOR && !crate::mega::active() {
                self.air_seen = None;
                crate::log("moves: meteor dive (air string, Y)");
                return Some(Request::Action(ACT_ER_METEOR, 0));
            }
            // (also out of a jump kick or the air dash: kick, then spin)
            if in_air && !self.air_spun && a != ACT_TWIRLING {
                self.air_spun = true;
                crate::log("moves: twirl");
                return Some(Request::Twirl(state.velocity));
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::weapons::{CHOMP, FISTS, HAMMER, RANG, SWORD};

    /// A press while a blow of the string is still in its wait is kept until the tick the next one
    /// opens (S1-S3's NEXT is 6 ticks in at most) and dropped some ticks after.
    #[test]
    fn a_press_waits_for_the_next_blow() {
        use crate::script::{MOVES, NEXT, SW_S1, SW_S3};
        for id in SW_S1..=SW_S3 {
            let next = MOVES[id as usize].cancels.iter().find(|c| c.into & NEXT != 0).unwrap().from;
            // (pressed on the blow's first tick)
            assert!(still_held(Some((crate::combo::X, 100)), 100 + next as u32).is_some(), "{}", MOVES[id as usize].name);
        }
        assert!(still_held(Some((crate::combo::X, 100)), 100 + SCRIPT_BUFFER).is_some());
        assert!(still_held(Some((crate::combo::X, 100)), 101 + SCRIPT_BUFFER).is_none());
        assert!(still_held(None, 5).is_none());
    }

    fn action(r: Option<Request>) -> Option<(u32, u32)> {
        match r {
            Some(Request::Action(a, arg)) => Some((a, arg)),
            _ => None,
        }
    }

    fn script(r: Option<Request>) -> Option<u16> {
        match r {
            Some(Request::Script { id, air: false, .. }) => Some(id),
            _ => None,
        }
    }

    /// One tick of `Moves::tick` with the fists, standing (X down: `x`).
    fn step(m: &mut Moves, action: u32, anim: i32, x: bool, tick: u32) -> Option<Request> {
        let state = sm64::SM64MarioState { action, anim_id: anim, health: 0x880, ..Default::default() };
        m.tick(false, false, x, false, false, true, false, &state, 0, false, 0.0, (0.0, 0.0), None, false, false, tick)
    }

    /// One tick with B held now (`b`), the sword in hand or not, `weapon` the one the fists' table is on.
    fn b_step(m: &mut Moves, action: u32, b: bool, sword: bool, tick: u32) -> Option<Request> {
        let state = sm64::SM64MarioState { action, health: 0x880, ..Default::default() };
        m.tick(b, false, false, false, false, true, false, &state, 0, false, 0.0, (0.0, 0.0), None, sword, false, tick)
    }

    /// Part 12.6a: B is the weapon's own move: the sword's Star Step, the dash for the rest.
    #[test]
    fn b_is_the_star_step_with_the_sword_and_the_dash_with_the_rest() {
        use crate::weapons::{CHOMP, FISTS, HAMMER, RANG, SWORD};
        assert_eq!(b_kind(SWORD), BKind::Star);
        assert_eq!(b_kind(FISTS), BKind::Dash);
        // (Part 12.6b: the others' own)
        assert_eq!(b_kind(HAMMER), BKind::Guard);
        assert_eq!(b_kind(RANG), BKind::Glide);
        assert_eq!(b_kind(CHOMP), BKind::Dash);
        let mut m = Moves::new();
        b_step(&mut m, ACT_IDLE, false, true, 100);
        let r = b_step(&mut m, ACT_IDLE, true, true, 101);
        assert!(matches!(r, Some(Request::StarStep { air: false })), "{r:?}");
        let mut m = Moves::new();
        b_step(&mut m, ACT_IDLE, false, false, 100);
        let r = b_step(&mut m, ACT_IDLE, true, false, 101);
        assert!(matches!(r, Some(Request::Action(ACT_ER_DASH, 0))), "{r:?}");
    }

    /// The dash's follow-up (X, Y, RB): not in its first ticks (the dodge), up to POST_AFTER after
    /// it, once a dash; never in L2's roll itself (X is its tackle) but out of it.
    #[test]
    fn a_dash_opens_its_follow_up() {
        let mut m = Moves::new();
        m.note_dash(ACT_ER_DASH, 100);
        assert!(!m.post_ready(ACT_ER_DASH, 100));
        m.note_dash(ACT_ER_DASH, 101);
        m.note_dash(ACT_ER_DASH, 102);
        m.note_dash(ACT_ER_DASH, 103);
        assert!(m.post_ready(ACT_ER_DASH, 103));
        m.note_dash(ACT_IDLE, 104);
        assert!(m.post_ready(ACT_IDLE, 103 + POST_AFTER));
        assert!(!m.post_ready(ACT_IDLE, 104 + POST_AFTER));
        // (in the air: no)
        assert!(!m.post_ready(ACT_JUMP, 105));
        // (used: not again until the next dash)
        m.post_used = true;
        assert!(!m.post_ready(ACT_IDLE, 105));
        for t in 200..206 {
            m.note_dash(crate::roll::ACT_ER_ROLL, t);
        }
        assert!(!m.post_ready(crate::roll::ACT_ER_ROLL, 205));
        assert!(m.post_ready(ACT_IDLE, 207));
    }

    /// The Star Trick: two in an airtime (a plain air dash with no enemy counts), landing gives them back.
    #[test]
    fn the_star_trick_is_two_an_airtime() {
        const ACT_JUMP: u32 = 0x0300_0880;
        let mut m = Moves::new();
        let mut t = 100;
        let press = |m: &mut Moves, t: &mut u32, air: bool| {
            let a = if air { ACT_JUMP } else { ACT_IDLE };
            *t += 20;
            b_step(m, a, false, true, *t);
            *t += 1;
            b_step(m, a, true, true, *t)
        };
        assert!(matches!(press(&mut m, &mut t, true), Some(Request::StarStep { air: true })));
        assert!(matches!(press(&mut m, &mut t, true), Some(Request::StarStep { air: true })));
        assert!(press(&mut m, &mut t, true).is_none());
        // (the ground gives them back)
        b_step(&mut m, ACT_IDLE, false, true, t + 2);
        assert!(matches!(press(&mut m, &mut t, true), Some(Request::StarStep { air: true })));
    }

    /// One tick with `weapon` in hand (not the sword), B held (`b`), the stick pushed `push`.
    fn w_step(m: &mut Moves, weapon: u8, action: u32, b: bool, push: f32, x: bool, tick: u32) -> Option<Request> {
        m.weapon = weapon;
        m.set_raw_stick(push);
        let state = sm64::SM64MarioState { action, health: 0x880, ..Default::default() };
        m.tick(b, false, x, false, false, true, false, &state, 0, false, 0.0, (0.0, 0.0), None, false, false, tick)
    }

    /// The hammer's B with the stick still is the guard, up while B is held; let go, or in a swing, it drops.
    #[test]
    fn the_hammers_b_with_the_stick_still_is_a_guard() {
        let mut m = Moves::new();
        w_step(&mut m, HAMMER, ACT_IDLE, false, 0.0, false, 100);
        let r = w_step(&mut m, HAMMER, ACT_IDLE, true, 0.0, false, 101);
        assert!(r.is_none(), "{r:?}");
        assert!(m.guarding());
        assert_eq!(m.guard_age(104), Some(3));
        // (held, walking: still up)
        w_step(&mut m, HAMMER, ACT_WALKING, true, 0.5, false, 102);
        assert!(m.guarding());
        // (let go)
        w_step(&mut m, HAMMER, ACT_IDLE, false, 0.0, false, 103);
        assert!(!m.guarding());
        // (a hammer swing drops it; so does another weapon)
        w_step(&mut m, HAMMER, ACT_IDLE, true, 0.0, false, 110);
        w_step(&mut m, HAMMER, ACT_IDLE, true, 0.0, false, 111);
        assert!(m.guarding());
        w_step(&mut m, HAMMER, ACT_ER_HAMMER, true, 0.0, false, 112);
        assert!(!m.guarding());
        w_step(&mut m, HAMMER, ACT_IDLE, false, 0.0, false, 120);
        w_step(&mut m, HAMMER, ACT_IDLE, true, 0.0, false, 121);
        assert!(m.guarding());
        w_step(&mut m, FISTS, ACT_IDLE, true, 0.0, false, 122);
        assert!(!m.guarding());
    }

    /// The Just Guard window counts from the press, however soon after a dash it came.
    #[test]
    fn the_guard_does_not_wait_for_the_dash_cooldown() {
        let mut m = Moves::new();
        m.dash_ready = 200;
        w_step(&mut m, HAMMER, ACT_IDLE, false, 0.0, false, 100);
        w_step(&mut m, HAMMER, ACT_IDLE, true, 0.0, false, 101);
        assert!(m.guarding());
    }

    #[test]
    fn the_hammers_b_with_the_stick_pushed_is_a_heavy_roll() {
        let mut m = Moves::new();
        w_step(&mut m, HAMMER, ACT_IDLE, false, 1.0, false, 100);
        let r = w_step(&mut m, HAMMER, ACT_IDLE, true, 1.0, false, 101);
        assert_eq!(action(r), Some((ACT_ER_DASH, crate::guard::ROLL_ARG)), "{r:?}");
        assert!(!m.guarding());
        // (the other weapons' plain dash keeps its arg)
        let mut m = Moves::new();
        w_step(&mut m, FISTS, ACT_IDLE, false, 1.0, false, 100);
        let r = w_step(&mut m, FISTS, ACT_IDLE, true, 1.0, false, 101);
        assert_eq!(action(r), Some((ACT_ER_DASH, 0)));
    }

    /// The boomerang's B: the dash on foot; in the air the glide, once an airtime.
    #[test]
    fn the_boomerangs_b_in_the_air_is_the_glide_once_an_airtime() {
        const ACT_JUMP: u32 = 0x0300_0880;
        let mut m = Moves::new();
        w_step(&mut m, RANG, ACT_IDLE, false, 0.0, false, 100);
        let r = w_step(&mut m, RANG, ACT_IDLE, true, 0.0, false, 101);
        assert_eq!(action(r), Some((ACT_ER_DASH, 0)), "{r:?}");
        // (in the air)
        w_step(&mut m, RANG, ACT_JUMP, false, 0.0, false, 130);
        let r = w_step(&mut m, RANG, ACT_JUMP, true, 0.0, false, 131);
        assert!(matches!(r, Some(Request::Glide)), "{r:?}");
        // (gliding: the glide's rule is asked for each tick)
        let state = sm64::SM64MarioState { action: ACT_ER_GLIDE, ..Default::default() };
        assert!(m.glide_params(&state, 0.0, 0.0, 132).is_some());
        // (it ends: the second B in the same airtime is the air dash)
        w_step(&mut m, RANG, ACT_JUMP, false, 0.0, false, 140);
        w_step(&mut m, RANG, ACT_JUMP, false, 0.0, false, 141);
        w_step(&mut m, RANG, ACT_JUMP, false, 0.0, false, 142);
        w_step(&mut m, RANG, ACT_JUMP, false, 0.0, false, 143);
        let r = w_step(&mut m, RANG, ACT_JUMP, true, 0.0, false, 144);
        assert_eq!(action(r), Some((ACT_ER_AIR_DASH, 0)), "{r:?}");
        // (the ground gives it back; so does an enemy step)
        w_step(&mut m, RANG, ACT_IDLE, false, 0.0, false, 200);
        w_step(&mut m, RANG, ACT_JUMP, false, 0.0, false, 230);
        let r = w_step(&mut m, RANG, ACT_JUMP, true, 0.0, false, 231);
        assert!(matches!(r, Some(Request::Glide)), "{r:?}");
    }

    /// Another weapon in hand ends the glide (it would go on prop-less): he falls free.
    #[test]
    fn a_weapon_swap_ends_the_glide() {
        const ACT_JUMP: u32 = 0x0300_0880;
        let mut m = Moves::new();
        w_step(&mut m, RANG, ACT_JUMP, false, 0.0, false, 130);
        w_step(&mut m, RANG, ACT_JUMP, true, 0.0, false, 131);
        w_step(&mut m, RANG, ACT_ER_GLIDE, false, 0.0, false, 132);
        let r = w_step(&mut m, HAMMER, ACT_ER_GLIDE, false, 0.0, false, 133);
        assert_eq!(action(r), Some((ACT_FREEFALL, 0)), "{r:?}");
        let state = sm64::SM64MarioState { action: ACT_ER_GLIDE, ..Default::default() };
        assert!(m.glide_params(&state, 0.0, 0.0, 134).is_none());
    }

    #[test]
    fn x_in_the_glide_throws_the_boomerang_from_the_air() {
        const ACT_JUMP: u32 = 0x0300_0880;
        let mut m = Moves::new();
        w_step(&mut m, RANG, ACT_JUMP, false, 0.0, false, 130);
        w_step(&mut m, RANG, ACT_JUMP, true, 0.0, false, 131);
        w_step(&mut m, RANG, ACT_ER_GLIDE, true, 0.0, false, 132);
        let r = w_step(&mut m, RANG, ACT_ER_GLIDE, true, 0.0, true, 133);
        assert_eq!(action(r), Some((ACT_ER_AIR_THROW, 0)), "{r:?}");
        // (the glide is over)
        let state = sm64::SM64MarioState { action: ACT_ER_AIR_THROW, ..Default::default() };
        assert!(m.glide_params(&state, 0.0, 0.0, 134).is_none());
    }

    /// The Chomp's B is the fists' dash, on foot and in the air (once an airtime), never a slam.
    #[test]
    fn the_chomps_b_is_the_dash() {
        const ACT_JUMP: u32 = 0x0300_0880;
        let mut m = Moves::new();
        w_step(&mut m, CHOMP, ACT_IDLE, false, 0.0, false, 100);
        let r = w_step(&mut m, CHOMP, ACT_IDLE, true, 0.0, false, 101);
        assert_eq!(action(r), Some((ACT_ER_DASH, 0)), "{r:?}");
        let mut m = Moves::new();
        w_step(&mut m, CHOMP, ACT_JUMP, false, 0.0, false, 100);
        let r = w_step(&mut m, CHOMP, ACT_JUMP, true, 0.0, false, 101);
        assert_eq!(action(r), Some((ACT_ER_AIR_DASH, 0)), "{r:?}");
    }

    #[test]
    fn a_lone_punch_then_a_beat_is_the_heavy_hook() {
        const FIRST_PUNCH: i32 = 0x67;
        const FIRST_PUNCH_FAST: i32 = 0x69;
        let mut m = Moves::new();
        let mut t = 100;
        // X: SM64's first punch (its two halves), then he stands
        step(&mut m, ACT_IDLE, 0, true, t);
        for (action, anim) in [(ACT_PUNCHING, FIRST_PUNCH), (ACT_PUNCHING, FIRST_PUNCH), (ACT_PUNCHING, FIRST_PUNCH_FAST), (ACT_PUNCHING, FIRST_PUNCH_FAST)] {
            t += 1;
            step(&mut m, action, anim, false, t);
        }
        for _ in 0..12 {
            t += 1;
            step(&mut m, ACT_IDLE, 0, false, t);
        }
        t += 1;
        let r = step(&mut m, ACT_IDLE, 0, true, t);
        assert!(matches!(r, Some(Request::Script { id: crate::script::HEAVY_HOOK, .. })), "{r:?}");
    }

    #[test]
    fn a_dash_after_the_punch_is_no_beat() {
        let mut m = Moves::new();
        let mut t = 100;
        step(&mut m, ACT_IDLE, 0, true, t);
        for anim in [0x67, 0x69] {
            t += 1;
            step(&mut m, ACT_PUNCHING, anim, false, t);
        }
        // (cut into the dash: the X after it is the dash strike's, or a new string)
        for _ in 0..6 {
            t += 1;
            step(&mut m, ACT_ER_DASH, 0, false, t);
        }
        for _ in 0..4 {
            t += 1;
            step(&mut m, ACT_IDLE, 0, false, t);
        }
        t += 1;
        let r = step(&mut m, ACT_IDLE, 0, true, t);
        assert!(!matches!(r, Some(Request::Script { id: crate::script::HEAVY_HOOK, .. })), "{r:?}");
    }

    #[test]
    fn the_fists_air_blows_hold_him_up_only_so_often_a_jump() {
        const ACT_JUMP: u32 = 0x0300_0880;
        let mut m = Moves::new();
        let mut t = 100;
        let back_x = |m: &mut Moves, t: &mut u32, action: u32| {
            let state = sm64::SM64MarioState { action, health: 0x880, ..Default::default() };
            *t += 1;
            m.tick(false, false, false, false, false, true, false, &state, 0, false, 0.0, (-1.0, 0.0), None, false, false, *t);
            *t += 1;
            m.tick(false, false, true, false, false, true, false, &state, 0, false, 0.0, (-1.0, 0.0), None, false, false, *t)
        };
        let dropkick = |r: Option<Request>| matches!(r, Some(Request::Script { id: crate::script::FIST_DROPKICK, .. }));
        assert!(dropkick(back_x(&mut m, &mut t, ACT_JUMP)));
        assert!(dropkick(back_x(&mut m, &mut t, ACT_JUMP)));
        assert!(!dropkick(back_x(&mut m, &mut t, ACT_JUMP)));
        // (down again, a new jump)
        let state = sm64::SM64MarioState { action: ACT_IDLE, health: 0x880, ..Default::default() };
        t += 1;
        m.tick(false, false, false, false, false, true, false, &state, 0, false, 0.0, (0.0, 0.0), None, false, false, t);
        assert!(dropkick(back_x(&mut m, &mut t, ACT_JUMP)));
    }

    #[test]
    fn a_pair_finisher_once_a_string() {
        let mut m = Moves::new();
        assert_eq!(m.take_mix(), None);
        m.swapped = Some(crate::weapons::HAMMER);
        assert_eq!(m.take_mix(), Some(crate::weapons::HAMMER));
        // (taken: once a swap)
        assert_eq!(m.take_mix(), None);
        m.mixed();
        m.swapped = Some(crate::weapons::CHOMP);
        assert_eq!(m.take_mix(), None);
        // (the string over: the next one may mix again)
        let state = sm64::SM64MarioState { action: ACT_IDLE, health: 0x880, ..Default::default() };
        m.tick(false, false, false, false, false, true, false, &state, 0, false, 0.0, (0.0, 0.0), None, false, false, 500);
        m.swapped = Some(crate::weapons::CHOMP);
        assert_eq!(m.take_mix(), Some(crate::weapons::CHOMP));
    }

    #[test]
    fn the_dodge_offset_goes_on_with_every_weapons_string() {
        // (the blows done so far: the next one comes)
        assert_eq!(action(offset_step(FISTS, 1, true)), Some((ACT_PUNCHING, 3)));
        assert_eq!(action(offset_step(FISTS, 2, true)), Some((ACT_PUNCHING, 6)));
        assert_eq!(action(offset_step(FISTS, 5, true)), Some((ACT_ER_CHAIN, 0)));
        assert_eq!(action(offset_step(HAMMER, 1, true)), Some((ACT_ER_HAMMER, 1)));
        assert_eq!(action(offset_step(HAMMER, 7, true)), Some((ACT_ER_HAMMER, 2)));
        assert_eq!(action(offset_step(CHOMP, 1, true)), Some((ACT_ER_CHOMP, 1)));
        assert_eq!(action(offset_step(CHOMP, 5, true)), Some((ACT_ER_CHOMP, 2)));
        assert_eq!(script(offset_step(SWORD, 1, true)), Some(crate::script::SW_S2));
        assert_eq!(script(offset_step(SWORD, 3, true)), Some(crate::script::SW_S4));
        assert_eq!(script(offset_step(SWORD, 4, true)), Some(crate::script::SW_S1));
        assert_eq!(action(offset_step(RANG, 2, true)), Some((ACT_ER_THROW, 0)));
        assert!(offset_step(RANG, 2, false).is_none());
    }
}
