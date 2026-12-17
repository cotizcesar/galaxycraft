#![allow(unused_imports)]
use super::super::*;

// ===========================================================================
// Merged from src/wave36/agent04.rs
// ===========================================================================
// Wave 36 translation batch 04 (staging).
//
// Window: queue: 9 addresses, module `runtime.rs`.
//
// Translated (8):
// - `0x007a4200` -> `w36a04_decode_nul_to_utf16`
// - `0x007a5ad0` -> `w36a04_utf8_to_utf16`
// - `0x009f9300` -> `w36a04_vorbis_huff_decode`
// - `0x009f96a0` -> `w36a04_vorbis_book_decodev_set`
// - `0x00ac0550` -> `w36a04_parse_short_hex_id`
// - `0x00acdbc0` -> `w36a04_parse_hex_digest`
// - `0x00ae9d00` -> `w36a04_stream_read_at`
// - `0x00b0b8f0` -> `w36a04_stream_find_start`
//
// Skipped (1):
// - `FUN_00918560`: opaque `in_ECX` bare call chain to non-returning UI
//   callback registration helpers (`FUN_006fa0d0`, `FUN_0087bf20`).

/// Callback for `FUN_00c67c30` (UTF-8 byte -> UTF-16 code unit step).
pub type W36a04StepUtf16Fn<'a> = &'a mut dyn FnMut(u8, &mut u16, &mut u32) -> u32;
/// Callback for `FUN_007a4fa0` (flush pending U+FFFD output when bit `0x4000_0000` is set).
pub type W36a04FlushWriteFn<'a> =
    &'a mut dyn FnMut(&mut usize, &mut [u16], &mut usize, &mut u32, u32) -> u32;
/// Callback for `FUN_007a4620` (emit replacement code point `0xfffd` into UTF-16 slice).
pub type W36a04EmitWriteFn<'a> =
    &'a mut dyn FnMut(u32, &mut [u16], &mut usize, &mut u32, u32) -> u32;
/// Callback for `FUN_007a4370` (bounded UTF-8 -> UTF-16 loop for mode `0`).
pub type W36a04ConvertBoundedFn<'a> =
    &'a mut dyn FnMut(&[u8], usize, &mut [u16], &mut usize, &mut usize, &mut u32, u32) -> u32;

/// Callbacks for UTF-8 to UTF-16 streaming conversion (`w36a04_decode_nul_to_utf16`
/// and `w36a04_utf8_to_utf16`).
pub struct W36a04Utf8Env<'a> {
    /// Models `FUN_00c67c30` (UTF-8 byte -> UTF-16 code unit step; e.g.
    /// `crate::runtime::w35a02_utf8_to_utf16_step`).
    pub step_utf16: W36a04StepUtf16Fn<'a>,
    /// Models `FUN_007a4fa0` (flush pending U+FFFD output when bit `0x4000_0000` is set).
    pub flush_write: W36a04FlushWriteFn<'a>,
    /// Models `FUN_007a4620` (emit replacement code point `0xfffd` into UTF-16 slice).
    pub emit_write: W36a04EmitWriteFn<'a>,
    /// Models `FUN_007a4370` (bounded UTF-8 -> UTF-16 loop for mode `0`).
    pub convert_bounded: W36a04ConvertBoundedFn<'a>,
    /// Models `FUN_007a4f20` (flush pending replacement count when bit `0x4000_0000` is set).
    pub flush_count: &'a mut dyn FnMut(&mut usize, &mut usize, &mut u32, u32) -> u32,
    /// Models `FUN_007a44e0` (count replacement code point `0xfffd`).
    pub emit_count: &'a mut dyn FnMut(&mut usize, &mut u32, u32) -> u32,
}

fn w36a04_initial_status(state: u32) -> u32 {
    if (state & 0x0c00_0000) == 0 {
        if (state & 0x0300_0000) != 0 { 2 } else { 0 }
    } else {
        1
    }
}

fn w36a04_step_prefix(state: &mut u32) -> u32 {
    let bit31 = if (*state & 0x0c00_0000) == 0 {
        0x8000_0000
    } else {
        0
    };
    let next = bit31 | (*state & 0x7fff_ffff);
    *state = next;
    next
}

