//! Mario in the cutscenes. A cutscene draws its own copy of the player (the real one is hidden,
//! lib.rs), dressed in whatever the player wears: Mario's set. Nobody gave that copy Mario's pose,
//! so the game's human animation pulled every part of his (and the hammer, the sword, the
//! boomerangs, the Chain Chomp, the trap kit...) onto a person's bones: a deformed heap.
//! Now every frame each character wearing Mario's chest piece that isn't the player (nor a co-op
//! partner, coop.rs poses those) gets Mario's pose (engine_mario::apply_copy): standing at ease,
//! breathing and looking about (a few seconds of his own idle, recorded while he stood still in
//! the world, played back and forth so it never jumps), his gear put away, walking along where the
//! cutscene takes the copy. Each copy found and each cutscene's characters are logged ("cutscene:").

use std::sync::Mutex;
use std::time::Instant;

use eldenring::cs::{ChrIns, PlayerIns, WorldChrMan};
use fromsoftware_shared::FromStatic;

use crate::engine_mario::{self, PartPose, PARTS};
use crate::log;

/// SM64's plain standing idle
const ACT_IDLE: u32 = 0x0C40_0201;
/// his idle recorded at this rate (s a pose), this long at most, this long at least to be used
const STEP: f32 = 1.0 / 30.0;
const MOST: usize = 120;
const LEAST: usize = 30;
/// ChrAsm slot of the chest piece
const CHEST: usize = 13;

struct Calm {
    /// the idle being recorded now, and when the last pose went in
    now: Vec<[PartPose; PARTS]>,
    last: Option<Instant>,
    /// the last whole stretch of it
    kept: Vec<[PartPose; PARTS]>,
}

static CALM: Mutex<Calm> = Mutex::new(Calm { now: Vec::new(), last: None, kept: Vec::new() });
/// The copies this frame (character addresses), and when they were found: a list not renewed
/// lately (a load, a frame that ended early) is never used, its characters may be gone.
static LIVE: Mutex<(Vec<usize>, Option<Instant>)> = Mutex::new((Vec::new(), None));
const FRESH: f32 = 0.1;

fn fresh(l: &(Vec<usize>, Option<Instant>)) -> bool {
    l.1.is_some_and(|t| t.elapsed().as_secs_f32() < FRESH)
}
/// when the copies started being posed (the idle's clock)
static SINCE: Mutex<Option<Instant>> = Mutex::new(None);

/// Every frame, Mario's pose (character space) and SM64 action: his idle is recorded.
pub fn note_pose(pose: &[PartPose; PARTS], action: u32) {
    let mut c = CALM.lock().unwrap_or_else(|e| e.into_inner());
    if action != ACT_IDLE {
        if c.now.len() >= LEAST {
            c.kept = std::mem::take(&mut c.now);
        }
        c.now.clear();
        c.last = None;
        return;
    }
    if c.last.is_some_and(|t| t.elapsed().as_secs_f32() < STEP) {
        return;
    }
    c.last = Some(Instant::now());
    c.now.push(*pose);
    if c.now.len() > MOST {
        c.now.remove(0);
    }
    if c.now.len() == MOST || c.kept.len() < LEAST && c.now.len() >= LEAST {
        c.kept = c.now.clone();
    }
}

/// Which of `n` recorded poses shows `t` s in: forth and back, never a jump.
pub fn ping_pong(t: f32, n: usize) -> usize {
    if n < 2 {
        return 0;
    }
    let i = (t / STEP).max(0.0) as usize % (2 * (n - 1));
    if i < n { i } else { 2 * (n - 1) - i }
}

/// The pose a copy is given now: his idle (or his pose now, if he's never stood still yet), gear
/// put away.
fn calm_pose() -> Option<[PartPose; PARTS]> {
    let c = CALM.lock().unwrap_or_else(|e| e.into_inner());
    let since = SINCE.lock().unwrap_or_else(|e| e.into_inner()).map_or(0.0, |t| t.elapsed().as_secs_f32());
    let mut pose = if c.kept.is_empty() {
        (*engine_mario::POSE.lock().unwrap_or_else(|e| e.into_inner()))?
    } else {
        c.kept[ping_pong(since, c.kept.len())]
    };
    for p in pose.iter_mut().skip(engine_mario::HAMMER) {
        p.scale = 0.0;
    }
    Some(pose)
}

/// Whether `chr` is a copy being posed this frame (the animation workers: never waits).
pub fn is_live(chr: usize) -> bool {
    LIVE.try_lock().is_ok_and(|l| fresh(&l) && l.0.contains(&chr))
}

