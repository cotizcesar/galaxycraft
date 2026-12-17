//! `impl World`: production (moved out of `mod.rs` by scripts/split_impl.py).

use super::*;

impl World {
    pub fn supply_cap(&self, owner: u8) -> i32 {
        if self
            .players
            .get(owner as usize)
            .is_some_and(|p| p.cheats.no_supply)
        {
            return 400;
        }
        // Supply is stored in half-points, so the retail 200 cap is 400 raw.
        let cap: i32 = self
            .units
            .iter()
            .filter(|u| {
                u.alive
                    && u.owner == owner
                    && (u.completed
                        || (u.morph_to.is_some() && self.data.unit(u.type_id).is_building()))
            })
            .map(|u| self.data.unit(u.type_id).supply_provided as i32)
            .sum();
        cap.min(400)
    }

    pub fn supply_used(&self, owner: u8) -> i32 {
        let mut used: i32 = self
            .units
            .iter()
            // Units inside a transport/bunker are hidden (`alive == false`)
            // but still consume supply.
            .filter(|u| (u.alive || u.in_transport.is_some()) && u.owner == owner)
            .map(|u| self.data.unit(u.type_id).supply_required as i32)
            .sum();
        // Only the unit in training counts; queued ones take their supply
        // when they start (FACT, Backwater Station recording 83.5-121.5 s:
        // four SCVs queued at once, 200 minerals paid at once, supply 6 -> 7
        // at once and +1 at each start, every 12.5-13.0 s).
        for u in &self.units {
            if u.alive
                && u.owner == owner
                && let Order::Train { unit_type } = u.order
            {
                used += self.data.unit(unit_type).supply_required as i32;
            }
            // Morphing Zerg eggs reserve the hatched unit's supply right away
            // (`OpenBW increment_unit_counts` counts `build_queue.front()`).
            if u.alive
                && u.owner == owner
                && let Some(target) = u.morph_to
            {
                let tty = self.data.unit(target);
                let mult = if tty.two_units_in_one_egg() { 2 } else { 1 };
                used += tty.supply_required as i32 * mult;
            }
            // A missile waiting in its silo is a unit too (8 supply).
            if u.alive && u.owner == owner && u.type_id == uid::NUCLEAR_SILO && u.nuke_ready {
                used += self.data.unit(uid::NUCLEAR_MISSILE).supply_required as i32;
            }
        }
        used
    }

    pub fn can_afford(&self, owner: u8, type_id: u16) -> bool {
        let Some(p) = self.players.get(owner as usize) else {
            return false;
        };
        let ty = self.data.unit(type_id);
        p.minerals >= ty.mineral_cost as i32 && p.gas >= ty.gas_cost as i32
    }

    pub fn has_requirements(&self, owner: u8, type_id: u16) -> bool {
        let Some(info) = tree::build_info(type_id) else {
            return false;
        };
        let Some(p) = self.players.get(owner as usize) else {
            return false;
        };
        if p.cheats.build_anything {
            return true;
        }
        if let Some(t) = info.required_tech
            && !p.has_tech(t)
        {
            return false;
        }
        let attached_addons: std::collections::HashSet<u32> =
            self.units.iter().filter_map(|u| u.addon).collect();
        info.required_units.iter().all(|&(required, count)| {
            self.units
                .iter()
                .filter(|u| {
                    u.alive
                        && u.owner == owner
                        && u.completed
                        && requirement_equivalent(required, u.type_id)
                        && (addon_parent(u.type_id).is_none() || attached_addons.contains(&u.id))
                })
                .count()
                >= count as usize
        })
    }

    pub fn train(&mut self, building_id: u32, unit_type: u16) -> Result<(), SimError> {
        let i = self.index_of(building_id).ok_or(SimError::BadUnit)?;
        let owner = self.units[i].owner;
        let building_type = self.units[i].type_id;
        if !self.units[i].completed || self.units[i].lifted || self.units[i].is_detached_addon() {
            return Err(SimError::MissingRequirements);
        }
        if !self.building_powered(i) {
            return Err(SimError::Unpowered);
        }
        let info = tree::build_info(unit_type).ok_or(SimError::MissingRequirements)?;
        if info.producer != building_type {
            return Err(SimError::MissingRequirements);
        }
        if !self.has_requirements(owner, unit_type) {
            return Err(SimError::MissingRequirements);
        }
        if !self.producer_can_make(i, unit_type) {
            return Err(SimError::MissingRequirements);
        }
        if !self.unit_available(owner, unit_type) {
            return Err(SimError::MissingRequirements);
        }
        let ty = self.unit_stats(unit_type);
        {
            let p = &self.players[owner as usize];
            if p.minerals < ty.mineral_cost as i32 {
                return Err(SimError::NotEnoughMinerals);
            }
            if p.gas < ty.gas_cost as i32 {
                return Err(SimError::NotEnoughGas);
            }
        }
        let starts_now = self.units[i].production.is_empty() && self.units[i].order == Order::Idle;
        if starts_now
            && self.supply_used(owner) + ty.supply_required as i32 > self.supply_cap(owner)
        {
            return Err(SimError::NotEnoughSupply);
        }
        if self.units[i].production.len() >= MAX_PRODUCTION_QUEUE {
            return Err(SimError::QueueFull);
        }
        {
            let p = &mut self.players[owner as usize];
            p.pay_minerals(ty.mineral_cost as i32);
            p.pay_gas(ty.gas_cost as i32);
        }
        let order = Order::Train { unit_type };
        self.units[i].production.push_back(order);
        if self.units[i].order == Order::Idle {
            self.start_next_production(i);
        }
        if let Some(r) = self.recorder.as_mut() {
            r.record_econ(
                self.tick,
                crate::replay::RecAct::Train {
                    building: building_id,
                    unit: unit_type,
                },
            );
        }
        Ok(())
    }

    /// Morph a Zerg larva into a unit.  The larva becomes an egg and hatches
    /// after the target's build time.  Supply is checked and the cost is paid
    /// immediately, matching the retail build queue.
    /// Container unit shown while a Zerg morph is in progress.  Retail uses
    /// the generic Egg for a larva, the Lurker Egg for Hydralisk -> Lurker,
    /// and the Cocoon for Mutalisk -> Guardian/Devourer.
    pub(super) fn morph_container(source: u16, target: u16) -> u16 {
        match (source, target) {
            (uid::HYDRALISK, uid::LURKER) => uid::LURKER_EGG,
            (uid::MUTALISK, uid::GUARDIAN | uid::DEVOURER) => uid::COCOON,
            _ => uid::EGG,
        }
    }

