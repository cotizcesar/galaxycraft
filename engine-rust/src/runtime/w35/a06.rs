#![allow(unused_imports)]
use super::super::*;

// ===========================================================================
// Merged from src/wave35/agent06.rs
// ===========================================================================
// Wave 35 translation batch 06 (staging).
//
// Window: queue: 12 addresses, module `runtime.rs`.
// Translated: `0x00576ce0`, `0x0057e7d0`, `0x00c9fcf6`, `0x00c9fd2c`,
// `0x00c9fd7a`, `0x00ca03eb`, `0x00ca0469`, `0x00ca581a`, `0x00cb7871`.
// Skipped: `FUN_00585410` (calls `FUN_00c86dc0`, `rdtsc`, noreturn `FUN_00c87420`),
// `FUN_0059d010` (bare call chain ending in `rdtsc` + noreturn `FUN_00c87420`),
// `FUN_00cb7d3b` (bare thunk to hardcoded external address `0248_0d3c`).

/// `0x00576ce0`: unmangle the `u32` field at `this + 0x14` and fold its low and
/// high halves with the `0x00f7_ef98` / `0x00f7_ef9a` table entries selected by
/// the key pair produced by `derive_keys` (`FUN_004a_97c0`) from
/// `(0xea28_f948, 0xca6e_b03f)`.
pub fn w35a06_unmangle_field_14(
    field_14: u32,
    derive_keys: impl FnOnce(&mut u32, &mut u32),
    read_f98: impl Fn(usize) -> u16,
    read_f9a: impl Fn(usize) -> u16,
) -> u32 {
    let mut local_c: u32 = 0xea28_f948;
    let mut local_8: u32 = 0xca6e_b03f;
    derive_keys(&mut local_c, &mut local_8);

    let lo = field_14 & 0xffff;
    let term_a = lo
        .wrapping_mul(2)
        .wrapping_add(u32::from(read_f9a((local_8 & 0xfff) as usize)).wrapping_mul(0xffff_fe00));
    let term_b = (lo.wrapping_sub(u32::from(read_f98((local_8 >> 20) as usize)))
        ^ (field_14 >> 16))
        & 0xffff;
    let local_c = (((term_a ^ term_b) << 16) | lo) ^ local_c;

    let lo2 = local_c & 0xffff;
    let hi2 = !lo2
        ^ u32::from(read_f9a((local_8 >> 20) as usize) >> 11)
        ^ ((0xf948u32.wrapping_sub(lo2) ^ (local_c >> 16)) & 0xffff);
    (hi2 << 16) | lo2
}

/// `0x0057e7d0`: drain the intrusive list at `this + 0x20` (`on_item` models
/// `FUN_0057_4a70` and reports whether `this + 0x20` remains non-zero). Each
/// time `this + 0x20` reaches zero, unmangle `this + 0x18`, divide its signed
/// low 16 bits by 32 towards zero, clamp to `0..max_bucket` (`0..=0xff`), and
/// unlink from the bucket (`FUN_0057_7210`) before pushing to the free list
/// (`FUN_0057_71a0`).
#[allow(clippy::too_many_arguments)]
pub fn w35a06_drain_and_relink_bucket(
    mut node: u32,
    field_18: u32,
    max_bucket: u16,
    mut next_node: impl FnMut(u32) -> u32,
    mut on_item: impl FnMut(u32) -> bool,
    mut derive_keys: impl FnMut(&mut u32, &mut u32),
    read_f98: impl Fn(usize) -> u16,
    read_f9a: impl Fn(usize) -> u16,
    mut unlink_bucket: impl FnMut(u32),
    mut push_free: impl FnMut(),
) {
    loop {
        loop {
            if node == 0 {
                return;
            }
            let next = next_node(node);
            let head_nonzero = on_item(node);
            node = next;
            if !head_nonzero {
                break;
            }
        }

        let mut local_10: u32 = 0xea28_f948;
        let mut local_8: u32 = 0xca6e_b03f;
        derive_keys(&mut local_10, &mut local_8);

        let lo = field_18 & 0xffff;
        let term_a = ((field_18 >> 16)
            ^ lo.wrapping_sub(u32::from(read_f98((local_8 >> 20) as usize))))
            & 0xffff;
        let term_b = lo.wrapping_mul(2).wrapping_add(
            u32::from(read_f9a((local_8 & 0xfff) as usize)).wrapping_mul(0xffff_fe00),
        );
        let u3 = (((term_a ^ term_b) << 16) | lo) ^ local_10;

        let s = (u3 as i16) as i32;
        let mut bucket = (s + ((s >> 31) & 0x1f)) >> 5;
        if bucket < 0 {
            bucket = 0;
        } else {
            let limit = i32::from(max_bucket);
            if limit <= bucket {
                bucket = limit.wrapping_sub(1);
            }
            if (bucket as u32) > 0xff {
                return;
            }
        }
        unlink_bucket(bucket as u32);
        push_free();
    }
}

