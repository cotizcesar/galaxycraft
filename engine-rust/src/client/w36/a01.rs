#![allow(unused_imports)]
use super::super::*;

// ===========================================================================
// Merged from src/wave36/agent01.rs
// ===========================================================================
// Wave 36 translation batch 01 (staging).
//
// Window: queue: 9 addresses, module `client.rs`.
// Translated: `0x00563060`, `0x0057ca80`, `0x0058e260`, `0x0061fe50`,
// `0x006495e0`, `0x0064a020`, `0x007a4a70`, `0x007a4bb0`, `0x007a51a0`.

const W36A01_QUEUE_EMPTY: u16 = 0xe4;
const W36A01_GUARD_INIT_A: u32 = 0xea28_f948;
const W36A01_GUARD_INIT_B: u32 = 0xca6e_b03f;
const W36A01_AUSR_ARG_A: u32 = 0x5afe_3896;
const W36A01_AUSR_ARG_B: u32 = 0xd60c_d11d;

/// `0x00563060`: checks whether the primary mode word (`DAT_00f02d24 ^ 30ce292d`)
/// is `0` and `FUN_0064b2d0(0x11)` holds, forwarding `1` or `0` to `FUN_005658d0`.
pub fn w36a01_sync_skin_route_flag(
    mode_word: i32,
    skin_gate: impl FnOnce(u16) -> bool,
    apply: impl FnOnce(u32),
) {
    let flag = u32::from(mode_word == 0 && skin_gate(0x11));
    apply(flag);
}

/// `0x0057ca80`: decodes a sprite's obfuscated `+0x18` y-coordinate dword via
/// `FUN_004a97c0`, converts pixel `y` to a tile row (`floor_div_32(y)`), and
/// clamps it to `0..map_height_tiles` (returning `map_height_tiles.wrapping_sub(1)`
/// when `row >= map_height_tiles`).
pub fn w36a01_sprite_tile_row(
    pos_y_word: u32,
    map_height_tiles: u16,
    guard: impl FnOnce(&mut u32, &mut u32),
) -> i32 {
    let mut g_a = W36A01_GUARD_INIT_A;
    let mut g_b = W36A01_GUARD_INIT_B;
    guard(&mut g_a, &mut g_b);
    let y = ((pos_y_word as u16) ^ (g_a as u16)) as i16 as i32;
    let row = (((y >> 31) & 0x1f).wrapping_add(y)) >> 5;
    if row < 0 {
        return 0;
    }
    let limit = i32::from(map_height_tiles);
    if row < limit {
        row
    } else {
        u32::from(map_height_tiles).wrapping_sub(1) as i32
    }
}

/// `0x0058e260`: cancels queued build-ring slot `slot` (`0..5`, empty sentinel
/// `0xe4`) on a building unit (`+0x98` ring, `+0xa4` start index, `+0x4c` owner,
/// `+0xec` active build pointer).
///
/// If `slot == 0 && active_build_nonzero`, invokes `cancel_active` (`FUN_0058ca90`);
/// otherwise, when `(unit_flags & 1) == 0`, invokes `refund_unit(owner, unit_id)`
/// (`FUN_0067ce30`).  Shifts subsequent non-empty slots forward while copying
/// card slots (`FUN_00637b40`), marks the trailing slot `0xe4`, and returns
/// `true`.  The non-gameplay `rdtsc` anti-tamper guard is omitted.
#[allow(clippy::too_many_arguments)]
pub fn w36a01_cancel_build_queue_slot(
    ring: &mut [u16; 5],
    start: u8,
    owner: u8,
    active_build_nonzero: bool,
    slot: u32,
    unit_flags: impl FnOnce(u16) -> u32,
    cancel_active: impl FnOnce(),
    refund_unit: impl FnOnce(u8, u16),
    mut copy_card_slot: impl FnMut(usize, usize),
) -> bool {
    if slot >= 5 {
        return false;
    }
    let start_idx = (usize::from(start) + slot as usize) % 5;
    let unit_id = ring[start_idx];
    if unit_id == W36A01_QUEUE_EMPTY {
        return false;
    }

    if slot == 0 && active_build_nonzero {
        cancel_active();
    } else if (unit_flags(unit_id) & 1) == 0 {
        refund_unit(owner, unit_id);
    }

    let mut remaining = 4 - slot;
    let mut cur = start_idx;
    while remaining != 0 {
        remaining -= 1;
        if ring[cur] == W36A01_QUEUE_EMPTY {
            break;
        }
        let next = (cur + 1) % 5;
        ring[cur] = ring[next];
        copy_card_slot(cur, next);
        cur = next;
    }
    ring[cur] = W36A01_QUEUE_EMPTY;
    true
}