    pub fn morph(&mut self, larva_id: u32, unit_type: u16) -> Result<(), SimError> {
        let i = self.index_of(larva_id).ok_or(SimError::BadUnit)?;
        if self.units[i].type_id != uid::LARVA {
            return Err(SimError::MissingRequirements);
        }
        let info = tree::build_info(unit_type).ok_or(SimError::MissingRequirements)?;
        if info.producer != uid::LARVA {
            return Err(SimError::MissingRequirements);
        }
        let owner = self.units[i].owner;
        if !self.has_requirements(owner, unit_type) {
            return Err(SimError::MissingRequirements);
        }
        if !self.unit_available(owner, unit_type) {
            return Err(SimError::MissingRequirements);
        }
        let ty = self.unit_stats(unit_type);
        let mult = if ty.two_units_in_one_egg() { 2 } else { 1 };
        let need = ty.supply_required as i32 * mult;
        // Supply first, then the cost: a refused morph used to keep the
        // money, and an Overlord (no supply needed) was refused while supply
        // blocked, so a blocked Zerg could never recover (2026-11-06).
        if need > 0 && self.supply_used(owner) + need > self.supply_cap(owner) {
            return Err(SimError::NotEnoughSupply);
        }
        {
            let p = &mut self.players[owner as usize];
            if p.minerals < ty.mineral_cost as i32 {
                return Err(SimError::NotEnoughMinerals);
            }
            if p.gas < ty.gas_cost as i32 {
                return Err(SimError::NotEnoughGas);
            }
            p.pay_minerals(ty.mineral_cost as i32);
            p.pay_gas(ty.gas_cost as i32);
        }
        let container = Self::morph_container(uid::LARVA, unit_type);
        self.units[i].morph_prev_hp = self.units[i].hp;
        self.units[i].type_id = container;
        self.units[i].morph_to = Some(unit_type);
        // Translation batch 13 (`0x005b0b4b`): a morph starts uncompleted.
        self.units[i].a13_clear_completed_flag();
        self.units[i].credited = false;
        self.units[i].build_total = build_ticks(ty.build_time);
        self.units[i].build_remaining = self.units[i].build_total;
        self.units[i].hp = self.data.unit(container).hit_points_raw as i32;
        self.units[i].order = Order::Idle;
        if let Some(r) = self.recorder.as_mut() {
            r.record_econ(
                self.tick,
                crate::replay::RecAct::Morph {
                    larva: larva_id,
                    unit: unit_type,
                },
            );
        }
        Ok(())
    }

    /// A player's placement: the building goes exactly where the cursor
    /// puts it or nowhere.  The units.dat placement box (`placement`, px) is
    /// snapped to the 32 px tile grid around `cursor` (retail placement
    /// preview), then checked like [`Self::find_build_spot`] without
    /// searching further.  Gas buildings need the cursor on a free geyser.
    /// FACT (2026-11-06): the client used `find_build_spot` for the player
    /// too, which moved a depot ~96 px away from the click.
    pub fn placement_spot(&mut self, type_id: u16, cursor: (i32, i32)) -> Option<(i32, i32)> {
        self.placement_spot_for(None, type_id, cursor)
    }

    /// [`Self::placement_spot`] checked for `owner` (`Some(player)` enforces
    /// Pylon psi power for structures requiring a psionic matrix).
    pub fn placement_spot_for(
        &mut self,
        owner: Option<u8>,
        type_id: u16,
        cursor: (i32, i32),
    ) -> Option<(i32, i32)> {
        if is_gas_building(type_id) {
            let on_geyser = self.units.iter().any(|u| {
                u.alive
                    && u.type_id == uid::VESPENE_GEYSER
                    && (u.x / fp(1) - cursor.0).abs() <= 64
                    && (u.y / fp(1) - cursor.1).abs() <= 32
            });
            return on_geyser
                .then(|| self.find_build_spot_for(owner, type_id, cursor))
                .flatten()
                .filter(|g| (g.0 - cursor.0).abs() <= 64 && (g.1 - cursor.1).abs() <= 32);
        }
        let ty = self.data.unit(type_id);
        let (pw, ph) = (ty.placement.x.max(32) as i32, ty.placement.y.max(32) as i32);
        let left = ((cursor.0 - pw / 2) as f32 / 32.0).round() as i32 * 32;
        let top = ((cursor.1 - ph / 2) as f32 / 32.0).round() as i32 * 32;
        let centre = (left + pw / 2, top + ph / 2);
        self.build_spot_search(owner, type_id, centre, 1)
    }

    /// Placement preview at `cursor`: (snapped centre, placement box size
    /// in px, valid).  Same snapping as [`Self::placement_spot`].
    pub fn placement_preview(
        &mut self,
        type_id: u16,
        cursor: (i32, i32),
    ) -> ((i32, i32), (i32, i32), bool) {
        let ty = self.data.unit(type_id);
        let (pw, ph) = (ty.placement.x.max(32) as i32, ty.placement.y.max(32) as i32);
        let left = ((cursor.0 - pw / 2) as f32 / 32.0).round() as i32 * 32;
        let top = ((cursor.1 - ph / 2) as f32 / 32.0).round() as i32 * 32;
        let centre = (left + pw / 2, top + ph / 2);
        let spot = self.placement_spot(type_id, cursor);
        (spot.unwrap_or(centre), (pw, ph), spot.is_some())
    }

    /// Per-tile validity of a placement box at `cursor` (the build and Land
    /// previews): (snapped centre, box size px, row-major tiles, true =
    /// free).  A tile is free when its terrain is buildable and no structure
    /// or resource other than `ignore` overlaps it (FACT, Desperate Alliance
    /// recording 64 s: landing a Barracks, only the blocked tiles of the box
    /// turn red).
    pub fn placement_tiles(
        &self,
        type_id: u16,
        cursor: (i32, i32),
        ignore: Option<u32>,
    ) -> ((i32, i32), (i32, i32), Vec<bool>) {
        self.placement_tiles_for(None, type_id, cursor, ignore)
    }

    /// [`Self::placement_tiles`] checked for `owner` (`Some(player)` enforces
    /// Pylon psi power for Protoss structures that require it).
    pub fn placement_tiles_for(
        &self,
        owner: Option<u8>,
        type_id: u16,
        cursor: (i32, i32),
        ignore: Option<u32>,
    ) -> ((i32, i32), (i32, i32), Vec<bool>) {
        let ty = self.data.unit(type_id);
        let (pw, ph) = (ty.placement.x.max(32) as i32, ty.placement.y.max(32) as i32);
        let left = ((cursor.0 - pw / 2) as f32 / 32.0).round() as i32 * 32;
        let top = ((cursor.1 - ph / 2) as f32 / 32.0).round() as i32 * 32;
        let blockers: Vec<Rect> = self
            .units
            .iter()
            .filter(|u| u.alive && !u.lifted && Some(u.id) != ignore)
            .filter_map(|u| {
                let ut = self.data.unit(u.type_id);
                if !(ut.is_building() || is_resource_type(u.type_id)) {
                    return None;
                }
                let (ux, uy) = (u.x / fp(1), u.y / fp(1));
                Some(placement_rect(ut, (ux, uy)))
            })
            .collect();
        let mut tiles = Vec::new();
        let req_creep = ty.requires_creep();
        let forbid_creep = !is_zerg_building(type_id) && !is_gas_building(type_id);
        let psi_ok = owner.is_none_or(|o| {
            !ty.requires_psi() || self.has_power_px(o, left + pw / 2, top + ph / 2)
        });
        for ty_ in 0..ph / 32 {
            for tx in 0..pw / 32 {
                let (x0, y0) = (left + tx * 32, top + ty_ * 32);
                let (tile_x, tile_y) = (x0.div_euclid(32), y0.div_euclid(32));
                let creep_ok = if req_creep {
                    self.has_creep_tile_ro(tile_x, tile_y)
                } else if forbid_creep {
                    !self.has_creep_tile_ro(tile_x, tile_y)
                } else {
                    true
                };
                let free = x0 >= 0
                    && y0 >= 0
                    && creep_ok
                    && psi_ok
                    && self.terrain.footprint_buildable(x0, y0, x0 + 32, y0 + 32)
                    && !blockers
                        .iter()
                        .any(|r| Rect::new(x0 + 1, y0 + 1, x0 + 31, y0 + 31).intersects(r));
                tiles.push(free);
            }
        }
        ((left + pw / 2, top + ph / 2), (pw, ph), tiles)
    }

