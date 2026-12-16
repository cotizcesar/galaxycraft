# Pending

Open items found while working on something else.  Remove an entry when it
is fixed.

## Infantry (Marine, Firebat, Ghost, Medic), 2026-11-12

Checked against the OpenBW source (`bwgame.h`, `actions.h`) on 2026-11-12:
Stim Packs, range upgrades, Bunker +64, cloak cost and drain, starting
energy, Medic heal rules and search square, Ghost paint range, the nuke's
90 / 45 frame timers and 320 px drop, splash rings measured to unit boxes,
`attkshiftproj`, Lockdown 131, blind / restore.  What is still open:

- **Cloak of enemy units we detect** is not measured against a live retail
  recording: both HD and SD now draw them refracted over displaced ground
  (`refract_rect`, tuned by eye).  Own units are settled (see
  `engine-rust/docs/FIDELITY.md`).
## Vehicles and air units, 2026-11-12

Rules read from the OpenBW source; these parts are simplified or not checked
on screen.

- **Turrets are folded into the base unit.**  The base fires the turret's
  weapon; the turret turns at its own rate, gates the shot and plays its
  firing animation, and the hull holds still while it fires (tested).
- **Team colour in SD**: all 16 `game/tunit.pcx` ramps (classic slots plus
  Green, Pale Yellow, Tan, Pale Green, Bluish Grey, and Cyan) now use exact
  `tunit.pcx` shades; Remastered-only lobby colours absent from classic
  16-row `tunit.pcx` (Pink, Olive, Lime, Navy, Magenta, Grey, Black) still
  use the 8-step brightness curve.
- **Checked on screen only in outline** (scripted HD and SD sessions, small
  crops): the siege deploy, a mine chasing and exploding, the Yamato charge
  and blast, and the Matrix / Irradiate / EMP casts being accepted; the Matrix
  shell and the Irradiate cloud on their targets (front and back shells).  A
  Dropship loading, flying to a point and unloading was checked on screen.

## Campaign, 2026-11-13

- **The 68 campaign missions (all six episodes) reach victory only through
  `sc_solve`**, which moves or spawns the units a goal asks for and gives
  the player invincibility.  The first attack with the player idle is
  compared with retail for five Episode I and four Episode V missions
  (see `engine-rust/docs/CAMPAIGN-TERRAN.md`); a normal play-through
  (difficulty under player pressure) is not checked.
- **Campaign AI defence response** (`CampaignAi::defend`) timing and
  sending only idle defenders are inference (`defenseuse_*` opcodes
  register defenders via `FUN_00634520`), as is the `attack_prepare`
  gathering point (a third of the way to the target in
  `engine-rust/src/aiscript/attack_prep.rs`); only Desperate Alliance's
  first wave is matched to retail.
- **The Trump Card's Control Tower** `(1376, 1056)` is hit from the east
  at ~11 s in retail (player idle); in ours nothing hits it in the first
  50 s.  P4's Siege Tank at `(1640, 1209)` acquires the Control Tower on
  tick 1 (`dist = 305.1 px`), begins an A* detour north around the east
  cliff (`-> (1660, 1189)`), and stalls there once that northeast step
  pushes it outside its 256 px `target_acquisition_range` while still in
  `Order::Idle`.  Needs a retail recording / order-transition check
  before changing global `order_idle` chasing.
- **Emperor's Fall (Birds of War)**: the retail recording's minimap shows
  red attack pings at the player's base at ~30 s and ~40 s (off screen,
  no loud audio); ours: Battlecruisers (trigger T10) hit a Missile Turret
  at 27 s.  Consistent, but the ping colour was read by eye.