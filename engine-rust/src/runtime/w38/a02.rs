#![allow(unused_imports)]
use super::super::*;

// ===========================================================================
// Merged from src/wave38/agent02.rs
// ===========================================================================
// Wave 38 translation batch 02 (staging).
//
// Window: queue: 8 addresses, module `runtime.rs`.
// Translated: `0x00c12700`, `0x00c18b70`, `0x00c199e0`, `0x00c1cd50`,
// `0x00c1ee90`, `0x00c784c0`, `0x00c79900`, `0x00c9fe21`.

/// `0x00c12700`: atomically increments the shared 32-bit resource/view ID
/// counter (`DAT_00f48fe4`) and returns the new post-increment value.
pub fn w38a02_next_atomic_id(counter: &std::sync::atomic::AtomicI32) -> i32 {
    counter
        .fetch_add(1, std::sync::atomic::Ordering::SeqCst)
        .wrapping_add(1)
}

#[allow(clippy::too_many_arguments)]
fn w38a02_validate_and_dispatch_binding(
    ret_out: u32,
    rec: &[u8],
    extra: u32,
    want: u32,
    caps: &crate::runtime::W37a04DeviceCaps,
    query_desc: impl FnOnce(u32, &mut [u8; 20]),
    on_fail: impl FnOnce(),
    dispatch: impl FnOnce(u32, &[u8], u32),
) -> u32 {
    let handle = u32::from_le_bytes([rec[0], rec[1], rec[2], rec[3]]);
    let ok = if handle == 0 {
        crate::runtime::w37a04_validate_binding(rec, caps)
    } else {
        let mut desc = [0u8; 20];
        desc[4..8].copy_from_slice(&0x1007u32.to_le_bytes());
        query_desc(handle, &mut desc);
        crate::runtime::w37a04_validate_buffer_binding(rec, &desc, want, caps)
    };
    if !ok {
        on_fail();
        return ret_out;
    }
    dispatch(ret_out, rec, extra);
    ret_out
}

/// `0x00c18b70`: `pm_debug` wrapper that validates a 0x14-byte binding record
/// via `FUN_00c1f070` (when `rec[0..4] == 0`) or `FUN_00c1f110` with
/// `want = 0x200` after querying the 0x14-byte buffer descriptor (`flags`
/// seeded to `0x1007`), reports failure via `FUN_00c12670` and returns early if
/// invalid, or dispatches to inner vtable `+0xc`.
#[allow(clippy::too_many_arguments)]
pub fn w38a02_pm_validate_bind_200(
    ret_out: u32,
    rec: &[u8],
    extra: u32,
    caps: &crate::runtime::W37a04DeviceCaps,
    query_desc: impl FnOnce(u32, &mut [u8; 20]),
    on_fail: impl FnOnce(),
    dispatch: impl FnOnce(u32, &[u8], u32),
) -> u32 {
    w38a02_validate_and_dispatch_binding(
        ret_out, rec, extra, 0x200, caps, query_desc, on_fail, dispatch,
    )
}

/// `0x00c199e0`: `pm_debug` wrapper that validates a 0x14-byte binding record
/// via `FUN_00c1f070` (when `rec[0..4] == 0`) or `FUN_00c1f110` with
/// `want = 0x400` after querying the 0x14-byte buffer descriptor (`flags`
/// seeded to `0x1007`), reports failure via `FUN_00c12670` and returns early if
/// invalid, or dispatches to inner vtable `+0x10`.
#[allow(clippy::too_many_arguments)]
pub fn w38a02_pm_validate_bind_400(
    ret_out: u32,
    rec: &[u8],
    extra: u32,
    caps: &crate::runtime::W37a04DeviceCaps,
    query_desc: impl FnOnce(u32, &mut [u8; 20]),
    on_fail: impl FnOnce(),
    dispatch: impl FnOnce(u32, &[u8], u32),
) -> u32 {
    w38a02_validate_and_dispatch_binding(
        ret_out, rec, extra, 0x400, caps, query_desc, on_fail, dispatch,
    )
}