/// `0x0061fe50`: filters a list of candidate locale ids (`u32`), keeping each
/// id that passes availability (`FUN_00539700` override or `id != 0` with
/// `"rez/gluAll.json"` via `FUN_0054b610`) and, when `only_entitled` is true,
/// is either reserved (`!FUN_0061f820(id)`), permitted by the `"AUSR"` subsystem
/// (`0x5afe_3896`, `0xd60c_d11d`), or unlocked by `access_level > 2`.
pub fn w36a01_filter_locales(
    candidates: &[u32],
    only_entitled: bool,
    access_level: i32,
    mut has_override: impl FnMut() -> bool,
    mut has_rez_glu_all: impl FnMut(u32) -> bool,
    mut not_reserved: impl FnMut(u32) -> bool,
    mut has_ausr_entitlement: impl FnMut(u32, u32) -> bool,
) -> Vec<u32> {
    let mut out = Vec::new();
    for &id in candidates {
        let available = has_override() || (id != 0 && has_rez_glu_all(id));
        if !available {
            continue;
        }
        let entitled = !not_reserved(id)
            || has_ausr_entitlement(W36A01_AUSR_ARG_A, W36A01_AUSR_ARG_B)
            || access_level > 2;
        if !only_entitled || entitled {
            out.push(id);
        }
    }
    out
}

/// `0x006495e0`: recomputes the cached byte for `skin_id` (`DAT_00fc9e04`) via
/// `FUN_00648200` (`w11a01_skin_lookup`).  When `skin_id != 0`, the cached byte
/// is nonzero, `forced_carbot` (`FUN_0064a9c0`) is false, and
/// `access_level < i32::from(tier) + 2`, calls `apply_skin(skin_id)`
/// (`FUN_0064b510`).  Returns `Ok(true)` if `apply_skin` ran.
#[allow(clippy::too_many_arguments)]
pub fn w36a01_refresh_skin_and_fallback(
    buckets: &[Option<usize>],
    nodes: &mut [crate::client::W11a01SkinNode],
    skin_id: u16,
    tier: u8,
    access_level: i32,
    value_of: impl FnOnce(u16) -> u8,
    forced_carbot: impl FnOnce() -> bool,
    apply_skin: impl FnOnce(u16),
) -> Result<bool, crate::client::W11a01SkinFault> {
    if skin_id == 0 {
        return Ok(false);
    }
    let value = value_of(skin_id);
    let hit = crate::client::w11a01_skin_lookup(buckets, nodes, skin_id)?;
    nodes[hit.node].value = value;
    let check = crate::client::w11a01_skin_lookup(buckets, nodes, skin_id)?;
    if check.value != 0 && !forced_carbot() && access_level < i32::from(tier) + 2 {
        apply_skin(skin_id);
        return Ok(true);
    }
    Ok(false)
}

/// Saved toggle state persisted across calls to [`w36a01_sync_skin_override`]
/// (`DAT_00fc9e68` and `DAT_00fc9e69` in `0x0064a020`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct W36a01SkinOverrideState {
    pub saved_value: u8,
    pub active: bool,
}

/// `0x0064a020`: suspends or restores the skin toggle (`FUN_007af730`,
/// `FUN_007af750`, `FUN_007af760`) based on `primary_flag_0x61`,
/// `settings_enabled` (`FUN_0064bd50` `+4`), `memo_lookup(primary_id_0x24)`
/// (`FUN_0064ae80`), and `mode_word` (`DAT_00f02d24 ^ 30ce292d`).
#[allow(clippy::too_many_arguments)]
pub fn w36a01_sync_skin_override(
    state: &mut W36a01SkinOverrideState,
    primary_flag_0x61: bool,
    primary_id_0x24: u16,
    mode_word: i32,
    mut settings_enabled: impl FnMut() -> bool,
    memo_lookup: impl FnOnce(u16, u8) -> bool,
    read_current: impl FnOnce() -> u8,
    mut set_gate: impl FnMut(bool),
    mut apply_setting: impl FnMut(u8),
) {
    if primary_flag_0x61 && settings_enabled() && memo_lookup(primary_id_0x24, 0) && mode_word == 1
    {
        state.saved_value = read_current();
        if !state.active {
            state.active = true;
        }
        apply_setting(0);
        set_gate(false);
        return;
    }

    let enabled = settings_enabled();
    set_gate(!enabled || !primary_flag_0x61);
    if state.active {
        apply_setting(state.saved_value);
    }
    state.active = false;
}

