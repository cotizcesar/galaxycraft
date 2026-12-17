//! Terran buildings against the retail data (units.dat add-on positions,
//! iscript LiftOff / Landing) and OpenBW's rules (`order_LiftingOff`,
//! `order_BuildingLand`, `building_abandon_addon`, `find_connecting_addon`,
//! `unit_can_build`).

use std::sync::Arc;

use galaxycraft::data::GameData;
use galaxycraft::ids::unit as uid;
use galaxycraft::map::Terrain;
use galaxycraft::sim::{Order, World};
use galaxycraft::unit_anim::{LIFT_HEIGHT, building_lift_frame, lift_offset, lift_phase_ticks};

fn world() -> World {
    let mut w = World::new(
        Arc::new(GameData::bundled().expect("data")),
        Terrain::open(64, 64),
        2,
    );
    w.players[0].minerals = 10_000;
    w.players[0].gas = 10_000;
    w
}

fn fp(v: i32) -> i32 {
    v * 256
}

/// A finished building of `ty` at the pixel centre `at`.
fn building(w: &mut World, ty: u16, at: (i32, i32)) -> u32 {
    let i = w.spawn_px(0, ty, at.0, at.1).expect("spawn");
    w.units[i].id
}

fn unit(w: &World, id: u32) -> &galaxycraft::sim::SimUnit {
    w.unit(id).expect("unit")
}

fn finish_addon(w: &mut World, parent: u32, addon: u16) -> u32 {
    w.build_addon(parent, addon).expect("addon");
    let id = unit(w, parent).addon.expect("linked");
    for _ in 0..2000 {
        if unit(w, id).completed {
            break;
        }
        w.step();
    }
    assert!(unit(w, id).completed, "add-on finished");
    id
}

#[test]
fn addons_sit_at_the_units_dat_addon_position() {
    // units.dat: every add-on is placed 128 px right and 32 px down from
    // its parent's placement box (128 x 96); add-ons are 64 x 64.
    let d = GameData::bundled().expect("data");
    for addon in [
        uid::COMSAT_STATION,
        uid::NUCLEAR_SILO,
        uid::MACHINE_SHOP,
        uid::CONTROL_TOWER,
        uid::COVERT_OPS,
        uid::PHYSICS_LAB,
    ] {
        let a = d.unit(addon);
        assert_eq!(
            (a.addon_position.x, a.addon_position.y),
            (128, 32),
            "{addon}"
        );
        assert_eq!((a.placement.x, a.placement.y), (64, 64), "{addon}");
    }
    let mut w = world();
    let factory = building(&mut w, uid::FACTORY, (560, 560));
    let shop = finish_addon(&mut w, factory, uid::MACHINE_SHOP);
    // Parent box top-left (496, 512) + (128, 32) + half the add-on (32, 32).
    assert_eq!((unit(&w, shop).x, unit(&w, shop).y), (fp(656), fp(576)));
}

#[test]
fn a_building_rises_42_px_and_takes_no_orders_while_it_lifts() {
    let mut w = world();
    let rax = building(&mut w, uid::BARRACKS, (576, 560));
    w.issue(rax, Order::Lift).unwrap();
    let total = lift_phase_ticks(&w.data, uid::BARRACKS, false);
    // Barracks LiftOff: four frames 8 ticks apart, then `sigorder 16`;
    // the 42 px climb at 1 px per tick is the longer of the two.
    assert_eq!(total, LIFT_HEIGHT as u32);
    w.step();
    assert!(unit(&w, rax).lifted);
    assert_eq!(unit(&w, rax).y, fp(559));
    assert!(
        w.issue(rax, Order::Move { pos: (900, 900) }).is_err(),
        "not interruptible"
    );
    // The first LiftOff frame is 5 (legs folding).
    assert_eq!(building_lift_frame(&w.data, unit(&w, rax)), Some(5));
    for _ in 0..60 {
        w.step();
    }
    let u = unit(&w, rax);
    assert_eq!(u.y, fp(560 - LIFT_HEIGHT));
    assert_eq!(u.lift_phase, None);
    assert_eq!(u.order, Order::Idle);
    assert_eq!(lift_offset(u), LIFT_HEIGHT);
    // In the air it holds the last LiftOff frame (4).
    assert_eq!(building_lift_frame(&w.data, u), Some(4));
}

