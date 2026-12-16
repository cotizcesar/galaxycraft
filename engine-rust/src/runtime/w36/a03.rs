#![allow(unused_imports)]
use super::super::*;

// ===========================================================================
// Merged from src/wave36/agent03.rs
// ===========================================================================
// Wave 36 translation batch 03 (staging).
//
// Window: queue: 9 addresses, module `runtime.rs`.
//
// Translated: `0x005748c0`, `0x00577af0`, `0x0057e330`, `0x00587ee0`,
// `0x009a1f80`.
//
// Skipped:
// - `FUN_005604f0`: SEH frame (`patches=238`) with unrecovered stack
//   variables (`iStack0000001c`/`aiStack_4bc`) and non-returning calls
//   (`FUN_007e2680`, `FUN_0093ec70`, `FUN_00c86b6e`).
// - `FUN_00564f50`: SEH frame with truncated jump-table warning,
//   uninitialized default `pcVar1`, and non-returning `FUN_0053a640`.
// - `FUN_0063b8f0`: truncated at `swi(3)` bad-instruction trap (91 of 173
//   bytes decompiled).
// - `FUN_00702db0`: bare variadic call-chain wrapper (`va_list` ->
//   `FUN_00702da0` -> `FUN_00ca0546`) with no local logic.

const W36A03_GUARD_INIT_A: u32 = 0xea28_f948;
const W36A03_GUARD_INIT_B: u32 = 0xca6e_b03f;
const W36A03_MANGLE_SCALE: u32 = 0xffff_fe00;

/// Decode one mangled sprite coordinate dword (`FUN_004a97c0` + `DAT_00f7ef98`
/// table bytes) and return its signed 16-bit coordinate.
fn w36a03_decode_coord(
    mangled: u32,
    guard: &mut impl FnMut(&mut u32, &mut u32),
    table_word: &impl Fn(usize) -> u16,
) -> i16 {
    let mut g_a = W36A03_GUARD_INIT_A;
    let mut g_b = W36A03_GUARD_INIT_B;
    guard(&mut g_a, &mut g_b);
    let lo = mangled & 0xffff;
    let t_hi = u32::from(table_word((g_b & 0xfff) as usize + 2));
    let t_lo = u32::from(table_word((g_b >> 20) as usize));
    let lhs = lo
        .wrapping_mul(2)
        .wrapping_add(t_hi.wrapping_mul(W36A03_MANGLE_SCALE));
    let rhs = (lo.wrapping_sub(t_lo) ^ (mangled >> 16)) & 0xffff;
    let decoded = (((lhs ^ rhs) << 16) | lo) ^ g_a;
    decoded as u16 as i16
}

/// `0x005748c0`: zero-extends `val` to `u32` and stores it at `+0x30` in `rec`.
pub fn w36a03_set_record_word_30(rec: &mut [u8], val: u8) {
    rec[0x30..0x34].copy_from_slice(&u32::from(val).to_le_bytes());
}

/// `0x00577af0`: initializes a zeroed `0x28`-byte (`[u32; 10]`) guarded sprite
/// template (`FUN_005781c0`) and copies it across `records` (`FUN_00578460`),
/// returning the number of filled records.
pub fn w36a03_fill_guarded_records(
    records: &mut [[u32; 10]],
    mut guard: impl FnMut(&mut u32, &mut u32),
    table_word: impl Fn(usize) -> u16,
) -> usize {
    let mut template = [0u32; 10];
    let mut w14 = 0u32;
    let mut w18 = 0u32;
    crate::runtime::w35a02_init_guarded_pair(&mut w14, &mut w18, &mut guard, &table_word, |idx| {
        table_word(idx + 2)
    });
    template[5] = w14;
    template[6] = w18;

    if records.is_empty() {
        return 0;
    }

    for rec in records.iter_mut() {
        crate::runtime::w35a03_copy_sprite_record(rec, &template, &mut guard, &table_word);
    }
    records.len()
}

