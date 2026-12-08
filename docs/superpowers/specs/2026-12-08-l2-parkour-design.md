# Part 15: L2 Parkour (the Roll) — design

Approved by the user on 2026-12-08 (AskUserQuestion: scope "Kit de trampas, Z de SM64", direction
"Parkour de combate", design "Sí, así").

## Problem

- The crouched trap kit (LT crouched + X/Y/B/RB/LB: banana, shells, Bob-omb, spring, stopwatch)
  makes Mario stop and crouch to fight. The user doesn't like those abilities, and wants L2 to be
  something interesting, dynamic, polished, that uses the scenery and works in constant motion.
- SM64's Z on the ground (crouch, crouch slide, crawl, slide kick) is static and adds nothing in
  Elden Ring.

## What stays

- L2 in the air: the ground pound (and everything built on it: glide's pound, sword pogo).
- L2 + R3: grab / tail grab / Capture. L2 + RT: the hook's pull. L2 on a colossus: sliding down the
  limb. L2 in the kart, on Yoshi: their own.
- The backflip: L2 and A together with the stick still.

## Design

### 1. The Roll (L2 on the ground)

A fresh L2 press on the ground, from a free state (standing, walking, running, landing, the end of
the dash; not attacking, not holding anything, not in water / kart / rock / mega / riding /
carrying / colossus / Yoshi), starts `ACT_ER_ROLL` (libsm64, built like `act_er_rock`):

- **Tuck** (4 ticks, ~0.13 s): Mario squashes into a ball, no movement and no hits yet. R3 or RT
  pressed now cancels it (the grab / the hook pull get L2 held as before). A with the stick still is
  the backflip; A with the stick pushed is the long jump.
- **Roll**: he shoots off where the stick points (no stick: where he faces) at
  `max(speed, 40) + 12` SM64 units/tick (running is 32), curled in a ball and spinning (the crouch
  tuck pose, the body pitched round its centre, at most 45° a tick). The stick steers. Slopes:
  faster downhill, slower uphill (rock's slope push, lighter). Walls: bounce back (rock's bounce)
  unless the wall kick strike takes it (4).
- **Length**: 24 ticks (0.8 s). L2 tapped again while rolling is a boost (+10, the timer back to
  24), up to 3 boosts, top speed 72. It ends below 12 or out of time into walking/running with
  the speed kept (at most a run's), or standing.
- **Out of it**: A = long jump with the roll's speed (longer the faster; SM64's 48 cap lifted to
  the roll's speed × 1.1, at most 72); X = the **tackle** (2); B = the dash (dodge.rs takes it from
  the roll like from a run).
- No invulnerability: a blow on Mario ends it (SM64's knockback).

### 2. The Tackle (X out of the roll)

A low sliding kick (SM64's slide kick animation), 12 ticks, the roll's speed carried and braking.
Hit window in front (`Attack::RollTackle`):
- small and medium enemies are launched for the air combo (as the launcher does);
- bosses and big bodies take the blow and stance, no launch;
- an enemy with a wall right behind it is splatted (the existing WALL!);
- an enemy with a drop right behind it is **rung out** (3).

### 3. Ring-out (the scenery's drops)

When the tackle or the roll's hit lands on a regular (liftable) enemy, a ray looks 1.5 m past it
(away from Mario) down from 1 m above its feet to 4 m below. No floor there = a drop: the enemy is
thrown over the edge (`bat::throw` along Mario→enemy, 9 m/s out, 3 m/s up). The landing's damage
goes by the drop measured with a ray down to 40 m: `clamp(drop_m * 2.5, 8, 60)` % of max HP;
no floor within 40 m (an abyss) = 100%. If the flight times out without landing (it fell out of
reach), its landing damage is dealt then. Callout **¡AFUERA!** (RING OUT!) with 4 style points.
Never bosses, never big bodies.

### 4. Wall Kick Strike (the scenery's walls)

- Rolling into a wall at more than 24 units/tick, or SM64's wall kick in the air, with a
  hostile enemy within 10 m of Mario (the soft lock / nearest, `sm64_er_set_home`'s target) and
  in sight (a ray from his chest): Mario kicks off the wall into **ACT_ER_WALL_STRIKE**, a flying
  kick along the arc to that enemy's chest (at most 1 s; SM64's flying kick animation),
  `Attack::WallKick` in front as he arrives. Callout **WALL KICK!** (3 style points).
- Up to 3 per airtime (landing gives them back): kick off the next wall in a corridor.
- No enemy near: the plain bounce / SM64's wall kick, as now.
- On a hit he pops back up a little (an air combo can follow); missed, he lands rolling.

### 5. Slopes and crests

Leaving the ground mid-roll at more than 40 units/tick: a **ramp launch** (up `speed * 0.35`,
at most 30): the ball flies on, spinning; landing within the roll's time rolls on. X in the air out
of it = the wall strike's flying kick at the nearest enemy within 10 m (below or ahead), or SM64's
dive with no one. Airborne more than 20 ticks or falling faster than 50: SM64's freefall takes
over (its fall damage as always).

### 6. Ground pound links

- Landing a ground pound with the stick pushed: straight into the roll (no tuck), its speed 52.
- A within 6 ticks of a ground pound's landing: the **pound jump** (Odyssey's): straight up a
  little higher than the triple jump, its somersault.

### 7. Rolling into enemies (`Attack::Roll`, around Mario, once per enemy per roll)

- small: bowled up into the air (launched, for the air combo); medium: knocked down (the game's
  knockdown bullet, like the boulder); 3 in one roll: **STRIKE!**;
- big / boss: a small blow (some stance), and Mario bounces off it in a backflip facing it; the
  roll ends;
- crowds: each enemy once per roll; the Part 14 feedback gate keeps it from spamming.

### 8. Removed

- The trap kit on foot: its LT-crouched inputs and HUD. `traps.rs` itself stays (the kart's items,
  karting.rs, and the sword's Ricochet Bolt, bolt.rs, use it); `stopwatch.rs` (on foot only) is
  deleted with its checks elsewhere (`stopwatch::frozen`, …). The kit models stay (the kart draws
  them; the assets build is untouched).
- SM64's ground Z: crouch, crouch slide, crawl, the slide kick from a crouch slide. L2 on the ground
  is only ever the roll (or nothing, where the roll isn't allowed).

### 9. Feel

- Sounds: SM64's spin whoosh on the start and each boost (soft), a light roll rumble by speed (the
  boulder's, softer), the tackle's kick voice. Repeated sounds stay soft.
- Lakitu already backs off and widens the view with speed: nothing new.
- Damage (regular enemy, before factors): Roll 5%, RollTackle 9%, WallKick 12%; boss factor as the
  other blows. Ring-out as in 3.

## Testing

Unit tests (cargo test --release --lib): the roll's speed/boost/length rules, the ring-out's drop →
damage, the wall strike's target choice (in range, in sight, the chain limit), the pivot of the
spin (the ball's centre stays put), the attack table entries (codes, specs) for the three new
attacks. In game (user): roll on flat/slope/crests, boosts, long jump, tackle on small / medium /
boss, ring-out on a cliff, wall kicks in a corridor, pound links, L2+R3 grab and L2+RT pull still
work, ground pound in the air unchanged.
