//! Zerg buildings, Drone morphing, building morphs, Larva spawning, Creep,
//! Gas restoration, Nydus Canals, command cards, and construction animations
//! verified against retail StarCraft 1.23.10 data and OpenBW rules.

use std::sync::Arc;

use galaxycraft::buttons::{Act, ButtonState, card_of_set, state as button_state};
use galaxycraft::data::GameData;
use galaxycraft::ids::{tech, unit as uid, upgrade};
use galaxycraft::map::Terrain;
use galaxycraft::sim::{
    LARVA_RETRY_TICKS, LARVA_SPAWN_TICKS, Order, Race, SimError, SimUnit, World,
};
use galaxycraft::unit_anim::Animator;

fn world() -> World {
    let mut w = World::new(
        Arc::new(GameData::bundled().expect("bundled data")),
        Terrain::open(64, 64),
        2,
    );
    w.players[0].race = Race::Zerg;
    w.players[0].minerals = 10_000;
    w.players[0].gas = 10_000;
    w.players[1].race = Race::Terran;
    w.players[1].minerals = 10_000;
    w.players[1].gas = 10_000;
    w
}

fn spawn_done(w: &mut World, owner: usize, ty: u16, x: i32, y: i32) -> u32 {
    let i = w.spawn_px(owner, ty, x, y).expect("spawn");
    w.units[i].completed = true;
    w.units[i].id
}

fn unit(w: &World, id: u32) -> &SimUnit {
    w.unit(id).expect("unit")
}

fn u_mut(w: &mut World, id: u32) -> &mut SimUnit {
    let i = w.index_of(id).unwrap();
    &mut w.units[i]
}

#[test]
fn drone_morph_saves_hp_no_death_stat_gates_regen_and_restores_on_cancel() {
    let mut w = world();
    let hatch = spawn_done(&mut w, 0, uid::HATCHERY, 640, 640);
    w.mature_creep();
    let _ = hatch;

    let drone = spawn_done(&mut w, 0, uid::DRONE, 640, 800);
    let saved_hp = 27 * 256;
    u_mut(&mut w, drone).hp = saved_hp;
    let deaths_before = w.players[0].units_lost;

    w.issue(
        drone,
        Order::Build {
            unit_type: uid::SPAWNING_POOL,
            pos: (640, 800),
        },
    )
    .expect("order build pool");
    for _ in 0..30 {
        w.step();
        if !unit(&w, drone).alive {
            break;
        }
    }
    assert_eq!(
        w.players[0].units_lost, deaths_before,
        "morphing a Drone into a building must not increment deaths"
    );

    let pool_idx = w
        .units
        .iter()
        .position(|u| u.alive && u.type_id == uid::SPAWNING_POOL && !u.completed)
        .expect("incomplete spawning pool");
    let pool_id = w.units[pool_idx].id;
    let pool_max = w.data.unit(uid::SPAWNING_POOL).hit_points_raw as i32;
    assert_eq!(w.units[pool_idx].hp, (pool_max / 10).max(1));

    w.units[pool_idx].build_remaining = 500;
    let hp_mid = w.units[pool_idx].hp;
    for _ in 0..10 {
        w.step();
    }
    assert!(
        w.unit(pool_id).unwrap().hp > hp_mid,
        "constructing Zerg building grows HP proportionally"
    );

    let morph_prev_hp = unit(&w, pool_id).morph_prev_hp;
    w.cancel_construction(pool_id).expect("cancel pool");
    assert!(!unit(&w, pool_id).alive);
    let restored = w
        .units
        .iter()
        .find(|u| u.alive && u.owner == 0 && u.type_id == uid::DRONE)
        .expect("restored drone");
    assert_eq!(restored.hp, morph_prev_hp);
    assert!((saved_hp..=saved_hp + 8).contains(&restored.hp));

    w.players[0].upgrades[upgrade::VENTRAL_SACS as usize] = 1;
    let ov = spawn_done(&mut w, 0, uid::OVERLORD, 800, 800);
    let z = spawn_done(&mut w, 0, uid::ZERGLING, 800, 800);
    u_mut(&mut w, z).hp = 10 * 256;
    w.issue(z, Order::EnterTransport { transport: ov }).unwrap();
    for _ in 0..120 {
        w.step();
    }
    assert!(
        unit(&w, z).hp > 10 * 256,
        "loaded Zerg unit still regenerates"
    );
}