/// `0x00c9fcf6`: read the next byte via `next_byte` (`FUN_00c9_fa8d`). If not
/// `0xffff_ffff` and equal to `delim` (`this + 0x2c`), delegate to `on_match`
/// (`FUN_00c9fd2c`); otherwise push the byte back via `unget_byte`
/// (`FUN_00ca03eb`) and return `(byte & 0xffff_ff00)` (clearing `AL`).
pub fn w35a06_match_delim_or_unget(
    delim: u8,
    mut next_byte: impl FnMut() -> u32,
    on_match: impl FnOnce(u8) -> u32,
    unget_byte: impl FnOnce(i32),
) -> u32 {
    let ch = next_byte();
    if ch != 0xffff_ffff {
        if ch == u32::from(delim) {
            return on_match(ch as u8);
        }
        unget_byte(ch as i32);
    }
    ch & 0xffff_ff00
}

/// `0x00c9fd2c`: if `first` is a DBCS lead byte (`ctype_word(first) < 0` from
/// `FUN_00ca_9a1d`), read the next byte (`FUN_00c9_fa8d`) and compare against
/// `trail_delim` (`this + 0x2d`). On mismatch, unget both bytes via `unget_byte`
/// (`FUN_00ca03eb`) and return `0`; otherwise return `1`.
pub fn w35a06_match_lead_trail_delim(
    first: u8,
    trail_delim: u8,
    ctype_word: impl FnOnce(u8) -> i16,
    next_byte: impl FnOnce() -> u32,
    mut unget_byte: impl FnMut(i32),
) -> u32 {
    if ctype_word(first) < 0 {
        let trail = next_byte();
        if trail != u32::from(trail_delim) {
            unget_byte(trail as i32);
            unget_byte(i32::from(first as i8));
            return 0;
        }
    }
    1
}

/// `0x00c9fd7a`: dispatch an input step by `mode_28` (`*(this + 0x28)`):
/// `2` -> `on_mode_2` (`FUN_00c9_fe04`), `3` -> `on_mode_3` (`FUN_00c9fcf6`),
/// `4` -> `on_mode_4` (`FUN_00c9_fbee`), incrementing `*count_70` when its low
/// byte is non-zero, `field_40 != 9`, and `flag_2e == 0`. Other modes return
/// `(mode_28.wrapping_sub(4) as u32) & 0xffff_ff00`.
pub fn w35a06_dispatch_input_mode(
    mode_28: i32,
    field_40: i32,
    flag_2e: u8,
    count_70: &mut i32,
    on_mode_2: impl FnOnce() -> u32,
    on_mode_3: impl FnOnce() -> u32,
    on_mode_4: impl FnOnce() -> u32,
) -> u32 {
    if mode_28 == 2 {
        return on_mode_2();
    }
    if mode_28 == 3 {
        return on_mode_3();
    }
    let diff = (mode_28 as u32).wrapping_sub(4);
    if diff == 0 {
        let res = on_mode_4();
        if (res as i8) != 0 && field_40 != 9 && flag_2e == 0 {
            *count_70 = count_70.wrapping_add(1);
        }
        return res;
    }
    diff & 0xffff_ff00
}