/// Which vtables are the players' (class names are slow to read: once per kind).
fn is_player_class(addr: usize) -> bool {
    static KNOWN: Mutex<Vec<(u64, bool)>> = Mutex::new(Vec::new());
    let Some(vt) = crate::explore::read_u64(addr) else { return false };
    let mut known = KNOWN.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(k) = known.iter().find(|k| k.0 == vt) {
        return k.1;
    }
    let player = crate::explore::class_of(addr).is_some_and(|c| c.ends_with("PlayerIns"));
    if known.len() < 64 {
        known.push((vt, player));
    }
    player
}

/// Game thread, every frame: finds the copies (`cutscene`: one is playing, for the log).
pub fn scan(cutscene: bool) {
    let found = find(cutscene);
    let was = {
        let mut live = LIVE.lock().unwrap_or_else(|e| e.into_inner());
        let was = if fresh(&live) { std::mem::take(&mut live.0) } else { Vec::new() };
        *live = (found.clone(), Some(Instant::now()));
        was
    };
    if found.is_empty() {
        if !was.is_empty() {
            log("cutscene: no copy of Mario any more");
            engine_mario::clear_copies();
            *SINCE.lock().unwrap_or_else(|e| e.into_inner()) = None;
        }
        return;
    }
    if was.is_empty() {
        let kept = CALM.lock().unwrap_or_else(|e| e.into_inner()).kept.len();
        log(format!("cutscene: {} copy(ies) of Mario {found:x?} posed (idle of {kept} poses)", found.len()));
        *SINCE.lock().unwrap_or_else(|e| e.into_inner()) = Some(Instant::now());
    }
}

fn find(cutscene: bool) -> Vec<usize> {
    let Ok(wcm) = (unsafe { WorldChrMan::instance() }) else { return Vec::new() };
    let main = wcm.main_player.as_ref().map(|p| &p.chr_ins as *const ChrIns as usize);
    let chests = crate::equip::mario_chests();
    let coop = crate::coop::active();
    let mut found = Vec::new();
    // (what each cutscene has of the player's kind: logged once a cutscene)
    static LOGGED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    let log_now = cutscene && !LOGGED.swap(true, std::sync::atomic::Ordering::Relaxed);
    if !cutscene {
        LOGGED.store(false, std::sync::atomic::Ordering::Relaxed);
    }
    let mut seen: Vec<String> = Vec::new();
    let mut look = |addr: usize, set: &str| {
        if Some(addr) == main || found.contains(&addr) || !is_player_class(addr) {
            return;
        }
        let p = unsafe { &*(addr as *const PlayerIns) };
        let chest = p.chr_asm.equipment_param_ids[CHEST];
        let mario = chests.contains(&chest);
        if log_now {
            seen.push(format!("{addr:#x} in {set}, c{:04}, chest {chest}{}", p.chr_ins.character_id, if mario { " (Mario's)" } else { "" }));
        }
        if mario {
            found.push(addr);
        }
    };
    // (the partners are coop.rs's)
    if !coop {
        for p in wcm.player_chr_set.characters() {
            look(p as *const PlayerIns as usize, "players");
        }
    }
    let others = wcm.chr_sets.iter().flatten().map(|s| (&**s, "sets")).chain([(&wcm.debug_chr_set, "debug"), (&wcm.ghost_chr_set, "ghosts"), (&wcm.summon_buddy_chr_set, "buddies")]);
    for (set, name) in others {
        for chr in set.characters() {
            let chr: &ChrIns = chr;
            if chr.character_id == 0 {
                look(chr as *const ChrIns as usize, name);
            }
        }
    }
    if log_now {
        log(format!("cutscene: characters of the player's kind: {}", if seen.is_empty() { "none".to_string() } else { seen.join("; ") }));
    }
    found
}

/// The pose tasks: Mario's pose on every copy.
pub fn apply() {
    let live = {
        let l = LIVE.lock().unwrap_or_else(|e| e.into_inner());
        if fresh(&l) { l.0.clone() } else { Vec::new() }
    };
    if live.is_empty() {
        return;
    }
    let Some(pose) = calm_pose() else { return };
    for chr in live {
        engine_mario::apply_copy(chr, &pose);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_idle_goes_forth_and_back_without_a_jump() {
        let n = 5;
        let seq: Vec<usize> = (0..12).map(|k| ping_pong(k as f32 * STEP + STEP * 0.5, n)).collect();
        assert_eq!(seq, vec![0, 1, 2, 3, 4, 3, 2, 1, 0, 1, 2, 3]);
        assert_eq!(ping_pong(3.0, 1), 0);
        assert_eq!(ping_pong(3.0, 0), 0);
    }
}
