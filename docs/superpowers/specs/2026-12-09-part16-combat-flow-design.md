# Part 16: combat flow, guard, weapon arts, Cappy, the web swing

User asks (2026-12-08, Spanish, summarised): the parkour idea is liked (adapt to enemy and scenery,
swing from things, knock enemies into each other, throw things); D-pad left's ball (Rock Mushroom)
goes, replaced by a quick, combo-able, creative ability with no cooldown and no coins; the fists
outclass the other weapons: raise their damage a little and above all their mechanics (Chain
Chomp's push, the sword's charged lightning reaching much farther so enemies get hit, the sword
"stretched" a little and more fluid, the hammer's hit-stop slows the screen so much it's boring);
juice the combos; more of the Spider-Man rope; RB in a combo is a combo blow themed on the weapon's
element, not a projectile; a block button on L1, and L1 + an attack button a themed melee skill;
lifts sometimes kill Mario (down and up); snoring 75% quieter; look at the logs for what is used
most and improve what is used least. "Avanzá sin trabas": decide and build.

## What the logs say (two sessions on Reforged, Dec 8, plus Nov 12)

Most used: the fists' air string (AirHit 79, Uppercut 61), the dash (115 starts), the Star Sword
(119 move starts, ~60 slashes), the boomerang (51), the Chomp's string and its dark beam (47 + 40),
MAX finishers, the hook (122 lines), perfect dodges (21). Barely or never: the hammer (about 30
hits, 3 slams), boomerang Y / glide (0), Rock Mushroom (0), Mega (0), cannon (0), wing cap, capture
(0), pair finishers (MIX 0), Star Power (1), the rope (1), the AoT line on Dec 8 (3). LB is pressed
to cycle through every weapon (each weapon's "weapons:" count is the same), so weapons are passed
through more than fought with.

## Fixes (done in 575635b)

- **Lifts**: an origin re-base under a long lift moved the lift's SM64 surface object 32 m in a
  tick and SM64 carried Mario with it down the shaft; the lift then snapped back and Mario fell
  32 m: ER_LETHAL_FALL. libsm64's platform displacement now refuses a jump over 2 m a tick, and
  tracked lifts keep their last pose across the origin shift (Moving::rewatch(d)).
- **Snoring** plays from a spot of its own at 25% volume (and is stopped from it).

## 1. Hammer: fast and punchy (the least used weapon)

- Hit-stop halved for every hammer blow (Hammer/HammerWide 6 -> 3, HammerAir/HammerRise/Pound
  4 -> 2, HammerSmash/QuakeBig/HammerChargeSlam 8 -> 4, Golf 6 -> 3, Titan/FlurryEnd 10 -> 5); the
  enemy's hold follows (it is built from the same stop).
- **Momentum** (new): every hammer blow that lands within a string adds a stack (max 3, lost 1.2 s
  after the last landed blow or on a hurt): the hammer's own C actions and scripted moves play
  10% faster per stack (SM64 animation speed + the move clock), and at 3 stacks its blows shove a
  regular enemy into a flight (see 5). A soft rising chime per stack, frost motes at 3.
- Damage x1.1 on all hammer blows.

## 2. Star Sword: longer, more fluid

- Its blade's hit reach +20% (the Weapon shape's capsule); the string's cuts (Combo A) cancel into
  the next cut 1 tick sooner on hit and the per-string growth of hit-stop is capped at +1 tick.
- Ricochet Bolt: the first bolt reaches 20 m (was the first enemy in front), each jump 16 m (was
  8), 6 jumps; each bolt shoves a regular enemy 1.5 m back.
- Damage x1.1.

## 3. Chain Chomp and boomerang

- Chomp: its blows shove regular enemies 2.5x as far; its string's end (ChainEnd) and the
  cyclone's release throw a small enemy into a flight (5). Damage x1.15.
- Boomerang: damage x1.25; its return pass drags a small enemy it hit 2 m toward Mario.

## 4. L1: guard and weapon arts

- **L1 pressed** (on the ground, not in a blow) raises the guard at once with any weapon (the
  hammer's guard.rs rules for all: front 120° blows cost 25%, the third breaks it, a press within 5
  ticks of a blow is the Just Guard: no damage, the attacker recoils, the next X is a x1.6
  counter). Poses: fists up like a boxer, the sword's blade across, the hammer's head up, the
  Chain Chomp hung in front as a shield, the boomerang held up.
- **L1 tapped** (let go within 0.4 s, nothing blocked meanwhile) still takes the next weapon, and
  in a string still makes the swap strike. Holding L1 no longer goes back to the fists (the guard
  is what holding means now).
- **L1 + X: the Weapon Art**, a heavy themed melee move from the guard (one each):
  - fists, **Volcano Kick**: a flaming axe kick from a hop, the enemy bounced off the ground (OTG)
    and fire bursting round where it lands (3 m).
  - sword, **Lightning Lance**: a lunge 9 m through everyone in the line, a crack of lightning
    along it.
  - hammer, **Avalanche**: the hammer grown to twice its size swung all the way round him, ending
    in a slam; regular enemies are flung outward (5).
  - Chain Chomp, **Wrecking Ball**: swung up over his head and down 5 m ahead in one arc; everyone
    on the line is struck, those at the impact launched.
  - boomerang, **Twin Fang**: two crossing cuts with both boomerangs and a back-flip kick that
    launches.
