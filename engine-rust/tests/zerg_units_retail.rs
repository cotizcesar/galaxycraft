//! Zerg units, upgrades, weapons, spells, overlays, and voices tested
//! against retail StarCraft 1.23.10 data (`units.dat`, `weapons.dat`,
//! `images.dat`, `sfxdata.tbl`) and OpenBW rules.

use std::sync::Arc;

use galaxycraft::data::GameData;
use galaxycraft::ids::{tech, unit as uid, upgrade, weapon as wid};
use galaxycraft::map::Terrain;
use galaxycraft::sim::{Order, Race, SimError, SimUnit, Spell, SpellTarget, World, can_burrow};
use galaxycraft::unit_anim::{
    ACID_SPORES_OVERLAY_IMAGE, Animator, ENSNARE_OVERLAY_IMAGE, PLAGUE_OVERLAY_IMAGE,
};
use galaxycraft::voice::folder_for;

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
fn two_unit_eggs_reserve_double_supply_hatch_two_and_transfer_hatchery_rally() {
    let mut w = world();
    assert!(w.data.unit(uid::ZERGLING).two_units_in_one_egg());
    assert!(w.data.unit(uid::SCOURGE).two_units_in_one_egg());
    assert!(!w.data.unit(uid::DRONE).two_units_in_one_egg());

    let hatch = spawn_done(&mut w, 0, uid::HATCHERY, 640, 640);
    w.set_rally(hatch, (1280, 640)).expect("rally");
    let _pool = spawn_done(&mut w, 0, uid::SPAWNING_POOL, 480, 640);

    let _ov = spawn_done(&mut w, 0, uid::OVERLORD, 600, 500);
    let used_before = w.supply_used(0);
    let l1 = spawn_done(&mut w, 0, uid::LARVA, 640, 688);
    u_mut(&mut w, l1).connected_unit = Some(hatch);
    let l2 = spawn_done(&mut w, 0, uid::LARVA, 672, 688);
    u_mut(&mut w, l2).connected_unit = Some(hatch);

    w.morph(l1, uid::ZERGLING).expect("zergling morph");
    // 2 * Zergling supply (1 each in half-supply) = 2.
    assert_eq!(w.supply_used(0), used_before + 2);

    // Leave only 1 half-supply free: 2-unit Zergling egg (needs 2) fails.
    w.players[0].minerals = 10_000;
    let cap = w.supply_cap(0);
    while w.supply_used(0) + 2 <= cap {
        spawn_done(&mut w, 0, uid::DRONE, 500, 500);
    }
    assert_eq!(w.morph(l2, uid::ZERGLING), Err(SimError::NotEnoughSupply));

    for _ in 0..800 {
        w.step();
        let hatched = w
            .units
            .iter()
            .filter(|u| u.alive && u.owner == 0 && u.type_id == uid::ZERGLING)
            .count();
        if hatched >= 2 {
            break;
        }
    }
    let zerglings: Vec<&SimUnit> = w
        .units
        .iter()
        .filter(|u| u.alive && u.owner == 0 && u.type_id == uid::ZERGLING)
        .collect();
    assert_eq!(zerglings.len(), 2, "Zergling egg hatches into two units");
    for z in zerglings {
        assert!(
            matches!(z.order, Order::Move { pos } if pos == (1280, 640)),
            "hatched unit follows Hatchery rally: {:?}",
            z.order
        );
    }
}