/// `0x007a4200`: decodes a NUL-terminated UTF-8 byte slice `src` starting at
/// `*src_pos` into UTF-16 `dst[*dst_pos..]`.  Returns `0` on complete decode,
/// `1` if the NUL terminator was reached mid-sequence, `2` if `dst` filled
/// (or a trailing surrogate was pending), or `3` on an invalid byte when
/// `(flags & 1) == 0` (when `(flags & 1) != 0`, invalid bytes emit `U+FFFD`
/// via `emit_replacement`).
#[allow(clippy::too_many_arguments)]
pub fn w36a04_decode_nul_to_utf16(
    src: &[u8],
    src_pos: &mut usize,
    dst: &mut [u16],
    dst_pos: &mut usize,
    state: &mut u32,
    flags: u32,
    step_utf16: W36a04StepUtf16Fn<'_>,
    flush_pending: W36a04FlushWriteFn<'_>,
    emit_replacement: W36a04EmitWriteFn<'_>,
) -> u32 {
    let mut status = w36a04_initial_status(*state);
    if ((*state & 0x4000_0000) != 0 && {
        status = flush_pending(src_pos, dst, dst_pos, state, flags);
        status != 0
    }) || src.get(*src_pos).copied().unwrap_or(0) == 0
    {
        return status;
    }

    loop {
        let prev_state = w36a04_step_prefix(state);
        let byte = src.get(*src_pos).copied().unwrap_or(0);
        let mut code_unit = 0u16;
        let step = step_utf16(byte, &mut code_unit, state);
        let res = if step == 3 {
            if (flags & 1) == 0 {
                return 3;
            }
            let lead = *state >> 31;
            *state &= 0x3fff_ffff;
            let rep = emit_replacement(0xfffd, dst, dst_pos, state, flags);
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
                    *state = prev_state;
                    return 2;
                }
                dst[*dst_pos] = code_unit;
                *dst_pos += 1;
            }
            if step != 2 {
                *src_pos += 1;
            }
            step
        };
        if src.get(*src_pos).copied().unwrap_or(0) == 0 {
            return res;
        }
    }
}

fn w36a04_count_utf8_to_utf16_loop(
    src: &[u8],
    bounded_len: Option<usize>,
    state: &mut u32,
    flags: u32,
    step_utf16: &mut dyn FnMut(u8, &mut u16, &mut u32) -> u32,
    flush_count: &mut dyn FnMut(&mut usize, &mut usize, &mut u32, u32) -> u32,
    emit_count: &mut dyn FnMut(&mut usize, &mut u32, u32) -> u32,
) -> (u32, usize, usize) {
    let mut read = 0usize;
    let mut written = 0usize;
    let mut status = w36a04_initial_status(*state);
    if (*state & 0x4000_0000) != 0 {
        status = flush_count(&mut read, &mut written, state, flags);
        if status != 0 {
            return (status, read, written);
        }
    }
    let has_more = |pos: usize| match bounded_len {
        Some(n) => pos < n,
        None => src.get(pos).copied().unwrap_or(0) != 0,
    };
    while has_more(read) {
        w36a04_step_prefix(state);
        let byte = src.get(read).copied().unwrap_or(0);
        let mut code_unit = 0u16;
        status = step_utf16(byte, &mut code_unit, state);
        if status == 3 {
            if (flags & 1) == 0 {
                status = 3;
                break;
            }
            let lead = *state >> 31;
            *state &= 0x3fff_ffff;
            status = emit_count(&mut written, state, flags);
            if status != 0 {
                if status != 3 {
                    *state = (lead << 31) | (*state & 0x3fff_ffff) | 0x4000_0000;
                }
                break;
            }
            if (lead as u8) != 0 {
                read += 1;
            }
            status = 0;
        } else {
            if status != 1 {
                written += 1;
            }
            if status != 2 {
                read += 1;
            }
        }
    }
    (status, read, written)
}