    /// Find a buildable spot near `near` (pixel coordinates).
    pub fn find_build_spot(&mut self, type_id: u16, near: (i32, i32)) -> Option<(i32, i32)> {
        self.find_build_spot_for(None, type_id, near)
    }

    /// [`World::find_build_spot`] for one player: a Protoss structure needs
    /// a spot inside that player's psi field (the test `order_build` makes on
    /// arrival); `None` accepts any player's field.
    pub fn find_build_spot_for(
        &mut self,
        owner: Option<u8>,
        type_id: u16,
        near: (i32, i32),
    ) -> Option<(i32, i32)> {
        self.rebuild_creep();
        // Gas buildings are not free-standing: they are placed on a geyser
        // and occupy the geyser tile.
        if is_gas_building(type_id) {
            // The Extractor is the one Zerg structure exempt from creep
            // (it lives off the geyser itself).
            let zerg = is_zerg_building(type_id) && type_id != uid::EXTRACTOR;
            // The free geyser nearest to the requested spot (an under-construction
            // refinery already occupies its geyser).
            let geyser = self
                .units
                .iter()
                .filter(|u| u.alive && u.type_id == uid::VESPENE_GEYSER)
                .filter(|u| {
                    !self.units.iter().any(|b| {
                        b.alive
                            && is_gas_building(b.type_id)
                            && (b.x - u.x).abs() < fp(64)
                            && (b.y - u.y).abs() < fp(64)
                    })
                })
                .map(|u| (u.x / fp(1), u.y / fp(1)))
                .min_by_key(|g| (g.0 - near.0).pow(2) as i64 + (g.1 - near.1).pow(2) as i64);
            if let Some((gx, gy)) = geyser {
                if zerg && !self.has_creep_px(gx, gy) {
                    return None;
                }
                return Some((gx, gy));
            }
            return None;
        }
        self.build_spot_search(owner, type_id, near, 20)
    }

    /// `0x00750b20`: search the candidate rectangle around `near` in 8 px
    /// steps for a free footprint, clamped to the retail map margins.
    /// `rings` is the Rust search radius in 32 px tiles.
    pub(super) fn build_spot_search(
        &mut self,
        owner: Option<u8>,
        type_id: u16,
        near: (i32, i32),
        rings: i32,
    ) -> Option<(i32, i32)> {
        self.rebuild_creep();
        let ty = self.data.unit(type_id).clone();
        let half_w = ty.dimensions.right.max(0).max(ty.dimensions.left.max(0)) as i32;
        let half_h = ty.dimensions.bottom.max(0).max(ty.dimensions.top.max(0)) as i32;
        let takes_addon = owner.is_some()
            && matches!(
                type_id,
                uid::COMMAND_CENTER | uid::FACTORY | uid::STARPORT | uid::SCIENCE_FACILITY
            );
        let need_power = ty.requires_psi();
        // Cache the Pylon field and the blocking footprint list once instead
        // of rescanning every unit for each candidate position.
        let pylons: Vec<(i32, i32)> = if need_power {
            self.units
                .iter()
                .filter(|u| u.alive && u.completed && is_pylon_type(u.type_id))
                .filter(|u| owner.is_none_or(|o| u.owner == o))
                .map(|u| (u.x / fp(1), u.y / fp(1)))
                .collect()
        } else {
            Vec::new()
        };
        let blockers: Vec<Rect> = self
            .units
            .iter()
            // Unfinished structures block too (two depots could overlap).
            .filter(|u| u.alive && !u.lifted)
            .filter_map(|u| {
                let ut = self.data.unit(u.type_id);
                if !(ut.is_building() || is_resource_type(u.type_id)) {
                    return None;
                }
                let ux = u.x / fp(1);
                let uy = u.y / fp(1);
                Some(unit_box_rect(ut, (ux, uy)))
            })
            .collect();
        let step = 16;
        for ring in 0..rings {
            for dy in -ring..=ring {
                for dx in -ring..=ring {
                    if ring > 0 && dx.abs() != ring && dy.abs() != ring {
                        continue;
                    }
                    let x = near.0 + dx * step * 2;
                    let y = near.1 + dy * step * 2;
                    let left = x - half_w;
                    let top = y - half_h;
                    // Room for the add-on (64 px to the right) of a Terran
                    // building that takes one.  INFERENCE: the retail AI
                    // leaves it; an add-on needs a buildable box there.
                    let right = x + half_w + if takes_addon { 64 } else { 0 };
                    let bottom = y + half_h;
                    if left < 0 || top < 0 {
                        continue;
                    }
                    if !self.terrain.footprint_buildable(left, top, right, bottom) {
                        continue;
                    }
                    let rect = Rect::new(left, top, right, bottom);
                    if blockers.iter().any(|r| rect.intersects(r)) {
                        continue;
                    }
                    if !self.placement_creep_ok_ro(type_id, (x, y)) {
                        continue;
                    }
                    if need_power
                        && !pylons
                            .iter()
                            .any(|&(px, py)| psi_field_covers(x - px, y - py))
                    {
                        continue;
                    }
                    return Some((x, y));
                }
            }
        }
        None
    }

    /// Build a Terran add-on on the right edge of its parent building.  The
    /// recovered build tree names the parent as the add-on's producer
    /// (Command Center → Comsat/Nuclear Silo, Factory → Machine Shop,
    /// Starport → Control Tower, Science Facility → Covert Ops/Physics Lab).
    /// Recorded mutator (`RecAct`): saves, replays and LAN replay it.
    pub fn build_addon(&mut self, parent_id: u32, addon_type: u16) -> Result<(), SimError> {
        self.build_addon_unrecorded(parent_id, addon_type)?;
        let tick = self.tick;
        if let Some(r) = self.recorder.as_mut() {
            r.record_econ(
                tick,
                crate::replay::RecAct::Addon {
                    parent: parent_id,
                    unit: addon_type,
                },
            );
        }
        Ok(())
    }

