#![allow(unused_imports)]
use super::super::*;

// ===========================================================================
// Merged from src/wave35/agent04.rs
// ===========================================================================
// Wave 35 translation batch 04 (staging).
//
// Window: queue: 12 addresses, module `runtime.rs`.
// Skipped (2):
// - `FUN_00a072c0`: x86 CPUID SIMD function-pointer dispatch table initializer
//   writing opaque `DAT_014126xx` globals.
// - `FUN_00a8bfe0`: bare call chain to non-returning `FUN_00a8b340`
//   (`FUN_007b3e10`) and `FUN_00a92320` with opaque globals `DAT_00f3ca88..94`.

/// `0x009f0200`: peeks `nbits` (0..=32) from a little-endian bitstream at
/// `(byte_pos, bit_pos)` within `buf`, returning `u32::MAX` if `nbits > 32` or
/// insufficient bytes remain.  Masks with the `0x00d7_f7b0` bitmask table.
pub fn w35a04_bitread_peek(buf: &[u8], byte_pos: i32, bit_pos: i32, nbits: u32) -> u32 {
    if nbits > 0x20 {
        return u32::MAX;
    }
    let total_bytes = buf.len() as i32;
    let total_bits = (nbits as i32).wrapping_add(bit_pos);
    if total_bytes.wrapping_sub(4) <= byte_pos {
        if total_bytes.wrapping_sub((total_bits + 7) >> 3) < byte_pos {
            return u32::MAX;
        }
        if total_bits == 0 {
            return 0;
        }
    }
    let tail = &buf[byte_pos as usize..];
    let b = bit_pos as u8;
    let mut v = (tail[0] as u32) >> (b & 0x1f);
    if total_bits > 8 {
        v |= (tail[1] as u32) << (8u8.wrapping_sub(b) & 0x1f);
        if total_bits > 0x10 {
            v |= (tail[2] as u32) << (16u8.wrapping_sub(b) & 0x1f);
            if total_bits > 0x18 {
                v |= (tail[3] as u32) << (24u8.wrapping_sub(b) & 0x1f);
                if total_bits > 0x20 && bit_pos != 0 {
                    v |= (tail[4] as u32) << (32u8.wrapping_sub(b) & 0x1f);
                }
            }
        }
    }
    let mask = if nbits == 32 {
        u32::MAX
    } else {
        (1u32 << nbits).wrapping_sub(1)
    };
    v & mask
}

/// `0x009f11d0`: Vorbis-style VQ codebook decode-and-accumulate.  Repeatedly
/// invokes `decode_entry` (models `FUN_009f1bc0`) and adds the `dim`-element
/// vector at `valuelist[entry * dim..]` into `out` until at least `n` floats
/// are written.  Returns `0` on success, or `-1` on EOF (`decode_entry == -1`).
pub fn w35a04_vq_decode_add(
    dim: i32,
    used_entries: i32,
    valuelist: &[f32],
    out: &mut [f32],
    n: i32,
    decode_entry: &mut dyn FnMut() -> i32,
) -> i32 {
    if used_entries <= 0 || n <= 0 {
        return 0;
    }
    if dim <= 0 {
        return -1;
    }
    let d = dim as usize;
    let limit = n as usize;
    let mut i6 = 0usize;
    while i6 < limit {
        let entry = decode_entry();
        if entry == -1 {
            return -1;
        }
        let base = (entry as usize) * d;
        for j in 0..d {
            out[i6] += valuelist[base + j];
            i6 += 1;
        }
    }
    0
}

/// `0x00a19970`: computes masked SSD over 256 `i16` coefficients (`coeff` at
/// `+0x748` and `dqcoeff` at `+0x14e4` in the block state) by delegating to
/// `w34a14_masked_ssd` (`0x004b_d548`).
pub fn w35a04_block_masked_ssd(
    coeff: &[i16],
    dqcoeff: &[i16],
    mask_pair: u32,
    lane7_nonzero: bool,
) -> i32 {
    let lo = mask_pair as u16;
    let hi = (mask_pair >> 16) as u16;
    crate::runtime::w34a14_masked_ssd(coeff, dqcoeff, lo, hi, lane7_nonzero)
}

/// `0x00a19990`: computes SSD over two 128-`i16` arrays (`+0x520` and
/// `+0x1320` in the block state) by delegating to `w34a15_ssd_128`
/// (`0x004b_d618`).
pub fn w35a04_block_ssd_128(a: &[i16], b: &[i16]) -> i32 {
    crate::runtime::w34a15_ssd_128(a, b)
}