- The hammer's B keeps its own guard and heavy roll.

## 5. RB in a string: the element strike

RB pressed while a string is going (a blow of the string or a scripted move plays, or one landed
in the last 0.5 s) is a melee blow of the weapon's element instead of the charge (once per string;
RB pressed from neutral, or held, charges as before):

- fists (fire), **Flame Knuckle**: a stepping uppercut wrapped in fire that launches.
- sword (lightning), **Thunder Rush**: a dash-through cut, lightning cracking behind him.
- hammer (frost), **Frost Pillar**: a slam that raises a pillar of ice under the enemy, launching
  it.
- Chain Chomp (blood), **Blood Whirl**: the Chomp swung once round him biting; regular enemies are
  flung outward (5).
- boomerang (poison), **Venom Cyclone**: Mario spins twice with both boomerangs held out.

Its blows carry the element's build-up like any of the weapon's blows, with the element's burst
where they land.

## 6. Pinball: enemies into enemies

A regular enemy thrown into a flight by the blows marked above (the hammer at 3 stacks, the
Avalanche, Blood Whirl, the Chomp's string end and cyclone release, the Ricochet Bolt's shove does
not fly) uses bat.rs's ring-out flight (no kill): whoever it meets on the way is bowled (the
Bowled share, a knockdown), 3 bowled in one flight: "PINBALL!". Small enemies fly 10 m, medium
ones 5 m; never bosses or big bodies.

## 7. D-pad left: Cappy (replaces the Rock Mushroom)

No cooldown, no coins, one cap out at a time. Tapped: Mario throws his cap (Odyssey's), at the
soft-locked enemy if one is within 12 m, else straight ahead 8 m; it spins where it stops for 1 s
(held: up to 2.5 s) then flies back to his head. Throwing doesn't break a string (like a swap, in
the cancel window) and works in the air.

- It strikes on its way out and while it spins: small enemies are popped up (air string ready),
  medium ones staggered, big ones **marked** (blows on them x1.2 for 3 s).
- **Cap jump**: falling onto the spinning cap (or A within 1.5 m of it in the air) bounces Mario up
  like a jump, once per airtime.
- **Vortex**: while it spins it drags small enemies within 3.5 m toward it (bunching them up) and
  pulls coins in.
- Mario is bareheaded while it's out (SM64's cap-off model).

## 8. The web swing (the hook's rope)

- **Anywhere**: in the open, with nothing high enough in the rope's cone, the rope hangs from a
  point in the sky 14 m up and 8 m ahead (Spider-Man games' fudge), a little puff of cloud there;
  only out in the open (the hook's openness), never shut in.
- In the air RT starts a rope straight away (a tap is enough: the rope is kept while RT is held,
  as now); chaining ropes is the way to travel.
- **Release boost**: let go of RT past the bottom of the swing going up (within 30° after the low
  point) for a "PERFECT!" x1.25 speed and a flip.
- **Swing kick**: X on the rope kicks the enemy nearest ahead within 3 m: a regular one is flung
  into a flight (6) along the swing.

## 9. L1 + R1: the weapon's Special (God of War's magic)

L1 and R1 pressed together (on the ground or in the air, out of anything but a locked blow) cast
the weapon's Special for **1 coin** ("NEED COINS" without it). It plays for 1.2 s; **every B press
while it plays evolves it** (God of War's mash): +0.3 s (up to 3.5 s in all) and a level (up to 5),
each level wider, harder and showier (a chime a note higher each). It strikes in pulses every 0.25 s
all round him:

- fists (fire), **Inferno Nova**: rings of fire burst out of him, 2.5 m + 0.6 m a level.
- sword (lightning), **Storm Crown**: bolts rain round him (Kratos' Army of Sparta / Poseidon's
  Rage), 3 m + 0.6 m a level, more bolts a level.
- hammer (frost), **Glacial Quake**: a slam a pulse with a ring of ice spikes, 2.5 m + 0.7 m a level.
- Chain Chomp (blood), **Cyclone of Chaos**: the Chomp whirled round him on its chain, faster and
  wider each level (2.5 m + 0.5 m), regular enemies flung outward at the end (pinball).
- boomerang (poison), **Toxic Tempest**: boomerangs orbiting him in a widening ring, poisoning.

Pulse damage 3% at level 0 to 6% at level 5 (Special attack codes, the element's build-up with
it); the last pulse a burst x2. Mario is untouchable while it plays (it costs a coin). With Star
Power on, L1 + R1 stays the STAR BLAST; **Star Power itself moves to D-pad right held 0.5 s** (a
tap is still the Mega Mushroom).

## Tests

Pure parts unit-tested: momentum stacks and decay, the guard's tap-vs-hold, the element strike's
gate (once a string, only in a string), Cappy's states (out, spin, back, cap jump once), the sky
anchor's place, the perfect release window, the attack codes' round trip. Built with no warnings,
installed in both folders.
