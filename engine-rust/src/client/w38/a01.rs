#![allow(unused_imports)]
use super::super::*;

// ===========================================================================
// Merged from src/wave38/agent01.rs
// ===========================================================================
// Wave 38 translation batch 01 (staging).
//
// Window: queue: 9 addresses, module `client.rs`.
//
// Translated: `0x007a5020`, `0x007a50a0`, `0x008afaf0`, `0x0095de30`,
// `0x00a8de20`, `0x00aeb890`, `0x00c66410`, `0x00c66530`.
// Skipped: `FUN_00571000` (depends on obfuscated/unrecovered callees
// `func_00570780`, `FUN_005716b0`, and truncated `FUN_00570d20` /
// `FUN_00537ef0` with incomplete ECX/argument recovery).

fn w38a01_finish_utf32_to_utf16_flush(
    saved: u32,
    src_pos: &mut usize,
    state: &mut u32,
    rc: u32,
) -> u32 {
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

/// `0x007a5020`: flushes a pending `U+FFFD` replacement scalar into the UTF-16
/// counter (`FUN_007a44e0` / `crate::runtime::w37a03_utf32_to_utf16_count`).
///
/// Clears bits `0xc000_0000` of `*state` before invoking the count pass.  When
/// that pass succeeds (`0`), advances `*src_pos` by 1 scalar (`+4` bytes in
/// retail) if bit 31 of the saved state was set; if it fails with a status
/// other than `3`, restores bit 31 from the saved state and sets `0x4000_0000`.
pub fn w38a01_utf32_to_utf16_count_flush_replacement(
    src_pos: &mut usize,
    count: &mut usize,
    state: &mut u32,
    flags: u32,
) -> u32 {
    let saved = *state;
    *state = saved & 0x3fff_ffff;
    let mut rep_pos = 0usize;
    let rc =
        crate::runtime::w37a03_utf32_to_utf16_count(&[0xfffd], &mut rep_pos, count, state, flags);
    w38a01_finish_utf32_to_utf16_flush(saved, src_pos, state, rc)
}

/// `0x007a50a0`: flushes a pending `U+FFFD` replacement scalar into UTF-16
/// `dst` (`FUN_007a4620` / `crate::runtime::w37a03_utf32_to_utf16_copy`).
///
/// Clears bits `0xc000_0000` of `*state` before invoking the copy pass.  When
/// that pass succeeds (`0`), advances `*src_pos` by 1 scalar (`+4` bytes in
/// retail) if bit 31 of the saved state was set; if it fails with a status
/// other than `3`, restores bit 31 from the saved state and sets `0x4000_0000`.
pub fn w38a01_utf32_to_utf16_copy_flush_replacement(
    src_pos: &mut usize,
    dst: &mut [u16],
    dst_pos: &mut usize,
    state: &mut u32,
    flags: u32,
) -> u32 {
    let saved = *state;
    *state = saved & 0x3fff_ffff;
    let mut rep_pos = 0usize;
    let rc = crate::runtime::w37a03_utf32_to_utf16_copy(
        &[0xfffd],
        &mut rep_pos,
        dst,
        dst_pos,
        state,
        flags,
    );
    w38a01_finish_utf32_to_utf16_flush(saved, src_pos, state, rc)
}

/// `0x008afaf0`: checks whether the `i16` field at `+0x0e` equals `10` and
/// forwards `1` or `0` to `FUN_007af760` (`w37a01_publish_option_flag`).
pub fn w38a01_publish_option_from_tag_0e(tag_0e: i16, publish: impl FnOnce(u8)) {
    publish(u8::from(tag_0e == 10));
}

/// `0x0095de30`: peeks the byte at `buf.cursor` without advancing `cursor`
/// (`stbtt__buf_peek8`), returning `0` when `cursor` is out of bounds.
pub fn w38a01_buf_peek8(buf: &crate::client::W36a02Buf<'_>) -> u8 {
    let Ok(idx) = usize::try_from(buf.cursor) else {
        return 0;
    };
    buf.data.get(idx).copied().unwrap_or(0)
}

/// `0x00a8de20`: lazily caches the active graphics backend's `+0x60`
/// capabilities byte at `+0x08` into `*cached` (`0` = unset, `1` = enabled,
/// `2` = disabled) and returns `*cached == 1`.
pub fn w38a01_cached_backend_cap_8(cached: &mut u32, query_cap_8: impl FnOnce() -> u8) -> bool {
    if *cached == 0 {
        *cached = u32::from(query_cap_8() == 0) + 1;
    }
    *cached == 1
}

/// `0x00aeb890`: guards `FUN_00b0b850` (`w37a04_stream_remaining_in_record`):
/// when `field_1c == 0 && field_34 != 0 && field_30 == 1`, computes and
/// returns `Some((rem_a, rem_b))`; otherwise returns `None`.
pub fn w38a01_try_stream_remaining_in_record(
    field_1c: i32,
    field_30: i32,
    field_34: i32,
    recs: &[[u32; 7]],
    state: &mut crate::runtime::W36a04StreamCursorState,
) -> Option<(u64, u64)> {
    if field_1c == 0 && field_34 != 0 && field_30 == 1 {
        Some(crate::runtime::w37a04_stream_remaining_in_record(
            recs, state,
        ))
    } else {
        None
    }
}

/// `0x00c66410`: acquires the current thread handle (`24c0386`) and applies
/// `affinity_mask` via `set_thread_affinity` (`24e0a2e`).
pub fn w38a01_set_current_thread_affinity<H>(
    affinity_mask: u32,
    get_current_thread: impl FnOnce() -> H,
    set_thread_affinity: impl FnOnce(H, u32),
) {
    let handle = get_current_thread();
    set_thread_affinity(handle, affinity_mask);
}

/// `0x00c66530`: sets the current thread's priority (`24c0386` / `24f0596`).
///
/// When `priority_index == 0`, re-applies the thread's existing priority
/// queried via `get_thread_priority` (`251049e`); otherwise indexes
/// `priority_table` (`DAT_00e430f4` indexed by `priority_index`) and returns
/// the applied priority, or `None` if `priority_index` is out of range.
pub fn w38a01_set_current_thread_priority<H>(
    priority_index: i32,
    priority_table: &[i32],
    mut get_current_thread: impl FnMut() -> H,
    get_thread_priority: impl FnOnce(H) -> i32,
    set_thread_priority: impl FnOnce(H, i32),
) -> Option<i32> {
    let target = get_current_thread();
    let priority = if priority_index == 0 {
        let cur = get_current_thread();
        get_thread_priority(cur)
    } else {
        let idx = usize::try_from(priority_index).ok()?;
        *priority_table.get(idx)?
    };
    set_thread_priority(target, priority);
    Some(priority)
}

#[cfg(test)]
mod tests_wave38_agent01 {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn utf32_to_utf16_flush_replacement_helpers() {
        let mut src_pos = 3usize;
        let mut count = 1usize;
        let mut state = 0xc000_0000u32;
        assert_eq!(
            w38a01_utf32_to_utf16_count_flush_replacement(&mut src_pos, &mut count, &mut state, 0),
            0
        );
        assert_eq!(src_pos, 4);
        assert_eq!(count, 2);

        let mut src_pos_no_adv = 3usize;
        let mut count2 = 0usize;
        let mut state2 = 0x4000_0000u32;
        assert_eq!(
            w38a01_utf32_to_utf16_count_flush_replacement(
                &mut src_pos_no_adv,
                &mut count2,
                &mut state2,
                0
            ),
            0
        );
        assert_eq!(src_pos_no_adv, 3);
        assert_eq!(count2, 1);

        let mut copy_src = 2usize;
        let mut dst = [0u16; 1];
        let mut dst_pos = 0usize;
        let mut state3 = 0xc000_0000u32;
        assert_eq!(
            w38a01_utf32_to_utf16_copy_flush_replacement(
                &mut copy_src,
                &mut dst,
                &mut dst_pos,
                &mut state3,
                0
            ),
            0
        );
        assert_eq!(copy_src, 3);
        assert_eq!(dst, [0xfffd]);
        assert_eq!(dst_pos, 1);

        // Full destination returns 2 and re-arms bit 0x4000_0000 while keeping bit 31.
        let mut full_src = 5usize;
        let mut full_dst = [0u16; 0];
        let mut full_dst_pos = 0usize;
        let mut full_state = 0xc000_0000u32;
        assert_eq!(
            w38a01_utf32_to_utf16_copy_flush_replacement(
                &mut full_src,
                &mut full_dst,
                &mut full_dst_pos,
                &mut full_state,
                0
            ),
            2
        );
        assert_eq!(full_src, 5);
        assert_eq!(full_state & 0xc000_0000, 0xc000_0000);
    }

    #[test]
    fn publish_option_from_tag_0e_and_buf_peek8() {
        let mut out = Vec::new();
        w38a01_publish_option_from_tag_0e(10, |v| out.push(v));
        w38a01_publish_option_from_tag_0e(9, |v| out.push(v));
        assert_eq!(out, vec![1, 0]);

        let data = [0x41u8, 0x42];
        let mut buf = crate::client::W36a02Buf::new(&data);
        assert_eq!(w38a01_buf_peek8(&buf), 0x41);
        assert_eq!(buf.cursor, 0);
        buf.cursor = 2;
        assert_eq!(w38a01_buf_peek8(&buf), 0);
        buf.cursor = -1;
        assert_eq!(w38a01_buf_peek8(&buf), 0);
    }

    #[test]
    fn cached_backend_cap_8_caches_first_probe() {
        let mut cached = 0u32;
        assert!(w38a01_cached_backend_cap_8(&mut cached, || 1));
        assert_eq!(cached, 1);
        assert!(w38a01_cached_backend_cap_8(&mut cached, || unreachable!()));

        let mut cached_off = 0u32;
        assert!(!w38a01_cached_backend_cap_8(&mut cached_off, || 0));
        assert_eq!(cached_off, 2);
        assert!(!w38a01_cached_backend_cap_8(&mut cached_off, || {
            unreachable!()
        }));
    }

    #[test]
    fn try_stream_remaining_in_record_guards_and_delegates() {
        let recs = [[10u32, 20, 0, 0, 0, 0, 0]];
        let mut state = crate::runtime::W36a04StreamCursorState {
            target_a: 3,
            limit_b: 5,
            cursor_idx: 0,
            acc_a: 0,
            acc_b: 0,
        };
        assert_eq!(
            w38a01_try_stream_remaining_in_record(1, 1, 1, &recs, &mut state),
            None
        );
        assert_eq!(
            w38a01_try_stream_remaining_in_record(0, 1, 0, &recs, &mut state),
            None
        );
        assert_eq!(
            w38a01_try_stream_remaining_in_record(0, 2, 1, &recs, &mut state),
            None
        );
        assert_eq!(
            w38a01_try_stream_remaining_in_record(0, 1, 1, &recs, &mut state),
            Some((7, 15))
        );
    }

    #[test]
    fn thread_affinity_and_priority_dispatch() {
        let applied_aff = RefCell::new(None);
        w38a01_set_current_thread_affinity(
            0x0f,
            || 77u32,
            |h, mask| *applied_aff.borrow_mut() = Some((h, mask)),
        );
        assert_eq!(*applied_aff.borrow(), Some((77, 0x0f)));

        let table = [0i32, -15, -2, -1, 0, 1, 2, 15];
        let applied_prio = RefCell::new(Vec::new());
        assert_eq!(
            w38a01_set_current_thread_priority(
                0,
                &table,
                || 99u32,
                |h| {
                    assert_eq!(h, 99);
                    2
                },
                |h, p| applied_prio.borrow_mut().push((h, p)),
            ),
            Some(2)
        );
        assert_eq!(
            w38a01_set_current_thread_priority(
                3,
                &table,
                || 99u32,
                |_| unreachable!(),
                |h, p| applied_prio.borrow_mut().push((h, p)),
            ),
            Some(-1)
        );
        assert_eq!(
            w38a01_set_current_thread_priority(
                99,
                &table,
                || 99u32,
                |_| unreachable!(),
                |_, _| unreachable!(),
            ),
            None
        );
        assert_eq!(*applied_prio.borrow(), vec![(99, 2), (99, -1)]);
    }
}