    pub(super) fn build_addon_unrecorded(
        &mut self,
        parent_id: u32,
        addon_type: u16,
    ) -> Result<(), SimError> {
        let p = self.index_of(parent_id).ok_or(SimError::BadUnit)?;
        if !self.units[p].alive || !self.units[p].completed || self.units[p].lifted {
            return Err(SimError::MissingRequirements);
        }
        if addon_parent(addon_type) != Some(self.units[p].type_id) {
            return Err(SimError::InvalidTarget);
        }
        if self.units[p].addon.is_some() {
            return Err(SimError::ProducerBusy);
        }
        let addon_owner = self.units[p].owner;
        if !self.has_requirements(addon_owner, addon_type) {
            return Err(SimError::MissingRequirements);
        }
        let owner = self.units[p].owner;
        let ty = self.unit_stats(addon_type);
        if self.players[owner as usize].minerals < ty.mineral_cost as i32 {
            return Err(SimError::NotEnoughMinerals);
        }
        if self.players[owner as usize].gas < ty.gas_cost as i32 {
            return Err(SimError::NotEnoughGas);
        }
        // `units.dat` add-on position: the add-on's placement box sits
        // that many pixels from the parent's placement box top-left.
        let ((left, top), (aw, ah)) = self.addon_box(p, addon_type);
        let px = (left + aw / 2) * fp(1);
        let py = (top + ah / 2) * fp(1);
        if !self
            .terrain
            .footprint_buildable(left, top, left + aw, top + ah)
        {
            return Err(SimError::InvalidTarget);
        }
        {
            let pl = &mut self.players[owner as usize];
            pl.pay_minerals(ty.mineral_cost as i32);
            pl.pay_gas(ty.gas_cost as i32);
        }
        let idx = self.spawn_px(owner as usize, addon_type, px / fp(1), py / fp(1))?;
        self.units[idx].a13_clear_completed_flag();
        self.units[idx].credited = false;
        self.units[idx].build_total = build_ticks(ty.build_time);
        self.units[idx].build_remaining = self.units[idx].build_total;
        self.units[idx].hp = (ty.hit_points_raw as i32 / 10).max(1);
        let addon_id = self.units[idx].id;
        // Translation batch 14 (`0x005b66a0`): install the parent link.
        self.units[p].a14_set_addon_link(addon_id);
        self.units[idx].addon_attached = true;
        Ok(())
    }

    /// Morph one Zerg unit into another (Hydralisk → Lurker, Mutalisk →
    /// Guardian/Devourer).  The unit becomes an egg until the morph time
    /// elapses, exactly like the larva morph path.
    pub fn morph_unit(&mut self, unit_id: u32, target_type: u16) -> Result<(), SimError> {
        self.morph_unit_unrecorded(unit_id, target_type)?;
        if let Some(r) = self.recorder.as_mut() {
            r.record_econ(
                self.tick,
                crate::replay::RecAct::MorphUnit {
                    unit: unit_id,
                    unit_type: target_type,
                },
            );
        }
        Ok(())
    }

    pub(super) fn morph_unit_unrecorded(
        &mut self,
        unit_id: u32,
        target_type: u16,
    ) -> Result<(), SimError> {
        let i = self.index_of(unit_id).ok_or(SimError::BadUnit)?;
        if !self.units[i].alive || !self.units[i].completed {
            return Err(SimError::MissingRequirements);
        }
        let source_type = self.units[i].type_id;
        let valid = matches!(
            (source_type, target_type),
            (uid::HYDRALISK, uid::LURKER)
                | (uid::MUTALISK, uid::GUARDIAN)
                | (uid::MUTALISK, uid::DEVOURER)
        );
        if !valid {
            return Err(SimError::InvalidTarget);
        }
        let container = Self::morph_container(source_type, target_type);
        let owner = self.units[i].owner;
        if !self.has_requirements(owner, target_type) {
            return Err(SimError::MissingRequirements);
        }
        let ty = self.unit_stats(target_type);
        let src_ty = self.unit_stats(source_type);
        let delta = (ty.supply_required as i32 - src_ty.supply_required as i32).max(0);
        if delta > 0 && self.supply_used(owner) + delta > self.supply_cap(owner) {
            return Err(SimError::NotEnoughSupply);
        }
        {
            let p = &mut self.players[owner as usize];
            if p.minerals < ty.mineral_cost as i32 {
                return Err(SimError::NotEnoughMinerals);
            }
            if p.gas < ty.gas_cost as i32 {
                return Err(SimError::NotEnoughGas);
            }
            p.pay_minerals(ty.mineral_cost as i32);
            p.pay_gas(ty.gas_cost as i32);
        }
        self.units[i].status.burrowed = false;
        self.units[i].morph_prev_hp = self.units[i].hp;
        self.units[i].type_id = container;
        self.units[i].morph_to = Some(target_type);
        self.units[i].a13_clear_completed_flag();
        self.units[i].credited = false;
        self.units[i].build_total = build_ticks(ty.build_time).max(1);
        self.units[i].build_remaining = self.units[i].build_total;
        self.units[i].hp = self.data.unit(container).hit_points_raw as i32;
        self.units[i].order = Order::Idle;
        Ok(())
    }

    pub fn addon_parent_unit(&self, owner: u8, addon: u16) -> Option<u32> {
        let parent = addon_parent(addon)?;
        self.units
            .iter()
            .find(|u| {
                u.alive
                    && u.completed
                    && u.owner == owner
                    && u.type_id == parent
                    && u.addon.is_none()
            })
            .map(|u| u.id)
    }

    /// Find the owned completed building that can morph into `target`.
    pub fn morph_source_unit(&self, owner: u8, target: u16) -> Option<u32> {
        let source = building_morph_source(target)?;
        self.units
            .iter()
            .find(|u| u.alive && u.completed && u.owner == owner && u.type_id == source)
            .map(|u| u.id)
    }

    /// Morph an existing Zerg building into its upgrade (Hatchery → Lair,
    /// Lair → Hive, Spire → Greater Spire, Creep Colony → Sunken/Spore
    /// Colony).  The building keeps its position and identity and becomes a
    /// construction site for the target type.
    pub fn morph_building(&mut self, building_id: u32, target_type: u16) -> Result<(), SimError> {
        let i = self.index_of(building_id).ok_or(SimError::BadUnit)?;
        if !self.units[i].alive || !self.units[i].completed {
            return Err(SimError::MissingRequirements);
        }
        if building_morph_source(target_type) != Some(self.units[i].type_id) {
            return Err(SimError::InvalidTarget);
        }
        let owner = self.units[i].owner;
        if !self.has_requirements(owner, target_type) {
            return Err(SimError::MissingRequirements);
        }
        let ty = self.unit_stats(target_type);
        {
            let p = &mut self.players[owner as usize];
            if p.minerals < ty.mineral_cost as i32 {
                return Err(SimError::NotEnoughMinerals);
            }
            if p.gas < ty.gas_cost as i32 {
                return Err(SimError::NotEnoughGas);
            }
            p.pay_minerals(ty.mineral_cost as i32);
            p.pay_gas(ty.gas_cost as i32);
        }
        self.units[i].morph_to = Some(target_type);
        self.units[i].a13_clear_completed_flag();
        self.units[i].credited = false;
        self.units[i].build_total = build_ticks(ty.build_time);
        self.units[i].build_remaining = self.units[i].build_total;
        self.units[i].order = Order::Idle;
        if let Some(r) = self.recorder.as_mut() {
            r.record_econ(
                self.tick,
                crate::replay::RecAct::MorphBuilding {
                    source: building_id,
                    unit: target_type,
                },
            );
        }
        Ok(())
    }

