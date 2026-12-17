//! Protoss buildings, Pylon psi matrix, Assimilator/Vespene, warp-in,
//! Shield Battery, upgrades, and command cards tested against retail
//! StarCraft 1.23.10 data and OpenBW rules.

use std::sync::Arc;

use galaxycraft::buttons::card;
use galaxycraft::combat::fp;
use galaxycraft::data::GameData;
use galaxycraft::ids::{tech, unit as uid, upgrade};
use galaxycraft::map::Terrain;
use galaxycraft::sim::{
    ENERGY_SCALE, Order, PSI_FIELD, Race, SimError, SimUnit, SpellCueKind, World, psi_field_covers,
};

fn world() -> World {
    let mut w = World::new(
        Arc::new(GameData::bundled().expect("bundled data")),
        Terrain::open(64, 64),
        2,
    );
    w.players[0].race = Race::Protoss;
    w.players[0].minerals = 10_000;
    w.players[0].gas = 10_000;
    w.players[1].race = Race::Zerg;
    w.players[1].minerals = 10_000;
    w.players[1].gas = 10_000;
    w.fog_of_war = false;
    w
}

fn spawn_done(w: &mut World, owner: usize, ty: u16, x: i32, y: i32) -> u32 {
    let i = w.spawn_px(owner, ty, x, y).expect("spawn");
    w.units[i].completed = true;
    w.units[i].id
}

fn u(w: &World, id: u32) -> &SimUnit {
    w.unit(id).expect("unit")
}

fn u_mut(w: &mut World, id: u32) -> &mut SimUnit {
    let i = w.index_of(id).unwrap();
    &mut w.units[i]
}

#[test]
fn protoss_requires_psi_matches_units_dat() {
    let w = world();
    assert!(!w.data.unit(uid::NEXUS).requires_psi());
    assert!(!w.data.unit(uid::PYLON).requires_psi());
    assert!(!w.data.unit(uid::ASSIMILATOR).requires_psi());
    assert!(!w.data.unit(168).requires_psi(), "Stasis Cell exempt");
    for id in [
        uid::ROBOTICS_FACILITY,
        uid::OBSERVATORY,
        uid::GATEWAY,
        uid::PHOTON_CANNON,
        uid::CITADEL_OF_ADUN,
        uid::CYBERNETICS_CORE,
        uid::TEMPLAR_ARCHIVES,
        uid::FORGE,
        uid::STARGATE,
        uid::FLEET_BEACON,
        uid::ARBITER_TRIBUNAL,
        uid::ROBOTICS_SUPPORT_BAY,
        uid::SHIELD_BATTERY,
    ] {
        assert!(
            w.data.unit(id).requires_psi(),
            "Protoss building {id} requires psi"
        );
    }
}

#[test]
fn psi_field_symmetry_and_placement_power_gate() {
    let mut w = world();
    // Pylon psi field is symmetric across all 4 quadrants.
    for row in 0..5usize {
        for col in 0..8usize {
            assert_eq!(PSI_FIELD[row][col], PSI_FIELD[9 - row][col]);
            assert_eq!(PSI_FIELD[row][col], PSI_FIELD[row][15 - col]);
        }
    }
    assert!(psi_field_covers(0, 0));
    assert!(psi_field_covers(-1, -1));
    assert!(!psi_field_covers(256, 0));
    assert!(!psi_field_covers(0, 160));

    // Gateway placement fails without a Pylon, Nexus and Pylon succeed.
    assert!(
        w.placement_spot_for(Some(0), uid::GATEWAY, (640, 640))
            .is_none()
    );
    assert!(
        w.placement_spot_for(Some(0), uid::NEXUS, (640, 640))
            .is_some()
    );
    assert!(
        w.placement_spot_for(Some(0), uid::PYLON, (640, 640))
            .is_some()
    );

    let _pylon = spawn_done(&mut w, 0, uid::PYLON, 640, 640);
    assert!(
        w.placement_spot_for(Some(0), uid::GATEWAY, (704, 640))
            .is_some()
    );
    let (_, _, tiles) = w.placement_tiles_for(Some(0), uid::GATEWAY, (1280, 1280), None);
    assert!(
        tiles.iter().all(|&ok| !ok),
        "unpowered Gateway tiles report invalid"
    );
}