#[test]
fn hatched_casters_start_with_25_percent_energy_and_scourge_spawns_two() {
    let mut w = world();
    let hatch = spawn_done(&mut w, 0, uid::HATCHERY, 640, 640);
    let _ov1 = spawn_done(&mut w, 0, uid::OVERLORD, 500, 500);
    let _ov2 = spawn_done(&mut w, 0, uid::OVERLORD, 540, 500);
    let _lair = spawn_done(&mut w, 0, uid::LAIR, 800, 640);
    let _nest = spawn_done(&mut w, 0, uid::QUEENS_NEST, 480, 640);
    let _spire = spawn_done(&mut w, 0, uid::SPIRE, 480, 800);

    let l1 = spawn_done(&mut w, 0, uid::LARVA, 640, 688);
    u_mut(&mut w, l1).connected_unit = Some(hatch);
    let l2 = spawn_done(&mut w, 0, uid::LARVA, 672, 688);
    u_mut(&mut w, l2).connected_unit = Some(hatch);

    w.morph(l1, uid::QUEEN).expect("queen");
    w.morph(l2, uid::SCOURGE).expect("scourge");
    for _ in 0..2000 {
        w.step();
        if w.units.iter().any(|u| u.alive && u.type_id == uid::QUEEN)
            && w.units.iter().any(|u| u.alive && u.type_id == uid::SCOURGE)
        {
            break;
        }
    }
    let q = w
        .units
        .iter()
        .find(|u| u.alive && u.type_id == uid::QUEEN)
        .expect("queen");
    assert_eq!(q.energy, 50, "Queen spawns with 25% of 200 max energy");
    let scourge_count = w
        .units
        .iter()
        .filter(|u| u.alive && u.type_id == uid::SCOURGE)
        .count();
    assert_eq!(scourge_count, 2);
}

#[test]
fn cocoon_and_lurker_egg_cancel_reverts_proportionally_while_egg_cancel_kills() {
    let mut w = world();
    let _ov = spawn_done(&mut w, 0, uid::OVERLORD, 500, 500);
    let _ov2 = spawn_done(&mut w, 0, uid::OVERLORD, 550, 500);
    let _hive = spawn_done(&mut w, 0, uid::HIVE, 640, 640);
    let _gspire = spawn_done(&mut w, 0, uid::GREATER_SPIRE, 480, 640);
    let _den = spawn_done(&mut w, 0, uid::HYDRALISK_DEN, 480, 800);
    w.players[0].techs[tech::LURKER_ASPECT as usize] = true;

    let larva = spawn_done(&mut w, 0, uid::LARVA, 640, 688);
    let m0 = w.players[0].minerals;
    w.morph(larva, uid::HYDRALISK).expect("hydra egg");
    let spent = m0 - w.players[0].minerals;
    w.cancel_morph(larva).expect("cancel egg");
    assert_eq!(
        w.players[0].minerals, m0,
        "Egg cancel refunds 100%: {spent}"
    );
    assert!(!unit(&w, larva).alive);

    let muta = spawn_done(&mut w, 0, uid::MUTALISK, 900, 640);
    w.morph_unit(muta, uid::GUARDIAN).expect("guardian cocoon");
    let cocoon_ty = unit(&w, muta).type_id;
    let cocoon_max = w.data.unit(cocoon_ty).hit_points_raw as i32;
    u_mut(&mut w, muta).hp = cocoon_max / 2;
    let m1 = w.players[0].minerals;
    w.cancel_morph(muta).expect("cancel cocoon");
    let muta_u = unit(&w, muta);
    assert_eq!(muta_u.type_id, uid::MUTALISK);
    assert!(muta_u.completed);
    let muta_max = w.data.unit(uid::MUTALISK).hit_points_raw as i32;
    assert!(
        (muta_u.hp - muta_max / 2).abs() <= 256,
        "proportional HP revert: hp={} max={}",
        muta_u.hp,
        muta_max
    );
    assert!(w.players[0].minerals > m1);

    let hydra = spawn_done(&mut w, 0, uid::HYDRALISK, 960, 640);
    u_mut(&mut w, hydra).status.burrowed = true;
    w.morph_unit(hydra, uid::LURKER).expect("lurker morph");
    let h_u = unit(&w, hydra);
    assert_eq!(h_u.type_id, uid::LURKER_EGG);
    assert!(!h_u.status.burrowed, "morph unburrows Hydralisk");
    w.cancel_morph(hydra).expect("cancel lurker egg");
    assert_eq!(unit(&w, hydra).type_id, uid::HYDRALISK);
}

