# Big fights, crowds and feel (Part 14) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Giants framed head to feet (up and down), the enemy fought never see-through, a soft lock,
telegraph framing, Head Bonk criticals, boss tiers + regular +10%, a Chain Chomp beam with impact,
crowds without glitchy stacking or feedback spam, a farther kart camera.

**Architecture:** Pure helpers with unit tests in the module they serve (lakitu.rs `fit_pitch`,
combat.rs `boss_tier`, impact.rs `gate`, new unstack.rs `apart`), wired into the existing per-tick
code in lib.rs. Spec: `docs/superpowers/specs/2026-12-08-big-fights-design.md`.

**Tech Stack:** Rust (cdylib for Elden Ring via fromsoftware-rs), glam, libsm64.

## Global Constraints
- Tests: `cargo test --release --lib <filter>` with build.ps1's env (clang-cl, LLVM on PATH);
  script `scratchpad/test.ps1`.
- Build + install: `build.ps1 -Dist C:\ER-Mario` and `-Dist "C:\ERR - Elden Ring Reforged\ERRv2.3.9.1\dll\offline"`.
- Style: comments in the codebase's plain-English voice; constants documented; no new Attack codes.
- Never fade the enemy fought; other occluders never below 0.4 opacity.
- Regular ×1.10 (`regular_damage_factor`), boss tier `(12000/max_hp)^0.15` clamped 0.7..1.0 (`boss_hp_ref`).

---

### Task 1: Damage (boss tier, regular +10%)
**Files:** Modify `src/combat.rs` (`take_share`, constants near `REFORGED_TOUGHER`, tests module).
- [ ] Test: `boss_tier(101_272, 12000.) ≈ 0.726`, `boss_tier(21_592, 12000.) ≈ 0.915`, `boss_tier(5000, 12000.) == 1.0`, `boss_tier(10_000_000, 12000.) == 0.7`.
- [ ] Implement:
```rust
const REGULAR_BONUS: f32 = 1.1;
const BOSS_HP_REF: f32 = 12000.0;
pub(crate) fn boss_tier(max_hp: i32, reference: f32) -> f32 {
    (reference / (max_hp.max(1) as f32)).powf(0.15).clamp(0.7, 1.0)
}
```
In `take_share` after the boss factor: `if boss { pct *= boss_tier(chr.modules.data.max_hp, config_f32("boss_hp_ref", BOSS_HP_REF)) } else if !invader { pct *= config_f32("regular_damage_factor", REGULAR_BONUS) }`.
- [ ] Run tests, commit.

### Task 2: Feedback gate in crowds
**Files:** Modify `src/impact.rs` (`hit`, tests).
- [ ] Test: `gate(None, 5, 0.0) == (1, true)`; same code within 0.05 s: 2nd full, 3rd not; other code or older than 0.05 s: full again (count 1).
- [ ] Implement `fn gate(prev: Option<(u8, f32, u32)>, code: u8, age: f32) -> (u32, bool)` (prev = code, its age s, count) with `FEEDBACK_EACH: u32 = 2`, `FEEDBACK_WINDOW: f32 = 0.05`; a static `LAST_BLOW: Mutex<Option<(u8, Instant, u32)>>`; in `hit` right after the spark: past the gate's count, return (no rumble, punch, shake, sfx, hit-stop).
- [ ] Run tests, commit.

### Task 3: Unstack crowds
**Files:** Create `src/unstack.rs`; modify `src/lib.rs` (mod + per-tick call after targets).
- [ ] Tests for `apart(a: Body, b: Body) -> Option<(Vec3, Vec3)>`: overlapping side by side → pushed apart along their line, each ≤ STEP; one on the other's head → only the top one moves, sideways; far apart → None; different floors (b's feet 3 m over a's top) → None; same spot → split along X.
- [ ] Implement:
```rust
pub struct Body { pub feet: Vec3, pub r: f32, pub h: f32 }
const OVERLAP: f32 = 0.6; const STEP: f32 = 0.06; const TOUCH: f32 = 0.4;
pub fn apart(a: &Body, b: &Body) -> Option<(Vec3, Vec3)>
```
and `pub fn tick(targets: &[combat::Target], ray)`: liftable, hostile, not busy (juggled/carried/knocked/bat/down/frozen/stance-grabbed), at most 16 bodies, displacements summed per body, clamped to STEP, ray-checked from chest, written to `physics.position` with `chr_proxy_pos_update_requested`. Not as a co-op guest.
- [ ] Run tests, commit.

### Task 4: Camera framing (vertical solve, sticky, telegraph, occlusion swing, crowd, fade)
**Files:** Modify `src/lakitu.rs`, `src/combat.rs` (`fight_focus`, `fade_occluders`, `threats`, sticky), `src/colossus.rs` (`Titan::head` pub(crate)), `src/lib.rs` (calls).
- [ ] Tests (`lakitu`): `fit_pitch(0.0, &[-0.2, 0.1], 0.35) == (0.0, 0.3)`; `fit_pitch(0.0, &[-0.1, 0.6], 0.35)` → pitch 0.25; `fit_pitch(0.0, &[-0.6, 0.6], 0.35)` → pitch 0.0, spread 1.2; `elevation(eye, point)`.
- [ ] Implement `fit_pitch(base, angles, half) -> (pitch, spread)`, `Framed`, `set_fight(Option<Framed>)`, `set_threat(Option<(Vec3, f32)>)`; Cam fields `tilt, vback, vsink, hidden_for, threat_k`; the solve after `cam.pos`; `vback`/`vsink` applied with `dist`/`height` next frame; occlusion swing; crowd 4+ (CROWD_MAX_MANY 3.4, height share 0.5); THREAT backs off 1.5 m and assist ×1.8.
- [ ] combat: `STICKY` + `stick(key)` (on a blow that took; on Mario hurt by a fresh attacker), `fight_focus` → `Option<lakitu::Framed>` with the sticky bonus 350 and giants included (`big`), head from `colossus::titan`, `open` = `swing::is_open`; `threats(targets) -> Option<(Vec3, f32)>`; `fade_occluders(.., keep: &[u64])` FADED 0.4, cylinder ×0.7.
- [ ] Run tests, build, commit.

### Task 5: Head Bonk
**Files:** Modify `src/critical.rs` (`Ctx.head_open`, `HEAD_BONK`, `kind`), `src/combat.rs` (`critical`, callout).
- [ ] Test: `kind(Attack::Punch, &Ctx{head_open: true, ..})` == Some(HEAD_BONK); without → None.
- [ ] Implement; `critical()` reads the head (only when `swing::is_open` and not `liftable`), lets any blow through when `head_open`; callout "HEAD BONK!" at the head.
- [ ] Run tests, commit.

### Task 6: Chain Chomp dark beam impact
**Files:** Modify `src/combat.rs` (percent table ×1.35), `src/beam.rs` (start feel, per-hit rumble, crimson burst).
- [ ] Test: `crimson_worth(level)` = 2 + level; `bursting(counts)` keeps keys with ≥ 3 hits.
- [ ] Implement; Live gets `count: HashMap<u64, u32>`; at the end (not Abyss) `deal_scaled(.., crimson_worth)` on those, bursts level 2, boom, shake 0.35, rumble, shove regular ones 0.6 m (ray-checked).
- [ ] Run tests, commit.

### Task 7: Kart zoom + docs + install
**Files:** Modify `src/lakitu.rs` (KART_ZOOM, zoom input, clamp), README.md (Part 14 notes).
- [ ] Test: `KART_ZOOM[..3] == ZOOM`, farther steps grow.
- [ ] Implement; build both installs; commit; push.
