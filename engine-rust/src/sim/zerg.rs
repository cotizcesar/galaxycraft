//! `impl World`: Zerg-specific production (Nydus exits and Larva spawning).

use super::*;

impl World {
    /// Place a free Nydus Canal exit on creep and link it bidirectionally to
    /// `canal_id` (`OpenBW order_BuildNydusExit`).
    pub fn build_nydus_exit(&mut self, canal_id: u32, pos: (i32, i32)) -> Result<u32, SimError> {
        let exit_id = self.build_nydus_exit_unrecorded(canal_id, pos)?;
        if let Some(r) = self.recorder.as_mut() {
            r.record_econ(
                self.tick,
                crate::replay::RecAct::BuildNydusExit {
                    canal: canal_id,
                    pos,
                },
            );
        }
        Ok(exit_id)
    }

    pub(super) fn build_nydus_exit_unrecorded(
        &mut self,
        canal_id: u32,
        pos: (i32, i32),
    ) -> Result<u32, SimError> {
        let c = self.index_of(canal_id).ok_or(SimError::BadUnit)?;
        if !self.units[c].alive
            || !self.units[c].completed
            || self.units[c].type_id != uid::NYDUS_CANAL
        {
            return Err(SimError::MissingRequirements);
        }
        if self.units[c].nydus_exit.is_some() {
            return Err(SimError::InvalidTarget);
        }
        let owner = self.units[c].owner as usize;
        let Some(spot) = self.placement_spot(uid::NYDUS_CANAL, pos) else {
            return Err(if !self.placement_creep_ok(uid::NYDUS_CANAL, pos) {
                SimError::RequiresCreep
            } else {
                SimError::InvalidTarget
            });
        };
        let e = self.spawn_px(owner, uid::NYDUS_CANAL, spot.0, spot.1)?;
        let ty = self.data.unit(uid::NYDUS_CANAL).clone();
        self.units[e].a13_clear_completed_flag();
        self.units[e].credited = false;
        self.units[e].build_total = build_ticks(ty.build_time);
        self.units[e].build_remaining = self.units[e].build_total;
        self.units[e].hp = (ty.hit_points_raw as i32 / 10).max(1);
        let exit_id = self.units[e].id;
        self.units[c].nydus_exit = Some(exit_id);
        self.units[e].nydus_exit = Some(canal_id);
        Ok(exit_id)
    }

    pub(super) fn update_larva(&mut self) {
        type LarvaSpawn = (usize, usize, usize, (i32, i32), u32);
        let mut spawns: Vec<LarvaSpawn> = Vec::new();
        for i in 0..self.units.len() {
            let (alive, operational, hatch) = {
                let u = &self.units[i];
                (
                    u.alive,
                    u.completed
                        || (u.morph_to.is_some() && self.data.unit(u.type_id).is_building()),
                    matches!(u.type_id, uid::HATCHERY | uid::LAIR | uid::HIVE),
                )
            };
            if !alive || !operational || !hatch {
                continue;
            }
            if self.larva_count_for(i) >= 3 {
                // Retail returns before touching CUnit+0xca while capped.
                continue;
            }
            if self.units[i].larva_timer <= 1 {
                if let Some((side, pos)) = self.larva_spawn_point(i) {
                    self.units[i].larva_timer = LARVA_SPAWN_TICKS;
                    spawns.push((i, side, self.units[i].owner as usize, pos, self.units[i].id));
                } else {
                    self.units[i].larva_timer = LARVA_RETRY_TICKS;
                }
            } else {
                self.units[i].larva_timer -= 1;
            }
        }
        for (hatch_idx, side, owner, (x, y), parent) in spawns {
            if let Ok(l) = self.spawn_px(owner, uid::LARVA, x, y) {
                self.units[l].set_connected_unit(Some(parent));
                self.units[hatch_idx].larva_spawn_side_values[side] =
                    (self.units[hatch_idx].larva_spawn_side_values[side] + 25).min(100);
            }
        }
    }

    /// `0x005dfe20`: choose the next larva spot from the bottom/left/right/
    /// top side scores, requiring creep and a walkable/creep neighbour.
    pub(super) fn larva_spawn_point(&mut self, hatch_idx: usize) -> Option<(usize, (i32, i32))> {
        let (hx, hy, type_id, values) = {
            let h = &self.units[hatch_idx];
            (
                h.x / fp(1),
                h.y / fp(1),
                h.type_id,
                h.larva_spawn_side_values,
            )
        };
        let d = self.data.unit(type_id).dimensions;
        let candidates = [
            (3usize, (hx, hy + d.bottom as i32 + 10), (0, 22)),
            (0, (hx - d.left as i32 - 10, hy), (-22, 0)),
            (2, (hx + d.right as i32 + 10, hy), (22, 0)),
            (1, (hx, hy - d.top as i32 - 10), (0, -22)),
        ];
        let mut best: Option<(usize, (i32, i32))> = None;
        let mut best_score = 101;
        for (side, pos, off) in candidates {
            let score = values[side];
            if score < best_score && self.larva_spawn_clear(pos, (pos.0 + off.0, pos.1 + off.1)) {
                best_score = score;
                best = Some((side, pos));
            }
        }
        if best.is_some() {
            return best;
        }
        // Fallback when map has no creep yet (bare unit tests) vs blocked.
        let fallback = (hx, hy + d.bottom as i32 + 10);
        if self.has_creep_px(hx, hy) {
            None
        } else {
            Some((3, fallback))
        }
    }

    pub(super) fn larva_spawn_clear(&mut self, pos: (i32, i32), neighbour: (i32, i32)) -> bool {
        let max_x = self.terrain.width as i32 * 32;
        let max_y = self.terrain.height as i32 * 32;
        if pos.0 < 0 || pos.1 < 0 || pos.0 >= max_x || pos.1 >= max_y {
            return false;
        }
        if neighbour.0 < 0 || neighbour.1 < 0 || neighbour.0 >= max_x || neighbour.1 >= max_y {
            return false;
        }
        self.has_creep_px(pos.0, pos.1)
            && (self.terrain.walkable_px(neighbour.0, neighbour.1)
                || self.has_creep_px(neighbour.0, neighbour.1))
    }

    /// Retail `0x5e0290`: larvae are counted per linked hatchery inside a
    /// +/-256 px square, not per owner.
    pub(super) fn larva_count_for(&self, hatch_idx: usize) -> usize {
        let h = &self.units[hatch_idx];
        let (hx, hy) = (h.x, h.y);
        self.units
            .iter()
            .filter(|l| {
                l.alive
                    && l.type_id == uid::LARVA
                    && l.connected_unit == Some(h.id)
                    && (l.x - hx).abs() <= fp(256)
                    && (l.y - hy).abs() <= fp(256)
            })
            .count()
    }
}