/// `0x00ac7d20`: when `len == 0`, copies the 24-byte default (`+0x2c..+0x44`)
/// into `out_buf[offset..offset + 24]` and returns `true`.  Otherwise checks
/// `(len >> 1) <= max_bytes` (`*(param_3 + 0xc)`), invokes `parse_hex`
/// (models `FUN_00ac04e0`), and if `len` bytes are consumed sets `*flag = true`
/// (`+0x28`) and returns `true`.
#[allow(clippy::too_many_arguments)]
pub fn w35a04_parse_hex_or_default(
    text: &[u8],
    len: u32,
    max_bytes: u32,
    offset: usize,
    default_24: &[u8; 24],
    out_buf: &mut [u8],
    flag: &mut bool,
    parse_hex: &mut dyn FnMut(&[u8], u32) -> u32,
) -> bool {
    if len == 0 {
        out_buf[offset..offset + 24].copy_from_slice(default_24);
        return true;
    }
    if (len >> 1) <= max_bytes && parse_hex(text, len) == len {
        *flag = true;
        return true;
    }
    false
}

/// `0x00b09640`: segmented 64-bit stream range read/position calculator.
/// Each entry in `recs` is 7 `u32` dwords (`[len_a, len_b, ..., flag]`).
/// Models `FUN_00b0b8f0` (`find_start`), `FUN_00b0bb60` (`accumulate_until`),
/// `FUN_00aeadf0` (`seek_fn`), and `FUN_00ae9d00` (`read_inner`).
#[allow(clippy::too_many_arguments)]
pub fn w35a04_stream_read_range(
    recs: &[[u32; 7]],
    max_end: u64,
    pos_a: u64,
    pos_b: u64,
    len: u64,
    find_start: &mut dyn FnMut() -> (u32, u64, u64),
    accumulate_until: &mut dyn FnMut(u64) -> u32,
    seek_fn: &mut dyn FnMut(u64) -> (i32, u64),
    read_inner: &mut dyn FnMut(u64) -> i64,
) -> i32 {
    if recs.is_empty() {
        return -1;
    }
    if recs.len() < 2 && recs[0][0] == 0 {
        if recs[0][6] == 0 {
            return -1;
        }
        return read_inner(len) as i32;
    }
    let (start_idx, acc_a, acc_b) = find_start();
    if start_idx as usize == recs.len() {
        return 0;
    }
    let r = &recs[start_idx as usize];
    let delta_b = pos_b.wrapping_sub(acc_b);
    let delta_a_lo = pos_a.wrapping_sub(acc_a) as i32;
    let rec_end_b = acc_b.wrapping_add(r[1] as u64);
    let req_end_b = pos_b.wrapping_add(len);
    if rec_end_b < req_end_b {
        let mut n = len;
        if max_end < req_end_b {
            n = max_end.wrapping_sub(pos_b);
        }
        let end_idx = accumulate_until(pos_b.wrapping_add(n).wrapping_sub(1));
        let mut total = (r[0] as i32).wrapping_sub(delta_a_lo);
        let next_idx = start_idx.wrapping_add(1);
        if end_idx < next_idx {
            return total;
        }
        for k in next_idx..=end_idx {
            total = total.wrapping_add(recs[k as usize][0] as i32);
        }
        return total;
    }
    if r[6] == 0 {
        return (r[0] as i32).wrapping_sub(delta_a_lo);
    }
    let (status, seek_a) = seek_fn(delta_b);
    if status != 0 {
        return status;
    }
    let sum_a = seek_a.wrapping_add(acc_a);
    let extra = if sum_a <= pos_a {
        0
    } else {
        (sum_a as u32).wrapping_sub(pos_a as u32) as i32
    };
    let inner = read_inner(len);
    let base = if inner != -1 {
        inner as i32
    } else {
        (r[0] as i32).wrapping_sub(delta_a_lo)
    };
    base.wrapping_add(extra)
}

/// Writes a clamped `[start, end)` range into `out[slot]` as `[lo, hi, len]`.
fn w35a04_write_clamped_range(
    out: &mut [[u32; 4]],
    slot: usize,
    q_start: u64,
    q_end: u64,
    iv_start: u64,
    iv_end: u64,
) {
    let start = if iv_start <= q_start {
        q_start
    } else {
        iv_start
    };
    let end = if q_end <= iv_end { q_end } else { iv_end };
    out[slot][0] = start as u32;
    out[slot][1] = (start >> 32) as u32;
    out[slot][2] = (end as u32).wrapping_sub(start as u32);
}