#[test]
fn a_lifted_building_flies_at_one_pixel_per_tick() {
    // OpenBW `order_LiftingOff` leaves `flingy_top_speed` at 1 for buildings.
    let mut w = world();
    let rax = building(&mut w, uid::BARRACKS, (576, 560));
    w.issue(rax, Order::Lift).unwrap();
    for _ in 0..60 {
        w.step();
    }
    w.issue(rax, Order::Move { pos: (900, 518) }).unwrap();
    for _ in 0..40 {
        w.step();
    }
    let dx = unit(&w, rax).x / 256 - 576;
    assert!((30..=40).contains(&dx), "moved {dx} px in 40 ticks");
}

#[test]
fn a_landing_hovers_over_the_spot_and_sets_down_42_px() {
    let mut w = world();
    let rax = building(&mut w, uid::BARRACKS, (576, 560));
    w.issue(rax, Order::Lift).unwrap();
    for _ in 0..60 {
        w.step();
    }
    w.issue(rax, Order::Land { pos: (576, 560) }).unwrap();
    let mut seen_phase = false;
    let mut ticks = 0;
    while unit(&w, rax).lifted && ticks < 400 {
        w.step();
        ticks += 1;
        seen_phase |= unit(&w, rax).lift_phase.is_some();
    }
    assert!(seen_phase, "the set-down phase ran");
    let u = unit(&w, rax);
    assert!(!u.lifted);
    assert_eq!((u.x, u.y), (fp(576), fp(560)));
    // Barracks Landing: wait 15, four frames 8 ticks apart, then sigorder,
    // counted from the tick it starts: 48 ticks, longer than the 42 px
    // descent.
    assert_eq!(lift_phase_ticks(&w.data, uid::BARRACKS, true), 48);
    assert_eq!(building_lift_frame(&w.data, u), None, "grounded frame");
}

#[test]
fn lifting_abandons_the_addon_and_landing_on_its_spot_takes_it_back() {
    let mut w = world();
    let factory = building(&mut w, uid::FACTORY, (576, 560));
    let shop = finish_addon(&mut w, factory, uid::MACHINE_SHOP);
    w.issue(factory, Order::Lift).unwrap();
    for _ in 0..60 {
        w.step();
    }
    assert!(unit(&w, shop).is_detached_addon());
    assert_eq!(unit(&w, factory).addon, None);
    // An abandoned add-on researches nothing.
    assert!(
        w.research(shop, galaxycraft::ids::tech::TANK_SIEGE_MODE)
            .is_err()
    );
    // Landing one tile off does not reconnect it.
    w.issue(factory, Order::Land { pos: (544, 560) }).unwrap();
    for _ in 0..300 {
        w.step();
    }
    assert!(!unit(&w, factory).lifted);
    assert!(unit(&w, shop).is_detached_addon());
    // Back on the original spot it reconnects.
    w.issue(factory, Order::Lift).unwrap();
    for _ in 0..60 {
        w.step();
    }
    w.issue(factory, Order::Land { pos: (576, 560) }).unwrap();
    for _ in 0..300 {
        w.step();
    }
    assert!(!unit(&w, factory).lifted);
    assert_eq!(unit(&w, factory).addon, Some(shop));
    assert!(!unit(&w, shop).is_detached_addon());
}

#[test]
fn another_players_building_takes_over_an_abandoned_addon() {
    let mut w = world();
    let factory = building(&mut w, uid::FACTORY, (576, 560));
    let shop = finish_addon(&mut w, factory, uid::MACHINE_SHOP);
    w.issue(factory, Order::Lift).unwrap();
    for _ in 0..60 {
        w.step();
    }
    w.issue(factory, Order::Move { pos: (1500, 1500) }).unwrap();
    for _ in 0..1200 {
        w.step();
    }
    let i = w.spawn_px(1, uid::FACTORY, 300, 300).unwrap();
    let theirs = w.units[i].id;
    w.lift_building(theirs).unwrap();
    w.land_building(theirs, (576, 560)).unwrap();
    assert_eq!(unit(&w, theirs).addon, Some(shop));
    assert_eq!(unit(&w, shop).owner, 1);
}