fn w36a01_initial_utf_status(state: u32) -> u32 {
    if (state & 0x0c00_0000) == 0 {
        if (state & 0x0300_0000) != 0 { 2 } else { 0 }
    } else {
        1
    }
}

fn w36a01_step_utf_prefix(state: &mut u32) -> u32 {
    let bit31 = if (*state & 0x0c00_0000) == 0 {
        0x8000_0000
    } else {
        0
    };
    let next = bit31 | (*state & 0x7fff_ffff);
    *state = next;
    next
}

/// Validates one UTF-32 code point (`FUN_00c68220`): returns `0` and writes
/// `*out = cp` when valid (`< 0x11_0000`, non-surrogate, `(cp & 0xfffe) !=
/// 0xfffe`, outside `0xfdd0..=0xfdef`), otherwise returns `3`.
fn w36a01_validate_utf32_scalar(cp: u32, out: &mut u32) -> u32 {
    if cp < 0x11_0000
        && (cp > 0xffff || (cp & 0xf800) != 0xd800)
        && (cp & 0xfffe) != 0xfffe
        && !(0xfdd0..=0xfdef).contains(&cp)
    {
        *out = cp;
        0
    } else {
        3
    }
}

fn w36a01_flush_utf32_count(
    src_pos: &mut usize,
    count: &mut usize,
    state: &mut u32,
    flags: u32,
) -> u32 {
    let saved = *state;
    *state = saved & 0x3fff_ffff;
    let mut rep_pos = 0usize;
    let rc = w36a01_utf32_count(&[0xfffd], &mut rep_pos, count, state, flags);
    if rc == 0 {
        if (saved as i32) < 0 {
            *src_pos += 1;
        }
        0
    } else {
        if rc != 3 {
            *state = (saved & 0x8000_0000) | (*state & 0x3fff_ffff) | 0x4000_0000;
        }
        rc
    }
}

fn w36a01_flush_utf32_write(
    src_pos: &mut usize,
    dst: &mut [u32],
    dst_pos: &mut usize,
    state: &mut u32,
    flags: u32,
) -> u32 {
    let saved = *state;
    *state = saved & 0x3fff_ffff;
    let mut rep_pos = 0usize;
    let rc = w36a01_utf32_copy(&[0xfffd], &mut rep_pos, dst, dst_pos, state, flags);
    if rc == 0 {
        if (saved as i32) < 0 {
            *src_pos += 1;
        }
        0
    } else {
        if rc != 3 {
            *state = (saved & 0x8000_0000) | (*state & 0x3fff_ffff) | 0x4000_0000;
        }
        rc
    }
}

/// `0x007a4a70`: counts valid UTF-32 scalars in `src[*src_pos..]`, flushing any
/// pending `U+FFFD` (`FUN_007a5220`) when bit `0x4000_0000` is set in `state`.
/// Invalid code points return `3` when `(flags & 1) == 0`, or emit `U+FFFD`
/// into `count` when `(flags & 1) != 0`.
pub fn w36a01_utf32_count(
    src: &[u32],
    src_pos: &mut usize,
    count: &mut usize,
    state: &mut u32,
    flags: u32,
) -> u32 {
    let mut status = w36a01_initial_utf_status(*state);
    if ((*state & 0x4000_0000) != 0 && {
        status = w36a01_flush_utf32_count(src_pos, count, state, flags);
        status != 0
    }) || *src_pos >= src.len()
    {
        return status;
    }

    loop {
        w36a01_step_utf_prefix(state);
        let mut cp = 0u32;
        let step = w36a01_validate_utf32_scalar(src[*src_pos], &mut cp);
        status = if step == 3 {
            if (flags & 1) == 0 {
                return 3;
            }
            let saved = *state;
            *state = saved & 0x3fff_ffff;
            let mut rep_pos = 0usize;
            let rep = w36a01_utf32_count(&[0xfffd], &mut rep_pos, count, state, flags);
            if rep != 0 {
                if rep != 3 {
                    *state = (saved & 0x8000_0000) | (*state & 0x3fff_ffff) | 0x4000_0000;
                }
                return rep;
            }
            if (saved as i32) < 0 {
                *src_pos += 1;
            }
            0
        } else {
            if step != 1 {
                *count += 1;
            }
            if step != 2 {
                *src_pos += 1;
            }
            step
        };
        if *src_pos >= src.len() {
            return status;
        }
    }
}