    /// Recorded mutator (`RecAct`): saves, replays and LAN replay it.
    pub fn cancel_production(&mut self, building_id: u32) -> Result<(), SimError> {
        self.cancel_production_unrecorded(building_id)?;
        let tick = self.tick;
        if let Some(r) = self.recorder.as_mut() {
            r.record_econ(
                tick,
                crate::replay::RecAct::Cancel {
                    building: building_id,
                },
            );
        }
        Ok(())
    }

    /// Cancel an unfinished building (the Cancel button of a structure
    /// under construction, `0x74d440`).  Recorded (`RecAct::CancelBuild`).
    /// Retail refunds 75 % of the cost (FACT: `stat_txt` / OpenBW
    /// `cancel_building_unit`), removes the structure without counting a
    /// loss, frees the Terran SCV and gives a Zerg Drone back.
    pub fn cancel_construction(&mut self, building_id: u32) -> Result<(), SimError> {
        self.cancel_construction_unrecorded(building_id)?;
        let tick = self.tick;
        if let Some(r) = self.recorder.as_mut() {
            r.record_econ(
                tick,
                crate::replay::RecAct::CancelBuild {
                    building: building_id,
                },
            );
        }
        Ok(())
    }

    /// Cancel the add-on being built on `building_id` (the Cancel button of
    /// a Command Center / Factory / Starport / Science Facility).  Recorded
    /// (`RecAct::CancelAddon`, save tag 18).
    pub fn cancel_addon(&mut self, building_id: u32) -> Result<(), SimError> {
        self.cancel_addon_unrecorded(building_id)?;
        if let Some(r) = self.recorder.as_mut() {
            r.record_econ(
                self.tick,
                crate::replay::RecAct::CancelAddon {
                    building: building_id,
                },
            );
        }
        Ok(())
    }

    pub(super) fn cancel_addon_unrecorded(&mut self, building_id: u32) -> Result<(), SimError> {
        let i = self.index_of(building_id).ok_or(SimError::BadUnit)?;
        let addon = self.units[i].addon.ok_or(SimError::InvalidTarget)?;
        self.cancel_construction_unrecorded(addon)?;
        self.units[i].addon = None;
        Ok(())
    }

    /// Cancel an in-progress Zerg morph: an egg returns to its larva or the
    /// original unit, and an upgrading building returns to its source type.
    /// Recorded (`RecAct::CancelMorph`, save tag 19).
    pub fn cancel_morph(&mut self, building_id: u32) -> Result<(), SimError> {
        self.cancel_morph_unrecorded(building_id)?;
        if let Some(r) = self.recorder.as_mut() {
            r.record_econ(
                self.tick,
                crate::replay::RecAct::CancelMorph {
                    building: building_id,
                },
            );
        }
        Ok(())
    }

    pub(super) fn cancel_morph_unrecorded(&mut self, unit_id: u32) -> Result<(), SimError> {
        let i = self.index_of(unit_id).ok_or(SimError::BadUnit)?;
        if !self.units[i].alive {
            return Err(SimError::BadUnit);
        }
        let target = self.units[i].morph_to.ok_or(SimError::Unsupported)?;
        let cur_type = self.units[i].type_id;
        let ty = self.data.unit(target).clone();
        let owner = self.units[i].owner as usize;
        if self.data.unit(cur_type).is_building() {
            // Building-to-building morph cancel (`OpenBW cancel_morphing_building`):
            // 75% refund of target cost, clear morph, keep current HP.
            if owner < self.players.len() {
                self.players[owner].minerals += ty.mineral_cost as i32 * 3 / 4;
                self.players[owner].gas += ty.gas_cost as i32 * 3 / 4;
            }
            self.units[i].completed = true;
            self.units[i].credited = true;
            self.units[i].morph_to = None;
            self.units[i].build_remaining = 0;
            self.units[i].build_total = 0;
            self.units[i].order = Order::Idle;
            self.units[i].order_row = 0;
            if is_creep_source(cur_type) {
                self.creep_dirty = true;
            }
            return Ok(());
        }
        // Unit morph cancel (`OpenBW cancel_building_unit` / `refund_unit_costs`):
        // 100% refund; Eggs die without returning a Larva; Cocoon/LurkerEgg
        // revert with proportional HP.
        if owner < self.players.len() {
            self.players[owner].minerals += ty.mineral_cost as i32;
            self.players[owner].gas += ty.gas_cost as i32;
        }
        if cur_type == uid::EGG {
            self.units[i].alive = false;
            self.units[i].hp = 0;
            self.units[i].morph_to = None;
            self.units[i].build_remaining = 0;
            self.units[i].build_total = 0;
            self.units[i].order = Order::Die;
            self.units[i].clear_mask_121();
            self.units[i].clear_mask_123();
            return Ok(());
        }
        let source = match target {
            uid::LURKER => uid::HYDRALISK,
            uid::GUARDIAN | uid::DEVOURER => uid::MUTALISK,
            _ => uid::LARVA,
        };
        let source_ty = self.data.unit(source).clone();
        let egg_max = self.data.unit(cur_type).hit_points_raw.max(1) as i64;
        let cur_hp = self.units[i].hp.max(1) as i64;
        let src_max = source_ty.hit_points_raw.max(1) as i64;
        self.units[i].type_id = source;
        self.units[i].completed = true;
        self.units[i].credited = true;
        self.units[i].morph_to = None;
        self.units[i].morph_prev_hp = 0;
        self.units[i].build_remaining = 0;
        self.units[i].build_total = 0;
        self.units[i].hp = ((cur_hp * src_max) / egg_max).clamp(1, src_max) as i32;
        self.units[i].shields = if source_ty.has_shields {
            fp(source_ty.shield_points as i32)
        } else {
            0
        };
        self.units[i].order = Order::Idle;
        self.units[i].order_row = 0;
        Ok(())
    }