#[test]
fn assimilator_buildable_on_creep_claims_and_restores_neutral_geyser() {
    let mut w = world();
    let hatch = spawn_done(&mut w, 1, uid::HATCHERY, 640, 640);
    let _ = hatch;
    let geyser = spawn_done(&mut w, 11, uid::VESPENE_GEYSER, 640, 480);
    let idx = w.index_of(geyser).unwrap();
    w.units[idx].resource_amount = 1750;
    w.step();

    // Non-gas Terran/Protoss buildings fail on creep, while Assimilator is allowed on creep.
    assert!(
        w.placement_spot_for(Some(0), uid::PYLON, (640, 640))
            .is_none()
    );
    assert!(
        w.placement_spot_for(Some(0), uid::ASSIMILATOR, (640, 480))
            .is_some()
    );

    let probe = spawn_done(&mut w, 0, uid::PROBE, 560, 480);
    w.issue(
        probe,
        Order::Build {
            unit_type: uid::ASSIMILATOR,
            pos: (640, 480),
        },
    )
    .unwrap();
    w.step();
    let assim_id = w
        .units
        .iter()
        .find(|un| un.alive && un.type_id == uid::ASSIMILATOR)
        .unwrap()
        .id;
    assert_eq!(u(&w, assim_id).resource_amount, 1750);

    // Cancelling the unfinished Assimilator restores the neutral-11 geyser with remaining gas.
    w.cancel_construction(assim_id).unwrap();
    assert!(!u(&w, assim_id).alive);
    assert!(u(&w, geyser).alive);
    assert_eq!(u(&w, geyser).owner, 11);
    assert_eq!(u(&w, geyser).resource_amount, 1750);

    // Rebuild to completion, then destroy it: geyser again restores with preserved gas and owner 11.
    let probe2 = spawn_done(&mut w, 0, uid::PROBE, 560, 480);
    w.issue(
        probe2,
        Order::Build {
            unit_type: uid::ASSIMILATOR,
            pos: (640, 480),
        },
    )
    .unwrap();
    w.step();
    w.issue(probe2, Order::Stop).unwrap();
    let assim2 = w
        .units
        .iter()
        .find(|un| un.alive && un.type_id == uid::ASSIMILATOR)
        .unwrap()
        .id;
    let total = u(&w, assim2).build_total;
    for _ in 0..=total {
        w.step();
    }
    assert!(u(&w, assim2).completed);
    w.damage_unit(assim2, fp(10_000)).unwrap();
    assert!(
        u(&w, geyser).alive && u(&w, geyser).owner == 11 && u(&w, geyser).resource_amount == 1750
    );
}

#[test]
fn warp_in_grows_hp_and_shields_preserving_damage() {
    let mut w = world();
    let _nexus = spawn_done(&mut w, 0, uid::NEXUS, 160, 320);
    let _pylon = spawn_done(&mut w, 0, uid::PYLON, 320, 320);
    let probe = spawn_done(&mut w, 0, uid::PROBE, 384, 320);
    w.issue(
        probe,
        Order::Build {
            unit_type: uid::GATEWAY,
            pos: (448, 320),
        },
    )
    .unwrap();
    w.step();
    let gate = w
        .units
        .iter()
        .find(|un| un.alive && un.type_id == uid::GATEWAY)
        .unwrap()
        .id;
    let total = u(&w, gate).build_total;
    let half = total / 2;
    for _ in 0..half {
        w.step();
    }
    let s_mid = u(&w, gate).shields;
    let max_s = fp(w.data.unit(uid::GATEWAY).shield_points as i32);
    assert!(
        s_mid > max_s / 10 && s_mid < max_s,
        "warp-in shields grow gradually ({s_mid}/{max_s})"
    );

    // Damage HP during warp-in -> completion must preserve damage instead of resetting HP/shields.
    w.damage_unit(gate, fp(100)).unwrap();
    let remaining = u(&w, gate).build_remaining;
    for _ in 0..=remaining {
        w.step();
    }
    assert!(u(&w, gate).completed);
    assert!(u(&w, gate).hp < w.data.unit(uid::GATEWAY).hit_points_raw as i32);
}

