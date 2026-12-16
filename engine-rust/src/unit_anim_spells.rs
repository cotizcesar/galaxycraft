//! Protoss and Terran/Zerg spell-cue dispatch and status overlays for [`super::WorldAnimator`].

use super::*;

pub(super) fn spell_cue_effect(
    data: &GameData,
    rng: &mut u32,
    kind: crate::sim::SpellCueKind,
    type_id: u16,
) -> (Option<u16>, Option<u16>) {
    use crate::sim::SpellCueKind as K;
    let slot = size_slot(data, type_id);
    match kind {
        K::Stim => {
            *rng = rng.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            (None, Some(STIM_SOUNDS[(*rng >> 16) as usize % 2]))
        }
        K::LockdownHit => (None, None),
        K::Restoration => (Some(RESTORATION_IMAGE + slot), Some(RESTORATION_SOUND)),
        K::OpticalFlareCast => (None, Some(OPTICAL_FLARE_CAST_SOUND)),
        K::OpticalFlareHit => (
            Some(OPTICAL_FLARE_HIT_IMAGE + slot),
            Some(OPTICAL_FLARE_HIT_SOUND),
        ),
        K::ShieldHit => (Some(424), None),
        K::RechargeShields => (Some(368 + slot), None),
        K::StasisHit => (Some(365 + slot), None),
        K::MaelstromHit => (Some(998), None),
        K::FeedbackHit => (Some(979 + slot), None),
        K::MindControlHit => (Some(545), None),
        K::RecallWarp => (Some(391), None),
        K::HallucinationCast => (Some(973 + slot), None),
    }
}

pub(super) fn collect_status_overlays(
    world: &World,
    data: &GameData,
    wanted: &mut Vec<(u32, u16)>,
) {
    for (i, u) in world.units.iter().enumerate().filter(|(_, u)| u.alive) {
        let slot = size_slot(data, u.type_id);
        if u.status.lockdown_ticks > 0 {
            wanted.push((u.id, LOCKDOWN_FIELD_IMAGE + slot));
        }
        if u.status.matrix_ticks > 0 {
            wanted.push((u.id, MATRIX_FRONT_IMAGE + slot));
            wanted.push((u.id, MATRIX_BACK_IMAGE + slot));
        }
        if u.status.irradiate_ticks > 0 {
            wanted.push((u.id, IRRADIATE_IMAGE + slot));
        }
        if u.status.ensnare_ticks > 0 {
            wanted.push((u.id, ENSNARE_OVERLAY_IMAGE + slot));
        }
        if u.status.plague_ticks > 0 {
            wanted.push((u.id, PLAGUE_OVERLAY_IMAGE + slot));
        }
        if u.status.stasis_ticks > 0 {
            wanted.push((u.id, 365 + slot));
        }
        if u.status.maelstrom_ticks > 0 {
            wanted.push((u.id, 998));
        }
        if u.status.disruption_ticks > 0 && !world.is_air_unit(i) {
            wanted.push((u.id, 951));
        }
        if u.status.acid_spores > 0 {
            let stack = (u.status.acid_spores as u16 / 2).min(3);
            wanted.push((u.id, ACID_SPORES_OVERLAY_IMAGE + 4 * slot + stack));
        }
        if world.medic_is_healing(i)
            && let Some(p) = u.target.and_then(|t| world.unit(t))
        {
            let key = (p.id, HEAL_IMAGE + size_slot(data, p.type_id));
            if !wanted.contains(&key) {
                wanted.push(key);
            }
        }
    }
}
