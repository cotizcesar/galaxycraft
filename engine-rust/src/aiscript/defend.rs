//! The campaign AI's defence response.

use super::*;

impl CampaignAi {
    /// `defenseuse_gg/ag/ga/aa` (opcodes 23-26, `0x00634520`) append defender
    /// types to each slot (up to 20 entries); the slot is chosen by the layers
    /// of the attacked unit and the attacker (g ground, a air).  INFERENCE on
    /// the cadence (every 24 ticks) and on sending only idle defenders.
    pub(super) fn defend(&mut self, world: &mut World) {
        if self.defense_units.iter().all(Vec::is_empty)
            || !(world.tick + self.player as u64).is_multiple_of(24)
        {
            return;
        }
        let me = self.player;
        let attack = world.units.iter().enumerate().find_map(|(ai, a)| {
            let victim = a.target.and_then(|t| world.index_of(t))?;
            let v = &world.units[victim];
            (a.alive && v.alive && v.owner == me && world.hostile(a.owner, me))
                .then_some((ai, victim))
        });
        let Some((attacker, victim)) = attack else {
            return;
        };
        let slot = world.is_air_unit(victim) as usize + 2 * world.is_air_unit(attacker) as usize;
        let units = &self.defense_units[slot];
        if units.is_empty() {
            return;
        }
        let target = world.units[attacker].id;
        let defenders: Vec<u32> = world
            .units
            .iter()
            .filter(|u| {
                u.alive
                    && u.owner == me
                    && units.contains(&u.type_id)
                    && matches!(u.order, crate::sim::Order::Idle)
            })
            .map(|u| u.id)
            .collect();
        for id in defenders {
            let _ = world.issue(id, crate::sim::Order::AttackUnit { target });
        }
    }
}

impl CampaignAi {
    /// `enter_bunker` (the `EnBk` script a trigger starts at a location):
    /// the infantry near the Bunker closest to that location go in, up to
    /// its four seats.  The Trump Card starts it at four locations.
    /// Before, the first Bunker on the map was used whatever the location,
    /// the search square was 8 pixels (not tiles) and vehicles were sent
    /// too.  INFERENCE: the 8-tile gathering square.
    pub(super) fn enter_bunker(&self, world: &mut World) {
        use crate::ids::unit as uid;
        let (lx, ly) = self.location_center(world);
        let me = self.player;
        let Some(bunker) = world
            .units
            .iter()
            .filter(|u| u.alive && u.completed && u.owner == me && u.type_id == uid::BUNKER)
            .min_by_key(|u| {
                let (dx, dy) = ((u.x / 256 - lx) as i64, (u.y / 256 - ly) as i64);
                dx * dx + dy * dy
            })
        else {
            return;
        };
        let (bid, bx, by, seats) = (
            bunker.id,
            bunker.x,
            bunker.y,
            4usize.saturating_sub(bunker.cargo.len()),
        );
        let mut near: Vec<(i64, u32)> = world
            .units
            .iter()
            .filter(|u| {
                u.alive
                    && u.owner == me
                    && matches!(
                        u.type_id,
                        uid::MARINE | uid::FIREBAT | uid::GHOST | uid::MEDIC
                    )
                    && (u.x - bx).abs() < 8 * 32 * 256
                    && (u.y - by).abs() < 8 * 32 * 256
            })
            .map(|u| {
                let (dx, dy) = (((u.x - bx) / 256) as i64, ((u.y - by) / 256) as i64);
                (dx * dx + dy * dy, u.id)
            })
            .collect();
        near.sort();
        for (_, id) in near.into_iter().take(seats) {
            let _ = world.issue(id, crate::sim::Order::EnterTransport { transport: bid });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::GameData;
    use crate::ids::unit as uid;
    use crate::map::Terrain;
    use std::sync::Arc;

    #[test]
    fn defenseuse_appends_multiple_types_per_slot_up_to_twenty() {
        let mut world = World::new(
            Arc::new(GameData::bundled().unwrap()),
            Terrain::open(32, 32),
            2,
        );
        // defenseuse_gg 2 Marine; defenseuse_gg 1 Firebat; wait 1000
        let script = AiScript {
            id: *b"Def2",
            label: 1,
            flags: 0,
            code: vec![
                23, 2, 0, 0, // Marine
                23, 1, 32, 0, // Firebat
                3, 232, 3,
            ],
            external: false,
            base: 0,
        };
        let mut ai = CampaignAi::new(0, &script);
        ai.update(&mut world, None);
        assert_eq!(
            ai.defense_units[0],
            vec![uid::MARINE, uid::MARINE, uid::FIREBAT]
        );

        let marine = world.spawn_px(0, uid::MARINE, 300, 300).unwrap();
        let firebat = world.spawn_px(0, uid::FIREBAT, 320, 300).unwrap();
        let depot = world.spawn_px(0, uid::COMMAND_CENTER, 200, 200).unwrap();
        let intruder = world.spawn_px(1, uid::ZERGLING, 240, 240).unwrap();
        world.units[intruder].target = Some(world.units[depot].id);

        world.tick = 24; // (24 + player 0) % 24 == 0
        ai.defend(&mut world);
        assert!(matches!(
            world.units[marine].order,
            crate::sim::Order::AttackUnit { .. }
        ));
        assert!(matches!(
            world.units[firebat].order,
            crate::sim::Order::AttackUnit { .. }
        ));
    }
}