#[test]
fn tanks_and_starport_ships_need_the_addon_on_their_own_producer() {
    let mut w = world();
    building(&mut w, uid::COMMAND_CENTER, (1500, 300));
    building(&mut w, uid::ARMORY, (900, 900));
    building(&mut w, uid::SCIENCE_FACILITY, (900, 1100));
    let f1 = building(&mut w, uid::FACTORY, (300, 300));
    let f2 = building(&mut w, uid::FACTORY, (300, 600));
    finish_addon(&mut w, f2, uid::MACHINE_SHOP);
    // A Machine Shop on another Factory does not count.
    assert!(w.train(f1, uid::SIEGE_TANK).is_err());
    assert!(w.train(f2, uid::SIEGE_TANK).is_ok());
    let s1 = building(&mut w, uid::STARPORT, (300, 900));
    let s2 = building(&mut w, uid::STARPORT, (300, 1200));
    finish_addon(&mut w, s2, uid::CONTROL_TOWER);
    for ship in [uid::DROPSHIP, uid::SCIENCE_VESSEL, uid::VALKYRIE] {
        assert!(w.train(s1, ship).is_err(), "{ship} without a tower");
    }
    assert!(w.train(s1, uid::WRAITH).is_ok());
    assert!(w.train(s2, uid::DROPSHIP).is_ok());
    // Nothing trains while the building constructs its add-on.
    let f3 = building(&mut w, uid::FACTORY, (300, 1500));
    w.build_addon(f3, uid::MACHINE_SHOP).unwrap();
    assert!(w.train(f3, uid::VULTURE).is_err());
}

#[test]
fn every_terran_building_with_is_working_animates_while_it_works() {
    // iscript IsWorking: frames for the Barracks (7 / 8), Physics Lab
    // (1-4) and Machine Shop (0-3); an overlay (imgol) for the others.
    // WorkingToIdle ends both.
    let frames = [uid::BARRACKS, uid::PHYSICS_LAB, uid::MACHINE_SHOP];
    let overlays = [
        uid::COMMAND_CENTER,
        uid::NUCLEAR_SILO,
        uid::ACADEMY,
        uid::FACTORY,
        uid::STARPORT,
        uid::CONTROL_TOWER,
        uid::SCIENCE_FACILITY,
        uid::COVERT_OPS,
        uid::ARMORY,
    ];
    for ty in frames.iter().chain(overlays.iter()).copied() {
        let mut w = world();
        let i = w.spawn_px(0, ty, 576, 560).unwrap();
        let id = w.units[i].id;
        // Researching (the simplest kind of work for every producer).
        w.units[i].order = Order::Research { tech_id: 0 };
        w.units[i].build_remaining = 10_000;
        w.units[i].build_total = 10_000;
        let mut anim = galaxycraft::unit_anim::Animator::default();
        let (mut frame_seen, mut overlay_seen) = (false, false);
        for _ in 0..30 {
            w.step();
            w.units[i].order = Order::Research { tech_id: 0 };
            anim.advance(&w);
            frame_seen |= anim.work_frame(id).is_some();
            overlay_seen |= !anim.work_overlays(&w).is_empty();
        }
        if frames.contains(&ty) {
            assert!(frame_seen, "{ty}: IsWorking frames");
        } else {
            assert!(overlay_seen, "{ty}: IsWorking overlay");
        }
        // Done: back to idle, overlays gone.
        w.units[i].order = Order::Idle;
        w.step();
        anim.advance(&w);
        assert_eq!(anim.work_frame(id), None, "{ty}");
        assert!(anim.work_overlays(&w).is_empty(), "{ty}");
    }
}