/// `0x007a5ad0`: dispatches UTF-8 -> UTF-16 conversion or code-unit counting
/// based on `flags`:
/// - `flags & 6 == 0`: bounded input (`src_len`), write UTF-16 to `dst` (`FUN_007a4370`)
/// - `flags & 6 == 2`: bounded input (`src_len`), count UTF-16 units only
/// - `flags & 6 == 4`: NUL-terminated input, write UTF-16 to `dst` (`w36a04_decode_nul_to_utf16`)
/// - `flags & 6 == 6`: NUL-terminated input, count UTF-16 units only
///
/// When `(flags & 8) != 0`, reserves room for and writes a trailing NUL (`0u16`)
/// if `(flags & 2) == 0`, and increments the reported output count.
#[allow(clippy::too_many_arguments)]
pub fn w36a04_utf8_to_utf16(
    src: &[u8],
    src_len: usize,
    dst: &mut [u16],
    out_written: Option<&mut usize>,
    out_read: Option<&mut usize>,
    state: &mut u32,
    flags: u32,
    env: &mut W36a04Utf8Env<'_>,
) -> u32 {
    let mut cap = dst.len();
    if (flags & 0xa) == 8 {
        if cap == 0 {
            if let Some(w) = out_written {
                *w = 0;
            }
            if let Some(r) = out_read {
                *r = 0;
            }
            return 2 - u32::from((*state & 0x0c00_0000) != 0);
        }
        cap -= 1;
    }

    let mut written = 0usize;
    let mut read = 0usize;
    let status = match flags & 6 {
        0 => (env.convert_bounded)(
            src,
            src_len,
            &mut dst[..cap],
            &mut read,
            &mut written,
            state,
            flags,
        ),
        2 => {
            let (s, r, w) = w36a04_count_utf8_to_utf16_loop(
                src,
                Some(src_len),
                state,
                flags,
                env.step_utf16,
                env.flush_count,
                env.emit_count,
            );
            read = r;
            written = w;
            s
        }
        4 => w36a04_decode_nul_to_utf16(
            src,
            &mut read,
            &mut dst[..cap],
            &mut written,
            state,
            flags,
            env.step_utf16,
            env.flush_write,
            env.emit_write,
        ),
        _ => {
            let (s, r, w) = w36a04_count_utf8_to_utf16_loop(
                src,
                None,
                state,
                flags,
                env.step_utf16,
                env.flush_count,
                env.emit_count,
            );
            read = r;
            written = w;
            s
        }
    };

    if (flags & 8) != 0 {
        if (flags & 2) == 0 {
            dst[written] = 0;
        }
        written += 1;
    }
    if let Some(w) = out_written {
        *w = written;
    }
    if let Some(r) = out_read {
        *r = read;
    }
    status
}

/// Vorbis-style codebook descriptor used by `w36a04_vorbis_book_decodev_set`.
pub struct W36a04VorbisCodebook<'a> {
    /// Vector dimension per entry (`*param_1`).
    pub dim: i32,
    /// Number of active entries (`param_1[2]`, `+0x08`).
    pub used_entries: i32,
    /// Quantized value table (`param_1[4]`, `+0x10`), `dim` words per entry.
    pub valuelist: &'a [u32],
    /// Canonical Huffman bit-reversed codewords (`param_1[5]`, `+0x14`).
    pub codes: &'a [u32],
    /// Codeword bit lengths (`param_1[7]`, `+0x1c`).
    pub lens: &'a [i8],
    /// First-level lookup table (`param_1[8]`, `+0x20`).
    pub lookup: &'a [u32],
    /// First-level lookup width in bits (`param_1[9]`, `+0x24`).
    pub lookup_bits: i32,
    /// Maximum codeword length in bits (`param_1[10]`, `+0x28`).
    pub max_bits: i32,
}

/// `0x009f9300`: canonical-Huffman symbol decode using `peek` (`FUN_00aad160`,
/// returning `n` bits or negative on EOF) and `consume` (`FUN_009f0180`).
/// Returns the decoded symbol index or `u32::MAX` on EOF/overrun.
#[allow(clippy::too_many_arguments)]
pub fn w36a04_vorbis_huff_decode(
    lookup: &[u32],
    lookup_bits: i32,
    max_bits: i32,
    limit: i32,
    codes: &[u32],
    lens: &[i8],
    peek: &mut dyn FnMut(i32) -> i32,
    consume: &mut dyn FnMut(i32),
) -> u32 {
    let mut max = max_bits;
    let (mut lo, mut hi): (u32, i32);
    let first = peek(lookup_bits);
    if first < 0 {
        lo = 0;
        hi = limit;
    } else {
        let e = lookup[first as usize];
        if (e as i32) >= 0 {
            if e == 0 {
                return u32::MAX;
            }
            let sym = e.wrapping_sub(1);
            consume(lens[sym as usize] as i32);
            return sym;
        }
        lo = ((e as i32) >> 15 & 0x7fff) as u32;
        hi = limit.wrapping_sub((e & 0x7fff) as i32);
    }

    let mut v = peek(max);
    loop {
        if v >= 0 {
            let x = (v as u32).reverse_bits();
            let mut d = hi.wrapping_sub(lo as i32);
            while d > 1 {
                let half = (d >> 1) as u32;
                let c = codes[(half + lo) as usize];
                if x < c {
                    hi = hi.wrapping_sub(half as i32);
                } else {
                    lo = lo.wrapping_add(half);
                }
                d = hi.wrapping_sub(lo as i32);
            }
            let l = lens[lo as usize] as i32;
            if max < l {
                consume(max);
                return u32::MAX;
            }
            consume(l);
            return lo;
        }
        if max < 2 {
            return u32::MAX;
        }
        max -= 1;
        v = peek(max);
    }
}