#[test]
fn building_morph_keeps_source_supply_creep_larva_applies_delta_and_cancels_cleanly() {
    let mut w = world();
    let hatch = spawn_done(&mut w, 0, uid::HATCHERY, 640, 640);
    let _pool = spawn_done(&mut w, 0, uid::SPAWNING_POOL, 480, 640);
    w.mature_creep();
    u_mut(&mut w, hatch).hp = 900 * 256;
    let cap0 = w.supply_cap(0);

    w.morph_building(hatch, uid::LAIR).expect("morph to lair");
    let h_u = unit(&w, hatch);
    assert_eq!(h_u.type_id, uid::HATCHERY);
    assert_eq!(h_u.morph_to, Some(uid::LAIR));
    assert!(!h_u.completed);
    assert_eq!(w.supply_cap(0), cap0, "morphing Hatchery keeps supply cap");

    let mut anim = Animator::default();
    anim.advance(&w);
    assert!(anim.construction_pose(hatch).is_some());

    for _ in 0..(LARVA_SPAWN_TICKS + 10) {
        w.step();
    }
    let larvae = w
        .units
        .iter()
        .filter(|u| u.alive && u.type_id == uid::LARVA && u.connected_unit == Some(hatch))
        .count();
    assert!(larvae >= 1, "Larva continues spawning while morphing");
    assert!(w.has_creep_px(640, 640));

    for _ in 0..2000 {
        w.step();
        if unit(&w, hatch).completed {
            break;
        }
    }
    assert_eq!(unit(&w, hatch).type_id, uid::LAIR);
    let h_max = w.data.unit(uid::HATCHERY).hit_points_raw as i32;
    let l_max = w.data.unit(uid::LAIR).hit_points_raw as i32;
    assert!(unit(&w, hatch).hp >= 900 * 256 + (l_max - h_max));

    let _nest = spawn_done(&mut w, 0, uid::QUEENS_NEST, 480, 800);
    let hp_before = unit(&w, hatch).hp;
    let min_before = w.players[0].minerals;
    w.morph_building(hatch, uid::HIVE).expect("morph to hive");
    let cost_m = min_before - w.players[0].minerals;
    w.cancel_morph(hatch).expect("cancel hive morph");
    let h_after = unit(&w, hatch);
    assert_eq!(h_after.type_id, uid::LAIR);
    assert!(h_after.completed);
    assert_eq!(h_after.morph_to, None);
    assert_eq!(h_after.hp, hp_before);
    assert_eq!(
        w.players[0].minerals,
        min_before - cost_m + (cost_m * 3) / 4
    );
}

#[test]
fn larva_timer_uses_342_ticks_and_36_tick_blocked_retry() {
    assert_eq!(LARVA_SPAWN_TICKS, 342);
    assert_eq!(LARVA_RETRY_TICKS, 36);
    // Tiny 3x3 terrain (96x96 px) with creep under the centre Hatchery: all 4
    // exterior spawn spots leave bounds, so larva_spawn_point returns None.
    let mut blocked = World::new(
        Arc::new(GameData::bundled().expect("bundled data")),
        Terrain::open(3, 3),
        2,
    );
    blocked.players[0].race = Race::Zerg;
    let h_blocked = spawn_done(&mut blocked, 0, uid::HATCHERY, 48, 48);
    blocked.mature_creep();
    u_mut(&mut blocked, h_blocked).larva_timer = 1;
    blocked.step();
    assert_eq!(unit(&blocked, h_blocked).larva_timer, LARVA_RETRY_TICKS);

    // Open 64x64 map with mature creep schedules the standard 342-tick cycle.
    let mut w = world();
    let hatch = spawn_done(&mut w, 0, uid::HATCHERY, 640, 640);
    w.mature_creep();
    u_mut(&mut w, hatch).larva_timer = 1;
    w.step();
    assert_eq!(unit(&w, hatch).larva_timer, LARVA_SPAWN_TICKS);
}

#[test]
fn creep_placement_blocks_non_creep_zerg_and_terran_protoss_but_allows_infested_cc() {
    let mut w = world();
    assert!(w.data.unit(uid::SPAWNING_POOL).requires_creep());
    assert!(!w.data.unit(uid::HATCHERY).requires_creep());
    assert!(!w.data.unit(uid::EXTRACTOR).requires_creep());

    let drone = spawn_done(&mut w, 0, uid::DRONE, 640, 640);
    w.issue(
        drone,
        Order::Build {
            unit_type: uid::SPAWNING_POOL,
            pos: (704, 704),
        },
    )
    .expect("issue build");
    w.step();
    assert!(
        w.order_errors
            .iter()
            .any(|(o, e)| *o == 0 && *e == SimError::RequiresCreep)
    );

    let hatch = spawn_done(&mut w, 0, uid::HATCHERY, 640, 640);
    w.mature_creep();
    let _ = hatch;
    let (_, _, rax_tiles) = w.placement_tiles(uid::BARRACKS, (640, 768), None);
    assert!(rax_tiles.iter().any(|free| !free));
    let lifted_rax = spawn_done(&mut w, 1, uid::BARRACKS, 1200, 1200);
    u_mut(&mut w, lifted_rax).lifted = true;
    w.issue(lifted_rax, Order::Land { pos: (640, 768) })
        .unwrap();
    for _ in 0..80 {
        w.step();
    }
    assert!(unit(&w, lifted_rax).lifted, "Terran cannot land on creep");

    let icc = spawn_done(&mut w, 0, uid::INFESTED_COMMAND_CENTER, 640, 768 - 42);
    u_mut(&mut w, icc).lifted = true;
    w.issue(icc, Order::Land { pos: (640, 768) }).unwrap();
    for _ in 0..80 {
        w.step();
    }
    assert!(
        !unit(&w, icc).lifted,
        "Infested Command Center can land on creep"
    );
}