#[test]
fn lift_off_and_landing_play_their_iscript_sounds() {
    // Barracks LiftOff `playsnd 471`, Landing `playsnd 472`.
    let mut w = world();
    let rax = building(&mut w, uid::BARRACKS, (576, 560));
    let mut anim = galaxycraft::unit_anim::Animator::default();
    let mut sounds = Vec::new();
    w.issue(rax, Order::Lift).unwrap();
    for _ in 0..60 {
        w.step();
        anim.advance(&w);
        sounds.extend(anim.take_sounds().into_iter().map(|s| s.0));
    }
    assert_eq!(
        sounds.iter().filter(|&&s| s == 471).count(),
        1,
        "{sounds:?}"
    );
    w.issue(rax, Order::Land { pos: (576, 560) }).unwrap();
    for _ in 0..120 {
        w.step();
        anim.advance(&w);
        sounds.extend(anim.take_sounds().into_iter().map(|s| s.0));
    }
    assert!(!unit(&w, rax).lifted);
    assert_eq!(
        sounds.iter().filter(|&&s| s == 472).count(),
        1,
        "{sounds:?}"
    );
}

#[test]
fn lift_off_raises_dust_at_the_lo_offsets() {
    let mut w = world();
    let f = building(&mut w, uid::FACTORY, (576, 560));
    let mut anim = galaxycraft::unit_anim::Animator::default();
    let img = galaxycraft::unit_anim::unit_image(&w.data, uid::FACTORY).unwrap();
    anim.set_dust_offsets(img, vec![(1, 2, 46)], vec![(5, -22, 37), (22, -43, 26)]);
    w.issue(f, Order::Lift).unwrap();
    let mut seen = Vec::new();
    for _ in 0..6 {
        w.step();
        anim.advance(&w);
        seen.extend(anim.effects().map(|e| e.image));
    }
    assert!(
        seen.contains(&(galaxycraft::unit_anim::DUST_IMAGE + 5)),
        "{seen:?}"
    );
    assert!(
        seen.contains(&(galaxycraft::unit_anim::DUST_IMAGE + 6)),
        "{seen:?}"
    );
}

#[test]
fn nobody_auto_attacks_an_abandoned_addon() {
    // Retail gives it to the neutral player.
    let mut w = world();
    let factory = building(&mut w, uid::FACTORY, (576, 560));
    let shop = finish_addon(&mut w, factory, uid::MACHINE_SHOP);
    w.lift_building(factory).unwrap();
    let i = w.index_of(factory).unwrap();
    w.units[i].x = fp(1500);
    w.units[i].y = fp(1500);
    w.spawn_px(1, uid::MARINE, 672, 640).unwrap();
    let hp = unit(&w, shop).hp;
    for _ in 0..200 {
        w.step();
    }
    assert_eq!(unit(&w, shop).hp, hp);
}

#[test]
fn spider_mine_does_not_collide_while_waiting_to_burrow() {
    let mut w = world();
    let mine_idx = w.spawn_px(0, uid::SPIDER_MINE, 640, 640).unwrap();
    let mine_id = w.units[mine_idx].id;
    let marine_idx = w.spawn_px(0, uid::MARINE, 620, 640).unwrap();
    let marine_id = w.units[marine_idx].id;
    w.issue(marine_id, Order::Move { pos: (680, 640) }).unwrap();
    for _ in 0..70 {
        w.step();
        let m = unit(&w, mine_id);
        assert_eq!((m.x, m.y), (fp(640), fp(640)), "mine stayed at placed spot");
    }
    assert!(unit(&w, mine_id).status.burrowed);
}