/// `0x009f96a0`: Vorbis-style VQ codebook decode (`decodev_set`).  When
/// `book.used_entries < 1`, zeroes `out` and returns `0`.  Otherwise decodes
/// Huffman symbols with `w36a04_vorbis_huff_decode` and copies `book.dim`
/// dwords per symbol from `book.valuelist` into `out`.  Returns `0` on
/// success or `-1` on decode failure.
pub fn w36a04_vorbis_book_decodev_set(
    book: &W36a04VorbisCodebook<'_>,
    out: &mut [u32],
    peek: &mut dyn FnMut(i32) -> i32,
    consume: &mut dyn FnMut(i32),
) -> i32 {
    if book.used_entries < 1 {
        out.fill(0);
        return 0;
    }
    if out.is_empty() {
        return 0;
    }
    if book.dim <= 0 {
        return -1;
    }
    let dim = book.dim as usize;
    let mut i = 0usize;
    while i < out.len() {
        let sym = w36a04_vorbis_huff_decode(
            book.lookup,
            book.lookup_bits,
            book.max_bits,
            book.used_entries,
            book.codes,
            book.lens,
            peek,
            consume,
        );
        if sym == u32::MAX {
            return -1;
        }
        let base = (sym as usize) * dim;
        let mut j = 0usize;
        while j < dim && i < out.len() {
            out[i] = book.valuelist[base + j];
            j += 1;
            i += 1;
        }
    }
    0
}

/// `0x00ac0550`: parses a NUL-terminated ASCII hex string into a 24-byte
/// length-prefixed record (`out[0]` = decoded byte count, `out[1..]` = bytes).
/// Succeeds only when the hex length is even and `2 <= len <= 0x2e` (1..=23
/// decoded bytes); otherwise returns all zeroes.
pub fn w36a04_parse_short_hex_id(cstr: &[u8]) -> [u8; 24] {
    let len = cstr.iter().position(|&b| b == 0).unwrap_or(cstr.len());
    let mut out = [0u8; 24];
    if crate::runtime::w35a04_is_even_hex(cstr, len) && len != 0 && (len & !1) < 0x2f {
        let written = crate::runtime::w35a04_decode_hex(cstr, len, &mut out[1..]);
        out[0] = written as u8;
    }
    out
}

/// 32-byte digest with decoded byte length (`0`, `16`, or `32`) returned by
/// `w36a04_parse_hex_digest`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct W36a04HexDigest {
    pub bytes: [u8; 32],
    pub len: u32,
}

/// `0x00acdbc0`: parses a NUL-terminated ASCII hex digest into a 32-byte
/// buffer plus `len` (`16` or `32` bytes).  Any invalid hex or unsupported
/// byte length leaves the output zeroed.
pub fn w36a04_parse_hex_digest(cstr: &[u8]) -> W36a04HexDigest {
    let len = cstr.iter().position(|&b| b == 0).unwrap_or(cstr.len());
    let mut out = W36a04HexDigest::default();
    if len != 0 && crate::runtime::w35a04_is_even_hex(cstr, len) {
        let half = len >> 1;
        if half == 0 || half == 0x10 || half == 0x20 {
            let written = crate::runtime::w35a04_decode_hex(cstr, len, &mut out.bytes);
            out.len = written as u32;
        }
    }
    out
}

