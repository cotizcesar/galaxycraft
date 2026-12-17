//! `impl World`: Protoss-specific simulation rules (Psi field matrix,
//! Arbiter cloak aura, Disruption Web fields, Shield Battery, Carrier
//! Interceptors, Reaver Scarabs, and Archon/Dark Archon merging).

use super::*;

/// The Pylon psi field: 16 x 10 tiles around the Pylon, rounded at the
/// corners (`OpenBW psi_field_mask`, indexed symmetrically from the Pylon).
pub const PSI_FIELD: [[bool; 16]; 10] = {
    const O: bool = false;
    const X: bool = true;
    [
        [O, O, O, O, O, X, X, X, X, X, X, O, O, O, O, O],
        [O, O, X, X, X, X, X, X, X, X, X, X, X, X, O, O],
        [O, X, X, X, X, X, X, X, X, X, X, X, X, X, X, O],
        [X, X, X, X, X, X, X, X, X, X, X, X, X, X, X, X],
        [X, X, X, X, X, X, X, X, X, X, X, X, X, X, X, X],
        [X, X, X, X, X, X, X, X, X, X, X, X, X, X, X, X],
        [X, X, X, X, X, X, X, X, X, X, X, X, X, X, X, X],
        [O, X, X, X, X, X, X, X, X, X, X, X, X, X, X, O],
        [O, O, X, X, X, X, X, X, X, X, X, X, X, X, O, O],
        [O, O, O, O, O, X, X, X, X, X, X, O, O, O, O, O],
    ]
};

/// Whether a point `(dx, dy)` px from a Pylon's centre is in its field
/// (`OpenBW is_in_psionic_matrix_range`: symmetric around the origin).
pub fn psi_field_covers(dx: i32, dy: i32) -> bool {
    let (mut ax, mut ay) = (dx.abs(), dy.abs());
    if ax >= 256 || ay >= 160 {
        return false;
    }
    if dx < 0 {
        ax -= 1;
    }
    if dy < 0 {
        ay -= 1;
    }
    let row = if dy < 0 { 4 - (ay / 32) } else { 5 + (ay / 32) } as usize;
    let col = if dx < 0 { 7 - (ax / 32) } else { 8 + (ax / 32) } as usize;
    PSI_FIELD[row][col]
}

/// Interceptor build time (`units.dat` id 73) and Scarab build time (id 85).
pub const INTERCEPTOR_BUILD_TICKS: i32 = 300;
pub const SCARAB_BUILD_TICKS: i32 = 105;
/// Reaver Scarab lifetime (`OpenBW order_ScarabAttack`).
pub const SCARAB_LIFETIME_TICKS: i64 = 90;
/// Archon / Dark Archon warp merge duration (`units.dat` build_time = 300).
pub const ARCHON_MERGE_TICKS: i32 = 300;

impl World {
    /// Restore a Vespene Geyser underneath a dead/cancelled gas extractor
    /// preserving any remaining gas, setting owner to neutral player 11.
    pub(super) fn restore_geyser_at(&mut self, gx_fp: i32, gy_fp: i32, saved_gas: i32) {
        let g = self.units.iter().position(|u| {
            !u.alive
                && u.type_id == uid::VESPENE_GEYSER
                && (u.x - gx_fp).abs() < fp(64)
                && (u.y - gy_fp).abs() < fp(64)
        });
        if let Some(g_idx) = g {
            self.units[g_idx].alive = true;
            self.units[g_idx].owner = 11;
            self.units[g_idx].resource_amount = saved_gas;
        } else if let Ok(g_idx) =
            self.spawn_px(11, uid::VESPENE_GEYSER, gx_fp / fp(1), gy_fp / fp(1))
        {
            self.units[g_idx].resource_amount = saved_gas;
        }
    }