#[test]
fn air_repulse_steers_inward_at_edges_and_respects_uninterruptible_states() {
    use galaxycraft::iscript::AnimState;
    use galaxycraft::sim::{Spell, SpellTarget};

    let mut w = world();
    // 1. Corner stacking (x < 48, y < 48) steers strictly SE (96).
    let w1 = w.spawn_px(0, uid::WRAITH, 20, 20).unwrap();
    let w2 = w.spawn_px(0, uid::WRAITH, 20, 20).unwrap();
    w.units[w1].repulse_dir = 0;
    w.units[w1].repulse_flags = 0x10;
    w.units[w2].repulse_dir = 192;
    w.units[w2].repulse_flags = 0x20;
    w.step();
    assert_eq!(w.units[w1].repulse_dir, 96);
    assert_eq!(w.units[w2].repulse_dir, 96);

    // 2. Single west edge with north heading turns inward NE (32).
    let w3 = w.spawn_px(0, uid::WRAITH, 20, 500).unwrap();
    let w4 = w.spawn_px(0, uid::WRAITH, 20, 500).unwrap();
    w.units[w3].repulse_dir = 0;
    w.units[w3].repulse_flags = 0x10;
    w.units[w4].repulse_dir = 128;
    w.units[w4].repulse_flags = 0x20;
    w.step();
    assert_eq!(w.units[w3].repulse_dir, 32);
    assert_eq!(w.units[w4].repulse_dir, 96);

    // 3. `nobrkcodestart` (`orders_blocked`) and `YamatoGun` cast do not drift.
    let a = w.spawn_px(0, uid::WRAITH, 900, 900).unwrap();
    let b = w.spawn_px(0, uid::BATTLECRUISER, 900, 900).unwrap();
    let b_id = w.units[b].id;
    let target = w.spawn_px(1, uid::COMMAND_CENTER, 1180, 900).unwrap();
    let target_id = w.units[target].id;
    w.players[0].techs[galaxycraft::ids::tech::YAMATO_GUN as usize] = true;
    w.units[b].set_energy_fixed(200 * 256);
    w.issue(
        b_id,
        Order::Cast {
            spell: Spell::YamatoGun,
            target: SpellTarget::Unit(target_id),
        },
    )
    .unwrap();
    w.units[a].anim = Some(AnimState {
        wait: 10,
        orders_blocked: true,
        ..Default::default()
    });
    w.units[a].repulse_dir = 64;
    w.units[a].repulse_flags = 0x10;
    w.units[b].repulse_dir = 64;
    w.units[b].repulse_flags = 0x20;
    let b_start = (w.units[b].x, w.units[b].y);
    w.step();
    assert_eq!((w.units[a].x, w.units[a].y), (fp(900), fp(900)));
    assert_eq!((w.units[b].x, w.units[b].y), b_start);

    // 4. Scanner Sweep does not participate in air repulse.
    let solo = w.spawn_px(0, uid::WRAITH, 1400, 1400).unwrap();
    w.spawn_px(0, uid::SCANNER_SWEEP, 1400, 1400).unwrap();
    w.step();
    assert_eq!((w.units[solo].x, w.units[solo].y), (fp(1400), fp(1400)));
}

#[test]
fn abandoned_addon_is_neutral_gives_no_credit_and_survives_parent_death() {
    let mut w = world();
    let factory = building(&mut w, uid::FACTORY, (576, 560));
    let shop = finish_addon(&mut w, factory, uid::MACHINE_SHOP);
    w.lift_building(factory).unwrap();
    assert_eq!(unit(&w, shop).owner, galaxycraft::sim::NEUTRAL_PLAYER);

    // Player 1 manually destroys the abandoned neutral add-on -> no losses or scores.
    for dx in [-40, -20, 0, 20, 40] {
        let m = w.spawn_px(1, uid::MARINE, 704 + dx, 620).unwrap();
        let m_id = w.units[m].id;
        w.issue(m_id, Order::AttackUnit { target: shop }).unwrap();
    }
    for _ in 0..700 {
        w.step();
    }
    assert!(
        !unit(&w, shop).alive,
        "manual attack destroyed neutral add-on"
    );
    assert_eq!(w.players[0].deaths, 0);
    assert_eq!(w.players[0].buildings_lost, 0);
    assert_eq!(w.players[1].kills, 0);
    assert_eq!(w.players[1].razings, 0);
    assert_eq!(w.players[1].scores[5], 0);

    // Parent destruction leaves a completed add-on neutral, kills an incomplete one.
    let f2 = building(&mut w, uid::FACTORY, (960, 560));
    let shop2 = finish_addon(&mut w, f2, uid::MACHINE_SHOP);
    let hp2 = unit(&w, f2).hp;
    w.damage_unit(f2, hp2).unwrap();
    assert!(unit(&w, shop2).alive);
    assert_eq!(unit(&w, shop2).owner, galaxycraft::sim::NEUTRAL_PLAYER);
    assert!(!unit(&w, shop2).addon_attached);

    let f3 = building(&mut w, uid::FACTORY, (960, 960));
    w.build_addon(f3, uid::MACHINE_SHOP).unwrap();
    let inc_shop = unit(&w, f3).addon.unwrap();
    let hp3 = unit(&w, f3).hp;
    w.damage_unit(f3, hp3).unwrap();
    assert!(!unit(&w, inc_shop).alive);
}