/// Stream state header used by `w36a04_stream_read_at` (`+0x00..+0x34`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct W36a04StreamReadState {
    /// Current 64-bit stream cursor (`in_ECX[0..=1]`).
    pub cur: u64,
    /// Base 64-bit offset added to `offset` (`in_ECX[4..=5]`).
    pub base: u64,
    /// Threshold offset (`in_ECX[6]`); when `cur < threshold`, adds
    /// `threshold - cur` to non-error results.
    pub threshold: u32,
    /// Disabled flag (`in_ECX[7]`): when non-zero, returns `0`.
    pub disabled: u32,
    /// Dispatch mode (`in_ECX[0xc]`): `0` direct, `1` `FUN_00b09640`, `3` `FUN_00b0d300`.
    pub mode: u32,
    /// Non-zero handle/validity flag (`in_ECX[0xd]`).
    pub handle: u32,
}

/// `0x00ae9d00`: 64-bit stream read/offset dispatcher.  Returns `0` when
/// `state.disabled != 0` or `offset == 0`, `-1` when `state.handle == 0` or
/// `state.mode` is not `0`, `1`, or `3`, and otherwise dispatches on
/// `offset + state.base`, adding `state.threshold - state.cur` when the
/// result is not `-1` and `state.cur < state.threshold`.
pub fn w36a04_stream_read_at(
    state: &W36a04StreamReadState,
    offset: u64,
    read_mode1: &mut dyn FnMut(u64) -> i64,
    read_mode3: &mut dyn FnMut(u64) -> i64,
) -> i64 {
    if state.disabled != 0 || offset == 0 {
        return 0;
    }
    if state.handle == 0 {
        return -1;
    }
    let combined = offset.wrapping_add(state.base);
    let mut res = match state.mode {
        0 => combined as i64,
        1 => read_mode1(combined),
        3 => read_mode3(combined),
        _ => return -1,
    };
    if res != -1 && state.cur < state.threshold as u64 {
        res = res.wrapping_add((state.threshold as u64 - state.cur) as i64);
    }
    res
}

/// Cursor state over 28-byte (`[u32; 7]`) stream records used by
/// `w36a04_stream_find_start`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct W36a04StreamCursorState {
    /// Target position in stream A (`in_ECX[6..=7]`).
    pub target_a: u64,
    /// Upper clamp in stream B (`in_ECX[8..=9]`).
    pub limit_b: u64,
    /// Cached record index (`in_ECX[10]`).
    pub cursor_idx: u32,
    /// Cached accumulated A offset (`in_ECX[0xc..=0xd]`).
    pub acc_a: u64,
    /// Cached accumulated B offset (`in_ECX[0xe..=0xf]`).
    pub acc_b: u64,
}

/// `0x00b0b8f0`: locates the starting 28-byte (`[u32; 7]`) record index and
/// accumulated `(acc_a, acc_b)` offsets for `state.target_a`, clamping if
/// `acc_b` exceeds `state.limit_b`.  Models `FUN_00b0bac0` via `scan_from_zero`
/// when `state.target_a < state.acc_a`.
pub fn w36a04_stream_find_start(
    recs: &[[u32; 7]],
    state: &mut W36a04StreamCursorState,
    scan_from_zero: &mut dyn FnMut(u64) -> (u32, u64, u64),
) -> (u32, u64, u64) {
    if recs.is_empty() || (recs.len() < 2 && recs[0][0] == 0) {
        return (0, 0, 0);
    }
    let (mut idx, mut out_a, mut out_b) = if state.target_a < state.acc_a {
        scan_from_zero(state.target_a)
    } else {
        let mut idx = state.cursor_idx;
        let Some(r) = recs.get(idx as usize) else {
            return (idx, state.acc_a, state.acc_b);
        };
        let next_a = state.acc_a.wrapping_add(r[0] as u64);
        if state.target_a < next_a {
            return (idx, state.acc_a, state.acc_b);
        }
        let mut cur_a = next_a;
        let mut cur_b = state.acc_b.wrapping_add(r[1] as u64);
        idx = idx.wrapping_add(1);
        let target_plus_1 = state.target_a.wrapping_add(1);
        while (idx as usize) < recs.len() {
            let cand_a = cur_a.wrapping_add(recs[idx as usize][0] as u64);
            if target_plus_1 <= cand_a {
                break;
            }
            cur_a = cand_a;
            cur_b = cur_b.wrapping_add(recs[idx as usize][1] as u64);
            idx = idx.wrapping_add(1);
        }
        (idx, cur_a, cur_b)
    };

    if state.limit_b < out_b {
        idx = idx.wrapping_sub(1);
        out_a = out_a.wrapping_sub(recs[idx as usize][0] as u64);
        out_b = out_b.wrapping_sub(recs[idx as usize][1] as u64);
    }
    state.cursor_idx = idx;
    state.acc_a = out_a;
    state.acc_b = out_b;
    (idx, out_a, out_b)
}