/// `0x007a4bb0`: validates and copies UTF-32 scalars from `src[*src_pos..]`
/// into `dst[*dst_pos..]`, flushing any pending `U+FFFD` (`FUN_007a52a0`) when
/// bit `0x4000_0000` is set in `state`.  Returns `0` on completion, `2` if
/// `dst` is full, or `3` on an invalid scalar when `(flags & 1) == 0`.
pub fn w36a01_utf32_copy(
    src: &[u32],
    src_pos: &mut usize,
    dst: &mut [u32],
    dst_pos: &mut usize,
    state: &mut u32,
    flags: u32,
) -> u32 {
    let mut status = w36a01_initial_utf_status(*state);
    if ((*state & 0x4000_0000) != 0 && {
        status = w36a01_flush_utf32_write(src_pos, dst, dst_pos, state, flags);
        status != 0
    }) || *src_pos >= src.len()
    {
        return status;
    }

    loop {
        let prev = w36a01_step_utf_prefix(state);
        let mut cp = 0u32;
        let step = w36a01_validate_utf32_scalar(src[*src_pos], &mut cp);
        status = if step == 3 {
            if (flags & 1) == 0 {
                return 3;
            }
            let lead = *state >> 31;
            *state &= 0x3fff_ffff;
            let mut rep_pos = 0usize;
            let rep = w36a01_utf32_copy(&[0xfffd], &mut rep_pos, dst, dst_pos, state, flags);
            if rep != 0 {
                if rep != 3 {
                    *state = (lead << 31) | (*state & 0x3fff_ffff) | 0x4000_0000;
                }
                return rep;
            }
            if (lead as u8) != 0 {
                *src_pos += 1;
            }
            0
        } else {
            if step != 1 {
                if *dst_pos >= dst.len() {
                    *state = prev;
                    return 2;
                }
                dst[*dst_pos] = cp;
                *dst_pos += 1;
            }
            if step != 2 {
                *src_pos += 1;
            }
            step
        };
        if *src_pos >= src.len() {
            return status;
        }
    }
}

/// `0x007a51a0`: flushes a pending `U+FFFD` replacement code point into
/// `dst[*dst_pos..]` for a byte-addressed UTF-8 source (`*src_pos += 1` when
/// bit 31 was set in `*state`), preserving bit `0x4000_0000` if `dst` is full.
pub fn w36a01_utf8_flush_replacement(
    src_pos: &mut usize,
    dst: &mut [u32],
    dst_pos: &mut usize,
    state: &mut u32,
    flags: u32,
) -> u32 {
    let saved = *state;
    *state = saved & 0x3fff_ffff;
    let mut rep_pos = 0usize;
    let rc = w36a01_utf32_copy(&[0xfffd], &mut rep_pos, dst, dst_pos, state, flags);
    if rc == 0 {
        if (saved as i32) < 0 {
            *src_pos += 1;
        }
        0
    } else {
        if rc != 3 {
            *state = (saved & 0x8000_0000) | (*state & 0x3fff_ffff) | 0x4000_0000;
        }
        rc
    }
}

#[cfg(test)]
mod tests_wave36_agent01 {
    use super::*;

    #[test]
    fn sync_skin_route_flag_cases() {
        let mut applied = Vec::new();
        w36a01_sync_skin_route_flag(0, |k| k == 0x11, |v| applied.push(v));
        w36a01_sync_skin_route_flag(0, |_| false, |v| applied.push(v));
        w36a01_sync_skin_route_flag(1, |_| panic!("must short-circuit"), |v| applied.push(v));
        assert_eq!(applied, vec![1, 0, 0]);
    }