    pub(super) fn cancel_construction_unrecorded(
        &mut self,
        building_id: u32,
    ) -> Result<(), SimError> {
        let i = self.index_of(building_id).ok_or(SimError::BadUnit)?;
        let u = &self.units[i];
        if !u.alive || u.completed || u.morph_to.is_some() {
            return Err(SimError::Unsupported);
        }
        let type_id = u.type_id;
        let ty = self.data.unit(type_id).clone();
        if !ty.is_building() {
            return Err(SimError::Unsupported);
        }
        let owner = u.owner as usize;
        let (x, y) = (u.x / fp(1), u.y / fp(1));
        let builder = u.builder;
        if owner < self.players.len() {
            self.players[owner].minerals += ty.mineral_cost as i32 * 3 / 4;
            self.players[owner].gas += ty.gas_cost as i32 * 3 / 4;
        }
        self.units[i].alive = false;
        self.units[i].order = Order::Die;
        // `0x005b02df`: cancel clears both per-unit masks before the
        // construction is removed.
        self.units[i].clear_mask_121();
        self.units[i].clear_mask_123();
        if let Some(b) = self.index_of(builder)
            && matches!(self.units[b].order, Order::Construct { building } if building == building_id)
        {
            self.units[b].order = Order::Idle;
            self.units[b].order_row = 0;
        }
        let prev_hp = self.units[i].morph_prev_hp;
        let saved_gas = self.units[i].resource_amount;
        let (gx_fp, gy_fp) = (self.units[i].x, self.units[i].y);
        if let Some(partner_id) = self.units[i].nydus_exit.take()
            && let Some(p) = self.index_of(partner_id)
        {
            self.units[p].nydus_exit = None;
        }
        if is_gas_building(type_id) {
            self.restore_geyser_at(gx_fp, gy_fp, saved_gas);
        }
        if is_zerg_building(type_id) && type_id != uid::NYDUS_CANAL {
            if let Ok(d) = self.spawn_px(owner, uid::DRONE, x, y)
                && prev_hp > 0
            {
                self.units[d].hp = prev_hp.min(self.units[d].hp);
            }
            self.creep_dirty = true;
        }
        Ok(())
    }

    /// `0x0058dcb9`: clear the active build unit and queue state.  The Rust
    /// path also refunds the current block (train/research/upgrade).
    pub(super) fn cancel_production_unrecorded(
        &mut self,
        building_id: u32,
    ) -> Result<(), SimError> {
        let i = self.index_of(building_id).ok_or(SimError::BadUnit)?;
        let owner = self.units[i].owner as usize;
        // `0x5d9f80` (research) and `0x5da010` (upgrade) refund the full
        // current-level price.  Train keeps the pre-existing full refund.
        let (minerals, gas, resume_queue) = match self.units[i].order.clone() {
            Order::Train { unit_type } => {
                let ty = self.data.unit(unit_type);
                (ty.mineral_cost as i32, ty.gas_cost as i32, true)
            }
            Order::Research { tech_id } => {
                let t = self.data.tech(tech_id).ok_or(SimError::BadUnit)?;
                (t.mineral_cost as i32, t.gas_cost as i32, false)
            }
            Order::Upgrade { upgrade_id, .. } => {
                let up = self.data.upgrade(upgrade_id).ok_or(SimError::BadUnit)?;
                let level = self.players[owner].upgrade_level(upgrade_id);
                (
                    up.mineral_cost(level) as i32,
                    up.gas_cost(level) as i32,
                    false,
                )
            }
            Order::Idle => return Ok(()),
            _ => return Err(SimError::Unsupported),
        };
        self.units[i].order = Order::Idle;
        self.units[i].build_remaining = 0;
        self.units[i].build_total = 0;
        self.players[owner].minerals += minerals;
        self.players[owner].gas += gas;
        if resume_queue {
            self.start_next_production(i);
        }
        Ok(())
    }

    /// Recorded mutator (`RecAct::Dequeue`): refund and remove the newest
    /// queued production item.  Returns false when the queue is empty; the
    /// item currently being built is untouched.
    pub fn dequeue_production(&mut self, building_id: u32) -> Result<bool, SimError> {
        let removed = self.dequeue_production_unrecorded(building_id)?;
        if removed {
            let tick = self.tick;
            if let Some(r) = self.recorder.as_mut() {
                r.record_econ(
                    tick,
                    crate::replay::RecAct::Dequeue {
                        building: building_id,
                    },
                );
            }
        }
        Ok(removed)
    }

    pub(super) fn dequeue_production_unrecorded(
        &mut self,
        building_id: u32,
    ) -> Result<bool, SimError> {
        let i = self.index_of(building_id).ok_or(SimError::BadUnit)?;
        let owner = self.units[i].owner as usize;
        let Some(order) = self.units[i].production.pop_back() else {
            return Ok(false);
        };
        let (minerals, gas) = match order {
            Order::Train { unit_type } => {
                let ty = self.data.unit(unit_type);
                (ty.mineral_cost as i32, ty.gas_cost as i32)
            }
            _ => (0, 0),
        };
        self.players[owner].minerals += minerals;
        self.players[owner].gas += gas;
        Ok(true)
    }

    /// Recorded mutator (`RecAct`): saves, replays and LAN replay it.
    pub fn research(&mut self, building_id: u32, tech_id: u8) -> Result<(), SimError> {
        self.research_unrecorded(building_id, tech_id)?;
        let tick = self.tick;
        if let Some(r) = self.recorder.as_mut() {
            r.record_econ(
                tick,
                crate::replay::RecAct::Research {
                    building: building_id,
                    tech: tech_id,
                },
            );
        }
        Ok(())
    }

    pub(super) fn research_unrecorded(
        &mut self,
        building_id: u32,
        tech_id: u8,
    ) -> Result<(), SimError> {
        let i = self.index_of(building_id).ok_or(SimError::BadUnit)?;
        let owner = self.units[i].owner;
        if !self.units[i].completed
            || self.units[i].lifted
            || self.units[i].is_detached_addon()
            || (owner as usize) >= self.players.len()
        {
            return Err(SimError::MissingRequirements);
        }
        if self.players[owner as usize].cheats.free_tech {
            self.players[owner as usize].techs[tech_id as usize] = true;
            return Ok(());
        }
        if !self.building_powered(i) {
            return Err(SimError::Unpowered);
        }
        if !tree::tech_buildings(tech_id)
            .iter()
            .any(|&b| requirement_equivalent(b, self.units[i].type_id))
        {
            return Err(SimError::MissingRequirements);
        }
        if !self.tech_available(owner, tech_id) {
            return Err(SimError::MissingTech);
        }
        if self.players[owner as usize].has_tech(tech_id) {
            return Err(SimError::MissingTech);
        }
        if self.units[i].order != Order::Idle {
            return Err(SimError::ProducerBusy);
        }
        let t = self.tech_stats(tech_id).ok_or(SimError::BadUnit)?;
        {
            let p = &mut self.players[owner as usize];
            if p.minerals < t.mineral_cost as i32 {
                return Err(SimError::NotEnoughMinerals);
            }
            if p.gas < t.gas_cost as i32 {
                return Err(SimError::NotEnoughGas);
            }
            p.pay_minerals(t.mineral_cost as i32);
            p.pay_gas(t.gas_cost as i32);
        }
        self.units[i].build_remaining = research_ticks(t.research_time);
        self.units[i].build_total = self.units[i].build_remaining;
        self.units[i].order = Order::Research { tech_id };
        Ok(())
    }