/// `0x00b4c820`: queries a 32-byte range table (`w34a45_record_count` /
/// `w34a45_read_record_pairs`) against `query = [start_lo, start_hi, len, _]`.
/// When `invert == false`, outputs intersections with the complement gaps in
/// `[0, base_start + base_len)`; when `invert == true`, intersects directly
/// with the table's intervals.  Returns `(0, total_matched_count)`.
#[allow(clippy::too_many_arguments)]
pub fn w35a04_query_ranges(
    query: [u32; 4],
    base_start: u64,
    base_len: u32,
    table_rows: &[u8],
    table_begin: i32,
    table_end: i32,
    invert: bool,
    out: &mut [[u32; 4]],
) -> (i32, u32) {
    let count = crate::runtime::w34a45_record_count(table_begin, table_end);
    let q_start = ((query[1] as u64) << 32) | (query[0] as u64);
    let q_end = q_start.wrapping_add(query[2] as u64);
    let cap = out.len();
    let mut matched = 0u32;

    if !invert {
        if count == 0 {
            if cap != 0 {
                out[0] = query;
            }
            return (0, 1);
        }
        let pair_u64 = |idx: u32| -> (u64, u64) {
            let (a, b) = crate::runtime::w34a45_read_record_pairs(table_rows, idx as usize)
                .expect("table_rows record in bounds");
            (
                ((a[1] as u64) << 32) | (a[0] as u64),
                ((b[1] as u64) << 32) | (b[0] as u64),
            )
        };
        let end_total = base_start.wrapping_add(base_len as u64);
        for i in 0..=count {
            let (gap_start, gap_end) = if i == 0 {
                let (a0, _) = pair_u64(0);
                if a0 == 0 {
                    continue;
                }
                (0u64, a0)
            } else if i == count {
                let (_, b_last) = pair_u64(count - 1);
                if b_last == end_total {
                    continue;
                }
                (b_last, end_total)
            } else {
                let (_, b_prev) = pair_u64(i - 1);
                let (a_cur, _) = pair_u64(i);
                (b_prev, a_cur)
            };
            if q_start < gap_end && gap_start < q_end {
                if (matched as usize) < cap {
                    w35a04_write_clamped_range(
                        out,
                        matched as usize,
                        q_start,
                        q_end,
                        gap_start,
                        gap_end,
                    );
                }
                matched += 1;
            }
        }
        return (0, matched);
    }

    for i in 0..count {
        let (a, b) = crate::runtime::w34a45_read_record_pairs(table_rows, i as usize)
            .expect("table_rows record in bounds");
        let iv_start = ((a[1] as u64) << 32) | (a[0] as u64);
        let iv_end = ((b[1] as u64) << 32) | (b[0] as u64);
        if q_start < iv_end && iv_start < q_end {
            if (matched as usize) < cap {
                w35a04_write_clamped_range(out, matched as usize, q_start, q_end, iv_start, iv_end);
            }
            matched += 1;
        }
    }
    (0, matched)
}

/// `0x00b4f5d0`: command dispatch (`0..=7`) for active/bounds/range validation
/// on a 64-bit bounded range stream.  `check_a` models `FUN_00b4ef50` and
/// `check_b` models `FUN_00b4eef0` (`w34a45_range_check`).
pub fn w35a04_range_stream_ctrl(
    cmd: u32,
    active: bool,
    base_start: u64,
    base_len: u32,
    query: Option<[u32; 3]>,
    check_a: &dyn Fn(u64, u64) -> bool,
    check_b: &dyn Fn(u64, u64) -> bool,
) -> i32 {
    let check_subrange = |check: &dyn Fn(u64, u64) -> bool| -> i32 {
        if !active {
            return -1;
        }
        if base_len == 0 {
            return -3;
        }
        let Some([q_lo, q_hi, q_len]) = query else {
            return -2;
        };
        let q_start = ((q_hi as u64) << 32) | (q_lo as u64);
        let q_end = q_start.wrapping_add(q_len as u64);
        let base_end = base_start.wrapping_add(base_len as u64);
        if q_start < base_start || base_end < q_end {
            return -2;
        }
        if check(q_start, q_end) { -3 } else { 0 }
    };
    let check_full = |check: &dyn Fn(u64, u64) -> bool| -> i32 {
        if !active {
            return -1;
        }
        if base_len == 0 {
            return -3;
        }
        let base_end = base_start.wrapping_add(base_len as u64);
        if check(base_start, base_end) { -3 } else { 0 }
    };

    match cmd {
        0 => -3,
        1 | 2 => {
            if active {
                -1
            } else {
                0
            }
        }
        3 => {
            if active {
                0
            } else {
                -1
            }
        }
        4 => check_full(check_a),
        5 => check_full(check_b),
        6 => check_subrange(check_a),
        7 => check_subrange(check_b),
        _ => -2,
    }
}

