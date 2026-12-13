# Part 18: Imbue (D-pad left) + Smash-style fluidity

User request (2026-12-13): D-pad left imbues the weapon in Mario's hand. No coins, a cooldown.
The POW Block (Part 17) is removed; the user never liked Cappy and asked for this instead.

## Imbue

- **Input.** A tap of D-pad left when ready starts a short flourish move, `script::IMBUE` (id 105,
  in POW_PUNCH's place). Mario thrusts the weapon or fist overhead with a little twist.
  - At tick `FLASH_AT` the "pium" fires: a 3D shell bursting out in the element's colour, a ground
    ring, shards or flames of the element, the `Sfx::Imbue` sweep, a rumble pulse, a camera punch
    and a callout:
    - fists: BLAZING FISTS
    - hammer: GLACIER HAMMER
    - Chain Chomp: BLOOD CHOMP
    - boomerang: VENOM RANG
    - sword: THUNDER BLADE
  - If the flourish never plays (cut, airborne lock and so on), the imbue still turns on at the due
    tick. The tap always pays off.
- **Timing.** On for `DURATION` = 20 s, then `COOLDOWN` = 60 s counted from when it ends.
  - A tap while it is on does nothing.
  - A tap while cooling down gives a dull buzz and logs the seconds left.
  - Death or a load clears it: ready again, as the POW did.
- **Weapon swaps.** It follows the weapon in hand. Swapping with LB while imbued imbues the new
  weapon at once, with a small flash and no flourish move.
- **Damage.** Every blow Mario deals is ×1.05 while imbued, except status ticks (ailment
  ticks). Status build-up is unchanged.
- **Hits.** Every landed blow (at most one every 0.08 s) adds an element accent in 3D and sound:
  - fire burst;
  - ice shards;
  - blood spray;
  - poison splash;
  - a bolt down onto the enemy with two side arcs. This is stronger than Storm Blade's, and both
    show when both are on.
- **Hum.** A soft hum of the element loops while imbued: the mixer synthesizes it (sfx.rs drone),
  fading in over 0.3 s and out over 0.8 s.
  - fire crackle;
  - icy shimmer;
  - dark pulse;
  - bubbling;
  - electric buzz.
- **More aggressive moveset.** The imbued weapon's scripted moves play at `TEMPO` = 1.1 and their
  forward lunge speed is ×1.1. They are the same moves, just snappier.
- **Look (3D, drawn every frame by imbuefx.rs, anchored to the weapon's parts and extrapolated
  between SM64 ticks):**
  - **Fists, fire.** Flame tongues licking off both fists and bent back by the hand's motion, a hot
    core, embers rising, and a flame trail behind a moving fist.
  - **Star Sword, lightning.** A white-blue core along the blade, two or three arcs crackling at
    once (thicker and more frequent than Storm Blade's), sparks leaping off it, and arcs to the
    ground now and then.
  - **Hammer, frost.** The head encased in a massive block of clear ice, with a frosted heart,
    crystals jutting from its corners, frost mist and snow falling. The hammer itself is drawn
    ×1.12 bigger.
  - **Chain Chomp, blood.** Dark red-black flame tongues off the ball, blood drops dripping,
    crimson eyes glowing, the chain links glowing red, and dark wisps trailing behind.
  - **Boomerang, poison.** A green haze shell round each boomerang (in hand and in flight), drops
    dripping, bubbles rising, and a toxic trail behind the flying ones.
  - **Ending.** It fades over its last 2 s, with a soft "fizz" as it goes out.
- **HUD.** The D-pad left slot shows the element's badge (`element_badge`):
  - lit and pulsing while on, with a bar draining;
  - dim while cooling, with a bar filling;
  - bright when ready.
- **Logs.** `imbue: ...` lines (start, swap, end, cooldown, buzz).

## Smash-style fluidity (all of Mario)

The concrete points come from the animation pipeline audit. The goal is moves that are snappy but
smooth, alive, never popping:

- eased blending into and out of scripted moves (no snap on action change);
- squash and stretch on take-off, landing and big hits where there is none;
- anticipation and follow-through on the weapons' swings.

These are low-risk changes in the pose pipeline, each one testable.

## Review

Three critical review rounds over the finished work, each fixing what it finds before the next.