/// `0x0057e330`: spawns overlay images for LO slots `start..=end`.
///
/// For each slot whose `(dx, dy)` pair (`FUN_005720d0`) is not `(0x7f, 0x7f)`,
/// decodes the sprite's mangled `y` (`+0x18`) and `x` (`+0x14`) coordinates via
/// `guard` (`FUN_004a97c0`) and `table_word` (`DAT_00f7ef98` byte-offset `u16`
/// lookup), offsets them by `(dx, dy)`, and invokes `create_image(image_id,
/// x, y)` (`FUN_00588410`).  When `create_image` returns non-zero, applies
/// `set_elevation(elevation + 1)` (`FUN_0058b430`), `on_created()`
/// (`FUN_005887d0`), and—if `flag` is true—`on_flag(1)` (`FUN_00588cd0`).
#[allow(clippy::too_many_arguments)]
pub fn w36a03_spawn_lo_overlays(
    sprite_x_mangled: u32,
    sprite_y_mangled: u32,
    elevation: i8,
    start: i32,
    end: i32,
    base_image_id: i32,
    flag: bool,
    mut frame_offset: impl FnMut(i32) -> (i32, i32),
    mut guard: impl FnMut(&mut u32, &mut u32),
    table_word: impl Fn(usize) -> u16,
    mut create_image: impl FnMut(i32, i32, i32) -> i32,
    mut set_elevation: impl FnMut(i32),
    mut on_created: impl FnMut(),
    mut on_flag: impl FnMut(u32),
) {
    if start > end {
        return;
    }
    let delta_id = base_image_id.wrapping_sub(start);
    for idx in start..=end {
        let (dx, dy) = frame_offset(idx);
        if dx != 0x7f || dy != 0x7f {
            let base_y = w36a03_decode_coord(sprite_y_mangled, &mut guard, &table_word);
            let y = i32::from(base_y).wrapping_add(i32::from(dy as i8));
            let base_x = w36a03_decode_coord(sprite_x_mangled, &mut guard, &table_word);
            let x = i32::from(base_x).wrapping_add(i32::from(dx as i8));
            let image_id = idx.wrapping_add(delta_id);
            if create_image(image_id, x, y) != 0 {
                set_elevation(i32::from(elevation).wrapping_add(1));
                on_created();
                if flag {
                    on_flag(1);
                }
            }
        }
    }
}

/// `0x00587ee0`: initializes a state block (`buf` at least `0x60` bytes):
/// byte `+0x4d = a`, `u16` `+0x50 = b`, `u16` `+0x58 = c`, `u32` `+0x5c = 0`,
/// `u16` `+0x5a = d`, and byte `+0x4e = 0`.
pub fn w36a03_init_state_block(buf: &mut [u8], a: u8, b: u16, c: u16, d: u16) {
    buf[0x4d] = a;
    buf[0x50..0x52].copy_from_slice(&b.to_le_bytes());
    buf[0x58..0x5a].copy_from_slice(&c.to_le_bytes());
    buf[0x5c..0x60].fill(0);
    buf[0x5a..0x5c].copy_from_slice(&d.to_le_bytes());
    buf[0x4e] = 0;
}

/// Callback for `0x009a1f80` (`+0x6c` handler taking `(&mut out, query) -> rc`).
pub type W36a03StreamHandler<'a> = &'a mut dyn FnMut(&mut i32, u32) -> i32;

/// `0x009a1f80`: stream query / tell dispatch.
///
/// When `query == 8`, clears `*out` if `flag_110 == 0`, calls `FUN_009a19d0`
/// (`w35a01_stream_tell`), zeros `*out` on non-zero status, and otherwise
/// subtracts `offset_cc` from `*out`.  For other queries, returns `0x50` when
/// `handler` is `None`, `0x19` when `mask_54 & query == 0`, or delegates to
/// `handler(out, query)`.
pub fn w36a03_stream_query(
    stream: &mut crate::client::W33a08Stream,
    out: &mut i32,
    query: u32,
    flag_110: u32,
    offset_cc: i32,
    mask_54: u32,
    handler: Option<W36a03StreamHandler<'_>>,
) -> i32 {
    if query == 8 {
        if flag_110 == 0 {
            *out = 0;
        }
        let rc = crate::client::w35a01_stream_tell(stream, Some(out)) as i32;
        if rc != 0 {
            *out = 0;
            return rc;
        }
        *out = out.wrapping_sub(offset_cc);
        return 0;
    }
    let Some(cb) = handler else {
        return 0x50;
    };
    if (mask_54 & query) == 0 {
        return 0x19;
    }
    cb(out, query)
}

#[cfg(test)]
mod tests_wave36_agent03 {
    use super::*;

    fn test_guard(a: &mut u32, b: &mut u32) {
        assert_eq!(*a, 0xea28_f948);
        assert_eq!(*b, 0xca6e_b03f);
        *a = 0x1234_5678;
        *b = 0x0050_0020;
    }

    fn test_table(off: usize) -> u16 {
        ((off as u16).wrapping_mul(37)) ^ 0x1357
    }

    #[test]
    fn set_record_word_30_writes_zero_extended_byte() {
        let mut rec = [0xffu8; 0x38];
        w36a03_set_record_word_30(&mut rec, 0xab);
        assert_eq!(&rec[0x30..0x34], &[0xab, 0, 0, 0]);
        assert_eq!(rec[0x2f], 0xff);
        assert_eq!(rec[0x34], 0xff);
    }