fn w35a04_hex_nibble(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

/// `0x00b8eeb0`: decodes `len` ASCII hex bytes from `text` into `out`,
/// returning the number of bytes written (`len / 2`), or `0` if `len` is odd
/// or any character is not a hex digit.
pub fn w35a04_decode_hex(text: &[u8], len: usize, out: &mut [u8]) -> usize {
    if (len & 1) != 0 {
        return 0;
    }
    let mut written = 0usize;
    let mut i = 0usize;
    while i < len {
        let Some(hi) = w35a04_hex_nibble(text[i]) else {
            return 0;
        };
        let Some(lo) = w35a04_hex_nibble(text[i + 1]) else {
            return 0;
        };
        out[written] = (hi << 4) | lo;
        written += 1;
        i += 2;
    }
    written
}

/// `0x00b8ef50`: returns `true` iff `len` is even and every byte in
/// `text[..len]` is an ASCII hex digit (`0-9`, `a-f`, `A-F`).
pub fn w35a04_is_even_hex(text: &[u8], len: usize) -> bool {
    if (len & 1) != 0 {
        return false;
    }
    text[..len].iter().all(|&b| w35a04_hex_nibble(b).is_some())
}

#[cfg(test)]
mod tests_wave35_agent04 {
    use super::*;

    #[test]
    fn bitread_peek() {
        let buf = [0xab, 0xcd, 0xef, 0x12, 0x34, 0x56];
        assert_eq!(w35a04_bitread_peek(&buf, 0, 0, 0), 0);
        assert_eq!(w35a04_bitread_peek(&buf, 0, 0, 8), 0xab);
        assert_eq!(w35a04_bitread_peek(&buf, 0, 4, 12), 0xcda);
        assert_eq!(w35a04_bitread_peek(&buf, 0, 0, 32), 0x12ef_cdab);
        assert_eq!(w35a04_bitread_peek(&buf, 1, 4, 32), 0x6341_2efc);
        assert_eq!(w35a04_bitread_peek(&buf, 0, 0, 33), u32::MAX);
        assert_eq!(w35a04_bitread_peek(&buf, 2, 4, 32), u32::MAX);
        assert_eq!(w35a04_bitread_peek(&buf, 5, 0, 16), u32::MAX);
        assert_eq!(w35a04_bitread_peek(&buf, 6, 0, 0), 0);
    }

    #[test]
    fn vq_decode_add() {
        let table = [1.0f32, 2.0, 3.0, 10.0, 20.0, 30.0];
        let mut out = [0.5f32; 6];
        let mut seq = [1i32, 0].into_iter();
        let rc = w35a04_vq_decode_add(3, 2, &table, &mut out, 6, &mut || seq.next().unwrap_or(-1));
        assert_eq!(rc, 0);
        assert_eq!(out, [10.5, 20.5, 30.5, 1.5, 2.5, 3.5]);

        let mut eof = [0i32].into_iter();
        assert_eq!(
            w35a04_vq_decode_add(3, 2, &table, &mut out, 6, &mut || eof.next().unwrap_or(-1)),
            -1
        );
    }

    #[test]
    fn block_ssd_wrappers() {
        let a = [4i16; 256];
        let b = [1i16; 256];
        assert_eq!(w35a04_block_masked_ssd(&a, &b, 0x0001_0000, false), 240 * 9);
        assert_eq!(w35a04_block_ssd_128(&a[..128], &b[..128]), 128 * 9);
    }

    #[test]
    fn parse_hex_or_default() {
        let def = [7u8; 24];
        let mut out = [0u8; 32];
        let mut flag = false;
        assert!(w35a04_parse_hex_or_default(
            b"",
            0,
            4,
            4,
            &def,
            &mut out,
            &mut flag,
            &mut |_, _| 0,
        ));
        assert_eq!(&out[4..28], &def);
        assert!(!flag);

        assert!(w35a04_parse_hex_or_default(
            b"deadbeef",
            8,
            4,
            0,
            &def,
            &mut out,
            &mut flag,
            &mut |_, n| n,
        ));
        assert!(flag);

        assert!(!w35a04_parse_hex_or_default(
            b"deadbeef",
            8,
            3,
            0,
            &def,
            &mut out,
            &mut flag,
            &mut |_, n| n,
        ));
    }

    #[test]
    fn stream_read_range() {
        let recs = [[100, 50, 0, 0, 0, 0, 1], [200, 50, 0, 0, 0, 0, 1]];
        // Single-segment path (end_b >= req_end_b)
        let r1 = w35a04_stream_read_range(
            &recs,
            100,
            10,
            10,
            20,
            &mut || (0, 0, 0),
            &mut |_| 0,
            &mut |_| (0, 0),
            &mut |n| n as i64,
        );
        assert_eq!(r1, 20);

        // Multi-segment path (end_b < req_end_b)
        let r2 = w35a04_stream_read_range(
            &recs,
            100,
            10,
            10,
            80,
            &mut || (0, 0, 0),
            &mut |_| 1,
            &mut |_| (0, 0),
            &mut |_| -1,
        );
        assert_eq!(r2, 290);
    }

    #[test]
    fn query_ranges() {
        let mut rows = vec![0u8; 64];
        let write_u32 = |buf: &mut [u8], off: usize, v: u32| {
            buf[off..off + 4].copy_from_slice(&v.to_le_bytes());
        };
        // Record 0: [10, 20)
        write_u32(&mut rows, 0, 10);
        write_u32(&mut rows, 0x10, 20);
        // Record 1: [30, 40)
        write_u32(&mut rows, 0x20, 30);
        write_u32(&mut rows, 0x30, 40);

        let mut out = [[0u32; 4]; 4];
        let (rc, n) = w35a04_query_ranges([5, 0, 30, 0], 0, 50, &rows, 0, 64, false, &mut out);
        assert_eq!((rc, n), (0, 2));
        assert_eq!(&out[0][..3], &[5, 0, 5]); // [5, 10)
        assert_eq!(&out[1][..3], &[20, 0, 10]); // [20, 30)

        let (rc2, n2) = w35a04_query_ranges([5, 0, 30, 0], 0, 50, &rows, 0, 64, true, &mut out);
        assert_eq!((rc2, n2), (0, 2));
        assert_eq!(&out[0][..3], &[10, 0, 10]); // [10, 20)
        assert_eq!(&out[1][..3], &[30, 0, 5]); // [30, 35)
    }

    #[test]
    fn range_stream_ctrl() {
        let t = |_: u64, _: u64| true;
        let f = |_: u64, _: u64| false;
        assert_eq!(w35a04_range_stream_ctrl(0, true, 0, 10, None, &f, &f), -3);
        assert_eq!(w35a04_range_stream_ctrl(1, false, 0, 10, None, &f, &f), 0);
        assert_eq!(w35a04_range_stream_ctrl(1, true, 0, 10, None, &f, &f), -1);
        assert_eq!(w35a04_range_stream_ctrl(3, true, 0, 10, None, &f, &f), 0);
        assert_eq!(w35a04_range_stream_ctrl(4, true, 0, 10, None, &t, &f), -3);
        assert_eq!(
            w35a04_range_stream_ctrl(6, true, 10, 20, Some([5, 0, 4]), &f, &f),
            -2
        );
        assert_eq!(
            w35a04_range_stream_ctrl(7, true, 10, 20, Some([12, 0, 8]), &f, &t),
            -3
        );
        assert_eq!(
            w35a04_range_stream_ctrl(7, true, 10, 20, Some([12, 0, 8]), &f, &f),
            0
        );
    }

    #[test]
    fn hex_decode_and_validate() {
        assert!(w35a04_is_even_hex(b"09afAF", 6));
        assert!(w35a04_is_even_hex(b"", 0));
        assert!(!w35a04_is_even_hex(b"09a", 3));
        assert!(!w35a04_is_even_hex(b"09ag", 4));

        let mut out = [0u8; 4];
        assert_eq!(w35a04_decode_hex(b"0aFf12", 6, &mut out), 3);
        assert_eq!(&out[..3], &[0x0a, 0xff, 0x12]);
        assert_eq!(w35a04_decode_hex(b"0aF", 3, &mut out), 0);
        assert_eq!(w35a04_decode_hex(b"0aFz", 4, &mut out), 0);
    }
}
