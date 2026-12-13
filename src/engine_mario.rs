//! Mario rendered by the game itself: the Vagabond chest piece (bd_m_1280, built by
//! tools/build_mario_parts.py) carries Mario's mesh, each SM64 body part skinned 100% to one
//! skeleton bone with an identity bind. Every frame we write SM64's part matrices into those
//! bones' model pose (character space), after the game's animation and before rendering.

use std::sync::Mutex;

use glam::{Mat3, Quat, Vec3};

use crate::{explore, log};

/// SM64 part -> skeleton bone (same list as tools/build_mario_parts.py; the hammer's comes from
/// the asset build, `hammer_bone`).
const PART_BONES: [&str; HAMMER] = [
    "", "Pelvis_Mantle", "Spine2", "Neck", "L_ShoulderArmor", "L_Pectoral", "Collar", "R_Shoulder", "R_Pectoral", "Spine2_Mantle", "L_Hip", "SpineArmor1", "Spine_Mantle", "R_Hip", "SpineArmor2", "L_Shoulder",
    // eye variants (open, half, closed, dead): only the one SM64 is drawing is shown
    "L_UpArmTwist", "L_Elbow", "L_ForeArmTwist", "L_ForeArmTwist1",
    // the peace-sign right hand (star dance), shown instead of the fist
    "R_Elbow",
];
/// SM64's body parts (0..16) plus the eye variants (16..20), the peace sign (20), the hammer (21)
/// and the gear (assets/gear.rs): three boomerangs, the Chain Chomp, its jaw, its chain's links.
pub const SM64_PARTS: usize = 16;
pub const PARTS: usize = 39;
/// Mario's hammer (hammer.rs), hidden in his hand unless it's out
pub const HAMMER: usize = 21;
/// the boomerangs (boomerang.rs), one part each
pub const RANG: usize = 22;
pub const RANGS: usize = 3;
/// the Chain Chomp (chomp.rs): its ball, its lower jaw, its chain's links (in pairs)
pub const CHOMP: usize = 25;
pub const JAW: usize = 26;
pub const CHAIN: usize = 27;
pub const CHAIN_LINKS: usize = 4;
/// the trap kit (assets/kit.rs, in the gauntlets; traps.rs, rock.rs): two bananas, the green and
/// the red shell, the Bob-omb, the spring, the Rock Mushroom's boulder; and the Star Sword
/// (sword.rs), the same way in the gauntlets
pub const KIT: usize = 31;
pub const KIT_PARTS: usize = 8;
pub const KIT_BANANA: usize = KIT;
pub const KIT_GREEN_SHELL: usize = KIT + 2;
pub const KIT_RED_SHELL: usize = KIT + 3;
pub const KIT_BOMB: usize = KIT + 4;
pub const KIT_SPRING: usize = KIT + 5;
pub const KIT_ROCK: usize = KIT + 6;
pub const KIT_SWORD: usize = KIT + 7;
const _: () = assert!(KIT + KIT_PARTS == PARTS);
/// The bones the gear goes on, part by part from RANG: the chest piece skins them all, and none
/// is above another bone of Mario's (map_bones checks) or carries much below it (a calf would have
/// dragged the Tarnished's feet, and their footsteps, along)
pub const GEAR_BONES: [&str; KIT - RANG] = [
    "R_ForeArmTwist1", "R_UpArmTwist", "R_UpArmTwist1",
    "L_UpArmTwist1", "R_ThighTwist",
    "L_Hand", "R_Hand", "L_Thigh_Skirt", "R_Thigh_Skirt",
];