#[test]
fn overlord_transport_requires_ventral_sacs_while_yggdrasill_is_exempt() {
    let mut w = world();
    let ov = spawn_done(&mut w, 0, uid::OVERLORD, 600, 600);
    let ling = spawn_done(&mut w, 0, uid::ZERGLING, 600, 600);
    w.issue(ling, Order::EnterTransport { transport: ov })
        .unwrap();
    for _ in 0..10 {
        w.step();
    }
    assert!(unit(&w, ling).alive);
    assert!(unit(&w, ov).cargo.is_empty());

    let ygg = spawn_done(&mut w, 0, 57, 700, 600);
    let ling2 = spawn_done(&mut w, 0, uid::ZERGLING, 700, 600);
    w.issue(ling2, Order::EnterTransport { transport: ygg })
        .unwrap();
    for _ in 0..10 {
        w.step();
    }
    assert_eq!(unit(&w, ygg).cargo, vec![ling2]);

    w.players[0].upgrades[upgrade::VENTRAL_SACS as usize] = 1;
    w.issue(ling, Order::EnterTransport { transport: ov })
        .unwrap();
    for _ in 0..10 {
        w.step();
    }
    assert_eq!(unit(&w, ov).cargo, vec![ling]);
}

#[test]
fn infested_terran_detonates_at_own_position_and_kills_self() {
    let mut w = world();
    let it = spawn_done(&mut w, 0, uid::INFESTED_TERRAN, 600, 600);
    let target = spawn_done(&mut w, 1, uid::COMMAND_CENTER, 620, 600);
    let hp_before = unit(&w, target).hp;
    w.issue(it, Order::AttackUnit { target }).unwrap();
    for _ in 0..40 {
        w.step();
        if !unit(&w, it).alive {
            break;
        }
    }
    assert!(
        !unit(&w, it).alive,
        "Infested Terran dies on suicide attack"
    );
    for _ in 0..15 {
        w.step();
    }
    assert!(unit(&w, target).hp < hp_before);
}

#[test]
fn dark_swarm_blocks_ranged_normal_and_acid_but_allows_splash() {
    let mut w = world();
    let defiler = spawn_done(&mut w, 0, uid::DEFILER, 600, 600);
    u_mut(&mut w, defiler).energy = 200;
    let guarded_ling = spawn_done(&mut w, 0, uid::ZERGLING, 640, 640);
    w.cast(defiler, Spell::DarkSwarm, SpellTarget::Point(640, 640))
        .expect("dark swarm");
    for _ in 0..30 {
        w.step();
        if w.units
            .iter()
            .any(|u| u.alive && u.type_id == uid::DARK_SWARM)
        {
            break;
        }
    }
    assert!(
        w.units
            .iter()
            .any(|u| u.alive && u.type_id == uid::DARK_SWARM),
        "Dark Swarm unit spawned"
    );

    let marine = spawn_done(&mut w, 1, uid::MARINE, 680, 640);
    let hp0 = unit(&w, guarded_ling).hp;
    w.issue(
        marine,
        Order::AttackUnit {
            target: guarded_ling,
        },
    )
    .unwrap();
    for _ in 0..45 {
        w.step();
    }
    assert_eq!(unit(&w, guarded_ling).hp, hp0);

    let tank = spawn_done(&mut w, 1, uid::SIEGE_MODE, 780, 640);
    w.issue(
        tank,
        Order::AttackUnit {
            target: guarded_ling,
        },
    )
    .unwrap();
    for _ in 0..60 {
        w.step();
    }
    assert!(unit(&w, guarded_ling).hp < hp0 || !unit(&w, guarded_ling).alive);
}