/// `0x00c1cd50`: `pm_debug::CmdList::SetIndexBuffer`.  When `validation_level > 1`,
/// queries format support (`9` for 16-bit when `kind == 0`, `0x17` for 32-bit
/// otherwise) and the 0x14-byte buffer descriptor (`flags` seeded to `0x1007`),
/// validates the sub-range via `FUN_00c21520` (reporting `"Validate Failed"` on
/// mismatch), and always forwards to the inner command list (`+0xec`).
#[allow(clippy::too_many_arguments)]
pub fn w38a02_pm_cmd_list_set_index_buffer(
    validation_level: u32,
    buf_handle: u32,
    size: u32,
    offset: u32,
    kind: u8,
    format_supported: impl FnOnce(u8, u32) -> bool,
    query_desc: impl FnOnce(u32, &mut [u8; 20]),
    on_validate_failed: impl FnOnce(&'static str, &'static str),
    inner_set_index_buffer: impl FnOnce(u32, u32, u32, u8),
) {
    if validation_level > 1 {
        let fmt = if kind == 0 { 9 } else { 0x17 };
        let enabled = format_supported(fmt, 0);
        let mut desc = [0u8; 20];
        desc[4..8].copy_from_slice(&0x1007u32.to_le_bytes());
        query_desc(buf_handle, &mut desc);
        let active = (desc[4] & 1) != 0;
        let capacity = u32::from_le_bytes([desc[12], desc[13], desc[14], desc[15]]);
        if !crate::runtime::w37a05_buffer_range_valid(active, capacity, size, offset, kind, enabled)
        {
            on_validate_failed("pm_debug::CmdList::SetIndexBuffer", "Validate Failed");
        }
    }
    inner_set_index_buffer(buf_handle, size, offset, kind);
}

/// `0x00c1ee90`: validates a draw-batch header (`flags` only using bits `0..=2`
/// and never both bits `1` and `2` simultaneously) and each `0x34`-byte draw
/// record in `records` via `FUN_00c1f380` against per-record buffer capacities
/// (`+0xc` of four `0x14`-byte descriptor arrays `caps2`..=`caps5`).
pub fn w38a02_validate_draw_batch(
    flags: u32,
    records: &[[u8; 0x34]],
    caps2: &[u32],
    caps3: &[u32],
    caps4: &[u32],
    caps5: &[u32],
) -> bool {
    let mut ok = (flags & 7) == flags && (flags & 6).count_ones() <= 1;
    for (i, rec) in records.iter().enumerate() {
        let (Some(&c2), Some(&c3), Some(&c4), Some(&c5)) =
            (caps2.get(i), caps3.get(i), caps4.get(i), caps5.get(i))
        else {
            return false;
        };
        ok &= crate::runtime::w37a04_validate_draw_record(rec, c2, c3, c4, c5);
    }
    ok
}

/// `0x00c784c0`: bzip2 `default_bzalloc(_opaque, items, size)` wrapper that
/// multiplies `items * size` and allocates via `FUN_00c9e3d3` -> `FUN_00caea7e`
/// (`w31a138_malloc`).
pub fn w38a02_bz_default_alloc(
    _opaque: usize,
    items: i32,
    size: i32,
    heap_alloc: impl FnMut(u32) -> u32,
    retry: impl FnMut(u32) -> bool,
) -> u32 {
    let total = items.wrapping_mul(size) as u32;
    crate::runtime::w31a138_malloc(total, heap_alloc, retry).0
}

/// `0x00c79900`: bzip2 `default_bzfree(_opaque, addr)` wrapper that ignores
/// `addr == 0` and otherwise frees via `FUN_00c94330` -> `FUN_00cae11e`
/// (`w31a138_free`).
pub fn w38a02_bz_default_free(
    _opaque: usize,
    addr: u32,
    heap_free: impl FnOnce(u32) -> bool,
    last_error: u32,
) -> Option<u32> {
    if addr != 0 {
        crate::runtime::w31a138_free(addr, heap_free, last_error)
    } else {
        None
    }
}

/// `0x00c9fe21`: checks whether `saved_pos` matches `cur_pos`.  On mismatch,
/// clears `*cur_ch` to `0` and returns `false`.
pub fn w38a02_check_stream_pos(
    cur_pos: (u32, u32),
    saved_pos: (u32, u32),
    cur_ch: &mut u8,
) -> bool {
    if saved_pos == cur_pos {
        true
    } else {
        *cur_ch = 0;
        false
    }
}

#[cfg(test)]
mod tests_wave38_agent02 {
    use super::*;
    use std::sync::atomic::AtomicI32;

    fn test_caps() -> crate::runtime::W37a04DeviceCaps {
        crate::runtime::W37a04DeviceCaps {
            limit_f8: 256,
            limit_fc: 1024,
            align_104: 4,
            align_108: 4,
            allow_kind3: false,
        }
    }