/// The kart (kartmesh.rs, in the legs piece): its parts' poses this frame in character space, and
/// whether its bones are there to show them (assets::KART_FILE: else the overlay draws it, hud.rs).
/// Its own list, apart from Mario's PARTS (the co-op pose packet stays as it is).
pub const KART_PARTS: usize = crate::kartplay::PARTS;
pub static KART: Mutex<Option<[PartPose; KART_PARTS]>> = Mutex::new(None);
static KART_DRAWN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The kart's parts have bones in the player's skeleton (it's drawn by the game itself).
pub fn kart_drawn() -> bool {
    KART_DRAWN.load(std::sync::atomic::Ordering::Relaxed)
}

/// The bone the asset build put the hammer on (assets::HAMMER_BONE_FILE), if it did.
fn hammer_bone() -> Option<String> {
    static NAME: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    NAME.get_or_init(|| std::fs::read_to_string(crate::paths::file(crate::assets::HAMMER_BONE_FILE)).ok().map(|s| s.trim().to_string()).filter(|s| !s.is_empty()))
        .clone()
}
/// SM64's right hand part, and our peace-sign copy of it
const RIGHT_HAND: usize = 9;
const LEFT_HAND: usize = 6;
const PEACE: usize = 20;
/// Triangles SM64 draws for the right hand as a fist (the peace sign has more)
pub const FIST_TRIANGLES: usize = 46;
const HEAD: usize = 3;
/// SM64 eye texture cells for the variant parts 16..20
const EYE_CELLS: [u8; 4] = [5, 6, 7, 8];
/// Into the head, in the head part's mesh space (metres): minus the eyes' mean normal (0.185, 0.983, 0
/// in SM64's head space, X mirrored) times 6 mm.
const EYE_TUCK: Vec3 = Vec3::new(0.185 * 0.006, -0.983 * 0.006, 0.0);
/// Mario's model scale inside SM64's part matrices (the mesh already has it baked in).
const MODEL_SCALE: f32 = 0.25;

/// One part's transform relative to Mario, in (mirrored) ER world axes, metres.
#[derive(Clone, Copy)]
pub struct PartPose {
    pub rot: Quat,
    pub pos: Vec3,
    /// ~0 hides the part (unused eye variants)
    pub scale: f32,
    /// on top of `scale`, along the part's own axes: the weapons' squash and stretch (1 1 1 for
    /// the rest)
    pub stretch: Vec3,
}

/// A part's matrix (column vectors: its axes in the world, model scale taken out) split into its
/// own size (`grow`: a punching fist's), its turn and the body's squash on its piece (along its
/// own axes). The body's squash is the same in every part: up by `k` and across by 1/sqrt(k)
/// (er_moves.c), so the size is the cube root of the matrix's determinant (the squash keeps the
/// volume) and the squash's `k` how much more than that its world up row is.
fn squashed(a: Mat3) -> (f32, Mat3, Vec3) {
    let det = a.determinant().abs();
    let grow = det.cbrt();
    if !grow.is_finite() || grow < 0.1 {
        let g = (a.x_axis.length() + a.y_axis.length() + a.z_axis.length()) / 3.0;
        let g = if g.is_finite() && g > 0.1 { g } else { 1.0 };
        return (g, a * (1.0 / g), Vec3::ONE);
    }
    let k = (a.row(1).length() / grow).clamp(0.5, 2.0);
    if (k - 1.0).abs() < 0.01 {
        return (grow, a * (1.0 / grow), Vec3::ONE);
    }
    let across = 1.0 / k.sqrt();
    let world = Vec3::new(across, k, across);
    // (its turn: the squash taken out of each world row)
    let r = Mat3::from_cols(a.x_axis / (world * grow), a.y_axis / (world * grow), a.z_axis / (world * grow));
    (grow, r, along_own_axes(r, world))
}

/// A squash `world` along the world's axes on a piece turned by `r` (its axes the columns): how
/// much along each of its own axes (near enough: what a scale along its own axes can show).
fn along_own_axes(r: Mat3, world: Vec3) -> Vec3 {
    let on = |axis: Vec3| {
        let axis = axis.normalize_or(Vec3::Y);
        (axis * axis * world * world).element_sum().sqrt()
    };
    Vec3::new(on(r.x_axis), on(r.y_axis), on(r.z_axis))
}

/// Smash-style life between the moves: a squash on landing, a stretch on take-off, sprung (it
/// overshoots a little and settles), for all of him but a scripted move's own squash. `k` 1 is
/// none; its speed. Game thread only.
struct Spring {
    k: f32,
    v: f32,
}
static SPRING: Mutex<Spring> = Mutex::new(Spring { k: 1.0, v: 0.0 });
/// the spring's stiffness (rad/s) and damping: a bounce about a fifth of a second long
const SPRING_W: f32 = 30.0;
const SPRING_DAMP: f32 = 0.42;

/// After an SM64 tick (`was` / `now` his actions, `fall` his speed down the tick before, SM64
/// units a tick): his body squashed and stretched by the landing or take-off (`parts` this tick's,
/// round his feet; what's in his hands with him, not what's far off: a flying boomerang).
pub fn spring(parts: &mut [PartPose; PARTS], was: u32, now: u32, fall: f32, rise: f32, own_squash: bool) {
    const AIR: u32 = 0x800;
    // (SM64's own squash on him this tick, a move's (er_moves.c): his pelvis's piece squashed)
    let own_squash = own_squash || (parts[1].stretch - Vec3::ONE).abs().max_element() > 0.005;
    let mut s = SPRING.lock().unwrap_or_else(|e| e.into_inner());
    if own_squash {
        *s = Spring { k: 1.0, v: 0.0 };
        return;
    }
    if was & AIR != 0 && now & AIR == 0 {
        // (landing: the harder, the lower)
        let hard = ((fall - 12.0) / 60.0).clamp(0.0, 1.0);
        s.v -= 3.4 + 4.2 * hard;
    } else if was & AIR == 0 && now & AIR != 0 && rise > 15.0 {
        s.v += 4.0;
    }
    // (a few small steps: steady)
    let dt = 1.0 / 30.0 / 4.0;
    for _ in 0..4 {
        let acc = -SPRING_W * SPRING_W * (s.k - 1.0) - 2.0 * SPRING_DAMP * SPRING_W * s.v;
        s.v += acc * dt;
        s.k += s.v * dt;
    }
    s.k = s.k.clamp(0.75, 1.25);
    if (s.k - 1.0).abs() < 0.004 && s.v.abs() < 0.05 {
        *s = Spring { k: 1.0, v: 0.0 };
        return;
    }
    let k = s.k;
    drop(s);
    squash_parts(parts, k);
}

/// His whole body squashed up by `k` (across by 1/sqrt k) round his feet: the parts' places and
/// their pieces; what's in his hands with them (within reach), not what's far off.
pub fn squash_parts(parts: &mut [PartPose; PARTS], k: f32) {
    let across = 1.0 / k.sqrt();
    let world = Vec3::new(across, k, across);
    for p in parts.iter_mut().skip(1) {
        if p.pos.length() > 1.6 {
            continue;
        }
        p.pos *= world;
        let r = Mat3::from_quat(p.rot);
        p.stretch *= along_own_axes(r, world);
    }
}

/// Smash-style: SM64 snaps to a new animation in one tick; the pose shown a moment before is blended
/// out over CUT_SECS instead, eased (the new one comes in fast and settles). Not into a blow (a
/// strike stays crisp) nor a scripted move (it blends itself in, script.rs).
const CUT_SECS: f32 = 0.085;
/// a weapon part whose grip (its place) is this near his right hand is in it (m): the hammer slung
/// on his back, the Chain Chomp on its chain aren't
const HELD_REACH: f32 = 0.15;
static SHOWN: Mutex<Option<([PartPose; PARTS], std::time::Instant)>> = Mutex::new(None);
static CUT: Mutex<Option<([PartPose; PARTS], std::time::Instant)>> = Mutex::new(None);

/// How far a blend out of a snap has his hands from where the tick put them (left, right: the
/// place, and the right one's turn): what's drawn on them goes with them (imbuefx.rs).
static HAND_SHIFT: Mutex<[(Vec3, Quat); 2]> = Mutex::new([(Vec3::ZERO, Quat::IDENTITY); 2]);

pub fn hand_shift() -> [(Vec3, Quat); 2] {
    *HAND_SHIFT.lock().unwrap_or_else(|e| e.into_inner())
}

/// The share of the way from the last SM64 tick's pose to the next one his pose is drawn at now
/// (lib.rs sets it each frame): what's drawn on him uses the same.
static ALPHA: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

pub fn set_alpha(a: f32) {
    ALPHA.store(a.clamp(0.0, 1.0).to_bits(), std::sync::atomic::Ordering::Relaxed);
}

pub fn alpha() -> f32 {
    f32::from_bits(ALPHA.load(std::sync::atomic::Ordering::Relaxed))
}

/// The spring's squash now (1: none), for what's drawn on him (lib.rs: the imbue's anchors).
pub fn spring_k() -> f32 {
    SPRING.lock().unwrap_or_else(|e| e.into_inner()).k
}

/// Death, a respawn, a load: nothing of the blends and the spring kept.
pub fn reset_fluid() {
    *SHOWN.lock().unwrap_or_else(|e| e.into_inner()) = None;
    *CUT.lock().unwrap_or_else(|e| e.into_inner()) = None;
    *HAND_SHIFT.lock().unwrap_or_else(|e| e.into_inner()) = [(Vec3::ZERO, Quat::IDENTITY); 2];
    *SPRING.lock().unwrap_or_else(|e| e.into_inner()) = Spring { k: 1.0, v: 0.0 };
}

/// His animation just changed (lib.rs): from the pose shown now.
pub fn cut() {
    // (only a pose shown just now: one from before a cutscene, the follow mode or a respawn isn't
    // where he is)
    let shown = *SHOWN.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((from, _)) = shown.filter(|(_, at)| at.elapsed().as_secs_f32() < 0.1) {
        *CUT.lock().unwrap_or_else(|e| e.into_inner()) = Some((from, std::time::Instant::now()));
    }
}

/// The pose to show this frame, out of a cut's blend (his body: the parts, the eyes, the peace
/// sign; the weapons pose themselves); kept as the pose shown.
pub fn crossfade(pose: [PartPose; PARTS]) -> [PartPose; PARTS] {
    let mut out = pose;
    let mut shift = [(Vec3::ZERO, Quat::IDENTITY); 2];
    let mut cut = CUT.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((from, at)) = cut.as_ref() {
        let k = at.elapsed().as_secs_f32() / CUT_SECS;
        if k >= 1.0 {
            *cut = None;
        } else {
            let w = 1.0 - (1.0 - k).powi(3);
            for i in 1..HAMMER {
                if from[i].pos.distance(pose[i].pos) < BLEND_JUMP {
                    out[i].pos = from[i].pos.lerp(pose[i].pos, w);
                    out[i].rot = from[i].rot.slerp(pose[i].rot, w);
                    out[i].stretch = from[i].stretch.lerp(pose[i].stretch, w);
                }
            }
            // (what's in his right hand goes with it, as held: the hammer, the sword, a boomerang;
            // not what's on his back, flying or on its chain)
            let (h0, h1) = (pose[RIGHT_HAND], out[RIGHT_HAND]);
            let turn = (h1.rot * h0.rot.inverse()).normalize();
            shift = [(out[LEFT_HAND].pos - pose[LEFT_HAND].pos, Quat::IDENTITY), (h1.pos - h0.pos, turn)];
            for i in HAMMER..PARTS {
                if pose[i].scale > 0.05 && pose[i].pos.distance(h0.pos) < HELD_REACH {
                    out[i].pos = h1.pos + turn * (pose[i].pos - h0.pos);
                    out[i].rot = (turn * pose[i].rot).normalize();
                }
            }
        }
    }
    drop(cut);
    *HAND_SHIFT.lock().unwrap_or_else(|e| e.into_inner()) = shift;
    *SHOWN.lock().unwrap_or_else(|e| e.into_inner()) = Some((out, std::time::Instant::now()));
    out
}

/// Part poses relative to Mario from one SM64 tick's matrices; None if the layout is unexpected.
pub fn relative_parts(mats: &[f32], count: i32, mario: [f32; 3], eye_cell: u8, peace: bool) -> Option<[PartPose; PARTS]> {
    if (count as usize) < SM64_PARTS || mats.len() < SM64_PARTS * 16 {
        return None;
    }
    let mut out = [PartPose { rot: Quat::IDENTITY, pos: Vec3::ZERO, scale: 1.0, stretch: Vec3::ONE }; PARTS];
    for (i, p) in out.iter_mut().enumerate().take(SM64_PARTS).skip(1) {
        let m = &mats[i * 16..i * 16 + 16];
        // row-vector storage: rows of M are the columns of the column-vector matrix
        let a = Mat3::from_cols(Vec3::new(m[0], m[1], m[2]), Vec3::new(m[4], m[5], m[6]), Vec3::new(m[8], m[9], m[10]))
            * (1.0 / MODEL_SCALE);
        // SM64 grows the fist on a punch and the foot on a kick (up to 3x): that scale is in the
        // matrix on top of the model scale; and a move's squash (er_moves.c) squashes his whole
        // body (up `k`, across 1/sqrt k) on top of that: each part's piece squashed with it
        let (grow, rot, stretch) = squashed(a);
        p.scale = grow;
        p.stretch = stretch;
        let q = Quat::from_mat3(&rot).normalize();
        // SM64 is mirrored on X: S R S
        p.rot = Quat::from_xyzw(q.x, -q.y, -q.z, q.w);
        let t = Vec3::new(m[12] - mario[0], m[13] - mario[1], m[14] - mario[2]) * crate::scale();
        p.pos = Vec3::new(-t.x, t.y, t.z);
    }
    // Mega Mario (mega.rs): his parts are already where his bigger world puts them; their meshes
    // grow with him (and while he grows, all of him: the steps up and down of the mushroom)
    let (visual, size) = (crate::mega::visual(), crate::size_factor());
    for p in out.iter_mut().take(SM64_PARTS).skip(1) {
        p.pos *= visual;
        p.scale *= size * visual;
    }
    // right hand: fist or peace sign (the hidden one shrinks; it only swaps twice per star dance)
    out[PEACE] = PartPose { scale: if peace { out[RIGHT_HAND].scale } else { 0.01 }, ..out[RIGHT_HAND] };
    if peace {
        out[RIGHT_HAND].scale = 0.01;
    }
    // the hammer and the gear hide in the right hand (hammer.rs, boomerang.rs, chomp.rs show them)
    for p in HAMMER..PARTS {
        out[p] = PartPose { scale: 0.01, ..out[RIGHT_HAND] };
    }
    // eyes ride the head; only the variant SM64 is drawing is visible
    for (k, &cell) in EYE_CELLS.iter().enumerate() {
        // hidden variants stay full size, tucked 6 mm into the head behind the visible one (scaling
        // them away made the game's motion blur smear every blink; zero scale also darkened the model)
        let head = out[HEAD];
        let pos = if cell == eye_cell { head.pos } else { head.pos + head.rot * EYE_TUCK * size * visual };
        out[SM64_PARTS + k] = PartPose { pos, ..head };
    }
    Some(out)
}

/// Between two ticks a part that moved this far (m) jumped (a teleport, a part shown again): it
/// isn't blended. The Chain Chomp and its chain go round metres from his hand in a tick (the
/// cyclone), so they get further, and go round his hand, not across.
const BLEND_JUMP: f32 = 2.0;
const BLEND_JUMP_CHOMP: f32 = 8.0;

/// The pose a share `t` of the way from one tick's to the next's.
pub fn blend(a: &[PartPose; PARTS], b: &[PartPose; PARTS], t: f32) -> [PartPose; PARTS] {
    let mut out = *b;
    for i in 0..PARTS {
        let chomp = (CHOMP..CHAIN + CHAIN_LINKS).contains(&i);
        if a[i].pos.distance(b[i].pos) < if chomp { BLEND_JUMP_CHOMP } else { BLEND_JUMP } {
            out[i].pos = if chomp { round_hand(a, b, i, t) } else { a[i].pos.lerp(b[i].pos, t) };
            out[i].rot = a[i].rot.slerp(b[i].rot, t);
            out[i].stretch = a[i].stretch.lerp(b[i].stretch, t);
            // (a fist growing on a punch, a weapon popping out: smooth between the ticks too; not
            // the hand and the peace sign, which swap in one go)
            if i != RIGHT_HAND && i != PEACE {
                out[i].scale = a[i].scale + (b[i].scale - a[i].scale) * t;
            }
        }
    }
    out
}

/// Part `i`'s place between two ticks, round his right hand: its angle about it the short way, its
/// distance and height from it in between (a straight line cut across a swing, inside the chain).
fn round_hand(a: &[PartPose; PARTS], b: &[PartPose; PARTS], i: usize, t: f32) -> Vec3 {
    let hand = a[RIGHT_HAND].pos.lerp(b[RIGHT_HAND].pos, t);
    let (da, db) = (a[i].pos - a[RIGHT_HAND].pos, b[i].pos - b[RIGHT_HAND].pos);
    let (ra, rb) = (da.with_y(0.0).length(), db.with_y(0.0).length());
    let (ya, yb) = (da.x.atan2(da.z), db.x.atan2(db.z));
    let turn = (yb - ya + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
    let yaw = ya + turn * t;
    let r = ra + (rb - ra) * t;
    hand + Vec3::new(yaw.sin() * r, da.y + (db.y - da.y) * t, yaw.cos() * r)
}

/// The pose to show this frame, in character space (set by the Mario frame, applied by `apply`).
pub static POSE: Mutex<Option<[PartPose; PARTS]>> = Mutex::new(None);

/// An enemy's grab (grab.rs) moves the Tarnished with its animation, not only his position: a
/// troll lifting him to its mouth raises his pelvis bone, a boss swinging him turns it. Mario's
/// pose replaces every bone of his, so meanwhile it follows that bone (the parent of Mario's pelvis
/// bone): how far it moved and turned from where it was just before. ROOT_FOLLOW turns it on;
/// ROOT holds that bone's pose before the grab (rest), the blend in or out and since when, and the
/// offset in use (character space, for the camera).
pub static ROOT_FOLLOW: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
struct Root {
    rest: Option<(Vec3, Quat)>,
    on: bool,
    since: std::time::Instant,
    offset: Vec3,
}
static ROOT: Mutex<Option<Root>> = Mutex::new(None);
/// blending into and out of following the bone (s)
const ROOT_BLEND: f32 = 0.15;

/// How far the grab's animation has moved Mario from where the game holds the Tarnished (character
/// space, m).
pub fn root_offset() -> Vec3 {
    ROOT.lock().unwrap_or_else(|e| e.into_inner()).as_ref().map_or(Vec3::ZERO, |r| r.offset)
}

/// The pose bone `pose` (character space) followed onto the root bone's move: `rest` where the
/// root was, `now` where it is, `w` how much (0-1).
fn follow_root(pose: (Vec3, Quat), rest: (Vec3, Quat), now: (Vec3, Quat), w: f32) -> (Vec3, Quat) {
    let turn = (now.1 * rest.1.inverse()).normalize();
    let pos = now.0 + turn * (pose.0 - rest.0);
    let rot = (turn * pose.1).normalize();
    (pose.0.lerp(pos, w), pose.1.slerp(rot, w).normalize())
}

/// Converts world-relative part poses to the character space of a character facing `char_rot`.
pub fn to_character(parts: &[PartPose; PARTS], char_rot: Quat) -> [PartPose; PARTS] {
    let inv = char_rot.inverse();
    parts.map(|p| PartPose { rot: (inv * p.rot).normalize(), pos: inv * p.pos, ..p })
}

struct BoneMap {
    skeleton: usize,
    bones: [usize; PARTS],
    /// the kart's (usize::MAX: none)
    kart: [usize; KART_PARTS],
}

static BONES: Mutex<Option<BoneMap>> = Mutex::new(None);

fn c_str(p: usize) -> Option<String> {
    if p == 0 || !explore::readable(p & !7, 72) {
        return None;
    }
    let mut s = Vec::new();
    for k in 0..64 {
        let b = unsafe { *((p + k) as *const u8) };
        if b == 0 {
            break;
        }
        s.push(b);
    }
    String::from_utf8(s).ok()
}

/// A skeleton's bone names (colossus.rs: an enemy's).
pub fn bone_names(skeleton: usize) -> Option<Vec<String>> {
    let names = explore::read_u64(skeleton + 0x30)? as usize;
    let count = (explore::read_u64(skeleton + 0x38)? as u32 as usize).min(1024);
    if names == 0 || !explore::readable(names, count * 16) {
        return None;
    }
    Some((0..count).map(|i| c_str(unsafe { *((names + i * 16) as *const usize) } & !1).unwrap_or_default()).collect())
}

/// Another character's pose after its animation (colossus.rs: an enemy's): its skeleton, its model
/// pose (hkQsTransform, 0x30 a bone, the translation first: model space) and its bone count,
/// validated once per change of its buffers.
pub fn pose_of(chr: usize) -> Option<(usize, usize, usize)> {
    // (a slot per character; one that failed waits a while before it's looked at again)
    type Slot = (usize, Option<(usize, PoseLayout)>, Option<std::time::Instant>);
    static CACHE: Mutex<Vec<Slot>> = Mutex::new(Vec::new());
    let raw = |a: usize| unsafe { *(a as *const usize) };
    let mut cache = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    let i = match cache.iter().position(|e| e.0 == chr) {
        Some(i) => i,
        None => {
            if cache.len() >= 8 {
                cache.remove(0);
            }
            cache.push((chr, None, None));
            cache.len() - 1
        }
    };
    if cache[i].2.is_some_and(|t| t.elapsed().as_secs_f32() < 2.0) {
        return None;
    }
    match pose_layout_in(chr, raw, &mut cache[i].1) {
        Some(l) => {
            cache[i].2 = None;
            Some((l.skeleton, l.model, l.count))
        }
        None => {
            cache[i].2 = Some(std::time::Instant::now());
            None
        }
    }
}

fn map_bones(skeleton: usize) -> Option<BoneMap> {
    let names = explore::read_u64(skeleton + 0x30)? as usize;
    let count = (explore::read_u64(skeleton + 0x38)? as u32 as usize).min(1024);
    if names == 0 || !explore::readable(names, count * 16) {
        return None;
    }
    let all: Vec<String> = (0..count).map(|i| c_str(unsafe { *((names + i * 16) as *const usize) } & !1).unwrap_or_default()).collect();
    let mut bones = [usize::MAX; PARTS];
    for (i, name) in PART_BONES.iter().enumerate().skip(1) {
        let Some(b) = all.iter().position(|n| n == name) else {
            log(format!("engine mario: bone {name} not found in {count} names (first {:?}, raw {:#x})", all.iter().take(5).collect::<Vec<_>>(), unsafe { *(names as *const usize) }));
            return None;
        };
        bones[i] = b;
    }
    // (without it, or on a skeleton without that bone, the hammer just isn't seen)
    if let Some(name) = hammer_bone() {
        bones[HAMMER] = all.iter().position(|n| *n == name).unwrap_or(usize::MAX);
    }
    // the gear's bones, only if the asset build put the gear in (assets::GEAR_FILE), and none
    // above a bone of Mario's (its size and place would carry him along)
    let gear = std::fs::read_to_string(crate::paths::file(crate::assets::GEAR_FILE)).is_ok_and(|s| s.trim() == "1");
    let parents = explore::read_u64(skeleton + 0x20).map(|p| p as usize).filter(|&p| p != 0 && explore::readable(p & !7, count * 2 + 8));
    let parent_of = |b: usize| parents.filter(|_| b < count).map_or(-1, |p| unsafe { *((p + b * 2) as *const i16) });
    for (k, name) in GEAR_BONES.iter().enumerate().filter(|_| gear) {
        let Some(b) = all.iter().position(|n| n == name) else { continue };
        let above_mario = bones[1..RANG].iter().filter(|&&m| m < count).any(|&m| {
            let mut p = parent_of(m);
            let mut steps = 0;
            while p >= 0 && steps < 64 {
                if p as usize == b {
                    return true;
                }
                p = parent_of(p as usize);
                steps += 1;
            }
            false
        });
        if above_mario || parents.is_none() || bones[..RANG].contains(&b) {
            log(format!("engine mario: gear bone {name} skipped (above a bone of Mario's, or taken)"));
            continue;
        }
        bones[RANG + k] = b;
    }
    // the trap kit's bones (in the gauntlets, assets::KIT_FILE), by the same rule
    let kit: Vec<String> = std::fs::read_to_string(crate::paths::file(crate::assets::KIT_FILE)).unwrap_or_default().lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect();
    for (k, name) in kit.iter().enumerate().take(KIT_PARTS) {
        let Some(b) = all.iter().position(|n| n == name) else { continue };
        let above_mario = bones[1..RANG].iter().filter(|&&m| m < count).any(|&m| {
            let mut p = parent_of(m);
            let mut steps = 0;
            while p >= 0 && steps < 64 {
                if p as usize == b {
                    return true;
                }
                p = parent_of(p as usize);
                steps += 1;
            }
            false
        });
        if above_mario || parents.is_none() || bones[..KIT].contains(&b) {
            log(format!("engine mario: kit bone {name} skipped (above a bone of Mario's, or taken)"));
            continue;
        }
        bones[KIT + k] = b;
    }
    // the kart's bones (in the legs piece, assets::KART_FILE), by the same rule, all or none
    let names: Vec<String> = std::fs::read_to_string(crate::paths::file(crate::assets::KART_FILE)).unwrap_or_default().lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect();
    let mut kart = [usize::MAX; KART_PARTS];
    for (k, name) in names.iter().enumerate().take(KART_PARTS) {
        let Some(b) = all.iter().position(|n| n == name) else { continue };
        let above_mario = bones[1..].iter().filter(|&&m| m < count).any(|&m| {
            let mut p = parent_of(m);
            let mut steps = 0;
            while p >= 0 && steps < 64 {
                if p as usize == b {
                    return true;
                }
                p = parent_of(p as usize);
                steps += 1;
            }
            false
        });
        if above_mario || parents.is_none() || bones.contains(&b) || kart.contains(&b) {
            log(format!("engine mario: kart bone {name} skipped (above a bone of Mario's, or taken)"));
            continue;
        }
        kart[k] = b;
    }
    if kart.contains(&usize::MAX) {
        kart = [usize::MAX; KART_PARTS];
    }
    log(format!("engine mario: skeleton {skeleton:#x} ({count} bones), part bones {:?}, kart bones {:?}", &bones[1..], kart));
    Some(BoneMap { skeleton, bones, kart })
}

#[derive(Clone, Copy, PartialEq)]
struct PoseLayout {
    imp: usize,
    skeleton: usize,
    model: usize,
    local: usize,
    parents: usize,
    count: usize,
}

static LAYOUT: Mutex<Option<(usize, PoseLayout)>> = Mutex::new(None);

/// The player's pose buffers, validated once per change of any pointer.
fn pose_layout(chr: usize, raw: impl Fn(usize) -> usize) -> Option<PoseLayout> {
    pose_layout_in(chr, raw, &mut LAYOUT.lock().unwrap_or_else(|e| e.into_inner()))
}

/// pose_layout with its own cache slot (the co-op partners' are apart from the player's: the
/// animation hook checks the player's).
fn pose_layout_in(chr: usize, raw: impl Fn(usize) -> usize, cached: &mut Option<(usize, PoseLayout)>) -> Option<PoseLayout> {
    if let Some((c, l)) = *cached {
        // cheap check: same character, same importer, same buffers
        if c == chr && raw(chr + 0x398) == l.imp && raw(l.imp + 0x60) == l.model && raw(l.imp + 0x50) == l.local {
            return Some(l);
        }
    }
    let imp = explore::read_u64(chr + 0x398)? as usize;
    let skeleton = explore::read_u64(imp + 0x48)? as usize;
    let model = explore::read_u64(imp + 0x60)? as usize;
    let count = explore::read_u64(imp + 0x68)? as u32 as usize;
    let local = explore::read_u64(imp + 0x50)? as usize;
    let local_count = explore::read_u64(imp + 0x58)? as u32 as usize;
    let parents = explore::read_u64(skeleton + 0x20)? as usize;
    let parent_count = explore::read_u64(skeleton + 0x28)? as u32 as usize;
    if count == 0 || count > 1024 || local_count != count || parent_count != count {
        return None;
    }
    if !explore::readable(model, count * 0x30) || !explore::readable(local, count * 0x30) || !explore::readable(parents & !7, count * 2 + 8) {
        return None;
    }
    let l = PoseLayout { imp, skeleton, model, local, parents, count };
    *cached = Some((chr, l));
    Some(l)
}

/// Where the game's character animation job has just written a pose (found with a hardware
/// watchpoint on a bone; run for every character, on the game's worker threads): right after the call that
/// writes the model pose (the job goes on to hand the bones to rendering, so later is too late),
/// and the job's return as a fallback. By their bytes (version.rs): the first right after its call to
/// hkaPose::syncModelSpace, the second right after the job's call to the first's function.
const ANIM_DONE: [(&str, &str, isize); 2] = [
    ("the animation job's pose", "48 89 7c 24 30 e8 ?? ?? ?? ?? 48 8b 4b 10 48 8b d0 48 8b f8 e8 ?? ?? ?? ?? 48 8b cf e8 ?? ?? ?? ?? 48 8b 4b 28 48 85 c9 74 08 48 8b d7 e8 ?? ?? ?? ??", 0x21),
    ("the animation job's return", "48 8b 8e 68 05 00 00 48 8b d0 e8 ?? ?? ?? ?? eb 0c 48 8b 96 98 03 00 00 e8 ?? ?? ?? ?? f3 41 0f 10 4e 08 48 8b 4e 58 e8 ?? ?? ?? ?? 48 8b 8e c0 00 00 00", 0x1d),
];

/// The renderer draws the previous frame while the next one updates: without this, Mario's bones
/// sit in the Tarnished's animated pose from the animation job until our next task runs, and
/// anything reading them in between (shadows) gets the Tarnished's shape. Putting our pose back the
/// moment the animation job is done closes that window.
pub unsafe fn install_anim_hook() {
    use ilhook::x64::{CallbackOption, HookFlags, hook_closure_jmp_back};
    for (what, pattern, offset) in ANIM_DONE {
        let Some(at) = crate::version::find(what, pattern, offset) else { continue };
        let hook = |_: *mut ilhook::x64::Registers| {
            let _ = std::panic::catch_unwind(reassert);
        };
        match unsafe { hook_closure_jmp_back(at, hook, CallbackOption::None, HookFlags::empty()) } {
            Ok(h) => {
                std::mem::forget(h);
                log(format!("engine mario: hooked {what}"));
            }
            Err(e) => log(format!("engine mario: hook on {what} failed: {e:?}")),
        }
    }
}

/// A pose the game just synced (hkaPose::syncModelSpace): if it's the player's or a cutscene copy's
/// (the hkaPose is its importer's +0x48), ours is put back. A cutscene animates the player's
/// skeleton outside the animation job our other hook follows: the Tarnished's bones moved under
/// Mario's parts and his hammer, sword, boomerangs and Chomp hung off an invisible person.
fn ours_synced(pose: usize) {
    let imp = pose.wrapping_sub(0x48);
    let player = LAYOUT.try_lock().ok().and_then(|l| l.map(|(_, l)| l.imp)) == Some(imp);
    let copy = !player && COPY_LAST.try_lock().is_ok_and(|c| c.iter().any(|e| e.1.imp == imp));
    if player || copy {
        reassert();
    }
}

/// Our pose was overwritten (the head bone isn't where we put it): write it again.
fn reassert() {
    reassert_remote();
    reassert_copies();
    if !crate::ENABLED.load(std::sync::atomic::Ordering::Relaxed) || POSE.lock().unwrap_or_else(|e| e.into_inner()).is_none() {
        return;
    }
    // (waits if one of our pose tasks is writing right now: it runs alongside the animation jobs,
    // and the animation may land after its write)
    let Some((chr, l)) = *LAYOUT.lock().unwrap_or_else(|e| e.into_inner()) else { return };
    let Some(b) = BONES.lock().unwrap_or_else(|e| e.into_inner()).as_ref().map(|m| m.bones[HEAD]) else { return };
    let Some(want) = *LAST_HEAD.lock().unwrap_or_else(|e| e.into_inner()) else { return };
    // the cached character may be gone after a load: only the live player, with the same pose
    // buffers (no memory checks here: this runs on the game's animation workers many times a frame)
    use fromsoftware_shared::FromStatic;
    let live = unsafe { eldenring::cs::WorldChrMan::instance() }
        .ok()
        .and_then(|w| w.main_player.as_ref())
        .map(|p| &p.chr_ins as *const _ as usize);
    let raw = |a: usize| unsafe { *(a as *const usize) };
    if live != Some(chr) || b >= l.count || raw(chr + 0x398) != l.imp || raw(l.imp + 0x60) != l.model {
        return;
    }
    let now = unsafe { *((l.model + b * 0x30) as *const [f32; 3]) };
    if Vec3::from(now).distance(Vec3::from(want)) > 1e-4 {
        apply(chr);
    }
}

/// Where apply last put the head bone (model space).
static LAST_HEAD: Mutex<Option<[f32; 3]>> = Mutex::new(None);

/// Writes the Mario pose into the player's render skeleton (after the game's animation, in every
/// task group up to drawing).
pub fn apply(chr: usize) {
    let Some(pose) = *POSE.lock().unwrap_or_else(|e| e.into_inner()) else { return };
    // ChrIns+0x398 CSFD4LocationHkaPoseImporter: +0x48 hkaSkeleton, +0x50 local / +0x60 model pose
    // (hkQsTransform, 0x30 each, counts at +0x58/+0x68); hkaSkeleton +0x20 parent indices.
    // Validating memory costs a slow Wine server call, and this runs ~9 times a frame: validate once,
    // then only re-validate when one of the pointers changes.
    let raw = |a: usize| unsafe { *(a as *const usize) };
    let Some(layout) = pose_layout(chr, raw) else { return };
    let PoseLayout { imp, skeleton, .. } = layout;
    let mut guard = BONES.lock().unwrap_or_else(|e| e.into_inner());
    if guard.as_ref().is_none_or(|b| b.skeleton != skeleton) {
        *guard = map_bones(skeleton);
    }
    let Some(map) = guard.as_ref() else {
        static LOGGED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
        if !LOGGED.swap(true, std::sync::atomic::Ordering::Relaxed) {
            log(format!("engine mario: bone mapping failed (importer {imp:#x}, skeleton {skeleton:#x})"));
        }
        return;
    };
    KART_DRAWN.store(map.kart[0] != usize::MAX, std::sync::atomic::Ordering::Relaxed);
    let kart = *KART.lock().unwrap_or_else(|e| e.into_inner());
    let mut extra = [(usize::MAX, PartPose { rot: Quat::IDENTITY, pos: Vec3::ZERO, scale: 1.0, stretch: Vec3::ONE }); KART_PARTS];
    if let Some(k) = kart.filter(|_| map.kart[0] != usize::MAX) {
        for i in 0..KART_PARTS {
            extra[i] = (map.kart[i], k[i]);
        }
    }
    let extra: &[(usize, PartPose)] = if kart.is_some() { &extra } else { &[] };
    if let Some(head) = write_pose(&layout, &map.bones, &pose, false, true, extra) {
        *LAST_HEAD.lock().unwrap_or_else(|e| e.into_inner()) = Some(head);
    }
}

/// Each co-op partner's last written pose: their character, its layout and bone map, where the
/// head bone was put, the pose, when. The animation job hook puts it back when the game's own
/// animation of their Tarnished overwrote it (their model flickered into the Tarnished's shape,
/// their shadow too), as it does the player's; a pose not renewed for REMOTE_KEEP is let go.
type RemoteLast = (usize, PoseLayout, [usize; PARTS], [f32; 3], [PartPose; PARTS], std::time::Instant);
static REMOTE_LAST: Mutex<Vec<RemoteLast>> = Mutex::new(Vec::new());
const REMOTE_KEEP: f32 = 0.25;

/// The animation workers, after each character's animation: each partner's pose back where the
/// game's animation overwrote it.
fn reassert_remote() {
    // (never wait here: the pose task may be writing the list)
    let Ok(list) = REMOTE_LAST.try_lock() else { return };
    if list.is_empty() {
        return;
    }
    use fromsoftware_shared::FromStatic;
    let Ok(wcm) = (unsafe { eldenring::cs::WorldChrMan::instance() }) else { return };
    let raw = |a: usize| unsafe { *(a as *const usize) };
    for (chr, l, bones, want, pose, at) in list.iter() {
        let b = bones[HEAD];
        if at.elapsed().as_secs_f32() > REMOTE_KEEP || b >= l.count {
            continue;
        }
        // (only a character still there, with the same pose buffers)
        if !wcm.player_chr_set.characters().any(|p| &p.chr_ins as *const _ as usize == *chr) || raw(chr + 0x398) != l.imp || raw(l.imp + 0x60) != l.model {
            continue;
        }
        let now = unsafe { *((l.model + b * 0x30) as *const [f32; 3]) };
        if Vec3::from(now).distance(Vec3::from(*want)) > 1e-4 {
            write_pose(l, bones, pose, false, false, &[]);
        }
    }
}

/// The cutscenes' copies of the player in Mario's set (cutscene.rs): each one's layout and bone
/// map, and its last written pose (put back when the cutscene's animation overwrites it, like the
/// partners').
type CopyLast = (usize, PoseLayout, [usize; PARTS], [f32; 3], [PartPose; PARTS]);
static COPY_LAST: Mutex<Vec<CopyLast>> = Mutex::new(Vec::new());
static COPY_LAYOUTS: Mutex<Vec<(usize, Option<(usize, PoseLayout)>)>> = Mutex::new(Vec::new());
static COPY_BONES: Mutex<Vec<(usize, Option<[usize; PARTS]>)>> = Mutex::new(Vec::new());
/// a copy's pelvis farther than this from its origin (m) is not walking: not followed
const COPY_FOLLOW_MOST: f32 = 4.0;

/// Writes Mario's pose (character space) into a cutscene's copy of the player: the cutscene walks
/// it about by its pelvis (the parent of Mario's pelvis bone), so Mario goes along flat with it.
pub fn apply_copy(chr: usize, pose: &[PartPose; PARTS]) {
    let raw = |a: usize| unsafe { *(a as *const usize) };
    let layout = {
        let mut slots = COPY_LAYOUTS.lock().unwrap_or_else(|e| e.into_inner());
        if !slots.iter().any(|s| s.0 == chr) {
            if slots.len() >= 8 {
                slots.remove(0);
            }
            slots.push((chr, None));
        }
        let Some(slot) = slots.iter_mut().find(|s| s.0 == chr) else { return };
        pose_layout_in(chr, raw, &mut slot.1)
    };
    let Some(layout) = layout else { return };
    let bones = {
        let mut maps = COPY_BONES.lock().unwrap_or_else(|e| e.into_inner());
        match maps.iter().find(|m| m.0 == layout.skeleton) {
            Some(m) => m.1,
            None => {
                let b = map_bones(layout.skeleton).map(|m| m.bones);
                if maps.len() >= 8 {
                    maps.remove(0);
                }
                maps.push((layout.skeleton, b));
                b
            }
        }
    };
    let Some(bones) = bones else { return };
    // (the pelvis's parent is never one of ours: its model pose is the cutscene's)
    let root = (bones[1] < layout.count).then(|| unsafe { *((layout.parents + bones[1] * 2) as *const i16) }).filter(|&p| p >= 0 && (p as usize) < layout.count);
    let off = root
        .map(|r| Vec3::from(unsafe { *((layout.model + r as usize * 0x30) as *const [f32; 3]) }).with_y(0.0))
        .filter(|o| o.is_finite() && o.length() < COPY_FOLLOW_MOST)
        .unwrap_or(Vec3::ZERO);
    let pose = pose.map(|p| PartPose { pos: p.pos + off, ..p });
    if let Some(head) = write_pose(&layout, &bones, &pose, false, false, &[]) {
        let mut last = COPY_LAST.lock().unwrap_or_else(|e| e.into_inner());
        let entry = (chr, layout, bones, head, pose);
        match last.iter_mut().find(|e| e.0 == chr) {
            Some(e) => *e = entry,
            None => {
                if last.len() >= 4 {
                    last.remove(0);
                }
                last.push(entry);
            }
        }
    }
}

/// The animation workers: each copy's pose back where the cutscene's animation overwrote it.
fn reassert_copies() {
    let Ok(list) = COPY_LAST.try_lock() else { return };
    if list.is_empty() {
        return;
    }
    let raw = |a: usize| unsafe { *(a as *const usize) };
    for (chr, l, bones, want, pose) in list.iter() {
        let b = bones[HEAD];
        // (only a copy still there this frame, with the same pose buffers)
        if b >= l.count || !crate::cutscene::is_live(*chr) || raw(chr + 0x398) != l.imp || raw(l.imp + 0x60) != l.model {
            continue;
        }
        let now = unsafe { *((l.model + b * 0x30) as *const [f32; 3]) };
        if Vec3::from(now).distance(Vec3::from(*want)) > 1e-4 {
            write_pose(l, bones, pose, false, false, &[]);
        }
    }
}

/// No copies any more (the cutscene is over).
pub fn clear_copies() {
    COPY_LAST.lock().unwrap_or_else(|e| e.into_inner()).clear();
}

/// Partners' poses no more (out of a session, out of Mario mode).
pub fn clear_remote() {
    REMOTE_LAST.lock().unwrap_or_else(|e| e.into_inner()).clear();
}

/// A co-op partner's layouts and bone maps (coop.rs), apart from the player's.
static REMOTE_LAYOUTS: Mutex<Vec<(usize, Option<(usize, PoseLayout)>)>> = Mutex::new(Vec::new());
static REMOTE_BONES: Mutex<Vec<(usize, Option<[usize; PARTS]>)>> = Mutex::new(Vec::new());

/// Writes a co-op partner's Mario pose (character space, as they sent it) into their character.
pub fn apply_remote(chr: usize, pose: &[PartPose; PARTS]) {
    let raw = |a: usize| unsafe { *(a as *const usize) };
    let layout = {
        let mut slots = REMOTE_LAYOUTS.lock().unwrap_or_else(|e| e.into_inner());
        if !slots.iter().any(|s| s.0 == chr) {
            if slots.len() >= 8 {
                slots.remove(0);
            }
            slots.push((chr, None));
        }
        let Some(slot) = slots.iter_mut().find(|s| s.0 == chr) else { return };
        pose_layout_in(chr, raw, &mut slot.1)
    };
    let Some(layout) = layout else { return };
    let mut maps = REMOTE_BONES.lock().unwrap_or_else(|e| e.into_inner());
    let bones = match maps.iter().find(|m| m.0 == layout.skeleton) {
        Some(m) => m.1,
        None => {
            let b = map_bones(layout.skeleton).map(|m| m.bones);
            if maps.len() >= 8 {
                maps.remove(0);
            }
            maps.push((layout.skeleton, b));
            b
        }
    };
    if let Some(bones) = bones {
        if let Some(head) = write_pose(&layout, &bones, pose, false, false, &[]) {
            let mut last = REMOTE_LAST.lock().unwrap_or_else(|e| e.into_inner());
            let entry = (chr, layout, bones, head, *pose, std::time::Instant::now());
            match last.iter_mut().find(|e| e.0 == chr) {
                Some(e) => *e = entry,
                None => {
                    if last.len() >= 4 {
                        last.remove(0);
                    }
                    last.push(entry);
                }
            }
        }
    }
}

/// Mario's pose for a skeleton outside the world (the character creation preview, menu_mario).
pub static STANDING: Mutex<Option<[PartPose; PARTS]>> = Mutex::new(None);

pub fn set_standing(parts: &[PartPose; PARTS]) {
    // facing the camera
    let pose = to_character(parts, Quat::from_rotation_y(std::f32::consts::PI));
    *STANDING.lock().unwrap_or_else(|e| e.into_inner()) = Some(pose);
}

/// The save's picture (pause menu, quit screen) is taken of a menu model, head and shoulders of
/// a person: Mario is made smaller and held up so his head is what's in it (scale, m).
const PICTURE_SIZE: f32 = 0.5;
const PICTURE_LIFT: f32 = 1.07;
/// (degrees, and about where his head is at full size, m)
const PICTURE_TILT: f32 = 25.0;
const PICTURE_HEAD: Vec3 = Vec3::new(0.0, 0.8, 0.0);

/// Mario standing still (menu_mario::still), in character space.
static STILL: Mutex<Option<[PartPose; PARTS]>> = Mutex::new(None);

pub fn set_still(parts: &[PartPose; PARTS]) {
    // facing the picture's camera, and leaning back around his head to look up at it (it looks
    // down on a person's face)
    let tilt = Quat::from_rotation_x(PICTURE_TILT.to_radians());
    let pose = to_character(parts, Quat::from_rotation_y(std::f32::consts::PI)).map(|q| PartPose { rot: (tilt * q.rot).normalize(), pos: PICTURE_HEAD + tilt * (q.pos - PICTURE_HEAD), ..q });
    *STILL.lock().unwrap_or_else(|e| e.into_inner()) = Some(pose);
}

/// In the world: the menus' Mario models stand still, so the picture is the same every time.
pub fn stand_for_picture() {
    let Some(pose) = *STILL.lock().unwrap_or_else(|e| e.into_inner()) else { return };
    let pose = pose.map(|q| PartPose { pos: q.pos * PICTURE_SIZE + Vec3::Y * PICTURE_LIFT, scale: q.scale * PICTURE_SIZE, ..q });
    *STANDING.lock().unwrap_or_else(|e| e.into_inner()) = Some(pose);
}

/// hkaPose::syncModelSpace: every skeleton's model pose goes through it, the menus' too (the
/// character creation preview isn't a ChrIns and never reaches the animation job above).
const SYNC_MODEL_CODE: (&str, isize) = ("48 8b 01 45 33 c9 48 89 5c 24 10 48 63 58 38 48 85 db 0f 8e ?? ?? ?? ?? 45 8b d1 0f 29 34 24 0f 1f 00", -0xe);

pub unsafe fn install_menu_hook() {
    use ilhook::x64::{CallbackOption, HookFlags, hook_closure_retn};
    let Some(at) = crate::version::find("the pose sync (no Mario in character creation)", SYNC_MODEL_CODE.0, SYNC_MODEL_CODE.1) else { return };
    let hook = |r: *mut ilhook::x64::Registers, original: usize| -> usize {
        let pose = unsafe { (*r).rcx } as usize;
        let sync: extern "win64" fn(usize) = unsafe { std::mem::transmute(original) };
        sync(pose);
        // (the player's or a cutscene copy's pose synced by the game after ours: ours back)
        let _ = std::panic::catch_unwind(|| ours_synced(pose));
        if HAVE_RENDS.load(std::sync::atomic::Ordering::Relaxed) && ACTIVE.load(std::sync::atomic::Ordering::Relaxed) {
            let _ = std::panic::catch_unwind(|| {
                note_importer(pose);
                if ANY.load(std::sync::atomic::Ordering::Relaxed) {
                    menu_pose(pose);
                }
            });
        }
        0
    };
    match unsafe { hook_closure_retn(at, hook, CallbackOption::None, HookFlags::empty()) } {
        Ok(h) => {
            std::mem::forget(h);
            log("engine mario: hooked the pose sync");
        }
        Err(e) => {
            log(format!("engine mario: pose sync hook failed: {e:?}"));
            return;
        }
    }
    let Some(at) = crate::version::find("the menu model update (no Mario in character creation)", REND_UPDATE_CODE.0, REND_UPDATE_CODE.1) else { return };
    let seen = |r: *mut ilhook::x64::Registers| {
        let _span = crate::perf::span(crate::perf::MENU_MODEL);
        let rend = unsafe { (*r).rcx } as usize;
        let mut rends = RENDS.lock().unwrap_or_else(|e| e.into_inner());
        let now = std::time::Instant::now();
        if let Some(e) = rends.iter_mut().find(|e| e.0 == rend) {
            e.2 = now;
        } else if rends.len() < 16 {
            rends.push((rend, now, now));
            log(format!("menu pose: a menu model appears ({} now)", rends.len()));
        }
        HAVE_RENDS.store(true, std::sync::atomic::Ordering::Relaxed);
    };
    match unsafe { ilhook::x64::hook_closure_jmp_back(at, seen, CallbackOption::None, HookFlags::empty()) } {
        Ok(h) => {
            std::mem::forget(h);
            MENU_HOOKS.store(true, std::sync::atomic::Ordering::Relaxed);
            log("engine mario: hooked the menu model update");
        }
        Err(e) => log(format!("engine mario: menu model hook failed: {e:?}")),
    }
}

/// CSMenuAsmModelRend's update (its task at +0xe0 calls it every frame): the menus' character
/// models. Character creation keeps four alive, a dressed and a bare one per body type, and shows
/// one of them.
const REND_UPDATE_CODE: (&str, isize) = ("48 8b 89 48 09 00 00 48 85 c9 74 21 48 83 bb 78 07 00 00 00 74 17 e8 ?? ?? ?? ?? 48 8b 8b 78 07 00 00", -0x10);
/// The renderers updated lately: (address, first seen, last seen).
static RENDS: Mutex<Vec<(usize, std::time::Instant, std::time::Instant)>> = Mutex::new(Vec::new());
/// Mario is wanted on the menus' models (set every frame, lib.rs).
pub static ACTIVE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// MARIO_IMPORTERS has any (the pose sync runs for every skeleton in the game).
static ANY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// Both menu hooks are in (they aren't on a game version they don't know): without them the
/// menus' models keep the Vagabond's look.
pub static MENU_HOOKS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// RENDS has any.
static HAVE_RENDS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// A pose importer's vtable, once known.
static IMPORTER: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
/// The importers synced lately, sorted: (address, when). Filled while menu models exist, so
/// finding a model's own is comparing addresses, not reading every object it points at.
static LIVE: Mutex<Vec<(usize, std::time::Instant)>> = Mutex::new(Vec::new());

fn note_importer(pose: usize) {
    let imp = pose.wrapping_sub(0x48);
    let vtable = IMPORTER.load(std::sync::atomic::Ordering::Relaxed);
    if vtable == 0 || explore::read_u64(imp) != Some(vtable as u64) {
        return;
    }
    let mut live = LIVE.lock().unwrap_or_else(|e| e.into_inner());
    let now = std::time::Instant::now();
    match live.binary_search_by_key(&imp, |e| e.0) {
        Ok(i) => live[i].1 = now,
        Err(i) if live.len() < 4096 => live.insert(i, (imp, now)),
        Err(_) => {}
    }
}
/// The pose importers of the renderers that wear the Mario set (refreshed by `menu_models`).
static MARIO_IMPORTERS: Mutex<Vec<usize>> = Mutex::new(Vec::new());

/// Every frame outside the world: which of the menus' character models wear the Mario set. Only
/// their skeletons get Mario's pose (the bare ones would be stretched over it). True if any does.
pub fn menu_models() -> bool {
    find_models(false)
}

/// `now`: don't wait for the next round (a new model: the save's picture is taken of one that
/// only lives for a moment).
fn find_models(now: bool) -> bool {
    use std::sync::atomic::Ordering;
    let chests = crate::equip::mario_chests();
    // (a model can be updated once and then sit there while its parts load: it's kept for a
    // while after its last update. Reading one that's gone is harmless, only poses the game
    // itself syncs are written to)
    let (rends, young): (Vec<usize>, bool) = {
        let mut r = RENDS.lock().unwrap_or_else(|e| e.into_inner());
        r.retain(|e| e.2.elapsed().as_secs_f32() < 3.0);
        HAVE_RENDS.store(!r.is_empty(), Ordering::Relaxed);
        (r.iter().map(|e| e.0).collect(), r.iter().any(|e| e.1.elapsed().as_secs_f32() < 3.0))
    };
    // (ten times a second while a model is new, a few times for those that stay: the walk
    // asks Windows about a lot of memory, and that can take a quarter of a millisecond a time)
    static LAST: Mutex<Option<std::time::Instant>> = Mutex::new(None);
    {
        let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
        let every = if now || young { 0.1 } else { 0.25 };
        if last.is_some_and(|t| t.elapsed().as_secs_f32() < every) {
            return ANY.load(Ordering::Relaxed);
        }
        *last = Some(std::time::Instant::now());
    }
    if rends.is_empty() {
        let mut known = MARIO_IMPORTERS.lock().unwrap_or_else(|e| e.into_inner());
        known.clear();
        ANY.store(false, Ordering::Relaxed);
        return false;
    }
    let _span = crate::perf::span(crate::perf::MENU_WALK);
    let pointer = |at: usize| explore::read_u64(at).map(|p| p as usize).filter(|p| *p > 0x10000 && p % 8 == 0 && p >> 47 == 0);
    let live: Vec<usize> = {
        let mut l = LIVE.lock().unwrap_or_else(|e| e.into_inner());
        l.retain(|e| e.1.elapsed().as_secs_f32() < 1.0);
        l.iter().map(|e| e.0).collect()
    };
    let is_live = |p: usize| live.binary_search(&p).is_ok();
    // the pointers in `len` bytes of an object (checked once, then read as they are)
    let pointers = |obj: usize, len: usize| -> Vec<usize> {
        if !explore::readable(obj, len) {
            return Vec::new();
        }
        (0..len).step_by(8).map(|off| unsafe { *((obj + off) as *const usize) }).filter(|p| *p > 0x10000 && p % 8 == 0 && p >> 47 == 0).collect()
    };
    // which vtables are armour pieces (class names are slow to read: once per kind)
    static PIECES: Mutex<Vec<(usize, bool)>> = Mutex::new(Vec::new());
    let is_piece = |obj: usize| -> bool {
        let Some(vtable) = explore::read_u64(obj).map(|v| v as usize) else { return false };
        let mut known = PIECES.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(k) = known.iter().find(|k| k.0 == vtable) {
            return k.1;
        }
        let piece = explore::class_of(obj).is_some_and(|c| c.ends_with("PartsModelIns"));
        if known.len() < 256 {
            known.push((vtable, piece));
        }
        piece
    };
    let mut found = Vec::new();
    for rend in rends {
        // renderer +0x1ac the armour ids of its ChrAsm (head, chest, arms, legs from +0x1dc),
        // +0x770 the body's model, +0x778 the armour's (its parts are models of their own)
        if !explore::read_u64(rend + 0x1e0).is_some_and(|v| chests.contains(&(v as u32 as i32))) {
            continue;
        }
        // the body's pose importer: model +0x18 display entity, its +0x210 exporter, that one's
        // +0x158 source
        let body = pointer(rend + 0x770).and_then(|m| pointer(m + 0x18)).and_then(|e| pointer(e + 0x210)).and_then(|e| pointer(e + 0x158));
        // what an importer is (its vtable): from this body, or from the player in the world
        // (ChrIns +0x398). The picture's model doesn't always have a body of its own.
        if IMPORTER.load(Ordering::Relaxed) == 0 {
            use fromsoftware_shared::FromStatic;
            let player = unsafe { eldenring::cs::WorldChrMan::instance() }
                .ok()
                .and_then(|w| w.main_player.as_ref())
                .and_then(|p| pointer(&p.chr_ins as *const _ as usize + 0x398));
            if let Some(imp) = [body, player].into_iter().flatten().find(|p| explore::class_of(*p).as_deref() == Some("CS::CSFD4LocationHkaPoseImporter")) {
                IMPORTER.store(explore::read_u64(imp).unwrap_or(0) as usize, Ordering::Relaxed);
            }
            // (the sync hook fills LIVE from the next frame on)
            continue;
        }
        if let Some(body) = body.filter(|b| is_live(*b)) {
            found.push(body);
        }
        // an armour piece's importer: the piece points at it itself, or it's on the piece's
        // cloth instance (piece +0x130 or +0x2f0, then +0x120). Only these places are read:
        // following every pointer a piece holds meant asking Windows about hundreds of
        // addresses, which takes a millisecond each on some systems (0.3 s a walk, and the
        // game makes the save picture's model every so often while playing).
        let Some(asm) = pointer(rend + 0x778) else { continue };
        for part in pointers(asm, 0x200).into_iter().filter(|p| is_piece(*p)) {
            found.extend(pointers(part, 0x3b0).into_iter().filter(|p| is_live(*p)));
            for cloth in [0x130, 0x2f0] {
                if let Some(imp) = pointer(part + cloth).and_then(|c| pointer(c + 0x120)).filter(|p| is_live(*p)) {
                    found.push(imp);
                }
            }
        }
    }
    found.sort();
    found.dedup();
    let mut known = MARIO_IMPORTERS.lock().unwrap_or_else(|e| e.into_inner());
    if *known != found {
        crate::dlog(format!("menu pose: Mario's skeletons {found:x?}"));
        *known = found;
    }
    ANY.store(!known.is_empty(), Ordering::Relaxed);
    !known.is_empty()
}

/// A pose that was just synced outside the world: if it's in one of Mario's pose importers (the
/// hkaPose is the importer's +0x48), Mario stands in it.
fn menu_pose(pose: usize) {
    let imp = pose.wrapping_sub(0x48);
    if !MARIO_IMPORTERS.lock().unwrap_or_else(|e| e.into_inner()).contains(&imp) {
        return;
    }
    let Some(stand) = *STANDING.lock().unwrap_or_else(|e| e.into_inner()) else { return };
    let layout = (|| {
        let skeleton = explore::read_u64(imp + 0x48)? as usize;
        let model = explore::read_u64(imp + 0x60)? as usize;
        let count = explore::read_u64(imp + 0x68)? as u32 as usize;
        let local = explore::read_u64(imp + 0x50)? as usize;
        let parents = explore::read_u64(skeleton + 0x20)? as usize;
        (count > 0 && count <= 1024 && explore::readable(model, count * 0x30) && explore::readable(local, count * 0x30) && explore::readable(parents & !7, count * 2 + 8))
            .then_some(PoseLayout { imp, skeleton, model, local, parents, count })
    })();
    let Some(layout) = layout else { return };
    // (the two body types have their own skeletons)
    static MAPS: Mutex<Vec<(usize, Option<[usize; PARTS]>)>> = Mutex::new(Vec::new());
    let mut maps = MAPS.lock().unwrap_or_else(|e| e.into_inner());
    let bones = match maps.iter().find(|m| m.0 == layout.skeleton) {
        Some(m) => m.1,
        None => {
            let b = map_bones(layout.skeleton).map(|m| m.bones);
            if maps.len() < 32 {
                maps.push((layout.skeleton, b));
            }
            b
        }
    };
    if let Some(bones) = bones {
        write_pose(&layout, &bones, &stand, true, false, &[]);
    }
}

/// Puts the part poses on their bones and hides the rest; returns where the head bone went.
/// `away`: hidden bones also go far below, each hidden branch by its first bone (in the menus the
/// weapons hang on theirs and don't shrink with them; in the world the game aims the camera at
/// some, so they stay put there). `root`: the player's own pose, which follows a grab's root bone.
/// `extra`: more bones and their poses (the kart's), pinned the same way.
fn write_pose(layout: &PoseLayout, bones: &[usize; PARTS], pose: &[PartPose; PARTS], away: bool, root: bool, extra: &[(usize, PartPose)]) -> Option<[f32; 3]> {
    let PoseLayout { model, local, parents, count, .. } = *layout;
    type Qs = (Vec3, Quat);
    let read = |base: usize, b: usize| -> Qs {
        let v = unsafe { *((base + b * 0x30) as *const [f32; 12]) };
        (Vec3::new(v[0], v[1], v[2]), Quat::from_xyzw(v[4], v[5], v[6], v[7]).normalize())
    };
    let write = |base: usize, b: usize, t: Qs, s: Vec3| unsafe {
        *((base + b * 0x30) as *mut [f32; 12]) = [t.0.x, t.0.y, t.0.z, 0.0, t.1.x, t.1.y, t.1.z, t.1.w, s.x, s.y, s.z, 0.0];
    };
    let n = count.min(512);
    let parent_of = |b: usize| unsafe { *((parents + b * 2) as *const i16) };
    let mut pinned: [Option<(Qs, Vec3)>; 512] = [None; 512];
    // bones that must keep scale 1: Mario's bones and their ancestors (the rest is scaled to 0,
    // which hides everything else on the Tarnished: weapons, face, fingers...)
    let mut keep = [false; 512];
    let pins = (1..PARTS).map(|i| (bones[i], pose[i])).chain(extra.iter().copied());
    for (b, p) in pins {
        let mut b = b;
        if b >= n {
            continue;
        }
        pinned[b] = Some(((p.pos, p.rot), p.stretch * p.scale));
        while b < n && !keep[b] {
            keep[b] = true;
            let p = parent_of(b);
            if p < 0 {
                break;
            }
            b = p as usize;
        }
    }
    // the root bone a grab moves (the parent of Mario's pelvis bone), followed while ROOT_FOLLOW
    // is on (only for the live pose, not the menus'): its rest is kept up while it's off
    let root_bone = (root && bones[1] < n).then(|| parent_of(bones[1])).filter(|&p| p >= 0).map(|p| p as usize);
    let follow_on = root_bone.is_some() && ROOT_FOLLOW.load(std::sync::atomic::Ordering::Relaxed);
    let mut follow: Option<((Vec3, Quat), (Vec3, Quat), f32)> = None;
    let mut world: Vec<Qs> = Vec::with_capacity(n);
    for b in 0..n {
        let p = parent_of(b);
        let parent: Qs = if p >= 0 && (p as usize) < b { world[p as usize] } else { (Vec3::ZERO, Quat::IDENTITY) };
        if let Some(f) = follow {
            if let Some((want, s)) = pinned[b] {
                let (rest, now, w) = f;
                pinned[b] = Some((follow_root(want, rest, now, w), s));
            }
        }
        let scale = match pinned[b] {
            Some((_, s)) => s,
            None if keep[b] => Vec3::ONE,
            None => Vec3::ZERO,
        };
        let m = match pinned[b] {
            Some((want, s)) => {
                let inv = parent.1.inverse();
                write(local, b, (inv * (want.0 - parent.0), (inv * want.1).normalize()), s);
                want
            }
            None if keep[b] => {
                let l = read(local, b);
                (parent.0 + parent.1 * l.0, (parent.1 * l.1).normalize())
            }
            None => {
                // hidden: scaled to 0 where the animation puts it (not moved: the game aims the camera
                // at bones like the head, e.g. when resting at a grace)
                let mut l = read(local, b);
                if away && (p < 0 || keep[p as usize]) {
                    l.0.y -= 1000.0;
                }
                write(local, b, l, Vec3::ZERO);
                (parent.0 + parent.1 * l.0, (parent.1 * l.1).normalize())
            }
        };
        write(model, b, m, scale);
        world.push(m);
        if Some(b) == root_bone {
            let mut root = ROOT.lock().unwrap_or_else(|e| e.into_inner());
            let r = root.get_or_insert(Root { rest: None, on: false, since: std::time::Instant::now(), offset: Vec3::ZERO });
            if follow_on != r.on {
                r.on = follow_on;
                r.since = std::time::Instant::now();
            }
            let t = (r.since.elapsed().as_secs_f32() / ROOT_BLEND).min(1.0);
            let w = if r.on { t } else { 1.0 - t };
            if !r.on && w <= 0.0 {
                r.rest = Some(m);
            }
            r.offset = Vec3::ZERO;
            if let Some(rest) = r.rest.filter(|_| w > 0.0) {
                // (a bone gone far off, a pose not of this skeleton: left alone)
                if m.0.distance(rest.0) < 8.0 {
                    follow = Some((rest, m, w));
                    r.offset = (m.0 - rest.0) * w;
                }
            }
        }
    }
    world.get(bones[HEAD]).map(|head| head.0.into())
}

#[cfg(test)]
mod tests {
    use super::follow_root;
    use glam::{Quat, Vec3};

    #[test]
    fn follows_the_root_bone() {
        let rest = (Vec3::new(0.0, 1.0, 0.0), Quat::IDENTITY);
        let pose = (Vec3::new(0.0, 1.5, 0.1), Quat::IDENTITY);
        // not following: untouched
        assert!(follow_root(pose, rest, (Vec3::new(0.0, 3.0, 0.0), Quat::IDENTITY), 0.0).0.distance(pose.0) < 1e-5);
        // lifted 2 m: up 2 m
        let up = follow_root(pose, rest, (Vec3::new(0.0, 3.0, 0.0), Quat::IDENTITY), 1.0);
        assert!(up.0.distance(Vec3::new(0.0, 3.5, 0.1)) < 1e-5);
        // turned upside down about the root: the head end goes below it
        let flip = follow_root(pose, rest, (rest.0, Quat::from_rotation_z(std::f32::consts::PI)), 1.0);
        assert!(flip.0.y < rest.0.y);
    }

    /// A part's matrix with a fist's grow and the body's squash on it comes apart into the three:
    /// its size, its turn untouched, the squash along its own axes.
    #[test]
    fn a_squashed_part_comes_apart() {
        use super::{along_own_axes, squashed};
        use glam::Mat3;
        let turn = Quat::from_rotation_y(0.7) * Quat::from_rotation_x(0.4);
        let r = Mat3::from_quat(turn);
        for (k, grow) in [(1.0f32, 1.0f32), (0.8, 1.0), (1.2, 2.5), (0.7, 1.5)] {
            let across = 1.0 / k.sqrt();
            let world = Mat3::from_diagonal(Vec3::new(across, k, across));
            let (g, rot, stretch) = squashed(world * r * grow);
            assert!((g - grow).abs() < 1e-3, "grow {g} for {grow}");
            assert!(Quat::from_mat3(&rot).normalize().angle_between(turn) < 1e-3, "turn kept at k {k}");
            let want = if (k - 1.0).abs() < 0.01 { Vec3::ONE } else { along_own_axes(r, Vec3::new(across, k, across)) };
            assert!(stretch.distance(want) < 1e-3, "{stretch} vs {want}");
        }
        // (a piece standing straight up takes the squash along its up)
        let s = along_own_axes(Mat3::IDENTITY, Vec3::new(1.2, 0.7, 1.2));
        assert!((s.y - 0.7).abs() < 1e-5 && (s.x - 1.2).abs() < 1e-5);
    }

    /// A landing squashes him, springs past straight a little and settles; a take-off stretches.
    #[test]
    fn a_landing_squashes_then_settles() {
        use super::{spring, PartPose, PARTS};
        let mut lowest: f32 = 1.0;
        let mut highest: f32 = 1.0;
        let head = |p: &[PartPose; PARTS]| p[3].pos.y;
        let fresh = || {
            let mut p = [PartPose { rot: Quat::IDENTITY, pos: Vec3::ZERO, scale: 1.0, stretch: Vec3::ONE }; PARTS];
            p[3].pos = Vec3::new(0.0, 1.0, 0.0);
            p
        };
        spring(&mut fresh(), 0, 0, 0.0, 0.0, true);
        for t in 0..30 {
            let mut p = fresh();
            let (was, now) = if t == 0 { (0x800, 0) } else { (0, 0) };
            spring(&mut p, was, now, 70.0, 0.0, false);
            lowest = lowest.min(head(&p));
            highest = highest.max(head(&p));
            if t == 29 {
                assert!((head(&p) - 1.0).abs() < 0.01, "settled: {}", head(&p));
            }
        }
        assert!(lowest < 0.9 && lowest > 0.75, "squashed to {lowest}");
        assert!(highest > 1.0 && highest < 1.08, "overshoots a little: {highest}");
        let mut p = fresh();
        spring(&mut p, 0, 0x800, 0.0, 40.0, false);
        assert!(head(&p) > 1.0, "a take-off stretches");
        spring(&mut fresh(), 0, 0, 0.0, 0.0, true);
    }
}