    #[test]
    fn fill_guarded_records_handles_empty_and_multiple() {
        let mut empty: [[u32; 10]; 0] = [];
        let mut guard_calls = 0usize;
        let count = w36a03_fill_guarded_records(
            &mut empty,
            |a, b| {
                guard_calls += 1;
                test_guard(a, b);
            },
            test_table,
        );
        assert_eq!(count, 0);
        // FUN_005781c0 still initializes the two guarded words on the template.
        assert_eq!(guard_calls, 2);

        let mut recs = [[0xdead_beefu32; 10]; 3];
        let count = w36a03_fill_guarded_records(&mut recs, test_guard, test_table);
        assert_eq!(count, 3);
        for rec in &recs {
            assert_eq!(&rec[0..5], &[0; 5]);
            assert_eq!(&rec[7..10], &[0; 3]);
            assert_eq!(w36a03_decode_coord(rec[5], &mut test_guard, &test_table), 0);
            assert_eq!(w36a03_decode_coord(rec[6], &mut test_guard, &test_table), 0);
        }
    }

    #[test]
    fn spawn_lo_overlays_skips_sentinel_and_spawns_active_slots() {
        let mut recs = [[0u32; 10]; 1];
        w36a03_fill_guarded_records(&mut recs, test_guard, test_table);
        let (left, right) = recs[0].split_at_mut(6);
        let mut tw = |off| test_table(off);
        crate::runtime::w35a03_set_sprite_pos(
            &mut left[5],
            &mut right[0],
            100,
            200,
            None,
            &mut [],
            test_guard,
            &mut tw,
            |_, _| 0,
            |_| {},
            |_| {},
        );
        let (x_mangled, y_mangled) = (left[5], right[0]);

        let mut spawned = Vec::new();
        let mut elevations = Vec::new();
        let mut created_calls = 0usize;
        let mut flag_calls = Vec::new();

        // Empty range does nothing.
        w36a03_spawn_lo_overlays(
            x_mangled,
            y_mangled,
            4,
            3,
            1,
            50,
            true,
            |_| unreachable!(),
            test_guard,
            test_table,
            |_, _, _| unreachable!(),
            |_| unreachable!(),
            || unreachable!(),
            |_| unreachable!(),
        );

        w36a03_spawn_lo_overlays(
            x_mangled,
            y_mangled,
            -2,
            1,
            4,
            300,
            true,
            |idx| match idx {
                1 => (0x7f, 0x7f), // sentinel: skipped
                2 => (0x7f, -5),   // only x is 0x7f: not skipped
                3 => (-10, 0x7f),  // only y is 0x7f: not skipped
                4 => (4, 8),
                _ => unreachable!(),
            },
            test_guard,
            test_table,
            |id, x, y| {
                spawned.push((id, x, y));
                if id == 302 { 0 } else { 1 }
            },
            |elev| elevations.push(elev),
            || created_calls += 1,
            |v| flag_calls.push(v),
        );

        assert_eq!(
            spawned,
            vec![(301, 227, 195), (302, 90, 327), (303, 104, 208)]
        );
        assert_eq!(elevations, vec![-1, -1]);
        assert_eq!(created_calls, 2);
        assert_eq!(flag_calls, vec![1, 1]);
    }

    #[test]
    fn init_state_block_writes_expected_fields() {
        let mut buf = [0xffu8; 0x64];
        w36a03_init_state_block(&mut buf, 0x12, 0x3456, 0x789a, 0xbcde);
        assert_eq!(buf[0x4d], 0x12);
        assert_eq!(buf[0x4e], 0);
        assert_eq!(&buf[0x50..0x52], &0x3456u16.to_le_bytes());
        assert_eq!(&buf[0x58..0x5a], &0x789au16.to_le_bytes());
        assert_eq!(&buf[0x5a..0x5c], &0xbcdeu16.to_le_bytes());
        assert_eq!(&buf[0x5c..0x60], &[0, 0, 0, 0]);
        assert_eq!(buf[0x4f], 0xff);
    }

    #[test]
    fn stream_query_handles_tell_and_callback_dispatch() {
        let mut stream = crate::client::W33a08Stream {
            base: 100,
            pos: 164,
            flag_b: 7,
            ..Default::default()
        };
        let mut out = 999;
        let rc = w36a03_stream_query(&mut stream, &mut out, 8, 0, 14, 0, None);
        assert_eq!(rc, 0);
        assert_eq!(stream.flag_b, 0);
        assert_eq!(out, 50);

        let mut out_missing = 123;
        assert_eq!(
            w36a03_stream_query(&mut stream, &mut out_missing, 4, 1, 0, 0xff, None),
            0x50
        );

        let mut cb = |val: &mut i32, q: u32| -> i32 {
            *val = (q * 10) as i32;
            0
        };
        assert_eq!(
            w36a03_stream_query(&mut stream, &mut out_missing, 4, 1, 0, 2, Some(&mut cb)),
            0x19
        );
        assert_eq!(
            w36a03_stream_query(&mut stream, &mut out_missing, 4, 1, 0, 4, Some(&mut cb)),
            0
        );
        assert_eq!(out_missing, 40);
    }
}
