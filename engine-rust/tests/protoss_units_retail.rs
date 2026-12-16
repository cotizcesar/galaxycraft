//! Protoss units, heroes, weapons, spells, hangars, overlays, buttons, and
//! voices tested against retail StarCraft 1.23.10 data (`units.dat`,
//! `weapons.dat`, `images.dat`, `sfxdata.tbl`) and OpenBW rules.

use std::sync::Arc;

use galaxycraft::buttons::{ButtonState, card};
use galaxycraft::combat::fp;
use galaxycraft::data::GameData;
use galaxycraft::ids::{tech, unit as uid, upgrade, weapon as wid};
use galaxycraft::map::Terrain;
use galaxycraft::sim::{
    ARCHON_MERGE_TICKS, ENERGY_SCALE, INTERCEPTOR_BUILD_TICKS, Order, Race, SCARAB_BUILD_TICKS,
    SimError, SimUnit, Spell, SpellCueKind, SpellTarget, World,
};
use galaxycraft::unit_anim::Animator;
use galaxycraft::voice::folder_for;

fn world() -> World {
    let mut w = World::new(
        Arc::new(GameData::bundled().expect("bundled data")),
        Terrain::open(64, 64),
        2,
    );
    w.players[0].race = Race::Protoss;
    w.players[0].minerals = 10_000;
    w.players[0].gas = 10_000;
    w.players[1].race = Race::Protoss;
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

#[test]
fn probe_assimilator_build_reach_and_auto_gather() {
    let mut w = world();
    let nexus = spawn_done(&mut w, 0, uid::NEXUS, 320, 320);
    let _ = nexus;
    let geyser = spawn_done(&mut w, 11, uid::VESPENE_GEYSER, 640, 320);
    u_mut(&mut w, geyser).resource_amount = 2500;
    // Probe placed 80 px from geyser (inside Assimilator 88 px reach, outside normal 70 px reach).
    let probe = spawn_done(&mut w, 0, uid::PROBE, 560, 320);
    w.issue(
        probe,
        Order::Build {
            unit_type: uid::ASSIMILATOR,
            pos: (640, 320),
        },
    )
    .unwrap();
    w.step();
    let assim = w
        .units
        .iter()
        .find(|un| un.alive && un.type_id == uid::ASSIMILATOR)
        .expect("Assimilator placed within 88 px reach");
    assert!(!assim.completed);
    let aid = assim.id;
    assert_eq!(assim.energy_fixed(), 0);
    assert!(
        assim.shields > 0 && assim.shields < fp(w.data.unit(uid::ASSIMILATOR).shield_points as i32)
    );
    assert_eq!(u(&w, probe).order, Order::Gather { resource: aid });
    assert!(!u(&w, geyser).alive, "geyser claimed under Assimilator");
}

#[test]
fn zealot_leg_enhancements_increases_speed() {
    let mut w = world();
    let z = spawn_done(&mut w, 0, uid::ZEALOT, 320, 320);
    let idx = w.index_of(z).unwrap();
    w.issue(z, Order::Move { pos: (640, 320) }).unwrap();
    for _ in 0..5 {
        w.step();
    }
    let x_base = w.units[idx].x;
    w.players[0].upgrades[upgrade::LEG_ENHANCEMENTS as usize] = 1;
    let z2 = spawn_done(&mut w, 0, uid::ZEALOT, 320, 420);
    let idx2 = w.index_of(z2).unwrap();
    w.issue(z2, Order::Move { pos: (640, 420) }).unwrap();
    for _ in 0..5 {
        w.step();
    }
    let dx_fast = w.units[idx2].x - 320 * fp(1);
    let dx_slow = x_base - 320 * fp(1);
    assert!(
        dx_fast > dx_slow,
        "Leg Enhancements must move Zealot faster ({dx_fast} vs {dx_slow})"
    );
}

#[test]
fn dragoon_singularity_charge_and_fenix_vs_zeratul_ranges() {
    let mut w = world();
    let d_idx = w.spawn_px(0, uid::DRAGOON, 320, 320).unwrap();
    let f_idx = w.spawn_px(0, 78, 320, 360).unwrap(); // Fenix (Dragoon)
    let z_idx = w.spawn_px(0, 75, 320, 400).unwrap(); // Zeratul (melee)
    let target = w.spawn_px(1, uid::MARINE, 600, 320).unwrap();
    let pb = w.data.weapon(wid::PHASE_DISRUPTOR).cloned().unwrap();

    assert_eq!(w.weapon_range_bonus_px(d_idx, target), 0);
    assert_eq!(w.weapon_range_bonus_px(f_idx, target), 64);
    assert_eq!(
        w.weapon_range_bonus_px(z_idx, target),
        0,
        "Zeratul is melee"
    );

    w.players[0].upgrades[upgrade::SINGULARITY_CHARGE as usize] = 1;
    assert_eq!(
        w.weapon_max_range_px(d_idx, target, &pb),
        pb.max_range as i32 + 64
    );

    // Acquisition range + weapon range both fail at ~176 px gap without Singularity Charge and succeed with it.
    let mut w2 = world();
    let d_only = spawn_done(&mut w2, 0, uid::DRAGOON, 320, 320);
    let far_enemy = spawn_done(&mut w2, 1, uid::NEXUS, 576, 320); // centre 256, gap ~ 176 px
    let di = w2.index_of(d_only).unwrap();
    let fi = w2.index_of(far_enemy).unwrap();
    let gap = w2.units_distance_px(di, fi);
    assert!(gap > 160 && gap <= 192, "gap={gap}");
    w2.step();
    assert_eq!(
        w2.units[di].target, None,
        "out of un-upgraded Dragoon range"
    );
    w2.players[0].upgrades[upgrade::SINGULARITY_CHARGE as usize] = 1;
    for _ in 0..8 {
        w2.step();
        if w2.units[di].target.is_some() {
            break;
        }
    }
    assert_eq!(w2.units[di].target, Some(far_enemy));
}

#[test]
fn high_templar_hallucination_rules_and_archon_warp() {
    let mut w = world();
    w.players[0].techs[tech::HALLUCINATION as usize] = true;
    let ht1 = spawn_done(&mut w, 0, uid::HIGH_TEMPLAR, 320, 320);
    let ht2 = spawn_done(&mut w, 0, uid::HIGH_TEMPLAR, 352, 320);
    u_mut(&mut w, ht1).kills = 2;
    u_mut(&mut w, ht2).kills = 5;
    u_mut(&mut w, ht1).set_energy_fixed(200 * ENERGY_SCALE);
    let zealot = spawn_done(&mut w, 0, uid::ZEALOT, 400, 320);
    let nexus = spawn_done(&mut w, 0, uid::NEXUS, 200, 200);
    let min_node = spawn_done(&mut w, 11, uid::MINERAL_FIELD_2, 160, 160);

    assert_eq!(
        w.cast(ht1, Spell::Hallucination, SpellTarget::Unit(nexus)),
        Err(SimError::InvalidTarget)
    );
    assert_eq!(
        w.cast(ht1, Spell::Hallucination, SpellTarget::Unit(min_node)),
        Err(SimError::InvalidTarget)
    );

    w.cast(ht1, Spell::Hallucination, SpellTarget::Unit(zealot))
        .unwrap();
    assert!(
        w.spell_cues
            .iter()
            .any(|c| c.kind == SpellCueKind::HallucinationCast)
    );
    let hallus: Vec<u32> = w
        .units
        .iter()
        .filter(|un| un.alive && un.status.hallucination && un.type_id == uid::ZEALOT)
        .map(|un| un.id)
        .collect();
    assert_eq!(hallus.len(), 2);

    // Hallucinations deal 0 damage and die immediately on spells (Psi Storm / Lockdown / Maelstrom).
    w.damage_unit(zealot, fp(10_000)).unwrap();
    let target = spawn_done(&mut w, 1, uid::ZEALOT, 408, 320);
    let shields_before = u(&w, target).shields;
    w.issue(hallus[0], Order::AttackUnit { target }).unwrap();
    for _ in 0..10 {
        w.step();
    }
    assert_eq!(
        u(&w, target).shields,
        shields_before,
        "hallucination deals no damage"
    );

    w.players[1].techs[tech::PSIONIC_STORM as usize] = true;
    let enemy_ht = spawn_done(&mut w, 1, uid::HIGH_TEMPLAR, 400, 340);
    u_mut(&mut w, enemy_ht).set_energy_fixed(200 * ENERGY_SCALE);
    let (hx, hy) = (u(&w, hallus[0]).x / fp(1), u(&w, hallus[0]).y / fp(1));
    w.cast(enemy_ht, Spell::PsionicStorm, SpellTarget::Point(hx, hy))
        .unwrap();
    for _ in 0..10 {
        w.step();
    }
    assert!(!u(&w, hallus[0]).alive, "Psionic Storm kills hallucination");

    // Archon Warp takes 300 ticks, preserves summed kills, starts shields at 10% (out of any lingering storm).
    let mut w_merge = world();
    let ht_a = spawn_done(&mut w_merge, 0, uid::HIGH_TEMPLAR, 900, 900);
    let ht_b = spawn_done(&mut w_merge, 0, uid::HIGH_TEMPLAR, 932, 900);
    u_mut(&mut w_merge, ht_a).kills = 2;
    u_mut(&mut w_merge, ht_b).kills = 5;
    w_merge
        .cast(ht_a, Spell::ArchonWarp, SpellTarget::None)
        .unwrap();
    assert!(!u(&w_merge, ht_a).alive && !u(&w_merge, ht_b).alive);
    let archon = w_merge
        .units
        .iter()
        .find(|un| un.alive && un.type_id == uid::ARCHON)
        .map(|un| un.id)
        .expect("Archon warping");
    assert!(!u(&w_merge, archon).completed);
    assert_eq!(u(&w_merge, archon).kills, 7);
    assert_eq!(u(&w_merge, archon).build_total, ARCHON_MERGE_TICKS);
    for _ in 0..ARCHON_MERGE_TICKS {
        w_merge.step();
    }
    let a_u = u(&w_merge, archon);
    assert!(
        a_u.completed,
        "archon not completed: alive={} completed={} rem={} total={} hp={} shields={}",
        a_u.alive, a_u.completed, a_u.build_remaining, a_u.build_total, a_u.hp, a_u.shields
    );
}

#[test]
fn dark_templar_cloak_and_dark_archon_meld_50_energy() {
    let mut w = world();
    let dt1 = spawn_done(&mut w, 0, uid::DARK_TEMPLAR, 320, 320);
    let _dt2 = spawn_done(&mut w, 0, uid::DARK_TEMPLAR, 348, 320);
    let zeratul = spawn_done(&mut w, 0, 75, 380, 320);
    assert!(u(&w, dt1).status.cloaked);
    assert!(u(&w, zeratul).status.cloaked);

    w.cast(dt1, Spell::DarkArchonMeld, SpellTarget::None)
        .unwrap();
    let da = w
        .units
        .iter()
        .find(|un| un.alive && un.type_id == uid::DARK_ARCHON)
        .map(|un| un.id)
        .expect("Dark Archon merging");
    assert!(!u(&w, da).completed);
    for _ in 0..ARCHON_MERGE_TICKS {
        w.step();
    }
    assert!(u(&w, da).completed);
    assert_eq!(
        u(&w, da).energy_fixed() / ENERGY_SCALE,
        50,
        "finished Dark Archon starts with flat 50 energy (plus passive tick regen)"
    );
}

#[test]
fn dark_archon_feedback_mind_control_and_maelstrom() {
    let mut w = world();
    // Feedback is implicit (no tech research needed).
    let da = spawn_done(&mut w, 0, uid::DARK_ARCHON, 320, 320);
    u_mut(&mut w, da).set_energy_fixed(200 * ENERGY_SCALE);

    // Protoss caster: Feedback drains energy and hits shields first (ignoring shield armor), then HP.
    let enemy_ht = spawn_done(&mut w, 1, uid::HIGH_TEMPLAR, 400, 320);
    w.players[1].upgrades[upgrade::PROTOSS_PLASMA_SHIELDS as usize] = 3;
    u_mut(&mut w, enemy_ht).shields = fp(20);
    u_mut(&mut w, enemy_ht).hp = fp(40);
    u_mut(&mut w, enemy_ht).set_energy_fixed(50 * ENERGY_SCALE);
    w.cast(da, Spell::Feedback, SpellTarget::Unit(enemy_ht))
        .unwrap();
    assert_eq!(u(&w, enemy_ht).shields, 0);
    assert_eq!(u(&w, enemy_ht).hp, fp(10));
    assert_eq!(u(&w, enemy_ht).energy_fixed(), 0);
    assert!(
        w.spell_cues
            .iter()
            .any(|c| c.kind == SpellCueKind::FeedbackHit)
    );

    // Zero-energy or non-caster target fails before spending DA energy.
    let e_before = u(&w, da).energy_fixed();
    let zealot = spawn_done(&mut w, 1, uid::ZEALOT, 420, 320);
    assert_eq!(
        w.cast(da, Spell::Feedback, SpellTarget::Unit(zealot)),
        Err(SimError::InvalidTarget)
    );
    assert_eq!(u(&w, da).energy_fixed(), e_before);

    // Mind Control captures enemy unit and drops DA shields to 0, refuses own unit/mine/larva/building.
    w.players[0].techs[tech::MIND_CONTROL as usize] = true;
    u_mut(&mut w, da).set_energy_fixed(200 * ENERGY_SCALE);
    let own_z = spawn_done(&mut w, 0, uid::ZEALOT, 340, 320);
    assert_eq!(
        w.cast(da, Spell::MindControl, SpellTarget::Unit(own_z)),
        Err(SimError::InvalidTarget)
    );
    let enemy_da = spawn_done(&mut w, 1, uid::DARK_ARCHON, 440, 320);
    u_mut(&mut w, enemy_da).set_energy_fixed(120 * ENERGY_SCALE);
    w.cast(da, Spell::MindControl, SpellTarget::Unit(enemy_da))
        .unwrap();
    assert_eq!(u(&w, enemy_da).owner, 0);
    assert_eq!(u(&w, enemy_da).energy_fixed(), 0);
    assert_eq!(u(&w, da).shields, 0);

    // Maelstrom stuns organic units in +-48 px box (not Dragoon / mechanical), stops movement.
    w.players[0].techs[tech::MAELSTROM as usize] = true;
    u_mut(&mut w, da).set_energy_fixed(200 * ENERGY_SCALE);
    let org = spawn_done(&mut w, 1, uid::HYDRALISK, 480, 320);
    let mech = spawn_done(&mut w, 1, uid::DRAGOON, 480, 358);
    w.cast(da, Spell::Maelstrom, SpellTarget::Point(480, 320))
        .unwrap();
    assert!(u(&w, org).status.maelstrom_ticks > 0);
    assert_eq!(u(&w, mech).status.maelstrom_ticks, 0);
    let ox = u(&w, org).x;
    w.issue(org, Order::Move { pos: (700, 320) }).unwrap();
    for _ in 0..10 {
        w.step();
    }
    assert_eq!(u(&w, org).x, ox, "Maelstrom immobilizes organic target");
}

#[test]
fn shuttle_reaver_unload_delay_and_scarab_ground_only() {
    let mut w = world();
    let shuttle = spawn_done(&mut w, 0, uid::SHUTTLE, 320, 320);
    let reaver = spawn_done(&mut w, 0, uid::REAVER, 330, 320);
    u_mut(&mut w, reaver).hangar = 2;
    let hallu_z = spawn_done(&mut w, 0, uid::ZEALOT, 325, 320);
    u_mut(&mut w, hallu_z).status.hallucination = true;

    w.issue(hallu_z, Order::EnterTransport { transport: shuttle })
        .unwrap();
    w.step();
    assert!(
        u(&w, shuttle).cargo.is_empty(),
        "Shuttle refuses hallucinations"
    );

    w.issue(reaver, Order::EnterTransport { transport: shuttle })
        .unwrap();
    for _ in 0..10 {
        w.step();
    }
    assert_eq!(u(&w, shuttle).cargo, vec![reaver]);
    w.issue(shuttle, Order::Unload).unwrap();
    for _ in 0..5 {
        w.step();
        if u(&w, reaver).in_transport.is_none() {
            break;
        }
    }
    assert_eq!(u(&w, reaver).in_transport, None);
    assert!(u(&w, reaver).cooldown >= 28 && u(&w, reaver).special_cooldown >= 28);

    // Air enemy is skipped; ground enemy receives Scarab unit (not instant projectile), 15m/105f queue.
    let wraith = spawn_done(&mut w, 1, uid::WRAITH, 400, 320);
    let rax = spawn_done(&mut w, 1, uid::BARRACKS, 460, 320);
    let _ = wraith;
    w.step();
    assert_eq!(u(&w, reaver).target, Some(rax), "Reaver skips air targets");

    // Scarab queue costs 15 minerals & 105 ticks; upgrade unlocks cap 10; Warbringer (81) cap 10.
    let warbringer = spawn_done(&mut w, 0, 81, 200, 200);
    assert_eq!(w.hangar_capacity(w.index_of(warbringer).unwrap()), 10);
    w.damage_unit(rax, fp(10_000)).unwrap();
    u_mut(&mut w, reaver).target = None;
    u_mut(&mut w, reaver).order = Order::Stop;
    u_mut(&mut w, reaver).cooldown = 0;
    u_mut(&mut w, reaver).special_cooldown = 0;
    let m0 = w.players[0].minerals;
    w.build_hangar_unit(reaver).unwrap();
    assert_eq!(w.players[0].minerals, m0 - 15);
    assert_eq!(u(&w, reaver).hangar, 2);
    for _ in 0..SCARAB_BUILD_TICKS {
        w.step();
    }
    assert_eq!(u(&w, reaver).hangar, 3);
}

#[test]
fn carrier_interceptors_queue_launch_leash_and_linked_death() {
    let mut w = world();
    let carrier = spawn_done(&mut w, 0, uid::CARRIER, 320, 320);
    let gantrithor = spawn_done(&mut w, 0, 82, 200, 200);
    assert_eq!(w.hangar_capacity(w.index_of(carrier).unwrap()), 4);
    assert_eq!(w.hangar_capacity(w.index_of(gantrithor).unwrap()), 8);
    w.players[0].upgrades[upgrade::CARRIER_CAPACITY as usize] = 1;
    assert_eq!(w.hangar_capacity(w.index_of(carrier).unwrap()), 8);

    let m0 = w.players[0].minerals;
    w.build_hangar_unit(carrier).unwrap();
    assert_eq!(
        w.players[0].minerals,
        m0 - 25,
        "Interceptor costs 25 minerals"
    );
    assert_eq!(u(&w, carrier).hangar, 0);
    for _ in 0..INTERCEPTOR_BUILD_TICKS {
        w.step();
    }
    assert_eq!(u(&w, carrier).hangar, 1);

    let target = spawn_done(&mut w, 1, uid::NEXUS, 480, 320);
    w.issue(carrier, Order::AttackUnit { target }).unwrap();
    for _ in 0..70 {
        w.step();
    }
    let interceptor = w
        .units
        .iter()
        .find(|un| un.alive && un.type_id == uid::INTERCEPTOR && un.connected_unit == Some(carrier))
        .map(|un| un.id)
        .expect("Carrier spawns real Interceptor unit");
    assert!(u(&w, interceptor).alive);

    // Killing the Carrier destroys its active attached Interceptors.
    w.damage_unit(carrier, fp(10_000)).unwrap();
    assert!(!u(&w, carrier).alive);
    assert!(
        !u(&w, interceptor).alive,
        "attached Interceptor dies with Carrier"
    );
}

#[test]
fn observer_and_corsair_disruption_web() {
    let mut w = world();
    let obs = spawn_done(&mut w, 0, uid::OBSERVER, 320, 320);
    let enemy_dt = spawn_done(&mut w, 1, uid::DARK_TEMPLAR, 400, 320);
    assert!(u(&w, obs).status.cloaked);
    assert!(w.can_see_unit(0, w.index_of(enemy_dt).unwrap()));

    // Disruption Web disables ground firing (and Bunker occupants) while leaving air units active.
    w.players[0].techs[tech::DISRUPTION_WEB as usize] = true;
    let corsair = spawn_done(&mut w, 0, uid::CORSAIR, 320, 320);
    u_mut(&mut w, corsair).set_energy_fixed(200 * ENERGY_SCALE);
    let dragoon = spawn_done(&mut w, 1, uid::DRAGOON, 500, 320);
    let scout = spawn_done(&mut w, 1, uid::SCOUT, 500, 320);
    w.cast(corsair, Spell::DisruptionWeb, SpellTarget::Point(500, 320))
        .unwrap();
    w.step();
    assert!(u(&w, dragoon).status.disruption_ticks > 0);
    assert_eq!(u(&w, scout).status.disruption_ticks, 0);

    let before_hp = u(&w, corsair).shields;
    w.issue(dragoon, Order::AttackUnit { target: corsair })
        .unwrap();
    for _ in 0..15 {
        w.step();
    }
    assert_eq!(
        u(&w, corsair).shields,
        before_hp,
        "Disruption Web stops Dragoon ground attack"
    );
}

#[test]
fn arbiter_passive_cloak_stasis_box_and_global_recall() {
    let mut w = world();
    let arbiter = spawn_done(&mut w, 0, uid::ARBITER, 320, 320);
    let zealot = spawn_done(&mut w, 0, uid::ZEALOT, 400, 320);
    let other_arb = spawn_done(&mut w, 0, uid::ARBITER, 360, 320);
    let pylon = spawn_done(&mut w, 0, uid::PYLON, 360, 360);
    let hallu = spawn_done(&mut w, 0, uid::ZEALOT, 370, 320);
    u_mut(&mut w, hallu).status.hallucination = true;

    w.step();
    assert!(u(&w, zealot).status.passively_cloaked);
    assert!(
        !u(&w, other_arb).status.passively_cloaked,
        "Arbiter does not cloak another Arbiter"
    );
    assert!(
        !u(&w, pylon).status.passively_cloaked,
        "Arbiter does not cloak buildings"
    );
    assert!(
        !u(&w, hallu).status.passively_cloaked,
        "Arbiter does not cloak hallucinations"
    );
    assert!(
        !w.can_see_unit(1, w.index_of(zealot).unwrap()),
        "enemy needs detector for Arbiter cloak"
    );

    // Stasis Field uses +-48 px box, freezes target, preserves shield regen, blocks damage.
    w.players[0].techs[tech::STASIS_FIELD as usize] = true;
    u_mut(&mut w, arbiter).set_energy_fixed(200 * ENERGY_SCALE);
    let enemy_ht = spawn_done(&mut w, 1, uid::HIGH_TEMPLAR, 420, 320);
    u_mut(&mut w, enemy_ht).shields = 0;
    u_mut(&mut w, enemy_ht).set_energy_fixed(0);
    w.cast(arbiter, Spell::StasisField, SpellTarget::Point(420, 320))
        .unwrap();
    assert!(u(&w, enemy_ht).status.stasis_ticks > 0);
    let s0 = u(&w, enemy_ht).shields;
    let hp0 = u(&w, enemy_ht).hp;
    w.damage_unit(enemy_ht, 5000).unwrap();
    w.step();
    assert_eq!(u(&w, enemy_ht).hp, hp0, "stasis target is invulnerable");
    assert!(
        u(&w, enemy_ht).shields > s0,
        "stasis target still regenerates shields"
    );

    // Recall works globally regardless of distance and moves +-64 box after 22 frames.
    w.players[0].techs[tech::RECALL as usize] = true;
    u_mut(&mut w, arbiter).set_energy_fixed(200 * ENERGY_SCALE);
    let distant_z = spawn_done(&mut w, 0, uid::ZEALOT, 1800, 1800);
    w.cast(arbiter, Spell::Recall, SpellTarget::Point(1800, 1800))
        .unwrap();
    for _ in 0..24 {
        w.step();
    }
    assert!(
        (u(&w, distant_z).x / fp(1) - 320).abs() <= 96,
        "global Recall brought Zealot near Arbiter (x={})",
        u(&w, distant_z).x / fp(1)
    );
}

#[test]
fn protoss_button_cards_hero_voices_and_spell_animations() {
    let mut w = world();
    let shuttle = spawn_done(&mut w, 0, uid::SHUTTLE, 320, 320);
    let shuttle_card = card(&w, u(&w, shuttle));
    // Shuttle slot 3 (index 2) Attack hidden via Cond::CanAttack.
    assert!(shuttle_card[2].is_none());

    let carrier = spawn_done(&mut w, 0, uid::CARRIER, 320, 320);
    let c_card = card(&w, u(&w, carrier));
    assert_eq!(c_card[2].map(|(_, st)| st), Some(ButtonState::Disabled));
    u_mut(&mut w, carrier).hangar = 4;
    let c_card_full = card(&w, u(&w, carrier));
    assert_eq!(c_card_full[2].map(|(_, st)| st), Some(ButtonState::Enabled));
    assert_eq!(
        c_card_full[6].map(|(_, st)| st),
        Some(ButtonState::Disabled)
    );

    let ht = spawn_done(&mut w, 0, uid::HIGH_TEMPLAR, 320, 320);
    let dt = spawn_done(&mut w, 0, uid::DARK_TEMPLAR, 350, 320);
    assert!(
        card(&w, u(&w, ht))[8].is_some(),
        "HT Archon Warp button visible"
    );
    assert!(
        card(&w, u(&w, dt))[8].is_some(),
        "DT Dark Archon Meld button visible"
    );
    u_mut(&mut w, ht).status.hallucination = true;
    assert!(
        card(&w, u(&w, ht))[8].is_none(),
        "hallucination hides Archon Warp"
    );

    // Hero voices
    assert_eq!(folder_for(75), Some("protoss/zeratul"));
    assert_eq!(folder_for(77), Some("protoss/fenixz"));
    assert_eq!(folder_for(78), Some("protoss/fenixd"));
    assert_eq!(folder_for(79), Some("protoss/tassadar"));
    assert_eq!(folder_for(81), Some("protoss/trilobyte"));
    assert_eq!(folder_for(82), Some("protoss/gantrithor"));
    assert_eq!(folder_for(86), Some("protoss/arbiter"));
    assert_eq!(folder_for(88), Some("protoss/artanis"));
    assert_eq!(folder_for(98), Some("protoss/corsair"));

    // Spell overlays work in Animator without panic and emit overlays for Stasis / Maelstrom.
    w.players[0].techs[tech::STASIS_FIELD as usize] = true;
    let arb = spawn_done(&mut w, 0, uid::ARBITER, 640, 640);
    u_mut(&mut w, arb).set_energy_fixed(200 * ENERGY_SCALE);
    let victim = spawn_done(&mut w, 1, uid::ZEALOT, 700, 640);
    let mut anim = Animator::default();
    anim.advance(&w);
    w.cast(arb, Spell::StasisField, SpellTarget::Point(700, 640))
        .unwrap();
    w.step();
    anim.advance(&w);
    assert!(
        !anim.status_overlays(&w).is_empty(),
        "Stasis overlay drawn on target"
    );
    let _ = victim;
}

fn u_mut(w: &mut World, id: u32) -> &mut SimUnit {
    let i = w.index_of(id).unwrap();
    &mut w.units[i]
}