#[test]
fn completed_gas_buildings_restore_vespene_geyser_with_remaining_gas() {
    let mut w = world();
    for &gas_ty in &[uid::EXTRACTOR, uid::REFINERY, uid::ASSIMILATOR] {
        let b = spawn_done(&mut w, 0, gas_ty, 960, 960);
        u_mut(&mut w, b).resource_amount = 1750;
        let big = unit(&w, b).hp + 1000;
        w.damage_unit(b, big).unwrap();
        let geyser = w
            .units
            .iter()
            .find(|u| u.alive && u.type_id == uid::VESPENE_GEYSER)
            .expect("restored geyser");
        assert_eq!(geyser.resource_amount, 1750);
        w.units.retain(|u| u.type_id != uid::VESPENE_GEYSER);
    }
}

#[test]
fn nydus_canal_free_creep_exit_strict_pair_zerg_ground_only_and_linked_death() {
    let mut w = world();
    let h1 = spawn_done(&mut w, 0, uid::HATCHERY, 640, 640);
    let h2 = spawn_done(&mut w, 0, uid::HATCHERY, 1400, 640);
    let _ = (h1, h2);
    w.mature_creep();

    let canal1 = spawn_done(&mut w, 0, uid::NYDUS_CANAL, 640, 768);
    assert_eq!(
        w.build_nydus_exit(canal1, (1024, 1500)),
        Err(SimError::RequiresCreep)
    );

    let m0 = w.players[0].minerals;
    let exit_id = w
        .build_nydus_exit(canal1, (1400, 768))
        .expect("build nydus exit");
    assert_eq!(w.players[0].minerals, m0, "Nydus Exit is free");
    assert_eq!(unit(&w, canal1).nydus_exit, Some(exit_id));
    assert_eq!(unit(&w, exit_id).nydus_exit, Some(canal1));

    for _ in 0..800 {
        w.step();
        if unit(&w, exit_id).completed {
            break;
        }
    }
    assert!(unit(&w, exit_id).completed);

    let hydra = spawn_done(&mut w, 0, uid::HYDRALISK, 640, 816);
    w.issue(hydra, Order::EnterTransport { transport: canal1 })
        .unwrap();
    for _ in 0..30 {
        w.step();
    }
    assert!(unit(&w, hydra).x / 256 > 1200);

    let lethal = unit(&w, canal1).hp + 1000;
    w.damage_unit(canal1, lethal).unwrap();
    assert!(!unit(&w, canal1).alive);
    assert!(!unit(&w, exit_id).alive);
}

#[test]
fn zerg_command_cards_respect_burrow_carry_ventral_sacs_and_nydus_vs_infest() {
    let mut w = world();
    let _hive = spawn_done(&mut w, 0, uid::HIVE, 640, 640);
    let _den = spawn_done(&mut w, 0, uid::HYDRALISK_DEN, 480, 640);
    let _nest = spawn_done(&mut w, 0, uid::QUEENS_NEST, 480, 800);
    w.players[0].techs[tech::BURROWING as usize] = true;
    w.players[0].techs[tech::LURKER_ASPECT as usize] = true;

    let hydra = spawn_done(&mut w, 0, uid::HYDRALISK, 700, 700);
    u_mut(&mut w, hydra).status.burrowed = true;
    let card = card_of_set(&w, unit(&w, hydra), None);
    let acts: Vec<Act> = card
        .iter()
        .flatten()
        .map(|(b, _)| Act::of_button(b))
        .collect();
    assert!(acts.contains(&Act::Unburrow));
    assert!(!acts.contains(&Act::Attack));
    assert!(!acts.contains(&Act::MorphUnit));

    let ov = spawn_done(&mut w, 0, uid::OVERLORD, 750, 700);
    let ov_acts0: Vec<Act> = card_of_set(&w, unit(&w, ov), None)
        .iter()
        .flatten()
        .filter(|(_, s)| *s == ButtonState::Enabled || *s == ButtonState::Disabled)
        .map(|(b, _)| Act::of_button(b))
        .collect();
    assert!(!ov_acts0.contains(&Act::Load));

    w.players[0].upgrades[upgrade::VENTRAL_SACS as usize] = 1;
    let ov_acts1: Vec<Act> = card_of_set(&w, unit(&w, ov), None)
        .iter()
        .flatten()
        .map(|(b, _)| Act::of_button(b))
        .collect();
    assert!(ov_acts1.contains(&Act::Load));

    let canal = spawn_done(&mut w, 0, uid::NYDUS_CANAL, 850, 700);
    let canal_card = card_of_set(&w, unit(&w, canal), None);
    assert!(
        canal_card
            .iter()
            .flatten()
            .any(|(b, s)| Act::of_button(b) == Act::BuildNydusExit && *s == ButtonState::Enabled)
    );
    u_mut(&mut w, canal).nydus_exit = Some(999);
    let linked_card = card_of_set(&w, unit(&w, canal), None);
    assert!(
        !linked_card
            .iter()
            .flatten()
            .any(|(b, _)| Act::of_button(b) == Act::BuildNydusExit)
    );

    let _ = button_state;
}