#[test]
fn hydralisk_grooved_spines_devourer_acid_spores_and_mutalisk_bounce() {
    let mut w = world();
    let hydra = spawn_done(&mut w, 0, uid::HYDRALISK, 600, 600);
    let dummy = spawn_done(&mut w, 1, uid::MARINE, 600 + 170, 600);
    let wd = w.data.weapon(wid::NEEDLE_SPINES).unwrap().clone();
    let h_idx = w.index_of(hydra).unwrap();
    let d_idx = w.index_of(dummy).unwrap();
    let r0 = w.weapon_max_range_px(h_idx, d_idx, &wd);
    w.players[0].upgrades[upgrade::GROOVED_SPINES as usize] = 1;
    let r1 = w.weapon_max_range_px(h_idx, d_idx, &wd);
    assert_eq!(r1, r0 + 32);

    // Grooved Spines extends Hydralisk acquisition range (+32 px), acquiring at 170 px.
    let far_hp = unit(&w, dummy).hp;
    for _ in 0..25 {
        w.step();
    }
    assert!(
        unit(&w, dummy).hp < far_hp,
        "Hydralisk with Grooved Spines acquires targets at +32 px"
    );

    let dev = spawn_done(&mut w, 0, uid::DEVOURER, 600, 600);
    let w1 = spawn_done(&mut w, 1, uid::WRAITH, 680, 600);
    let w2 = spawn_done(&mut w, 1, uid::WRAITH, 720, 620);
    let m1 = spawn_done(&mut w, 1, uid::MARINE, 690, 600);
    w.issue(dev, Order::AttackUnit { target: w1 }).unwrap();
    for _ in 0..80 {
        w.step();
        if unit(&w, w1).status.acid_spores > 0 {
            break;
        }
    }
    assert!(unit(&w, w1).status.acid_spores > 0);
    assert!(unit(&w, w2).status.acid_spores > 0);
    assert_eq!(unit(&w, m1).status.acid_spores, 0);

    let muta = spawn_done(&mut w, 0, uid::MUTALISK, 1100, 600);
    let t1 = spawn_done(&mut w, 1, uid::MARINE, 1150, 600);
    let inv = spawn_done(&mut w, 1, uid::MARINE, 1200, 600);
    u_mut(&mut w, inv).invincible = true;
    let inv_hp = unit(&w, inv).hp;
    let t3 = spawn_done(&mut w, 1, uid::MARINE, 1210, 630);
    let t3_hp = unit(&w, t3).hp;
    w.issue(muta, Order::AttackUnit { target: t1 }).unwrap();
    for _ in 0..40 {
        w.step();
    }
    assert_eq!(unit(&w, inv).hp, inv_hp);
    assert!(unit(&w, t3).hp < t3_hp);
}

#[test]
fn burrow_allowlist_cast_block_auto_unburrow_and_larva_non_collision() {
    assert!(can_burrow(uid::DRONE));
    assert!(can_burrow(uid::ZERGLING));
    assert!(can_burrow(uid::HYDRALISK));
    assert!(can_burrow(uid::DEFILER));
    assert!(can_burrow(uid::INFESTED_TERRAN));
    assert!(can_burrow(uid::LURKER));
    assert!(!can_burrow(uid::ULTRALISK));
    assert!(!can_burrow(uid::MUTALISK));
    assert!(!can_burrow(uid::BROODLING));

    let mut w = world();
    let defiler = spawn_done(&mut w, 0, uid::DEFILER, 600, 600);
    u_mut(&mut w, defiler).energy = 200;
    u_mut(&mut w, defiler).status.burrowed = true;
    assert_eq!(
        w.cast(defiler, Spell::DarkSwarm, SpellTarget::Point(640, 640)),
        Err(SimError::Unsupported)
    );

    u_mut(&mut w, defiler).status.revealed_ticks = 120;
    let marine = spawn_done(&mut w, 1, uid::MARINE, 660, 600);
    w.issue(marine, Order::AttackUnit { target: defiler })
        .unwrap();
    for _ in 0..20 {
        w.step();
        if !unit(&w, defiler).status.burrowed {
            break;
        }
    }
    assert!(!unit(&w, defiler).status.burrowed);

    let lurker = spawn_done(&mut w, 0, uid::LURKER, 700, 600);
    u_mut(&mut w, lurker).status.burrowed = true;
    u_mut(&mut w, lurker).status.revealed_ticks = 120;
    w.issue(marine, Order::AttackUnit { target: lurker })
        .unwrap();
    for _ in 0..20 {
        w.step();
    }
    assert!(unit(&w, lurker).status.burrowed);

    let _hatch = spawn_done(&mut w, 0, uid::HATCHERY, 900, 900);
    let _larva = spawn_done(&mut w, 0, uid::LARVA, 900, 948);
    let drone = spawn_done(&mut w, 0, uid::DRONE, 840, 948);
    w.issue(drone, Order::Move { pos: (960, 948) }).unwrap();
    for _ in 0..60 {
        w.step();
    }
    assert!(unit(&w, drone).x / 256 > 920);
}