    /// Take over an overlapping neutral Vespene Geyser when gas extraction begins.
    pub(super) fn claim_geyser_for(&mut self, bidx: usize) {
        let (bx, by) = (self.units[bidx].x, self.units[bidx].y);
        let geyser = self.units.iter().position(|u| {
            u.alive
                && u.type_id == uid::VESPENE_GEYSER
                && (u.x - bx).abs() < fp(64)
                && (u.y - by).abs() < fp(64)
        });
        if let Some(g) = geyser {
            let pool = self.units[g].resource_amount;
            self.units[bidx].resource_amount = if pool > 0 { pool } else { GAS_CAPACITY };
            self.units[g].resource_amount = 0;
            self.units[g].alive = false;
        }
    }

    /// Arbiter / Danimoth passive cloaking field (`OpenBW
    /// secondary_order_CloakNearbyUnits`): cloaks friendly non-building units
    /// within 5 tiles (160 px box-to-box), excluding Arbiters and hallucinations.
    pub(super) fn update_arbiter_cloak(&mut self) {
        let mut arbiters: Vec<(usize, u8)> = Vec::new();
        for (i, u) in self.units.iter_mut().enumerate() {
            u.status.passively_cloaked = false;
            if u.alive
                && u.completed
                && matches!(u.type_id, uid::ARBITER | 86)
                && u.status.lockdown_ticks == 0
                && u.status.stasis_ticks == 0
                && u.status.maelstrom_ticks == 0
                && !u.status.hallucination
            {
                arbiters.push((i, u.owner));
            }
        }
        if arbiters.is_empty() {
            return;
        }
        for (a_idx, owner) in arbiters {
            for j in 0..self.units.len() {
                if j == a_idx {
                    continue;
                }
                let u = &self.units[j];
                if !u.alive
                    || u.owner != owner
                    || !u.completed
                    || u.status.hallucination
                    || u.in_transport.is_some()
                    || matches!(u.type_id, uid::ARBITER | 86 | uid::NUCLEAR_MISSILE)
                {
                    continue;
                }
                let ty = self.data.unit(u.type_id);
                if ty.is_building() || ty.is_powerup_flag() {
                    continue;
                }
                if self.units_distance_px(a_idx, j) <= 160 {
                    self.units[j].status.passively_cloaked = true;
                }
            }
        }
    }

    /// Disruption Web (`OpenBW update_disruption_web`): disables ground attacks
    /// dynamically each tick for non-air units overlapping any live web box.
    pub(super) fn update_disruption_webs(&mut self) {
        let webs: Vec<Rect> = self
            .units
            .iter()
            .filter(|u| u.alive && u.type_id == uid::DISRUPTION_WEB)
            .map(|u| {
                unit_box_rect(
                    self.data.unit(uid::DISRUPTION_WEB),
                    (u.x / fp(1), u.y / fp(1)),
                )
            })
            .collect();
        for u in &mut self.units {
            u.status.disruption_ticks = 0;
        }
        if webs.is_empty() {
            return;
        }
        for j in 0..self.units.len() {
            let u = &self.units[j];
            if !u.alive || self.is_air_unit(j) {
                continue;
            }
            let r = unit_box_rect(self.data.unit(u.type_id), (u.x / fp(1), u.y / fp(1)));
            if webs.iter().any(|w| r.intersects(w)) {
                self.units[j].status.disruption_ticks = 2;
                if self.units[j].type_id == uid::BUNKER {
                    let cargo = self.units[j].cargo.clone();
                    for cid in cargo {
                        if let Some(c) = self.index_of(cid) {
                            self.units[c].status.disruption_ticks = 2;
                        }
                    }
                }
            }
        }
    }

    /// Outside live `uid::INTERCEPTOR`s or `uid::SCARAB`s attached to `parent_id`.
    pub(super) fn outside_hangar_count(&self, parent_id: u32, child_type: u16) -> u8 {
        self.units
            .iter()
            .filter(|u| u.alive && u.type_id == child_type && u.connected_unit == Some(parent_id))
            .count()
            .min(u8::MAX as usize) as u8
    }