#[cfg(test)]
mod tests_wave36_agent04 {
    use super::*;

    fn encode_utf16_helper(cp: u32, out_unit: &mut u16, state: &mut u32) -> u32 {
        if (*state & 0x0300_0000) != 0 {
            *out_unit = (0xdc00 + ((cp - 0x10000) & 0x3ff)) as u16;
            *state &= !0x0300_0000;
            return 0;
        }
        if cp <= 0xffff {
            *out_unit = cp as u16;
            0
        } else {
            *out_unit = (0xd800 + ((cp - 0x10000) >> 10)) as u16;
            *state |= 0x0100_0000;
            2
        }
    }

    #[test]
    fn utf8_to_utf16_decode_and_count() {
        // ASCII + 2-byte + 4-byte supplementary char (surrogate pair) + NUL
        let src = b"A\xc3\xa9\xf0\x9f\x98\x80\0";
        let mut dst = [0u16; 8];
        let mut written = 0usize;
        let mut read = 0usize;
        let mut state = 0u32;

        let mut step_fn = |b: u8, out: &mut u16, st: &mut u32| {
            crate::runtime::w35a02_utf8_to_utf16_step(b, out, st, encode_utf16_helper)
        };
        let mut noop_flush_w =
            |_sp: &mut usize, _d: &mut [u16], _dp: &mut usize, _st: &mut u32, _fl: u32| 0u32;
        let mut emit_w = |cp: u32, d: &mut [u16], dp: &mut usize, _st: &mut u32, _fl: u32| -> u32 {
            if *dp >= d.len() {
                return 2;
            }
            d[*dp] = cp as u16;
            *dp += 1;
            0
        };
        let mut noop_bounded = |_s: &[u8],
                                _sl: usize,
                                _d: &mut [u16],
                                _sp: &mut usize,
                                _dp: &mut usize,
                                _st: &mut u32,
                                _fl: u32| 0u32;
        let mut noop_flush_c = |_sp: &mut usize, _dp: &mut usize, _st: &mut u32, _fl: u32| 0u32;
        let mut emit_c = |dp: &mut usize, _st: &mut u32, _fl: u32| -> u32 {
            *dp += 1;
            0
        };

        let mut env = W36a04Utf8Env {
            step_utf16: &mut step_fn,
            flush_write: &mut noop_flush_w,
            emit_write: &mut emit_w,
            convert_bounded: &mut noop_bounded,
            flush_count: &mut noop_flush_c,
            emit_count: &mut emit_c,
        };

        // flags = 4 | 8 = 12: NUL-terminated write + append NUL terminator
        let rc = w36a04_utf8_to_utf16(
            src,
            0,
            &mut dst,
            Some(&mut written),
            Some(&mut read),
            &mut state,
            12,
            &mut env,
        );
        assert_eq!(rc, 0);
        assert_eq!(read, 7);
        assert_eq!(written, 5);
        assert_eq!(&dst[..5], &[0x0041, 0x00e9, 0xd83d, 0xde00, 0]);

        // flags = 2 | 8 = 10: bounded count-only + NUL count
        state = 0;
        let rc = w36a04_utf8_to_utf16(
            b"A\xffB",
            3,
            &mut dst,
            Some(&mut written),
            Some(&mut read),
            &mut state,
            2 | 8 | 1, // replace invalid byte with U+FFFD
            &mut env,
        );
        assert_eq!(rc, 0);
        assert_eq!((read, written), (3, 4));
    }