/// `0x00ca03eb`: unget one character on a `[begin, start, cur]` cursor. Moves
/// `cursor[2]` back by 1 unless it is already at `cursor[0]`, or at
/// `cursor[1]` with `ch == -1`.
pub fn w35a06_unget_cursor(cursor: &mut [i32; 3], ch: i32) {
    let cur = cursor[2];
    if cur != cursor[0] && (cur != cursor[1] || ch != -1) {
        cursor[2] = cur.wrapping_sub(1);
    }
}

/// `0x00ca0469`: collect a 1- or 2-byte character starting with `byte`
/// (reading a trail byte if `ctype_word(byte) < 0`), pass it to `mbtowc`
/// (`FUN_00ca_eacc`) with `wc` seeded to `(high_16 << 16) | 0x3f` and
/// `mb_cur_max`, then store `(byte as i8) as i16` into `out_buf[*out_idx]`,
/// advance `*out_idx` by 1 (`+2` bytes), decrement `*rem` by 1, and return `1`.
#[allow(clippy::too_many_arguments)]
pub fn w35a06_write_mb_char(
    out_buf: &mut [i16],
    out_idx: &mut usize,
    rem: &mut i32,
    byte: u8,
    mb_cur_max: u32,
    high_16: u16,
    ctype_word: impl FnOnce(u8) -> i16,
    next_byte: impl FnOnce() -> u8,
    mut mbtowc: impl FnMut(&mut u32, u16, u32) -> i32,
) -> u32 {
    let mut mb = u16::from(byte);
    if ctype_word(byte) < 0 {
        let trail = next_byte();
        mb = (u16::from(trail) << 8) | (mb & 0xff);
    }
    let mut wc = (u32::from(high_16) << 16) | 0x3f;
    mbtowc(&mut wc, mb, mb_cur_max);
    out_buf[*out_idx] = i16::from(byte as i8);
    *out_idx += 1;
    *rem = rem.wrapping_sub(1);
    1
}

/// `0x00ca581a`: returns `1` when the wide string `path` (up to its first NUL)
/// is a UNC root (`\\server\share` or `\\server\share\`, with `/` or `\`
/// accepted via `w34a56_is_path_separator` / `0x00ca_58ed`), and `0` otherwise.
pub fn w35a06_is_unc_root(path: &[u16]) -> u32 {
    let len = path.iter().position(|&c| c == 0).unwrap_or(path.len());
    if len <= 4 {
        return 0;
    }
    let sep = crate::runtime::w34a56_is_path_separator;
    if !sep(path[0]) || !sep(path[1]) || sep(path[2]) {
        return 0;
    }
    let mut i = 3;
    while i < len && !sep(path[i]) {
        i += 1;
    }
    if i >= len || i + 1 >= len {
        return 0;
    }
    let mut j = i + 1;
    while j < len && !sep(path[j]) {
        j += 1;
    }
    if j == len || j + 1 == len { 1 } else { 0 }
}

/// `0x00cb7871`: calls `w34a58_fp_status_mask` (`0x00ca_d705`) with `mask` and
/// returns the low 5 exception-status bits (`out & 0x1f`).
pub fn w35a06_fp_status_low5(mask: u32, fpu_status: u16, mxcsr: u32, has_sse: bool) -> u32 {
    let mut out = 0u32;
    crate::runtime::w34a58_fp_status_mask(&mut out, mask, fpu_status, mxcsr, has_sse);
    out & 0x1f
}

#[cfg(test)]
mod tests_wave35_agent06 {
    use super::*;