#[test]
fn zerg_spells_innate_heroes_broodlings_parasite_plague_consume_and_infestation() {
    let mut w = world();
    w.enable_fog();

    let queen = spawn_done(&mut w, 0, uid::QUEEN, 600, 600);
    u_mut(&mut w, queen).energy = 200;
    let defiler = spawn_done(&mut w, 0, uid::DEFILER, 640, 600);
    u_mut(&mut w, defiler).energy = 200;

    let matriarch = spawn_done(&mut w, 0, 49, 600, 700);
    u_mut(&mut w, matriarch).energy = 200;
    let vic = spawn_done(&mut w, 1, uid::SIEGE_TANK, 720, 700);
    w.players[0].techs[tech::SPAWN_BROODLINGS as usize] = true;
    w.cast(matriarch, Spell::SpawnBroodlings, SpellTarget::Unit(vic))
        .expect("Matriarch can cast Spawn Broodlings");

    // Dark Swarm needs no tech research.
    w.cast(defiler, Spell::DarkSwarm, SpellTarget::Point(640, 640))
        .expect("Dark Swarm innate");

    // Hero Infested Kerrigan (51) allowed as Zerg spell caster.
    let kerrigan = spawn_done(&mut w, 0, 51, 600, 620);
    u_mut(&mut w, kerrigan).energy = 200;
    w.players[0].techs[tech::ENSNARE as usize] = true;
    w.cast(kerrigan, Spell::Ensnare, SpellTarget::Point(650, 620))
        .expect("Infested Kerrigan can cast Ensnare");

    let dt = spawn_done(&mut w, 1, uid::DARK_TEMPLAR, 1600, 1600);
    u_mut(&mut w, dt).status.cloaked = true;
    u_mut(&mut w, queen).x = 1500 * 256;
    u_mut(&mut w, queen).y = 1600 * 256;
    w.cast(queen, Spell::Parasite, SpellTarget::Unit(dt))
        .expect("Parasite innate");
    for _ in 0..80 {
        w.step();
        if unit(&w, dt).status.parasite {
            break;
        }
    }
    assert_ne!(unit(&w, dt).status.parasite_mask & 1, 0);
    assert!(w.can_see_unit(0, w.index_of(dt).unwrap()));
    assert!(w.is_visible_to(0, 1600, 1600));

    let hallu_tank = spawn_done(&mut w, 1, uid::SIEGE_TANK, 640, 700);
    u_mut(&mut w, hallu_tank).status.hallucination = true;
    u_mut(&mut w, queen).x = 600 * 256;
    u_mut(&mut w, queen).y = 700 * 256;
    u_mut(&mut w, queen).energy = 200;
    w.cast(queen, Spell::SpawnBroodlings, SpellTarget::Unit(hallu_tank))
        .expect("cast broodlings on hallu");
    for _ in 0..80 {
        w.step();
    }
    assert!(!unit(&w, hallu_tank).alive);

    // Plague 128x128 box + skips invincible.
    let m_plg = spawn_done(&mut w, 1, uid::MARINE, 1100, 900);
    let inv_plg = spawn_done(&mut w, 1, uid::MARINE, 1140, 900);
    u_mut(&mut w, inv_plg).invincible = true;
    w.players[0].techs[tech::PLAGUE as usize] = true;
    u_mut(&mut w, defiler).x = 1050 * 256;
    u_mut(&mut w, defiler).y = 900 * 256;
    u_mut(&mut w, defiler).energy = 200;
    w.cast(defiler, Spell::Plague, SpellTarget::Point(1100, 900))
        .expect("plague");
    w.step();
    assert!(unit(&w, m_plg).status.plague_ticks > 0);
    assert_eq!(unit(&w, inv_plg).status.plague_ticks, 0);

    w.players[0].techs[tech::CONSUME as usize] = true;
    u_mut(&mut w, defiler).energy = 20;
    let snack = spawn_done(&mut w, 0, uid::ZERGLING, 1060, 900);
    w.cast(defiler, Spell::Consume, SpellTarget::Unit(snack))
        .expect("consume");
    w.step();
    assert!(!unit(&w, snack).alive);
    assert_eq!(unit(&w, defiler).energy, 70);

    let cc = spawn_done(&mut w, 1, uid::COMMAND_CENTER, 960, 960);
    u_mut(&mut w, cc).hp = 400 * 256;
    let addon = spawn_done(&mut w, 1, uid::COMSAT_STATION, 960 + 80, 960 + 16);
    u_mut(&mut w, cc).addon = Some(addon);
    u_mut(&mut w, cc).queue.push_back(Order::Train {
        unit_type: uid::SCV,
    });
    u_mut(&mut w, cc).status.parasite = true;
    u_mut(&mut w, cc).status.parasite_mask = 2;

    u_mut(&mut w, queen).x = 960 * 256;
    u_mut(&mut w, queen).y = 920 * 256;
    w.cast(queen, Spell::Infestation, SpellTarget::Unit(cc))
        .expect("infest");
    for _ in 0..10 {
        w.step();
    }
    assert!(!unit(&w, queen).alive, "Queen hides during Infestation");
    for _ in 0..70 {
        w.step();
    }
    assert!(unit(&w, queen).alive, "Queen respawns after Infestation");
    let infested = unit(&w, cc);
    assert_eq!(infested.type_id, uid::INFESTED_COMMAND_CENTER);
    assert_eq!(infested.owner, 0);
    assert_eq!(infested.hp, 1500 * 256);
    assert!(infested.addon.is_none());
    assert!(infested.queue.is_empty());
    assert!(!infested.status.parasite);
    assert!(unit(&w, addon).alive);
    assert_eq!(unit(&w, addon).owner, galaxycraft::sim::NEUTRAL_PLAYER);
    assert!(!unit(&w, addon).addon_attached);
}