#[test]
fn landing_crushes_burrowed_larva_and_mine_and_smoothly_relifts_when_blocked() {
    let mut w = world();
    let rax = building(&mut w, uid::BARRACKS, (576, 560));
    w.lift_building(rax).unwrap();

    // Burrowed Zergling, Spider Mine, and Larva under (576, 560) are crushed.
    let zergling = w.spawn_px(1, uid::ZERGLING, 560, 560).unwrap();
    w.units[zergling].status.burrowed = true;
    let z_id = w.units[zergling].id;
    let mine = w.spawn_px(1, uid::SPIDER_MINE, 592, 560).unwrap();
    let mine_id = w.units[mine].id;
    let larva = w.spawn_px(1, uid::LARVA, 576, 576).unwrap();
    let larva_id = w.units[larva].id;

    w.land_building(rax, (576, 560)).unwrap();
    assert!(!unit(&w, z_id).alive);
    assert!(!unit(&w, mine_id).alive);
    assert!(!unit(&w, larva_id).alive);

    // Standing Marine or invincible burrowed Zergling blocks landing.
    w.lift_building(rax).unwrap();
    let blocker = w.spawn_px(1, uid::MARINE, 576, 560).unwrap();
    assert!(w.land_building(rax, (576, 560)).is_err());
    let blocker_id = w.units[blocker].id;
    w.damage_unit(blocker_id, unit(&w, blocker_id).hp).unwrap();

    let inv_burrowed = w.spawn_px(1, uid::ZERGLING, 576, 560).unwrap();
    w.units[inv_burrowed].status.burrowed = true;
    w.units[inv_burrowed].invincible = true;
    assert!(w.land_building(rax, (576, 560)).is_err());
    assert!(w.units[inv_burrowed].alive);

    // Smooth re-lift when blocked during descent.
    let rax2 = building(&mut w, uid::BARRACKS, (1152, 560));
    w.issue(rax2, Order::Lift).unwrap();
    for _ in 0..60 {
        w.step();
    }
    w.issue(rax2, Order::Land { pos: (1152, 560) }).unwrap();
    // Step until descending nearly touches down (y at ~558, lift_phase = Some((true, _))).
    for _ in 0..40 {
        w.step();
    }
    assert!(matches!(unit(&w, rax2).lift_phase, Some((true, _))));
    // Walk/place a Marine underneath before touchdown completes at tick 48.
    w.spawn_px(1, uid::MARINE, 1152, 560).unwrap();
    for _ in 0..10 {
        w.step();
    }
    assert!(unit(&w, rax2).lifted);
    assert_eq!(unit(&w, rax2).order, Order::Lift);
    assert!(matches!(unit(&w, rax2).lift_phase, Some((false, _))));
    let mid_y = unit(&w, rax2).y;
    assert!(
        mid_y > fp(560 - LIFT_HEIGHT),
        "rising gradually, not snapped ({mid_y})"
    );
    for _ in 0..50 {
        w.step();
    }
    assert!(unit(&w, rax2).lifted);
    assert_eq!(unit(&w, rax2).y, fp(560 - LIFT_HEIGHT));
    assert_eq!(unit(&w, rax2).order, Order::Idle);
}
