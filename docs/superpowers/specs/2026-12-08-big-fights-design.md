# Big fights, crowds and feel (Part 14) — design

Date: 2026-12-08. Approved by the user in conversation (camera + fade as proposed; all three extras).
Reforged 2.3.9.1 is the game played; the log of 2026-12-07 is the evidence below.

## Problems (from the user and the log)

1. **Giants' heads off screen.** Lakitu leans up to a big body by at most 2.6 m (`BIG_FRAME_UP`) and
   aims at its chest (`h * 0.5`); `combat::fight_focus` skips bodies taller than `2 * STOMP_HEIGHT`, so
   giants get no fight framing at all. Mario can't aim the view up or down.
2. **Fighting "nothing".** `combat::fade_occluders` fades a big enemy to 22% opacity when the camera is in
   its capsule *cylinder* or the camera→Mario line crosses it. On a giant that cylinder is far bigger than
   the body, so the enemy Mario is hitting stays see-through for the whole fight.
3. **Major bosses melt.** Damage is a share of max HP. The Fire Giant (c4760, 101 272 HP) lost ~0.9% a
   blow, the same as a 3 448 HP field boss: it died in ~110 blows.
4. **Regular enemies take too long** (user): +10% on regular enemies, not bosses.
5. **The Chain Chomp's RB (blood "dark beam", the red ray) lacks impact**: 0.2% a tick on a boss, a 1.3 s
   charged beam ≈ 2.5 punches; only the Abyss beam shakes the camera; no ending.
6. **Crowds feel glitchy**: `impact::hit` plays its sound, rumble and shake once *per enemy struck*
   (a sweep through six = six thuds in one tick); the mod's direct position writes (hook drags, beam
   push/pull, knock landings, juggles) bypass the game's character collision and leave enemies inside or
   on top of each other; the camera's fight target can hop between enemies every tick.
7. **Kart camera** can't go far enough back.

## Design

### A. Vertical framing (lakitu.rs)
- `set_fight` carries a `Framed` target: chest, up (juggled), feet, top (absolute Y), big, key.
  `fight_focus` no longer skips giants (marks them `big`; the horizontal fight lean/fit keeps ignoring
  big ones as before: the big-body code frames those). For a big one the top is its **Head bone**
  (`colossus::titan(..).head()`), else the capsule top; +0.5 m margin.
- After the camera position is final, the view's pitch is solved so these points fit in 80% of the
  game's real vertical FOV (`render.fov`): Mario's feet and head, the framed enemy's feet and top.
  Base pitch kept when everything fits; otherwise clamped to the nearest pitch that fits; if the spread
  can't fit, the camera backs off (eased, up to `VFRAME_BACK_MAX`) and, when looking up, sinks the eye
  (low angle, up to 45% of its height, never under 1.2 m over the ground). Pitch limits −55°..+50°.
  Eased (`rate(3)`), applies looking down too (enemy below a ledge, Mario above one).
- Not in first person, kart, cannon flight; the colossus climb keeps its own framing (the vertical solve
  still runs on top, it only fixes what's off screen).

### B. No fading of the enemy fought (combat.rs + lakitu.rs)
- `fade_occluders(targets, cam, chest, keep)`: enemies in `keep` (the framed key and the sticky key)
  are never faded; the rest fade to **0.4** at most (was 0.22), with a tighter cylinder (r × 0.7).
- Lakitu instead **moves**: when a big body hides Mario (line camera→Mario's head through it) for
  0.25 s, it swings round to Mario's side of it (yaw toward the body→Mario direction), unless the player
  turned the camera just now.

### C1. Sticky focus (soft lock)
- `combat` keeps `STICKY: (key, Instant)`: the enemy Mario last struck, or that last struck Mario
  (`player.last_hit_by`), for 2 s. In `fight_focus` its score gets −350 units, so another enemy must be
  ~3.5 m nearer/ahead to take the framing. Its key goes to `fade_occluders`' keep list.

### C2. Telegraph framing (see the blow coming)
- `combat::threats(targets)`: hostile big bodies within 14 m whose current animation is an attack
  (3000–3999) younger than 0.9 s. Lakitu: for 0.8 s after one starts, backs off +1.5 m, includes the
  attacker's feet and head in the vertical framing, and its off-view assist turns ×1.8 faster.

### C3. Head Bonk
- Stance open (`swing::is_open`) on a big body + Mario within 2.2 m of its Head bone (or above its top
  half, within its radius) → the blow is a critical (×1.6, slow-mo, normal 20 s wait), any blow, called
  out **"HEAD BONK!"** at the head. Camera framing aims at the head while the stance is open.

### D. Damage
- Regular (non-boss, non-invader) enemies: **×1.10** (`REGULAR_BONUS`, ini `regular_damage_factor`).
- Bosses: tier by max HP: `(BOSS_HP_REF / max_hp)^0.15` clamped 0.7..1.0, `BOSS_HP_REF = 12 000`
  (ini `boss_hp_ref`). Fire Giant ×0.73, a 21.6k boss ×0.92, ≤12k unchanged.

### E. Chain Chomp's dark beam impact
- Per-hit damage ×1.35 (2.5/3.2/3.8/4.4 → 3.4/4.3/5.1/5.9).
- Start: shake 0.25 + 0.1·level, camera recoil, rumble pulse; each heard hit a light rumble.
- **Crimson burst** at its end: every enemy it struck ≥ 3 times bursts (worth 2 + level hits,
  `deal_scaled`), blood burst fx, soft boom, shake 0.35, regular ones shoved 0.6 m.

### F. Crowds
- **One feedback per blow**: `impact::hit` — the same attack within 50 ms past the 2nd target only
  sparks (no sound, rumble, shake, punch).
- **Unstack**: every tick, regular (liftable, not busy) enemies within 12 m of Mario whose capsules
  overlap (flat distance < 0.6 × radii sum, vertical spans overlapping or one resting on the other) are
  eased apart, at most 0.06 m a tick each, never into a wall (ray), the one on top pushed off sideways.
- Crowd camera: 4+ enemies → crowd back-off cap 2.4 → 3.4 m, a little higher (height share 0.35 → 0.5).

### G. Kart camera
- Two more C-down steps only in the kart: (13, 4.2) and (17, 5.5) m; leaving the kart clamps back.

## Testing
Unit tests for the pure parts (pitch solve, boss tier, unstack step, feedback gate, kart zoom); build;
install; the user tests in game (giants: Fire Giant, Tree Sentinel / dragon; crowds; Chomp RB; kart).