    #[test]
    fn unmangle_field_14_identity_keys() {
        let r = w35a06_unmangle_field_14(
            0x1234_5678,
            |c, l| {
                assert_eq!(*c, 0xea28_f948);
                assert_eq!(*l, 0xca6e_b03f);
                *c = 0x1111_2222;
                *l = 0x0020_0004;
            },
            |idx| {
                assert_eq!(idx, 2);
                0x0010
            },
            |idx| {
                if idx == 4 {
                    0x0003
                } else {
                    assert_eq!(idx, 2);
                    0x0800
                }
            },
        );
        // term_a = 0x5678*2 + 3*(-0x200) = 0xacf0 - 0x600 = 0xa6f0
        // term_b = (0x5678 - 0x10) ^ 0x1234 = 0x5668 ^ 0x1234 = 0x445c
        // local_c = (((0xa6f0 ^ 0x445c) << 16) | 0x5678) ^ 0x1111_2222
        //         = 0xe2ac_5678 ^ 0x1111_2222 = 0xf3bd_745a
        // lo2 = 0x745a; !lo2 = 0xffff_8ba5; (0x0800 >> 11) = 1
        // term3 = (0xf948 - 0x745a) ^ 0xf3bd = 0x84ee ^ 0xf3bd = 0x7753
        // hi2 = 0xffff_8ba5 ^ 1 ^ 0x7753 = 0xffff_fcf7 -> (hi2 << 16) | 0x745a = 0xfcf7_745a
        assert_eq!(r, 0xfcf7_745a);
    }

    #[test]
    fn drain_and_relink_bucket_walks_and_clamps() {
        let mut visited = Vec::new();
        let mut unlinked = Vec::new();
        let mut freed = 0usize;
        w35a06_drain_and_relink_bucket(
            1,
            0x0000_0000,
            10,
            |n| if n == 1 { 2 } else { 0 },
            |n| {
                visited.push(n);
                n == 1
            },
            |c, l| {
                *c = 0x0000_0000;
                *l = 0x0000_0000;
            },
            |_| 0,
            |_| 0,
            |b| unlinked.push(b),
            || freed += 1,
        );
        assert_eq!(visited, vec![1, 2]);
        // With field_18 == 0, local_10 == 0, tables == 0 => u3 == 0 => bucket == 0
        assert_eq!(unlinked, vec![0]);
        assert_eq!(freed, 1);

        // Negative signed low 16 bits clamp to 0; out-of-range > 0xff returns early.
        let mut unlinked_neg = Vec::new();
        w35a06_drain_and_relink_bucket(
            5,
            0x0000_ff00,
            10,
            |_| 0,
            |_| false,
            |c, l| {
                // Keep lo = 0xff00, set u3 low16 = 0xff00 (-256 -> -8 < 0 -> 0)
                *c = 0x0000_0000;
                *l = 0;
            },
            |_| 0,
            |_| 0,
            |b| unlinked_neg.push(b),
            || {},
        );
        assert_eq!(unlinked_neg, vec![0]);

        let mut unlinked_oob = Vec::new();
        w35a06_drain_and_relink_bucket(
            5,
            0x0000_4000,
            0, // limit 0 <= 512 -> bucket = -1 (0xffff_ffff > 0xff) -> returns without unlink
            |_| 0,
            |_| false,
            |c, l| {
                *c = 0;
                *l = 0;
            },
            |_| 0,
            |_| 0,
            |b| unlinked_oob.push(b),
            || {},
        );
        assert!(unlinked_oob.is_empty());
    }