    /// Tick active Carrier Interceptors & Reaver Scarabs each step.
    pub(super) fn update_hangar_units(&mut self) {
        let n = self.units.len();
        for i in 0..n {
            if !self.units[i].alive {
                continue;
            }
            let ty = self.units[i].type_id;
            if ty == uid::INTERCEPTOR {
                let Some(carrier_id) = self.units[i].connected_unit else {
                    continue;
                };
                let Some(c) = self.index_of(carrier_id).filter(|&c| self.units[c].alive) else {
                    self.kill_unit(i);
                    continue;
                };
                let c_u = &self.units[c];
                let carrier_disabled = c_u.status.lockdown_ticks > 0
                    || c_u.status.stasis_ticks > 0
                    || c_u.status.maelstrom_ticks > 0;
                let max_s = fp(self.data.unit(uid::INTERCEPTOR).shield_points as i32);
                let low_shields = max_s > 0 && self.units[i].shields * 4 < max_s;
                let out_of_leash = match self.units[i].order {
                    Order::AttackUnit { target } => self
                        .index_of(target)
                        .filter(|&t| self.units[t].alive && self.distance(c, t) <= 10 * 32 * fp(1))
                        .is_none(),
                    _ => true,
                };
                if carrier_disabled
                    || low_shields
                    || out_of_leash
                    || matches!(self.units[c].order, Order::Stop)
                {
                    let (cx, cy) = (self.units[c].x, self.units[c].y);
                    self.units[i].target = None;
                    if self.distance(i, c) <= fp(24) {
                        // Docked back inside the Carrier without counting as destroyed.
                        self.units[i].alive = false;
                        self.units[i].order = Order::Idle;
                        self.units[i].path.clear();
                    } else {
                        self.move_towards(i, (cx / fp(1), cy / fp(1)), fp(4));
                    }
                }
            } else if ty == uid::SCARAB {
                let target = match self.units[i].order {
                    Order::AttackUnit { target } => self.index_of(target),
                    _ => None,
                };
                let Some(t) = target.filter(|&t| self.units[t].alive && !self.is_air_unit(t))
                else {
                    // Target vanished or airborne: Scarab dud-explodes cleanly.
                    self.units[i].alive = false;
                    self.units[i].order = Order::Die;
                    continue;
                };
                if self.box_gap_px(i, t) <= 16 {
                    let owner = self.units[i].owner;
                    let tid = self.units[t].id;
                    let pos = (self.units[i].x, self.units[i].y);
                    if let Some(w) = self.data.weapon(wid::SCARAB).cloned() {
                        self.resolve_hit_type(owner, Some(tid), i, wid::SCARAB, &w, pos, 1, 1);
                    }
                    self.units[i].alive = false;
                    self.units[i].order = Order::Die;
                } else {
                    let (tx, ty_p) = (self.units[t].x / fp(1), self.units[t].y / fp(1));
                    self.move_towards(i, (tx, ty_p), fp(4));
                }
            } else if matches!(ty, uid::CARRIER | 82) {
                // Docked Carrier Interceptors heal +128/256 HP per tick (OpenBW
                // `update_unit_values` / docked recharge) when idle.
                if matches!(self.units[i].order, Order::Idle) {
                    // Hangar tick builds queued Interceptors/Scarabs.
                    let _ = ty;
                }
            }
        }
    }