    /// Recorded mutator (`RecAct`): saves, replays and LAN replay it.
    pub fn upgrade(&mut self, building_id: u32, upgrade_id: u8) -> Result<(), SimError> {
        self.upgrade_unrecorded(building_id, upgrade_id)?;
        let tick = self.tick;
        if let Some(r) = self.recorder.as_mut() {
            r.record_econ(
                tick,
                crate::replay::RecAct::Upgrade {
                    building: building_id,
                    upgrade: upgrade_id,
                },
            );
        }
        Ok(())
    }

    /// `0x005da550`: begin an upgrade.  Retail checks the producer, its
    /// requirements and the player's resources, writes the upgrade id to
    /// `CUnit+0xc8` and the duration to `CUnit+0xc6`; the Rust order carries
    /// the same target level.
    pub(super) fn upgrade_unrecorded(
        &mut self,
        building_id: u32,
        upgrade_id: u8,
    ) -> Result<(), SimError> {
        let i = self.index_of(building_id).ok_or(SimError::BadUnit)?;
        let owner = self.units[i].owner;
        if !self.units[i].completed
            || self.units[i].lifted
            || self.units[i].is_detached_addon()
            || (owner as usize) >= self.players.len()
        {
            return Err(SimError::MissingRequirements);
        }
        if self.players[owner as usize].cheats.free_upgrades {
            let up = self
                .data
                .upgrade(upgrade_id)
                .ok_or(SimError::BadUnit)?
                .clone();
            let level = &mut self.players[owner as usize].upgrades[upgrade_id as usize];
            if *level < up.max_level {
                *level += 1;
            }
            return Ok(());
        }
        if !self.building_powered(i) {
            return Err(SimError::Unpowered);
        }
        if !tree::upgrade_buildings(upgrade_id)
            .iter()
            .any(|&b| requirement_equivalent(b, self.units[i].type_id))
        {
            return Err(SimError::MissingRequirements);
        }
        let up = self.upgrade_stats(upgrade_id).ok_or(SimError::BadUnit)?;
        let level = self.players[owner as usize].upgrade_level(upgrade_id);
        if level >= self.upgrade_max_level(owner, upgrade_id) {
            return Err(SimError::MissingTech);
        }
        let next = level + 1;
        let extra = tree::upgrade_level_requirement(upgrade_id, level);
        for required in extra {
            if !self
                .units
                .iter()
                .any(|u| u.alive && u.owner == owner && u.completed && u.type_id == *required)
            {
                return Err(SimError::MissingRequirements);
            }
        }
        if self.units[i].order != Order::Idle {
            return Err(SimError::ProducerBusy);
        }
        {
            let p = &mut self.players[owner as usize];
            // `0x5da5d0` charges base + factor * current_level; the
            // target level is stored separately in the order.
            let m = up.mineral_cost(level);
            let g = up.gas_cost(level);
            if p.minerals < m as i32 {
                return Err(SimError::NotEnoughMinerals);
            }
            if p.gas < g as i32 {
                return Err(SimError::NotEnoughGas);
            }
            p.pay_minerals(m as i32);
            p.pay_gas(g as i32);
        }
        self.units[i].build_remaining = upgrade_ticks(up.time_cost(level));
        self.units[i].build_total = self.units[i].build_remaining;
        self.units[i].order = Order::Upgrade {
            upgrade_id,
            level: next,
        };
        Ok(())
    }

    pub(super) fn start_next_production(&mut self, i: usize) {
        // A queued unit starts only when its supply is free; otherwise it
        // waits at the front of the queue (retried every frame).
        if let Some(Order::Train { unit_type }) = self.units[i].production.front() {
            let owner = self.units[i].owner;
            let need = self.unit_stats(*unit_type).supply_required as i32;
            if need > 0 && self.supply_used(owner) + need > self.supply_cap(owner) {
                return;
            }
        }
        let next = self.units[i].production.pop_front();
        if let Some(Order::Train { unit_type }) = next {
            let ty = self.unit_stats(unit_type);
            self.units[i].build_remaining = build_ticks(ty.build_time);
            self.units[i].build_total = self.units[i].build_remaining;
            self.units[i].order = Order::Train { unit_type };
        }
    }

    pub(super) fn update_construction(&mut self, i: usize) {
        if self.units[i].completed {
            return;
        }
        // A Terran building that was started by an SCV only advances while
        // an SCV is constructing it (stopped SCV = paused construction), and
        // its hit points grow with the progress like retail.
        if self.units[i].builder != 0 {
            let bid = self.units[i].id;
            let busy = self.index_of(self.units[i].builder).is_some_and(|j| {
                self.units[j].alive
                    && matches!(self.units[j].order, Order::Construct { building } if building == bid)
            });
            if !busy {
                return;
            }
        }
        if self.units[i].build_remaining > 0 {
            let step = self.build_step(self.units[i].owner);
            let ty_cur = self.data.unit(self.units[i].type_id);
            if self.units[i].morph_to.is_none()
                && ty_cur.is_building()
                && self.units[i].build_total > 0
            {
                let max = ty_cur.hit_points_raw as i32;
                let gain = ((max - max / 10) / self.units[i].build_total).max(1) * step;
                self.units[i].hp = (self.units[i].hp + gain).min(max);
                if ty_cur.has_shields {
                    let max_s = fp(ty_cur.shield_points as i32);
                    let s_gain = ((max_s - max_s / 10) / self.units[i].build_total).max(1) * step;
                    self.units[i].shields = (self.units[i].shields + s_gain).min(max_s);
                }
            }
            self.units[i].build_remaining -= step;
            if self.units[i].build_remaining <= 0 {
                let prev_type = self.units[i].type_id;
                let parent = self.units[i].connected_unit;
                let owner = self.units[i].owner as usize;
                let (ux, uy) = (self.units[i].x / fp(1), self.units[i].y / fp(1));
                let was_damaged = self.units[i].last_damaged > 0;
                if let Some(target) = self.units[i].morph_to.take() {
                    let target_is_building = self.data.unit(target).is_building();
                    if target_is_building {
                        let old_max = self.data.unit(prev_type).hit_points_raw as i32;
                        let new_max = self.data.unit(target).hit_points_raw as i32;
                        let new_hp = (self.units[i].hp + (new_max - old_max)).clamp(1, new_max);
                        self.units[i].type_id = target;
                        self.units[i].a03_finish_construction(&self.data, target);
                        self.units[i].hp = new_hp;
                    } else {
                        self.units[i].type_id = target;
                        self.units[i].a03_finish_construction(&self.data, target);
                        let cap = self.max_energy_fixed(target, owner as u8);
                        self.units[i].energy_cap = cap;
                        if cap > 0 {
                            self.units[i].set_energy_fixed(cap / 4);
                        }
                        self.units[i].connected_unit = None;
                        let rally = (prev_type == uid::EGG)
                            .then_some(parent)
                            .flatten()
                            .and_then(|p| self.index_of(p))
                            .and_then(|p| self.units[p].rally);
                        if self.data.unit(target).two_units_in_one_egg() {
                            let spot = self
                                .free_spot_near(i, (self.units[i].x, self.units[i].y))
                                .map(|(fx, fy)| (fx / fp(1), fy / fp(1)))
                                .unwrap_or((ux, uy));
                            if let Ok(twin) = self.spawn_px(owner, target, spot.0, spot.1) {
                                self.units[twin].status = self.units[i].status.clone();
                                if cap > 0 {
                                    self.units[twin].set_energy_fixed(cap / 4);
                                }
                                if let Some(r) = rally {
                                    self.units[twin].order = Order::Move { pos: r };
                                }
                            }
                        }
                        if let Some(r) = rally {
                            self.units[i].order = Order::Move { pos: r };
                        }
                    }
                } else {
                    // Translation batch 03 (`0x005b0ba9`): mark the structure
                    // complete and restore its full raw HP when undamaged.
                    let type_id = self.units[i].type_id;
                    let saved_hp = self.units[i].hp;
                    let was_damaged = self.units[i].last_damaged > 0;
                    self.units[i].a03_finish_construction(&self.data, type_id);
                    if was_damaged {
                        self.units[i].hp = saved_hp.max(1);
                    }
                }
                self.units[i].morph_prev_hp = 0;
                let ty = self.data.unit(self.units[i].type_id).clone();
                if ty.has_shields && !was_damaged {
                    self.units[i].shields = fp(ty.shield_points as i32);
                }
                if is_creep_source(self.units[i].type_id) {
                    self.creep_dirty = true;
                }
                if is_gas_building(self.units[i].type_id) {
                    self.claim_geyser_for(i);
                }
            }
        }
    }