    #[test]
    fn delim_and_cursor_helpers() {
        let mut cursor = [10, 12, 13];
        w35a06_unget_cursor(&mut cursor, -1);
        assert_eq!(cursor[2], 12);
        // At start (12) with ch == -1: does not back up.
        w35a06_unget_cursor(&mut cursor, -1);
        assert_eq!(cursor[2], 12);
        // At start (12) with ch != -1: backs up to 11.
        w35a06_unget_cursor(&mut cursor, 0x41);
        assert_eq!(cursor[2], 11);
        // At begin (10): never backs up.
        cursor[2] = 10;
        w35a06_unget_cursor(&mut cursor, 0x41);
        assert_eq!(cursor[2], 10);

        let mut pushed = Vec::new();
        let r_eof = w35a06_match_delim_or_unget(b':', || 0xffff_ffff, |_| 1, |c| pushed.push(c));
        assert_eq!(r_eof, 0xffff_ff00);
        assert!(pushed.is_empty());

        let r_miss = w35a06_match_delim_or_unget(b':', || 0x00ab_0041, |_| 1, |c| pushed.push(c));
        assert_eq!(r_miss, 0x00ab_0000);
        assert_eq!(pushed, vec![0x00ab_0041]);

        let r_hit = w35a06_match_delim_or_unget(
            b':',
            || u32::from(b':'),
            |b| u32::from(b) + 1,
            |_| panic!("unexpected unget"),
        );
        assert_eq!(r_hit, 0x3b);
    }

    #[test]
    fn lead_trail_and_mode_dispatch() {
        let mut ungot = Vec::new();
        assert_eq!(
            w35a06_match_lead_trail_delim(0x81, 0x40, |_| -1, || 0x41, |c| ungot.push(c),),
            0
        );
        assert_eq!(ungot, vec![0x41, -127]);

        assert_eq!(
            w35a06_match_lead_trail_delim(
                0x81,
                0x40,
                |_| -1,
                || 0x40,
                |_| panic!("unexpected unget"),
            ),
            1
        );

        let mut count = 5;
        assert_eq!(
            w35a06_dispatch_input_mode(2, 0, 0, &mut count, || 11, || 22, || 33),
            11
        );
        assert_eq!(
            w35a06_dispatch_input_mode(3, 0, 0, &mut count, || 11, || 22, || 33),
            22
        );
        assert_eq!(
            w35a06_dispatch_input_mode(4, 5, 0, &mut count, || 11, || 22, || 0x101),
            0x101
        );
        assert_eq!(count, 6);
        assert_eq!(
            w35a06_dispatch_input_mode(4, 9, 0, &mut count, || 11, || 22, || 0x101),
            0x101
        );
        assert_eq!(count, 6);
        assert_eq!(
            w35a06_dispatch_input_mode(7, 0, 0, &mut count, || 11, || 22, || 33),
            0
        );
    }

    #[test]
    fn write_mb_char_stores_and_advances() {
        let mut out = [0i16; 4];
        let mut idx = 0;
        let mut rem = 4;
        let mut seen_mb = 0u16;
        let mut seen_wc_seed = 0u32;
        let r = w35a06_write_mb_char(
            &mut out,
            &mut idx,
            &mut rem,
            0x81,
            2,
            0x1234,
            |_| -1,
            || 0x55,
            |wc, mb, max| {
                seen_wc_seed = *wc;
                seen_mb = mb;
                assert_eq!(max, 2);
                *wc = 0x9999;
                2
            },
        );
        assert_eq!(r, 1);
        assert_eq!(seen_wc_seed, 0x1234_003f);
        assert_eq!(seen_mb, 0x5581);
        assert_eq!(out[0], -127);
        assert_eq!(idx, 1);
        assert_eq!(rem, 3);
    }

    #[test]
    fn unc_root_and_fp_status() {
        let w = |s: &str| s.encode_utf16().collect::<Vec<u16>>();
        assert_eq!(w35a06_is_unc_root(&w("\\\\a\\b")), 1);
        assert_eq!(w35a06_is_unc_root(&w("//srv/shr/")), 1);
        assert_eq!(w35a06_is_unc_root(&w("\\\\srv\\shr\\file")), 0);
        assert_eq!(w35a06_is_unc_root(&w("\\\\\\b\\c")), 0);
        assert_eq!(w35a06_is_unc_root(&w("\\\\srv\\")), 0);
        assert_eq!(w35a06_is_unc_root(&w("\\\\a")), 0);

        assert_eq!(w35a06_fp_status_low5(0x20, 0x3f, 0x3f, true), 0);
        assert_eq!(w35a06_fp_status_low5(0x1f, 0x01, 0, false), 0x10);
    }
}