    #[test]
    fn utf8_to_utf16_capacity_and_error_paths() {
        let mut step_fn = |b: u8, out: &mut u16, st: &mut u32| {
            crate::runtime::w35a02_utf8_to_utf16_step(b, out, st, encode_utf16_helper)
        };
        let mut noop_flush_w =
            |_sp: &mut usize, _d: &mut [u16], _dp: &mut usize, _st: &mut u32, _fl: u32| 0u32;
        let mut emit_w = |cp: u32, d: &mut [u16], dp: &mut usize, _st: &mut u32, _fl: u32| -> u32 {
            if *dp >= d.len() {
                return 2;
            }
            d[*dp] = cp as u16;
            *dp += 1;
            0
        };
        let mut noop_bounded = |_s: &[u8],
                                _sl: usize,
                                _d: &mut [u16],
                                _sp: &mut usize,
                                _dp: &mut usize,
                                _st: &mut u32,
                                _fl: u32| 0u32;
        let mut noop_flush_c = |_sp: &mut usize, _dp: &mut usize, _st: &mut u32, _fl: u32| 0u32;
        let mut emit_c = |dp: &mut usize, _st: &mut u32, _fl: u32| -> u32 {
            *dp += 1;
            0
        };
        let mut env = W36a04Utf8Env {
            step_utf16: &mut step_fn,
            flush_write: &mut noop_flush_w,
            emit_write: &mut emit_w,
            convert_bounded: &mut noop_bounded,
            flush_count: &mut noop_flush_c,
            emit_count: &mut emit_c,
        };

        let mut empty = [];
        let mut state = 0u32;
        let mut written = 99;
        let mut read = 99;
        assert_eq!(
            w36a04_utf8_to_utf16(
                b"abc\0",
                0,
                &mut empty,
                Some(&mut written),
                Some(&mut read),
                &mut state,
                4 | 8,
                &mut env,
            ),
            2
        );
        assert_eq!((written, read), (0, 0));

        let mut sp = 0usize;
        let mut dp = 0usize;
        let mut dst = [0u16; 2];
        state = 0;
        assert_eq!(
            w36a04_decode_nul_to_utf16(
                b"\xff\0",
                &mut sp,
                &mut dst,
                &mut dp,
                &mut state,
                0,
                env.step_utf16,
                env.flush_write,
                env.emit_write,
            ),
            3
        );
    }

    #[test]
    fn vorbis_huff_and_book_decodev_set() {
        // Two-symbol Huffman tree: sym 0 = 1-bit `0`, sym 1 = 2-bit `10` (LSB-first `0b01`),
        // lookup width = 2 bits -> lookup[0b00]=1, lookup[0b10]=1, lookup[0b01]=2, lookup[0b11]=0 (unused).
        // Also test binary search fallback by forcing lookup miss when `first < 0` on 1-bit left?
        // Instead let's test both lookup hit and binary-search fallback cleanly:
        // Bitstream bytes: sym 1 (bits `1, 0` -> 0b01), sym 0 (bit `0`), sym 1 (bits `1, 0` -> 0b01)
        // Packed LSB-first: bits [1, 0, 0, 1, 0] = 0b01001 = 0x09.
        let stream = [0x09u8, 0, 0, 0, 0];
        let bit_cursor = std::cell::RefCell::new([0i32, 0, 0, 0, stream.len() as i32]);
        let lookup = [1u32, 2, 1, 0];
        let codes = [0x0000_0000u32, 0x8000_0000];
        let lens = [1i8, 2];
        let valuelist = [10u32, 20, 30, 40];
        let book = W36a04VorbisCodebook {
            dim: 2,
            used_entries: 2,
            valuelist: &valuelist,
            codes: &codes,
            lens: &lens,
            lookup: &lookup,
            lookup_bits: 2,
            max_bits: 2,
        };

        let mut out = [0u32; 5];
        let rc = w36a04_vorbis_book_decodev_set(
            &book,
            &mut out,
            &mut |nb| {
                let c = bit_cursor.borrow();
                crate::runtime::w35a04_bitread_peek(&stream, c[0], c[1], nb as u32) as i32
            },
            &mut |nb| {
                let mut c = bit_cursor.borrow_mut();
                crate::runtime::w35a03_bit_advance(&mut c, nb);
            },
        );
        assert_eq!(rc, 0);
        // sym1 -> [30, 40], sym0 -> [10, 20], sym1 -> [30] (truncated at out.len()=5)
        assert_eq!(out, [30, 40, 10, 20, 30]);

        // Binary-search fallback path (negative lookup entry -> lo=0, hi=2)
        let neg_lookup = [0x8000_0000u32];
        let cursor2 = std::cell::RefCell::new([0i32, 0, 0, 0, 4]);
        let bs_stream = [0x01u8, 0, 0, 0]; // LSB-first `1, 0` -> bit-reversed = 0x8000_0000 -> sym 1
        let sym = w36a04_vorbis_huff_decode(
            &neg_lookup,
            0,
            2,
            2,
            &codes,
            &lens,
            &mut |nb| {
                let c = cursor2.borrow();
                crate::runtime::w35a04_bitread_peek(&bs_stream, c[0], c[1], nb as u32) as i32
            },
            &mut |nb| {
                let mut c = cursor2.borrow_mut();
                crate::runtime::w35a03_bit_advance(&mut c, nb);
            },
        );
        assert_eq!(sym, 1);
        assert_eq!((cursor2.borrow()[0], cursor2.borrow()[1]), (0, 2));

        // used_entries < 1 zeroes output
        let empty_book = W36a04VorbisCodebook {
            used_entries: 0,
            ..book
        };
        assert_eq!(
            w36a04_vorbis_book_decodev_set(&empty_book, &mut out, &mut |_| -1, &mut |_| {}),
            0
        );
        assert_eq!(out, [0; 5]);
    }