#[test]
fn unpowered_protoss_buildings_halt_cannon_detector_production_research_and_battery() {
    let mut w = world();
    let pylon = spawn_done(&mut w, 0, uid::PYLON, 320, 320);
    let cannon = spawn_done(&mut w, 0, uid::PHOTON_CANNON, 384, 320);
    let gate = spawn_done(&mut w, 0, uid::GATEWAY, 320, 224);
    let _core = spawn_done(&mut w, 0, uid::CYBERNETICS_CORE, 240, 320);
    let battery = spawn_done(&mut w, 0, uid::SHIELD_BATTERY, 256, 256);
    let _ = spawn_done(&mut w, 0, uid::NEXUS, 200, 200);

    // Powered first: verify busy check in research doesn't deduct minerals/gas.
    let archives = spawn_done(&mut w, 0, uid::TEMPLAR_ARCHIVES, 400, 320);
    w.research(archives, tech::PSIONIC_STORM).unwrap();
    let m0 = w.players[0].minerals;
    let g0 = w.players[0].gas;
    assert_eq!(
        w.research(archives, tech::HALLUCINATION),
        Err(SimError::ProducerBusy)
    );
    assert_eq!(w.players[0].minerals, m0);
    assert_eq!(w.players[0].gas, g0);

    w.train(gate, uid::ZEALOT).unwrap();
    let rem_before = u(&w, gate).build_remaining;

    // Kill the Pylon -> everything loses power!
    w.damage_unit(pylon, fp(10_000)).unwrap();
    assert!(!w.building_powered(w.index_of(cannon).unwrap()));
    assert!(!w.building_powered(w.index_of(battery).unwrap()));

    // Unpowered Photon Cannon card disables Attack/Stop; unpowered Cannon neither fires nor detects.
    assert_eq!(card(&w, u(&w, cannon))[2].map(|(_, st)| st), None);
    let dt = spawn_done(&mut w, 1, uid::DARK_TEMPLAR, 420, 320);
    assert!(
        !w.can_see_unit(0, w.index_of(dt).unwrap()),
        "unpowered Cannon does not detect"
    );

    // Unpowered Shield Battery fails both single and area recharge while Pylon is dead.
    let zealot = spawn_done(&mut w, 0, uid::ZEALOT, 256, 224);
    let mut b_mut = w.index_of(battery).unwrap();
    w.units[b_mut].set_energy_fixed(100 * ENERGY_SCALE);
    b_mut = w.index_of(zealot).unwrap();
    w.units[b_mut].shields = 0;
    assert_eq!(
        w.shield_battery(battery, zealot),
        Err(SimError::InvalidTarget)
    );
    assert_eq!(
        w.shield_battery_area(battery, (256, 224)),
        Err(SimError::InvalidTarget)
    );

    // Unpowered Gateway pauses training progress, then resumes when Pylon returns.
    for _ in 0..10 {
        w.step();
    }
    assert_eq!(
        u(&w, gate).build_remaining,
        rem_before,
        "unpowered Gateway pauses"
    );
    let _new_pylon = spawn_done(&mut w, 0, uid::PYLON, 320, 224);
    w.step();
    assert!(
        u(&w, gate).build_remaining < rem_before,
        "repowered Gateway resumes"
    );
}

#[test]
fn shield_battery_race_filter_and_area_recharge() {
    let mut w = world();
    let _pylon = spawn_done(&mut w, 0, uid::PYLON, 320, 320);
    let battery = spawn_done(&mut w, 0, uid::SHIELD_BATTERY, 320, 360);
    let b_idx = w.index_of(battery).unwrap();
    w.units[b_idx].set_energy_fixed(100 * ENERGY_SCALE);

    let z1 = spawn_done(&mut w, 0, uid::ZEALOT, 340, 360);
    let z2 = spawn_done(&mut w, 0, uid::DRAGOON, 360, 360);
    let interceptor = spawn_done(&mut w, 0, uid::INTERCEPTOR, 350, 360);
    let marine = spawn_done(&mut w, 0, uid::MARINE, 350, 360);
    u_mut(&mut w, z1).shields = fp(20);
    u_mut(&mut w, z2).shields = fp(40);
    u_mut(&mut w, interceptor).shields = 0;

    assert!(!w.can_shield_battery_target(battery, interceptor));
    assert!(!w.can_shield_battery_target(battery, _pylon));
    assert!(!w.can_shield_battery_target(battery, marine));

    let restored = w.shield_battery_area(battery, (350, 360)).unwrap();
    assert_eq!(restored, 40 + 40);
    assert!(
        w.spell_cues
            .iter()
            .any(|c| c.kind == SpellCueKind::RechargeShields)
    );
}

#[test]
fn protoss_upgrade_requirements_shields_and_air() {
    let mut w = world();
    let _pylon = spawn_done(&mut w, 0, uid::PYLON, 320, 320);
    let forge = spawn_done(&mut w, 0, uid::FORGE, 384, 320);
    let stargate = spawn_done(&mut w, 0, uid::STARGATE, 320, 240);
    let core = spawn_done(&mut w, 0, uid::CYBERNETICS_CORE, 256, 320);

    // Plasma Shields level 1 succeeds at Forge; level 2 requires Cybernetics Core + Forge.
    w.players[0].upgrades[upgrade::PROTOSS_PLASMA_SHIELDS as usize] = 1;
    // With core alive, level 2 succeeds!
    assert!(w.upgrade(forge, upgrade::PROTOSS_PLASMA_SHIELDS).is_ok());
    w.cancel_production(forge).unwrap();
    w.damage_unit(core, fp(10_000)).unwrap();
    assert_eq!(
        w.upgrade(forge, upgrade::PROTOSS_PLASMA_SHIELDS),
        Err(SimError::MissingRequirements)
    );

    // Protoss Air Weapons / Air Armor L2 require Fleet Beacon.
    let c2 = spawn_done(&mut w, 0, uid::CYBERNETICS_CORE, 256, 320);
    w.players[0].upgrades[upgrade::PROTOSS_AIR_WEAPONS as usize] = 1;
    assert_eq!(
        w.upgrade(c2, upgrade::PROTOSS_AIR_WEAPONS),
        Err(SimError::MissingRequirements)
    );
    let _fleet = spawn_done(&mut w, 0, uid::FLEET_BEACON, 400, 240);
    assert!(w.upgrade(c2, upgrade::PROTOSS_AIR_WEAPONS).is_ok());
    let _ = stargate;
}