#[test]
fn zerg_animator_overlays_burrowed_lurker_and_voice_folders() {
    let mut w = world();
    let m = spawn_done(&mut w, 1, uid::MARINE, 600, 600);
    u_mut(&mut w, m).status.ensnare_ticks = 40;
    u_mut(&mut w, m).status.plague_ticks = 40;
    let dev_tgt = spawn_done(&mut w, 1, uid::OVERLORD, 700, 600);
    u_mut(&mut w, dev_tgt).status.acid_spores = 6;

    let lurker = spawn_done(&mut w, 0, uid::LURKER, 800, 600);
    u_mut(&mut w, lurker).status.burrowed = true;

    let mut anim = Animator::default();
    for _ in 0..6 {
        w.tick += 1;
        anim.advance(&w);
    }
    let overlays = anim.status_overlays(&w);
    assert!(overlays.iter().any(|p| p.image == ENSNARE_OVERLAY_IMAGE));
    assert!(overlays.iter().any(|p| p.image == PLAGUE_OVERLAY_IMAGE));
    assert!(
        overlays
            .iter()
            .any(|p| p.image == ACID_SPORES_OVERLAY_IMAGE + 11)
    );
    assert!(anim.unit_frame(unit(&w, lurker).id).is_some());

    u_mut(&mut w, lurker).cooldown = 37;
    w.tick += 1;
    anim.advance(&w);
    w.tick += 1;
    anim.advance(&w);
    assert!(anim.unit_frame(unit(&w, lurker).id).is_some());

    assert_eq!(folder_for(uid::INFESTED_TERRAN), Some("zerg/avenger"));
    assert_eq!(folder_for(48), Some("zerg/ultra"));
    assert_eq!(folder_for(49), Some("zerg/queen"));
    assert_eq!(folder_for(51), Some("zerg/zergkerri"));
    assert_eq!(folder_for(52), Some("zerg/defiler"));
    assert_eq!(folder_for(53), Some("zerg/hydra"));
    assert_eq!(folder_for(54), Some("zerg/zergling"));
    assert_eq!(folder_for(55), Some("zerg/mutalid"));
    assert_eq!(folder_for(56), Some("zerg/guardian"));
    assert_eq!(folder_for(57), Some("zerg/overlord"));
    assert_eq!(folder_for(104), Some("zerg/zergduran"));
}
