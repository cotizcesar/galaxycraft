//! `impl World`: starting alliances of a use-map-settings scenario.

use super::*;

/// Retail neutral player slot (`player 12`, 0-based index `11`), used for
/// abandoned add-ons and neutral scenario units.
pub const NEUTRAL_PLAYER: u8 = 11;

/// `OWNR` value of a "Rescue Passive" player.
pub const OWNR_RESCUE_PASSIVE: u8 = 3;
/// Ticks between two rescue checks (retail order 160 handler resets its
/// timer at `+0x54` to 15).
pub const RESCUE_INTERVAL: u64 = 15;
/// Gap between the `units.dat` boxes (larger of the x and y gaps) at which
/// a rescuable unit is rescued.  INFERENCE fitted to three observations:
/// the retail Wasteland recording (2026-11-05,
/// `Screencast_20261105_074011`) rescues Raynor's Vulture with the nearest
/// Marine ~55 px away centre to centre (a gap of ~31 px) and not at
/// ~65-75 px; Brood War Zerg 8 and Protoss 5 have a defeat trigger that
/// fires within two seconds unless rescuable units beside the starting
/// force change hands at once (Zerg 8: gateways and Dark Templars a few
/// px away by their boxes; Protoss 5: Artanis 29 x 33 px away, ~45 px
/// diagonally, so the gap is per axis, not Euclidean).  Any value from 33
/// to 40 fits; 36 is the middle.
pub const RESCUE_RANGE_PX: i32 = 36;

/// The owner a trigger sees: map resources are kept under player 0 for
/// bookkeeping but belong to player 12 (index 11) in retail, so "Player 1
/// commands at most 0 buildings" is not held up by a Vespene Geyser.
pub fn trigger_owner(u: &SimUnit) -> usize {
    if is_resource_type(u.type_id) {
        11
    } else {
        u.owner as usize
    }
}

impl World {
    /// Directed alliance status from `from` toward `to` (`0` enemy, `1`
    /// ally, `2` allied victory).  Self-alliance is always `2`.
    pub fn alliance(&self, from: u8, to: u8) -> u8 {
        if from == to {
            return 2;
        }
        if (from as usize) < 12 && (to as usize) < 12 {
            self.alliances[from as usize][to as usize]
        } else {
            0
        }
    }

    /// Set directed alliance status from `from` toward `to` (`0` enemy, `1`
    /// ally, `2` allied victory).
    pub fn set_alliance(&mut self, from: u8, to: u8, status: u8) {
        if from != to && (from as usize) < 12 && (to as usize) < 12 {
            self.alliances[from as usize][to as usize] = status.min(2);
        }
    }

    /// Populate `alliances` symmetrically from lobby `Player::team` and
    /// `Player::allied_victory` for multiplayer/lobby setups.
    pub fn sync_alliances_from_teams(&mut self) {
        self.alliances = std::array::from_fn(|a| {
            std::array::from_fn(|b| {
                if a == b {
                    2
                } else if let (Some(pa), Some(pb)) = (self.players.get(a), self.players.get(b))
                    && pa.team == pb.team
                {
                    if pa.allied_victory { 2 } else { 1 }
                } else {
                    0
                }
            })
        });
    }

    /// Retail use-map-settings alliances: computer players with a start
    /// location are allied with each other whatever their force (a
    /// trigger has to make them enemies), and the members of a force with
    /// the "allies" property (`FORC` flag 2) are allied pairwise without
    /// transitive propagation.  Every other pair starts as enemies.
    pub(super) fn apply_ums_alliances(&mut self, scenario: &crate::map::Scenario) {
        let n = self.players.len().min(8);
        self.alliances =
            std::array::from_fn(|a| std::array::from_fn(|b| if a == b { 2 } else { 0 }));
        let occupied = |p: usize| matches!(scenario.owners.get(p), Some(5 | 6));
        let computers: Vec<usize> = (0..n)
            .filter(|&p| {
                scenario.owners.get(p) == Some(&5) && scenario.start_location_of(p as u8).is_some()
            })
            .collect();
        for &a in &computers {
            for &b in &computers {
                if a != b {
                    self.set_alliance(a as u8, b as u8, 1);
                }
            }
        }
        for f in 0..4 {
            if scenario.force_flags[f] & 2 == 0 {
                continue;
            }
            let status = if scenario.force_flags[f] & 4 != 0 {
                2
            } else {
                1
            };
            let members: Vec<usize> = (0..n)
                .filter(|&p| occupied(p) && scenario.forces[p] as usize == f)
                .collect();
            for &a in &members {
                if status == 2 {
                    self.players[a].allied_victory = true;
                }
                for &b in &members {
                    if a != b {
                        self.set_alliance(a as u8, b as u8, status);
                    }
                }
            }
        }
    }
}