    #[test]
    fn sprite_tile_row_decodes_and_clamps() {
        let guard = |a: &mut u32, b: &mut u32| {
            *a = 0x1234_5678;
            *b = 0xabcd_0001;
        };
        // y = -32 (0xffe0) -> floor_div_32 = -1 -> clamped to 0
        let neg_y = u32::from((-32i16 as u16) ^ 0x5678u16);
        assert_eq!(w36a01_sprite_tile_row(neg_y, 128, guard), 0);
        // y = 65 -> row 2
        let mid_y = u32::from(65u16 ^ 0x5678u16);
        assert_eq!(w36a01_sprite_tile_row(mid_y, 128, guard), 2);
        // y = 16000 -> row 500 -> clamped to 127
        let high_y = u32::from(16000u16 ^ 0x5678u16);
        assert_eq!(w36a01_sprite_tile_row(high_y, 128, guard), 127);
    }

    #[test]
    fn cancel_build_queue_slot_shifts_ring_and_refunds() {
        let mut ring = [10, 20, 30, 0xe4, 0xe4];
        let mut refunds = Vec::new();
        let mut card_copies = Vec::new();
        let mut cancelled_active = false;

        // Invalid slot or empty slot -> false
        assert!(!w36a01_cancel_build_queue_slot(
            &mut ring,
            1,
            2,
            false,
            5,
            |_| 0,
            || {},
            |_, _| {},
            |_, _| {},
        ));
        assert!(!w36a01_cancel_build_queue_slot(
            &mut ring,
            0,
            2,
            false,
            3,
            |_| 0,
            || {},
            |_, _| {},
            |_, _| {},
        ));

        // Cancel middle slot 1 (index (3 + 1) % 5 = 4 -> value 20 with start=3)
        let mut ring2 = [20, 30, 0xe4, 10, 15]; // logical order from start=3: [10, 15, 20, 30, e4]
        assert!(w36a01_cancel_build_queue_slot(
            &mut ring2,
            3,
            4,
            true,
            1,
            |_| 0,
            || cancelled_active = true,
            |p, u| refunds.push((p, u)),
            |d, s| card_copies.push((d, s)),
        ));
        assert!(!cancelled_active);
        assert_eq!(refunds, vec![(4, 15)]);
        assert_eq!(card_copies, vec![(4, 0), (0, 1), (1, 2)]);
        assert_eq!(ring2, [30, 0xe4, 0xe4, 10, 20]);

        // Cancel slot 0 with active_build_nonzero=true calls cancel_active instead of refund
        let mut ring3 = [10, 0xe4, 0xe4, 0xe4, 0xe4];
        refunds.clear();
        assert!(w36a01_cancel_build_queue_slot(
            &mut ring3,
            0,
            1,
            true,
            0,
            |_| 0,
            || cancelled_active = true,
            |p, u| refunds.push((p, u)),
            |_, _| {},
        ));
        assert!(cancelled_active);
        assert!(refunds.is_empty());
        assert_eq!(ring3, [0xe4, 0xe4, 0xe4, 0xe4, 0xe4]);
    }

    #[test]
    fn filter_locales_checks_availability_and_entitlement() {
        let input = [0, 1, 2, 3, 4];
        let kept = w36a01_filter_locales(
            &input,
            true,
            2,
            || false,
            |id| id != 4,
            |id| id != 1, // id 1 is reserved -> always entitled
            |a, b| {
                assert_eq!((a, b), (W36A01_AUSR_ARG_A, W36A01_AUSR_ARG_B));
                false
            },
        );
        // 0 fails id != 0; 2 fails entitlement (reserved=false, ausr=false, access<=2); 4 fails gluAll
        assert_eq!(kept, vec![1]);

        let kept_all = w36a01_filter_locales(
            &input,
            false,
            0,
            || false,
            |id| id != 4,
            |_| true,
            |_, _| false,
        );
        assert_eq!(kept_all, vec![1, 2, 3]);
    }