    #[test]
    fn next_atomic_id_increments_and_returns_new_value() {
        let counter = AtomicI32::new(0);
        assert_eq!(w38a02_next_atomic_id(&counter), 1);
        assert_eq!(w38a02_next_atomic_id(&counter), 2);
        assert_eq!(counter.load(std::sync::atomic::Ordering::SeqCst), 2);

        let wrapping = AtomicI32::new(i32::MAX);
        assert_eq!(w38a02_next_atomic_id(&wrapping), i32::MIN);
    }

    #[test]
    fn pm_validate_bind_200_and_400_paths() {
        let caps = test_caps();

        // Handle == 0 uses w37a04_validate_binding (kind 0, 4-byte aligned offset/size).
        let mut rec_null = [0u8; 20];
        rec_null[8..12].copy_from_slice(&8u32.to_le_bytes());
        rec_null[12..16].copy_from_slice(&16u32.to_le_bytes());
        let mut failed = false;
        let mut dispatched = None;
        let ret = w38a02_pm_validate_bind_200(
            0xaa,
            &rec_null,
            0xbb,
            &caps,
            |_, _| panic!("query_desc must not run when handle == 0"),
            || failed = true,
            |r, _, e| dispatched = Some((r, e)),
        );
        assert_eq!(ret, 0xaa);
        assert!(!failed);
        assert_eq!(dispatched, Some((0xaa, 0xbb)));

        // Handle != 0 seeds desc flags to 0x1007 before query_desc, checks want = 0x200 / 0x400.
        let mut rec = [0u8; 20];
        rec[0..4].copy_from_slice(&7u32.to_le_bytes()); // handle = 7
        rec[4] = 0; // kind = 0
        rec[8..12].copy_from_slice(&4u32.to_le_bytes());
        rec[12..16].copy_from_slice(&16u32.to_le_bytes());

        let mut failed_200 = false;
        let mut dispatched_200 = false;
        w38a02_pm_validate_bind_200(
            1,
            &rec,
            2,
            &caps,
            |h, desc| {
                assert_eq!(h, 7);
                assert_eq!(&desc[4..8], &0x1007u32.to_le_bytes());
                desc[4..8].copy_from_slice(&(0x200u32 | (1 << 4)).to_le_bytes());
                desc[12..16].copy_from_slice(&64u32.to_le_bytes());
            },
            || failed_200 = true,
            |_, _, _| dispatched_200 = true,
        );
        assert!(!failed_200);
        assert!(dispatched_200);

        // Same descriptor missing 0x400 fails bind_400 and skips dispatch.
        let mut failed_400 = false;
        let mut dispatched_400 = false;
        let ret400 = w38a02_pm_validate_bind_400(
            99,
            &rec,
            2,
            &caps,
            |_, desc| {
                desc[4..8].copy_from_slice(&(0x200u32 | (1 << 4)).to_le_bytes());
                desc[12..16].copy_from_slice(&64u32.to_le_bytes());
            },
            || failed_400 = true,
            |_, _, _| dispatched_400 = true,
        );
        assert_eq!(ret400, 99);
        assert!(failed_400);
        assert!(!dispatched_400);

        // Enabling 0x400 makes bind_400 succeed.
        let mut dispatched_400_ok = false;
        w38a02_pm_validate_bind_400(
            55,
            &rec,
            3,
            &caps,
            |_, desc| {
                desc[4..8].copy_from_slice(&(0x400u32 | (1 << 4)).to_le_bytes());
                desc[12..16].copy_from_slice(&64u32.to_le_bytes());
            },
            || panic!("must not fail"),
            |r, _, e| dispatched_400_ok = (r, e) == (55, 3),
        );
        assert!(dispatched_400_ok);
    }