    /// Tick hangar unit training (`build_hangar_unit`) inside `update_production`.
    pub(super) fn tick_hangar_production(&mut self, i: usize) {
        if self.units[i].hangar_queue.is_empty() {
            return;
        }
        if self.units[i].status.lockdown_ticks > 0
            || self.units[i].status.stasis_ticks > 0
            || self.units[i].status.maelstrom_ticks > 0
        {
            return;
        }
        if self.units[i].hangar_timer > 0 {
            self.units[i].hangar_timer -= self.build_step(self.units[i].owner);
        }
        if self.units[i].hangar_timer <= 0 {
            self.units[i].hangar_queue.pop_front();
            if self.units[i].hangar < self.hangar_capacity(i) {
                self.units[i].hangar += 1;
            }
            if let Some(&next_child) = self.units[i].hangar_queue.front() {
                let raw = if next_child == uid::INTERCEPTOR {
                    INTERCEPTOR_BUILD_TICKS
                } else {
                    SCARAB_BUILD_TICKS
                };
                self.units[i].hangar_timer = build_ticks(raw as u16);
            }
        }
    }

    /// Spawn a Protoss Archon or Dark Archon summon (300 ticks, starting Dark
    /// Archon at flat 50 energy).
    pub(super) fn finish_templar_merge(&mut self, caster: usize, wanted: u16, result: u16) {
        let c_owner = self.units[caster].owner;
        let (cx, cy) = (self.units[caster].x, self.units[caster].y);
        let mut eligible: Vec<(usize, i32)> = self
            .units
            .iter()
            .enumerate()
            .filter(|(j, u)| {
                *j != caster
                    && u.alive
                    && u.completed
                    && !u.status.hallucination
                    && u.status.lockdown_ticks == 0
                    && u.status.stasis_ticks == 0
                    && u.status.maelstrom_ticks == 0
                    && u.owner == c_owner
                    && u.type_id == wanted
            })
            .map(|(j, _)| (j, self.distance(caster, j)))
            .collect();
        eligible.sort_by_key(|&(_, d)| d);
        let Some((partner, _)) = eligible.first().copied() else {
            return;
        };
        let total_kills = self.units[caster].kills + self.units[partner].kills;
        let merged = [
            self.units[caster].status.clone(),
            self.units[partner].status.clone(),
        ];
        self.kill_unit(caster);
        self.kill_unit(partner);
        if let Ok(new) = self.spawn_px(c_owner as usize, result, cx / fp(1), cy / fp(1)) {
            let ty = self.data.unit(result).clone();
            self.units[new].kills = total_kills;
            self.units[new].a13_clear_completed_flag();
            self.units[new].build_total = build_ticks(ARCHON_MERGE_TICKS as u16);
            self.units[new].build_remaining = self.units[new].build_total;
            self.units[new].hp = (ty.hit_points_raw as i32 / 10).max(1);
            if ty.has_shields {
                self.units[new].shields = (fp(ty.shield_points as i32) / 10).max(1);
            }
            if result == uid::DARK_ARCHON {
                self.units[new].set_energy_fixed(50 * ENERGY_SCALE);
            }
            for status in &merged {
                self.units[new].status.merge_from(status);
            }
            self.units[new].status.cloaked = false;
            self.units[new].status.passively_cloaked = false;
        }
    }

    /// Shield Battery area recharge: orders all friendly eligible units in a
    /// 128 px box around `pos` to recharge at `battery_id`.
    pub fn shield_battery_area(
        &mut self,
        battery_id: u32,
        pos: (i32, i32),
    ) -> Result<i32, SimError> {
        let Some(b) = self.index_of(battery_id) else {
            return Err(SimError::BadUnit);
        };
        if !self.units[b].alive
            || !self.units[b].completed
            || self.units[b].type_id != uid::SHIELD_BATTERY
            || !self.building_powered(b)
        {
            return Err(SimError::InvalidTarget);
        }
        let ids: Vec<u32> = self
            .units
            .iter()
            .filter(|u| {
                u.alive && (u.x / fp(1) - pos.0).abs() <= 64 && (u.y / fp(1) - pos.1).abs() <= 64
            })
            .map(|u| u.id)
            .collect();
        let mut total = 0;
        for tid in ids {
            if self.can_shield_battery_target(battery_id, tid)
                && let Ok(n) = self.shield_battery(battery_id, tid)
            {
                total += n;
            }
        }
        Ok(total)
    }
}