    #[test]
    fn refresh_skin_and_fallback_matches_gate() {
        use crate::client::{W11a01SkinFault, W11a01SkinNode};
        let buckets = [Some(0)];
        let mut nodes = [W11a01SkinNode {
            next: None,
            key: 0x11,
            value: 0,
        }];
        let mut applied = None;
        // skin_id == 0 -> Ok(false)
        assert_eq!(
            w36a01_refresh_skin_and_fallback(
                &buckets,
                &mut nodes,
                0,
                1,
                0,
                |_| 1,
                || false,
                |id| applied = Some(id),
            ),
            Ok(false)
        );
        // access_level 2 < 1 + 2 -> applies fallback
        assert_eq!(
            w36a01_refresh_skin_and_fallback(
                &buckets,
                &mut nodes,
                0x11,
                1,
                2,
                |_| 7,
                || false,
                |id| applied = Some(id),
            ),
            Ok(true)
        );
        assert_eq!(nodes[0].value, 7);
        assert_eq!(applied, Some(0x11));

        // access_level 3 >= 1 + 2 -> no fallback
        applied = None;
        assert_eq!(
            w36a01_refresh_skin_and_fallback(
                &buckets,
                &mut nodes,
                0x11,
                1,
                3,
                |_| 7,
                || false,
                |id| applied = Some(id),
            ),
            Ok(false)
        );
        assert_eq!(applied, None);

        // missing key propagates NotFound
        assert_eq!(
            w36a01_refresh_skin_and_fallback(
                &buckets,
                &mut nodes,
                0x99,
                1,
                0,
                |_| 1,
                || false,
                |_| {},
            ),
            Err(W11a01SkinFault::NotFound)
        );
    }

    #[test]
    fn sync_skin_override_suspends_and_restores() {
        let mut state = W36a01SkinOverrideState::default();
        let mut gates = Vec::new();
        let mut applied = Vec::new();

        // Suspend active state
        w36a01_sync_skin_override(
            &mut state,
            true,
            0x11,
            1,
            || true,
            |id, arg| id == 0x11 && arg == 0,
            || 5,
            |g| gates.push(g),
            |v| applied.push(v),
        );
        assert_eq!(
            state,
            W36a01SkinOverrideState {
                saved_value: 5,
                active: true,
            }
        );
        assert_eq!(gates, vec![false]);
        assert_eq!(applied, vec![0]);

        // Leave mode_word == 1 -> restores saved_value = 5 and sets gate
        gates.clear();
        applied.clear();
        w36a01_sync_skin_override(
            &mut state,
            true,
            0x11,
            0,
            || true,
            |_, _| true,
            || unreachable!(),
            |g| gates.push(g),
            |v| applied.push(v),
        );
        assert!(!state.active);
        assert_eq!(gates, vec![false]);
        assert_eq!(applied, vec![5]);
    }

    #[test]
    fn utf32_count_copy_and_flush_replacement() {
        // Strict count rejects lone surrogate 0xd800
        let src = [0x41, 0xd800, 0x42];
        let mut src_pos = 0;
        let mut count = 0;
        let mut state = 0;
        assert_eq!(
            w36a01_utf32_count(&src, &mut src_pos, &mut count, &mut state, 0),
            3
        );
        assert_eq!((src_pos, count), (1, 1));

        // Permissive count replaces invalid scalar with U+FFFD
        src_pos = 0;
        count = 0;
        state = 0;
        assert_eq!(
            w36a01_utf32_count(&src, &mut src_pos, &mut count, &mut state, 1),
            0
        );
        assert_eq!((src_pos, count), (3, 3));

        // Copy into 1-element dst fills, pends U+FFFD, then flushes into next dst
        let mut dst1 = [0u32; 1];
        let mut dst_pos = 0;
        src_pos = 0;
        state = 0;
        assert_eq!(
            w36a01_utf32_copy(&src, &mut src_pos, &mut dst1, &mut dst_pos, &mut state, 1),
            2
        );
        assert_eq!(dst1, [0x41]);
        assert_eq!(src_pos, 1);
        assert_ne!(state & 0x4000_0000, 0);

        let mut dst2 = [0u32; 4];
        dst_pos = 0;
        assert_eq!(
            w36a01_utf32_copy(&src, &mut src_pos, &mut dst2, &mut dst_pos, &mut state, 1),
            0
        );
        assert_eq!(dst2[..dst_pos], [0xfffd, 0x42]);
        assert_eq!(src_pos, 3);

        // 0x007a51a0 advances byte src_pos by 1 when bit 31 was set
        let mut utf8_pos = 4usize;
        let mut utf8_state = 0xc000_0000u32;
        let mut dst3 = [0u32; 1];
        dst_pos = 0;
        assert_eq!(
            w36a01_utf8_flush_replacement(
                &mut utf8_pos,
                &mut dst3,
                &mut dst_pos,
                &mut utf8_state,
                1
            ),
            0
        );
        assert_eq!(dst3, [0xfffd]);
        assert_eq!(utf8_pos, 5);
        assert_eq!(utf8_state & 0x4000_0000, 0);
    }
}