    #[test]
    fn hex_parsers() {
        let short = w36a04_parse_short_hex_id(b"deadBEEF\0");
        assert_eq!(short[0], 4);
        assert_eq!(&short[1..5], &[0xde, 0xad, 0xbe, 0xef]);
        assert_eq!(&short[5..], &[0u8; 19]);

        // Odd or >46 chars rejected
        assert_eq!(w36a04_parse_short_hex_id(b"abc\0"), [0u8; 24]);
        let too_long = [b'a'; 49];
        assert_eq!(w36a04_parse_short_hex_id(&too_long), [0u8; 24]);

        let mut md5_hex = [b'a'; 33];
        md5_hex[32] = 0;
        let d16 = w36a04_parse_hex_digest(&md5_hex);
        assert_eq!(d16.len, 16);
        assert_eq!(&d16.bytes[..16], &[0xaa; 16]);
        assert_eq!(&d16.bytes[16..], &[0u8; 16]);

        let sha_hex = b"00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff\0";
        let d32 = w36a04_parse_hex_digest(sha_hex);
        assert_eq!(d32.len, 32);
        assert_eq!(d32.bytes[0], 0x00);
        assert_eq!(d32.bytes[15], 0xff);
        assert_eq!(d32.bytes[31], 0xff);

        // Unsupported byte length (e.g., 4 bytes = 8 hex chars) -> zeroed
        assert_eq!(
            w36a04_parse_hex_digest(b"deadbeef\0"),
            W36a04HexDigest::default()
        );
    }

    #[test]
    fn stream_read_at_and_find_start() {
        let mut s = W36a04StreamReadState {
            cur: 10,
            base: 100,
            threshold: 25,
            disabled: 0,
            mode: 0,
            handle: 1,
        };
        assert_eq!(
            w36a04_stream_read_at(&s, 5, &mut |_| -1, &mut |_| -1),
            105 + 15
        );
        s.mode = 1;
        assert_eq!(
            w36a04_stream_read_at(&s, 5, &mut |off| (off * 2) as i64, &mut |_| -1),
            210 + 15
        );
        s.mode = 3;
        assert_eq!(w36a04_stream_read_at(&s, 5, &mut |_| -1, &mut |_| -1), -1);
        s.disabled = 1;
        assert_eq!(w36a04_stream_read_at(&s, 5, &mut |_| 99, &mut |_| 99), 0);

        let recs = [
            [10, 100, 0, 0, 0, 0, 0],
            [20, 200, 0, 0, 0, 0, 0],
            [30, 300, 0, 0, 0, 0, 0],
        ];
        let mut cs = W36a04StreamCursorState {
            target_a: 35,
            limit_b: 500,
            cursor_idx: 0,
            acc_a: 0,
            acc_b: 0,
        };
        // Forward scan: rec0(10,100), rec1(30,300), rec2 would reach (60,600) >= 36 so stops at idx=2,
        // and limit_b (500) >= 300 so no clamp.
        let r1 = w36a04_stream_find_start(&recs, &mut cs, &mut |_| unreachable!());
        assert_eq!(r1, (2, 30, 300));
        assert_eq!((cs.cursor_idx, cs.acc_a, cs.acc_b), (2, 30, 300));

        // Target within current record -> early return without mutating state
        cs.target_a = 45;
        let r2 = w36a04_stream_find_start(&recs, &mut cs, &mut |_| unreachable!());
        assert_eq!(r2, (2, 30, 300));

        // Backward target -> scan_from_zero + limit_b clamp
        cs.target_a = 5;
        cs.limit_b = 50;
        let r3 = w36a04_stream_find_start(&recs, &mut cs, &mut |_| (1, 10, 100));
        assert_eq!(r3, (0, 0, 0));
    }
}