    pub(super) fn update_production(&mut self, i: usize) {
        if !self.units[i].alive || !self.units[i].completed || self.units[i].lifted {
            return;
        }
        // Production and research pause while a Protoss structure is outside
        // a Pylon field; it resumes when power returns.
        if !self.building_powered(i) {
            return;
        }
        self.tick_hangar_production(i);
        if self.units[i].order == Order::Idle && !self.units[i].production.is_empty() {
            self.start_next_production(i);
        }
        if self.units[i].build_remaining > 0 {
            self.units[i].build_remaining -= self.build_step(self.units[i].owner);
            if self.units[i].build_remaining > 0 {
                return;
            }
        }
        let order = self.units[i].order.clone();
        match order {
            // A Nuclear Silo "trains" its missile: it stays inside, armed.
            Order::Train { unit_type }
                if unit_type == uid::NUCLEAR_MISSILE
                    && self.units[i].type_id == uid::NUCLEAR_SILO =>
            {
                self.units[i].nuke_ready = true;
                self.units[i].order = Order::Idle;
                self.start_next_production(i);
            }
            Order::Train { unit_type } => {
                let owner = self.units[i].owner;
                let spawn_pos = self.exit_position(i);
                let rally = self.units[i].rally;
                if let Ok(new_idx) = self.spawn_px(
                    owner as usize,
                    unit_type,
                    spawn_pos.0 / fp(1),
                    spawn_pos.1 / fp(1),
                ) {
                    // A trained caster starts with a quarter of its maximum
                    // energy: 50, or 62.5 with its reactor upgrade (retail
                    // `finish_building_unit`: `energy = max_energy / 4`).
                    if self.units[new_idx].energy_cap > 0 {
                        let quarter = self.units[new_idx].energy_cap / 4;
                        self.units[new_idx].set_energy_fixed(quarter);
                    }
                    if let Some(rally) = rally {
                        self.units[new_idx].order = Order::Move { pos: rally };
                    }
                }
                self.units[i].order = Order::Idle;
                self.start_next_production(i);
            }
            Order::Research { tech_id } => {
                let owner = self.units[i].owner as usize;
                if let Some(t) = self.data.tech(tech_id) {
                    let _ = t;
                }
                self.players[owner].techs[tech_id as usize] = true;
                self.units[i].order = Order::Idle;
            }
            Order::Upgrade { upgrade_id, level } => {
                let owner = self.units[i].owner as usize;
                self.players[owner].upgrades[upgrade_id as usize] = level;
                self.units[i].order = Order::Idle;
                self.refresh_energy_caps();
            }
            _ => {}
        }
    }

    pub(super) fn cancel_nuke_for(&mut self, unit_id: u32) {
        self.nuke_strikes
            .retain(|s| s.timer <= -NUKE_WARP_FRAMES || (s.ghost != unit_id && s.silo != unit_id));
    }

    // ------------------------------------------------------------------
    // Carriers, Reavers, Spider Mines and other special units
    // ------------------------------------------------------------------

    /// Add one interceptor/scarab to a carrier/reaver hangar.
    pub fn build_hangar_unit(&mut self, unit_id: u32) -> Result<(), SimError> {
        self.build_hangar_unit_unrecorded(unit_id)?;
        if let Some(r) = self.recorder.as_mut() {
            r.record_econ(self.tick, crate::replay::RecAct::Hangar { unit: unit_id });
        }
        Ok(())
    }

    pub(super) fn build_hangar_unit_unrecorded(&mut self, unit_id: u32) -> Result<(), SimError> {
        let i = self.index_of(unit_id).ok_or(SimError::BadUnit)?;
        if !self.units[i].alive || !self.units[i].completed || self.units[i].status.hallucination {
            return Err(SimError::Unsupported);
        }
        let owner = self.units[i].owner;
        let type_id = self.units[i].type_id;
        let (child, cost, raw_time) = match type_id {
            uid::CARRIER | 82 => (uid::INTERCEPTOR, 25, INTERCEPTOR_BUILD_TICKS),
            uid::REAVER | 81 => (uid::SCARAB, 15, SCARAB_BUILD_TICKS),
            _ => return Err(SimError::Unsupported),
        };
        let max = self.hangar_capacity(i);
        if (self.units[i].hangar as usize) + self.units[i].hangar_queue.len() >= max as usize {
            return Err(SimError::QueueFull);
        }
        if self.players[owner as usize].minerals < cost {
            return Err(SimError::NotEnoughMinerals);
        }
        self.players[owner as usize].pay_minerals(cost);
        let was_empty = self.units[i].hangar_queue.is_empty();
        self.units[i].hangar_queue.push_back(child);
        if was_empty {
            self.units[i].hangar_timer = build_ticks(raw_time as u16);
        }
        Ok(())
    }

    pub fn hangar_capacity(&self, i: usize) -> u8 {
        let u = &self.units[i];
        let owner = u.owner as usize;
        match u.type_id {
            uid::CARRIER => {
                if self.players[owner].upgrade_level(upgrade::CARRIER_CAPACITY) > 0 {
                    8
                } else {
                    CARRIER_HANGAR
                }
            }
            82 => 8,
            uid::REAVER => {
                if self.players[owner].upgrade_level(upgrade::REAVER_CAPACITY) > 0 {
                    10
                } else {
                    REAVER_HANGAR
                }
            }
            81 => 10,
            _ => 0,
        }
    }
}