    #[test]
    fn pm_cmd_list_set_index_buffer_validates_and_always_forwards() {
        // validation_level <= 1 skips validation and forwards directly.
        let mut forwarded = None;
        w38a02_pm_cmd_list_set_index_buffer(
            1,
            10,
            3,
            0,
            0,
            |_, _| panic!("should not check format"),
            |_, _| panic!("should not query desc"),
            |_, _| panic!("should not report failure"),
            |h, sz, off, k| forwarded = Some((h, sz, off, k)),
        );
        assert_eq!(forwarded, Some((10, 3, 0, 0)));

        // validation_level > 1, valid 32-bit index buffer (kind = 1 -> fmt 0x17, size 8).
        let mut checked_fmt = None;
        let mut failed_msg = None;
        let mut forwarded_ok = None;
        w38a02_pm_cmd_list_set_index_buffer(
            2,
            11,
            8,
            4,
            1,
            |fmt, extra| {
                checked_fmt = Some((fmt, extra));
                true
            },
            |h, desc| {
                assert_eq!(h, 11);
                assert_eq!(&desc[4..8], &0x1007u32.to_le_bytes());
                desc[12..16].copy_from_slice(&32u32.to_le_bytes());
            },
            |who, msg| failed_msg = Some((who, msg)),
            |h, sz, off, k| forwarded_ok = Some((h, sz, off, k)),
        );
        assert_eq!(checked_fmt, Some((0x17, 0)));
        assert_eq!(failed_msg, None);
        assert_eq!(forwarded_ok, Some((11, 8, 4, 1)));

        // validation_level > 1, unaligned 16-bit size (kind = 0 -> fmt 9, size 3) logs and still forwards.
        let mut checked_fmt_16 = None;
        let mut failed_16 = None;
        let mut forwarded_fail = None;
        w38a02_pm_cmd_list_set_index_buffer(
            2,
            12,
            3,
            0,
            0,
            |fmt, extra| {
                checked_fmt_16 = Some((fmt, extra));
                true
            },
            |_, desc| {
                desc[12..16].copy_from_slice(&32u32.to_le_bytes());
            },
            |who, msg| failed_16 = Some((who, msg)),
            |h, sz, off, k| forwarded_fail = Some((h, sz, off, k)),
        );
        assert_eq!(checked_fmt_16, Some((9, 0)));
        assert_eq!(
            failed_16,
            Some(("pm_debug::CmdList::SetIndexBuffer", "Validate Failed"))
        );
        assert_eq!(forwarded_fail, Some((12, 3, 0, 0)));
    }

    #[test]
    fn validate_draw_batch_checks_flags_and_records() {
        // Valid flags: bits 0..=2 only, and never both bit 1 (2) and bit 2 (4).
        for f in [0u32, 1, 2, 3, 4, 5] {
            assert!(w38a02_validate_draw_batch(f, &[], &[], &[], &[], &[]));
        }
        for f in [6u32, 7, 8, 0x10] {
            assert!(!w38a02_validate_draw_batch(f, &[], &[], &[], &[], &[]));
        }

        // One kind-1 draw record (offset 8, count 4 => 96 bytes at +0xc, cap5 >= 104).
        let mut rec = [0u8; 0x34];
        rec[0] = 1;
        rec[4..8].copy_from_slice(&1u32.to_le_bytes());
        rec[8..12].copy_from_slice(&1u32.to_le_bytes()); // p08 != 0
        rec[12..16].copy_from_slice(&8u32.to_le_bytes()); // p0c (8-byte aligned)
        rec[16..20].copy_from_slice(&4u32.to_le_bytes()); // p10 = 4 => size = 96

        assert!(w38a02_validate_draw_batch(
            5,
            &[rec],
            &[0],
            &[0],
            &[0],
            &[104],
        ));
        assert!(!w38a02_validate_draw_batch(
            5,
            &[rec],
            &[0],
            &[0],
            &[0],
            &[103],
        ));
    }

    #[test]
    fn bz_default_alloc_and_free() {
        let mut allocated = None;
        let ptr = w38a02_bz_default_alloc(
            0,
            10,
            16,
            |sz| {
                allocated = Some(sz);
                0x2000
            },
            |_| false,
        );
        assert_eq!(allocated, Some(160));
        assert_eq!(ptr, 0x2000);

        // Zero size promotes to 1 via w31a138_malloc.
        let mut zero_alloc = None;
        let ptr_zero = w38a02_bz_default_alloc(
            0,
            0,
            16,
            |sz| {
                zero_alloc = Some(sz);
                0x3000
            },
            |_| false,
        );
        assert_eq!(zero_alloc, Some(1));
        assert_eq!(ptr_zero, 0x3000);

        // Null pointer is ignored by free.
        assert_eq!(
            w38a02_bz_default_free(0, 0, |_| panic!("null must not call heap_free"), 5),
            None
        );

        let mut freed = None;
        assert_eq!(
            w38a02_bz_default_free(
                0,
                0x2000,
                |p| {
                    freed = Some(p);
                    true
                },
                5
            ),
            None
        );
        assert_eq!(freed, Some(0x2000));
        assert_eq!(w38a02_bz_default_free(0, 0x2000, |_| false, 12), Some(12));
    }

    #[test]
    fn check_stream_pos_matches_and_clears_on_mismatch() {
        let mut ch = b'x';
        assert!(w38a02_check_stream_pos((10, 20), (10, 20), &mut ch));
        assert_eq!(ch, b'x');

        assert!(!w38a02_check_stream_pos((10, 20), (10, 21), &mut ch));
        assert_eq!(ch, 0);
    }
}
