use super::*;

#[test]
fn every_act_roundtrips_including_the_v4_card_acts() {
    let acts = vec![
        RecAct::Issue {
            unit: 1,
            order: Order::Stop,
        },
        RecAct::Train {
            building: 2,
            unit: 7,
        },
        RecAct::Morph { larva: 3, unit: 37 },
        RecAct::MorphBuilding {
            source: 4,
            unit: 131,
        },
        RecAct::Research {
            building: 5,
            tech: 0,
        },
        RecAct::Upgrade {
            building: 6,
            upgrade: 7,
        },
        RecAct::Cancel { building: 8 },
        RecAct::CancelBuild { building: 12 },
        RecAct::UnloadOne {
            transport: 13,
            unit: 14,
        },
        RecAct::Rally {
            building: 9,
            pos: (-10, 2000),
        },
        RecAct::Addon {
            parent: 10,
            unit: 107,
        },
        RecAct::Cast {
            caster: 11,
            spell: Spell::StimPacks,
            target: SpellTarget::None,
        },
        RecAct::MorphUnit {
            unit: 15,
            unit_type: 43,
        },
        RecAct::Cloak {
            unit: 16,
            cloaked: true,
        },
        RecAct::Nuke {
            ghost: 17,
            pos: (-20, 3000),
        },
        RecAct::ShieldBattery {
            battery: 18,
            target: 19,
        },
        RecAct::Hangar { unit: 20 },
        RecAct::SpawnLarva { hatchery: 21 },
        RecAct::CancelAddon { building: 22 },
        RecAct::CancelMorph { building: 23 },
        RecAct::Cheat { player: 2, code: 9 },
        RecAct::Beacon {
            player: 3,
            pos: (64, 96),
        },
        RecAct::Dequeue { building: 24 },
        RecAct::QueueOrder {
            unit: 26,
            order: Order::Move { pos: (10, -20) },
        },
        RecAct::BuildNydusExit {
            canal: 27,
            pos: (128, 256),
        },
    ];
    for act in acts {
        let mut out = Vec::new();
        encode_act(&mut out, &act);
        let mut c = Cursor::new(&out);
        assert_eq!(decode_act(&mut c), Some(act));
    }
}

#[test]
fn rally_points_enter_the_log_and_replay() {
    // A command-card mutator that bypassed the log broke saves and
    // replays (the rally point was lost on load).
    let data = std::sync::Arc::new(crate::data::GameData::bundled().expect("tables"));
    let mut w = World::new(data.clone(), crate::map::Terrain::open(64, 64), 2);
    w.recorder = Some(Recorder::new());
    let cc = w
        .spawn_px(0, crate::ids::unit::COMMAND_CENTER, 512, 512)
        .expect("cc");
    w.units[cc].completed = true;
    let id = w.units[cc].id;
    w.set_rally(id, (900, 700)).expect("rally");
    let log = w.recorder.as_ref().expect("recorder").cmds.clone();
    assert!(matches!(
        log.last().map(|c| &c.act),
        Some(RecAct::Rally { .. })
    ));
    let mut fresh = World::new(data, crate::map::Terrain::open(64, 64), 2);
    let cc2 = fresh
        .spawn_px(0, crate::ids::unit::COMMAND_CENTER, 512, 512)
        .expect("cc");
    fresh.units[cc2].completed = true;
    for cmd in &log {
        apply_act(&mut fresh, &cmd.act);
    }
    assert_eq!(fresh.units[cc2].rally, Some((900, 700)));
}

#[test]
fn order_roundtrip_all_tags() {
    let samples = vec![
        Order::Idle,
        Order::Stop,
        Order::Move { pos: (1, -2) },
        Order::AttackMove { pos: (3, 4) },
        Order::AttackUnit { target: 99 },
        Order::HoldPosition,
        Order::Patrol {
            a: (1, 2),
            b: (3, 4),
            forward: true,
        },
        Order::Gather { resource: 7 },
        Order::ReturnCargo { depot: 8 },
        Order::Build {
            unit_type: 106,
            pos: (-5, 6),
        },
        Order::Repair { target: 9 },
        Order::Train { unit_type: 10 },
        Order::Research { tech_id: 3 },
        Order::Upgrade {
            upgrade_id: 4,
            level: 2,
        },
        Order::Cast {
            spell: Spell::PsionicStorm,
            target: SpellTarget::Point(100, -200),
        },
        Order::Cast {
            spell: Spell::MindControl,
            target: SpellTarget::Unit(11),
        },
        Order::Cast {
            spell: Spell::Healing,
            target: SpellTarget::None,
        },
        Order::EnterTransport { transport: 12 },
        Order::Unload,
        Order::Burrow,
        Order::Unburrow,
        Order::Siege,
        Order::Unsiege,
        Order::Lift,
        Order::Land { pos: (7, 7) },
        Order::Die,
    ];
    assert_eq!(samples.len(), 26); // 24 variantes + 2 formas Cast extra
    let mut tags = std::collections::BTreeSet::new();
    for o in &samples {
        let mut buf = Vec::new();
        encode_order(&mut buf, o);
        tags.insert(buf[0]);
        let mut c = Cursor { b: &buf, o: 0 };
        assert_eq!(decode_order(&mut c), Some(o.clone()), "tag {:?}", o);
        assert_eq!(c.o, buf.len());
    }
    // All 24 variants (tags 0..=23) are covered.
    assert_eq!(tags.len(), 24);
    assert!(tags.contains(&0) && tags.contains(&23));
    assert!(decode_order(&mut Cursor { b: &[99], o: 0 }).is_none());
}
