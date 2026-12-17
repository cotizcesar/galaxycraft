#![allow(unused_imports)]
use super::super::*;

// ===========================================================================
// Merged from src/wave35/agent01.rs
// ===========================================================================
// Wave 35 translation batch 01 (target: `src/client.rs`).
//
// Translated: `0x0057bf50`, `0x007a4790`, `0x007a5e60`, `0x0095cda0`,
// `0x009607a0`, `0x009a19d0`.
//
// Skipped:
// - FUN_00572bd0: SEH frame and bare call chain over opaque globals ending in
//   non-returning FUN_00c86b6e.
// - FUN_0058fef0: `patches=4` with a non-returning branch at FUN_005b4cd0 and
//   obfuscated coordinate decode (FUN_004a97c0).
// - FUN_00598440: SEH stub ending in `invalidInstructionException`.
// - FUN_00612a30: STL/SEH glue (`patches=130`) with vtable calls and multiple
//   non-returning calls.
// - FUN_0063ce60: bare `rdtsc` + non-returning call FUN_00c87420 (`patches=22`).
// - FUN_0064bae0: SEH frame (`patches=10`) ending in non-returning FUN_00538810.

/// `0x0057bf50`: destroys all images linked from `image_head`, decodes the
/// sprite's obfuscated position word into a tile row (`floor_div_32(y)` clamped
/// to `0..map_height_tiles`), and—when `row <= 0xff`—unlinks the sprite from
/// its row bucket and inserts it into the free pool.
#[allow(clippy::too_many_arguments)]
pub fn w35a01_sprite_destroy(
    image_head: usize,
    pos_word: u32,
    map_height_tiles: u16,
    next_image: impl Fn(usize) -> usize,
    mut destroy_image: impl FnMut(usize),
    guard: impl FnOnce(u32, u32) -> (u32, u32),
    table_u16: impl Fn(usize) -> u16,
    unlink_row: impl FnOnce(usize),
    insert_free: impl FnOnce(),
) {
    let mut cur = image_head;
    while cur != 0 {
        let next = next_image(cur);
        destroy_image(cur);
        cur = next;
    }

    let (l10, l8) = guard(0xea28_f948, 0xca6e_b03f);
    let low = pos_word & 0xffff;
    let t_lo = table_u16((l8 >> 20) as usize) as u32;
    let t_hi = table_u16(2 + (l8 & 0xfff) as usize) as u32;
    let lhs = ((pos_word >> 16) ^ low.wrapping_sub(t_lo)) & 0xffff;
    let rhs = low
        .wrapping_mul(2)
        .wrapping_add(t_hi.wrapping_mul(0xffff_fe00));
    let decoded = (((lhs ^ rhs) << 16) | low) ^ l10;
    let _tag =
        ((decoded >> 16 ^ 0xf948u32.wrapping_sub(decoded & 0xffff)) << 16) | (decoded & 0xffff);

    let y = (decoded as u16 as i16) as i32;
    let mut row = (((y >> 31) & 0x1f).wrapping_add(y)) >> 5;
    if row < 0 {
        row = 0;
    } else {
        let limit = map_height_tiles as i32;
        if limit <= row {
            row = limit.wrapping_sub(1);
        }
        if (row as u32) > 0xff {
            return;
        }
    }
    unlink_row(row as usize);
    insert_free();
}

/// Callback for FUN_007a51a0 (flush pending U+FFFD output when bit `0x4000_0000` is set).
pub type W35a01FlushWriteFn<'a> =
    &'a mut dyn FnMut(&mut usize, &mut [u32], &mut usize, &mut u32, u32) -> u32;
/// Callback for FUN_007a4bb0 (emit replacement code point `0xfffd` into output slice).
pub type W35a01EmitWriteFn<'a> =
    &'a mut dyn FnMut(u32, &mut [u32], &mut usize, &mut u32, u32) -> u32;
/// Callback for FUN_007a4900 (bounded UTF-8 -> UTF-32 loop for mode `0`).
pub type W35a01ConvertBoundedFn<'a> =
    &'a mut dyn FnMut(&[u8], usize, &mut [u32], &mut usize, &mut usize, &mut u32, u32) -> u32;

/// Callbacks for unresolved UTF-8/UTF-32 conversion helpers in `0x007a4790`
/// and `0x007a5e60`.
pub struct W35a01Utf8Env<'a> {
    /// Models FUN_007a51a0 (flush pending U+FFFD output when bit `0x4000_0000` is set).
    pub flush_write: W35a01FlushWriteFn<'a>,
    /// Models FUN_007a4bb0 (emit replacement code point `0xfffd` into output slice).
    pub emit_write: W35a01EmitWriteFn<'a>,
    /// Models FUN_007a4900 (bounded UTF-8 -> UTF-32 loop for mode `0`).
    pub convert_bounded: W35a01ConvertBoundedFn<'a>,
    /// Models FUN_007a5120 (flush pending replacement count when bit `0x4000_0000` is set).
    pub flush_count: &'a mut dyn FnMut(&mut usize, &mut usize, &mut u32, u32) -> u32,
    /// Models FUN_007a4a70 (count replacement code point `0xfffd`).
    pub emit_count: &'a mut dyn FnMut(&mut usize, &mut u32, u32) -> u32,
}

fn w35a01_initial_status(state: u32) -> u32 {
    if (state & 0x0c00_0000) == 0 {
        if (state & 0x0300_0000) != 0 { 2 } else { 0 }
    } else {
        1
    }
}

fn w35a01_step_prefix(state: &mut u32) -> u32 {
    let bit31 = if (*state & 0x0c00_0000) == 0 {
        0x8000_0000
    } else {
        0
    };
    let next = bit31 | (*state & 0x7fff_ffff);
    *state = next;
    next
}

/// `0x007a4790`: decodes a NUL-terminated UTF-8 byte slice `src` starting at
/// `*src_pos` into `dst[*dst_pos..]`.  Returns 0 on complete decode, 1 if the
/// NUL terminator was reached mid-sequence, 2 if `dst` filled, or 3 on an
/// invalid byte when `(flags & 1) == 0` (when `(flags & 1) != 0`, invalid
/// bytes emit `U+FFFD` via `emit_write`).
#[allow(clippy::too_many_arguments)]
pub fn w35a01_decode_nul_to_utf32(
    src: &[u8],
    src_pos: &mut usize,
    dst: &mut [u32],
    dst_pos: &mut usize,
    state: &mut u32,
    flags: u32,
    flush_pending: W35a01FlushWriteFn<'_>,
    emit_replacement: W35a01EmitWriteFn<'_>,
) -> u32 {
    let mut status = w35a01_initial_status(*state);
    if ((*state & 0x4000_0000) != 0 && {
        status = flush_pending(src_pos, dst, dst_pos, state, flags);
        status != 0
    }) || src.get(*src_pos).copied().unwrap_or(0) == 0
    {
        return status;
    }

    loop {
        let prev_state = w35a01_step_prefix(state);
        let byte = src.get(*src_pos).copied().unwrap_or(0);
        let mut cp = 0u32;
        let step = crate::client::w34a04_utf8_step(byte, &mut cp, state);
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
                dst[*dst_pos] = cp;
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

fn w35a01_count_utf8_loop(
    src: &[u8],
    bounded_len: Option<usize>,
    state: &mut u32,
    flags: u32,
    flush_count: &mut dyn FnMut(&mut usize, &mut usize, &mut u32, u32) -> u32,
    emit_count: &mut dyn FnMut(&mut usize, &mut u32, u32) -> u32,
) -> (u32, usize, usize) {
    let mut read = 0usize;
    let mut written = 0usize;
    let mut status = w35a01_initial_status(*state);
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
        w35a01_step_prefix(state);
        let byte = src.get(read).copied().unwrap_or(0);
        let mut cp = 0u32;
        status = crate::client::w34a04_utf8_step(byte, &mut cp, state);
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

/// `0x007a5e60`: dispatches UTF-8 -> UTF-32 conversion or code-point counting
/// based on `flags`:
/// - `flags & 6 == 0`: bounded input (`src_len`), write to `dst`
/// - `flags & 6 == 2`: bounded input (`src_len`), count only
/// - `flags & 6 == 4`: NUL-terminated input, write to `dst` (`0x007a4790`)
/// - `flags & 6 == 6`: NUL-terminated input, count only
///
/// When `(flags & 8) != 0`, reserves room for and writes a trailing NUL (`0`)
/// if `(flags & 2) == 0`, and increments the reported output count.
#[allow(clippy::too_many_arguments)]
pub fn w35a01_utf8_to_utf32(
    src: &[u8],
    src_len: usize,
    dst: &mut [u32],
    out_written: Option<&mut usize>,
    out_read: Option<&mut usize>,
    state: &mut u32,
    flags: u32,
    env: &mut W35a01Utf8Env<'_>,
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
            let (s, r, w) = w35a01_count_utf8_loop(
                src,
                Some(src_len),
                state,
                flags,
                env.flush_count,
                env.emit_count,
            );
            read = r;
            written = w;
            s
        }
        4 => w35a01_decode_nul_to_utf32(
            src,
            &mut read,
            &mut dst[..cap],
            &mut written,
            state,
            flags,
            env.flush_write,
            env.emit_write,
        ),
        _ => {
            let (s, r, w) =
                w35a01_count_utf8_loop(src, None, state, flags, env.flush_count, env.emit_count);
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

/// Byte sub-slice reference populated by `0x0095cda0` (`offset`, `size`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct W35a01FontBuf {
    pub offset: usize,
    pub size: usize,
}

/// Font table directory and CFF state initialized by `0x0095cda0`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct W35a01FontInfo {
    pub fontstart: usize,
    pub num_glyphs: u32,
    pub loca: u32,
    pub head: u32,
    pub glyf: u32,
    pub hhea: u32,
    pub hmtx: u32,
    pub kern: u32,
    pub index_map: u32,
    pub index_to_loc_format: u32,
    pub cff: W35a01FontBuf,
    pub charstrings: W35a01FontBuf,
    pub gsubrs: W35a01FontBuf,
    pub subrs: W35a01FontBuf,
    pub fontdicts: W35a01FontBuf,
    pub fdselect: W35a01FontBuf,
}

#[derive(Clone, Copy)]
struct W35a01BufCursor<'a> {
    data: &'a [u8],
    base: usize,
    cursor: usize,
    size: usize,
}

impl<'a> W35a01BufCursor<'a> {
    fn new(data: &'a [u8], buf: W35a01FontBuf) -> Self {
        Self {
            data,
            base: buf.offset,
            cursor: 0,
            size: buf.size,
        }
    }

    fn byte_at(&self, rel: usize) -> u8 {
        if rel < self.size {
            self.data.get(self.base + rel).copied().unwrap_or(0)
        } else {
            0
        }
    }

    fn get8(&mut self) -> u8 {
        if self.cursor < self.size {
            let v = self.byte_at(self.cursor);
            self.cursor += 1;
            v
        } else {
            0
        }
    }

    fn peek8(&self) -> u8 {
        if self.cursor < self.size {
            self.byte_at(self.cursor)
        } else {
            0
        }
    }

    fn seek(&mut self, pos: i32) {
        if pos >= 0 && (pos as usize) <= self.size {
            self.cursor = pos as usize;
        } else {
            self.cursor = self.size;
        }
    }

    fn skip(&mut self, delta: i32) {
        let next = (self.cursor as i32).wrapping_add(delta);
        self.seek(next);
    }

    fn get_be(&mut self, n: usize) -> u32 {
        let mut v = 0u32;
        for _ in 0..n {
            v = (v << 8) | self.get8() as u32;
        }
        v
    }

    fn range(&self, off: usize, len: usize) -> W35a01FontBuf {
        if off <= self.size && len <= self.size - off {
            W35a01FontBuf {
                offset: self.base + off,
                size: len,
            }
        } else {
            W35a01FontBuf::default()
        }
    }

    fn cff_get_index(&mut self) -> W35a01FontBuf {
        let start = self.cursor;
        let b0 = self.get8() as usize;
        let b1 = self.get8() as usize;
        let count = (b0 << 8) | b1;
        if count != 0 {
            let offsize = self.get8() as usize;
            let mut cur = self.cursor + count * offsize;
            if cur > self.size {
                cur = self.size;
            }
            self.cursor = cur;
            let off = self.get_be(offsize) as i32;
            let next = (self.cursor as i32).wrapping_add(off).wrapping_sub(1);
            self.seek(next);
        }
        self.range(start, self.cursor - start)
    }

    fn cff_int(&mut self) -> i32 {
        let b0 = self.get8() as i32;
        if (0x20..=0xf6).contains(&b0) {
            b0 - 0x8b
        } else if (0xf7..=0xfa).contains(&b0) {
            b0 * 0x100 - 0xf694 + self.get8() as i32
        } else if (0xfb..=0xfe).contains(&b0) {
            b0 * -0x100 + 0xfa94 - self.get8() as i32
        } else if b0 == 0x1c {
            let hi = self.get8() as u32;
            let lo = self.get8() as u32;
            ((hi << 8) | lo) as i32
        } else if b0 == 0x1d {
            let b1 = self.get8() as u32;
            let b2 = self.get8() as u32;
            let b3 = self.get8() as u32;
            let b4 = self.get8() as u32;
            ((b1 << 24) | (b2 << 16) | (b3 << 8) | b4) as i32
        } else {
            0
        }
    }

    fn cff_skip_operand(&mut self) {
        if self.peek8() == 0x1e {
            self.skip(1);
            while self.cursor < self.size {
                let v = self.get8();
                if (v & 0xf) == 0xf || (v & 0xf0) == 0xf0 {
                    break;
                }
            }
        } else {
            self.cff_int();
        }
    }

    fn dict_get(&mut self, key: u32) -> W35a01FontBuf {
        self.seek(0);
        while self.cursor < self.size {
            let start = self.cursor;
            while self.peek8() >= 0x1c {
                self.cff_skip_operand();
            }
            let end = self.cursor;
            let mut op = self.get8() as u32;
            if op == 12 {
                op = (self.get8() as u32) | 0x100;
            }
            if op == key {
                return self.range(start, end - start);
            }
        }
        W35a01FontBuf::default()
    }

    fn dict_get_ints(&mut self, key: u32, out: &mut [i32]) {
        let found = self.dict_get(key);
        let mut cur = W35a01BufCursor::new(self.data, found);
        for slot in out.iter_mut() {
            if cur.cursor >= cur.size {
                break;
            }
            *slot = cur.cff_int();
        }
    }
}

fn w35a01_cff_index_get(data: &[u8], idx: W35a01FontBuf, n: usize) -> W35a01FontBuf {
    let mut cur = W35a01BufCursor::new(data, idx);
    let _count = cur.get_be(2);
    let offsize = cur.get8() as usize;
    cur.skip((n * offsize) as i32);
    let start = cur.get_be(offsize) as i32;
    let end = cur.get_be(offsize) as i32;
    let len = end.wrapping_sub(start);
    let off = ((_count as usize + 1) * offsize)
        .wrapping_add(start as usize)
        .wrapping_add(2);
    if len >= 0 {
        cur.range(off, len as usize)
    } else {
        W35a01FontBuf::default()
    }
}

fn w35a01_get_subrs(data: &[u8], cff: W35a01FontBuf, fontdict: W35a01FontBuf) -> W35a01FontBuf {
    let mut private = [0i32; 2];
    let mut fd_cur = W35a01BufCursor::new(data, fontdict);
    fd_cur.dict_get_ints(0x12, &mut private);
    if private[1] == 0 || private[0] == 0 {
        return W35a01FontBuf::default();
    }
    let cff_cur = W35a01BufCursor::new(data, cff);
    let pdict_buf = if private[1] >= 0 && private[0] >= 0 {
        cff_cur.range(private[1] as usize, private[0] as usize)
    } else {
        W35a01FontBuf::default()
    };
    let mut subrsoff = [0i32; 1];
    let mut pdict_cur = W35a01BufCursor::new(data, pdict_buf);
    pdict_cur.dict_get_ints(0x13, &mut subrsoff);
    if subrsoff[0] == 0 {
        return W35a01FontBuf::default();
    }
    let mut cff_seek = cff_cur;
    cff_seek.seek(private[1].wrapping_add(subrsoff[0]));
    cff_seek.cff_get_index()
}

fn w35a01_be_u16(data: &[u8], off: usize) -> u32 {
    let b0 = data.get(off).copied().unwrap_or(0) as u32;
    let b1 = data.get(off + 1).copied().unwrap_or(0) as u32;
    (b0 << 8) | b1
}

fn w35a01_find_table(data: &[u8], fontstart: usize, tag: &[u8; 4]) -> u32 {
    let num_tables = w35a01_be_u16(data, fontstart + 4) as usize;
    let mut off = fontstart + 0xc;
    for _ in 0..num_tables {
        if data.get(off..off + 4) == Some(tag.as_slice()) {
            return crate::client::w34a02_read_be_u32(data.get(off + 8..off + 12).unwrap_or(&[]))
                .unwrap_or(0);
        }
        off += 0x10;
    }
    0
}

/// `0x0095cda0`: initializes a TrueType/OpenType/CFF `W35a01FontInfo` from
/// `data` starting at `fontstart`.  Returns `true` on success, `false` when
/// required tables (`cmap`, `head`, `hhea`, `hmtx`, `loca` or `CFF `, and a
/// supported platform 0 or 3 encoding 1/10 `cmap` subtable) are missing or
/// malformed.
pub fn w35a01_init_font(data: &[u8], fontstart: usize, info: &mut W35a01FontInfo) -> bool {
    info.fontstart = fontstart;
    info.cff = W35a01FontBuf::default();

    let cmap = w35a01_find_table(data, fontstart, b"cmap");
    let loca = w35a01_find_table(data, fontstart, b"loca");
    let head = w35a01_find_table(data, fontstart, b"head");
    let glyf = w35a01_find_table(data, fontstart, b"glyf");
    let hhea = w35a01_find_table(data, fontstart, b"hhea");
    let hmtx = w35a01_find_table(data, fontstart, b"hmtx");
    let kern = w35a01_find_table(data, fontstart, b"kern");

    info.loca = loca;
    info.head = head;
    info.glyf = glyf;
    info.hhea = hhea;
    info.hmtx = hmtx;
    info.kern = kern;

    if cmap == 0 || head == 0 || hhea == 0 || hmtx == 0 {
        return false;
    }
    if glyf != 0 {
        if loca == 0 {
            return false;
        }
    } else {
        let cff_off = w35a01_find_table(data, fontstart, b"CFF ");
        if cff_off == 0 {
            return false;
        }
        info.fontdicts = W35a01FontBuf::default();
        info.fdselect = W35a01FontBuf::default();
        let cff_buf = W35a01FontBuf {
            offset: cff_off as usize,
            size: 0x2000_0000,
        };
        info.cff = cff_buf;
        let mut b = W35a01BufCursor::new(data, cff_buf);
        b.skip(2);
        let hdr_size = b.get8() as i32;
        b.seek(hdr_size);
        let _name_idx = b.cff_get_index();
        let topdict_idx = b.cff_get_index();
        let topdict = w35a01_cff_index_get(data, topdict_idx, 0);
        let _string_idx = b.cff_get_index();
        info.gsubrs = b.cff_get_index();

        let mut charstrings_off = [0i32; 1];
        let mut cstype = [2i32; 1];
        let mut fdarray_off = [0i32; 1];
        let mut fdselect_off = [0i32; 1];
        let mut td_cur = W35a01BufCursor::new(data, topdict);
        td_cur.dict_get_ints(0x11, &mut charstrings_off);
        td_cur.dict_get_ints(0x106, &mut cstype);
        td_cur.dict_get_ints(0x124, &mut fdarray_off);
        td_cur.dict_get_ints(0x125, &mut fdselect_off);
        info.subrs = w35a01_get_subrs(data, cff_buf, topdict);

        if cstype[0] != 2 || charstrings_off[0] == 0 {
            return false;
        }
        if fdarray_off[0] != 0 {
            if fdselect_off[0] == 0 {
                return false;
            }
            b.seek(fdarray_off[0]);
            info.fontdicts = b.cff_get_index();
            info.fdselect = if fdselect_off[0] >= 0 && (fdselect_off[0] as usize) <= b.size {
                W35a01FontBuf {
                    offset: b.base + fdselect_off[0] as usize,
                    size: b.size - fdselect_off[0] as usize,
                }
            } else {
                W35a01FontBuf::default()
            };
        }
        b.seek(charstrings_off[0]);
        info.charstrings = b.cff_get_index();
    }

    let maxp = w35a01_find_table(data, fontstart, b"maxp");
    info.num_glyphs = if maxp == 0 {
        0xffff
    } else {
        w35a01_be_u16(data, (maxp as usize) + 4)
    };

    let num_tables = w35a01_be_u16(data, (cmap as usize) + 2);
    info.index_map = 0;
    if num_tables != 0 {
        let mut off = (cmap as usize) + 4;
        for _ in 0..num_tables {
            let platform_id = w35a01_be_u16(data, off);
            let encoding_id = w35a01_be_u16(data, off + 2);
            if platform_id == 0 || (platform_id == 3 && (encoding_id == 1 || encoding_id == 10)) {
                let sub =
                    crate::client::w34a02_read_be_u32(data.get(off + 4..off + 8).unwrap_or(&[]))
                        .unwrap_or(0);
                info.index_map = cmap.wrapping_add(sub);
            }
            off += 8;
        }
        if info.index_map != 0 {
            info.index_to_loc_format = w35a01_be_u16(data, (info.head as usize) + 0x32);
            return true;
        }
    }
    false
}

/// `0x009607a0`: returns the byte offset of font `index` inside `data` (a
/// single sfnt/OTF font or a `"ttcf"` TrueType Collection), or `-1` if `index`
/// is out of range or the header is unrecognized.
pub fn w35a01_font_offset_for_index(data: &[u8], index: i32) -> i32 {
    let Some(hdr) = data.get(..4) else {
        return -1;
    };
    let is_single = matches!(
        hdr,
        [b'1', 0, 0, 0] | b"typ1" | b"OTTO" | [0, 1, 0, 0] | b"true"
    );
    if is_single {
        return if index == 0 { 0 } else { -1 };
    }
    if hdr == b"ttcf" {
        let Some(ver) = crate::client::w34a02_read_be_u32(&data[4..]) else {
            return -1;
        };
        if ver != 0x10000 && ver != 0x20000 {
            return -1;
        }
        let Some(n) = crate::client::w34a02_read_be_u32(&data[8..]) else {
            return -1;
        };
        if index >= 0 && index < n as i32 {
            let off = ((index + 3) as usize) * 4;
            return crate::client::w34a02_read_be_u32(data.get(off..).unwrap_or(&[]))
                .map(|v| v as i32)
                .unwrap_or(-1);
        }
    }
    -1
}

/// `0x009a19d0`: stream `tell`.  Returns `0x25` when `out` is `None`;
/// otherwise clears `flag_b` (`+0x2c`), stores `pos.wrapping_sub(base)`
/// (`+0x16c - +0x178`), and returns `0`.
pub fn w35a01_stream_tell(stream: &mut crate::client::W33a08Stream, out: Option<&mut i32>) -> u32 {
    let Some(dst) = out else {
        return 0x25;
    };
    stream.flag_b = 0;
    *dst = stream.pos.wrapping_sub(stream.base) as i32;
    0
}

#[cfg(test)]
mod tests_wave35_agent01 {
    use super::*;

    #[test]
    fn sprite_destroy_clamps_and_unlinks() {
        let mut destroyed = vec![];
        let mut unlinked = None;
        let mut inserted = false;
        // Choose guard outputs (0, 0) and zero table entries so low16 = pos_word & 0xffff.
        // y = 96 -> row = 96 / 32 = 3 (clamped to map_height_tiles - 1 = 2).
        w35a01_sprite_destroy(
            1,
            96,
            3,
            |n| if n == 1 { 2 } else { 0 },
            |n| destroyed.push(n),
            |a, b| {
                assert_eq!((a, b), (0xea28_f948, 0xca6e_b03f));
                (0, 0)
            },
            |_| 0,
            |r| unlinked = Some(r),
            || inserted = true,
        );
        assert_eq!(destroyed, vec![1, 2]);
        assert_eq!(unlinked, Some(2));
        assert!(inserted);

        // Negative y clamps to row 0.
        let mut neg_row = None;
        w35a01_sprite_destroy(
            0,
            0xffff_ff80u32,
            10,
            |_| 0,
            |_| {},
            |_, _| (0, 0),
            |_| 0,
            |r| neg_row = Some(r),
            || {},
        );
        assert_eq!(neg_row, Some(0));

        // Row > 0xff returns early without unlinking or inserting.
        let mut unlinked_over = false;
        let mut inserted_over = false;
        w35a01_sprite_destroy(
            0,
            0x4000,
            300,
            |_| 0,
            |_| {},
            |_, _| (0, 0),
            |_| 0,
            |_| unlinked_over = true,
            || inserted_over = true,
        );
        assert!(!unlinked_over && !inserted_over);
    }

    #[test]
    fn decode_nul_and_dispatch() {
        let mut flush_w = |_: &mut usize, _: &mut [u32], _: &mut usize, _: &mut u32, _: u32| 0;
        let mut emit_w = |cp: u32, d: &mut [u32], dp: &mut usize, _: &mut u32, _: u32| {
            if *dp >= d.len() {
                return 2;
            }
            d[*dp] = cp;
            *dp += 1;
            0
        };
        let mut conv_b = |_: &[u8],
                          _: usize,
                          _: &mut [u32],
                          _: &mut usize,
                          _: &mut usize,
                          _: &mut u32,
                          _: u32| 9;
        let mut flush_c = |_: &mut usize, _: &mut usize, _: &mut u32, _: u32| 0;
        let mut emit_c = |w: &mut usize, _: &mut u32, _: u32| {
            *w += 1;
            0
        };

        // Mode 4 + flag 8 (NUL-terminated write with trailing 0) and flag 1 (replace bad byte).
        let mut dst = [0u32; 8];
        let (mut written, mut read, mut state) = (0usize, 0usize, 0u32);
        let src = b"A\xff\xe2\x82\xac\0";
        let mut env = W35a01Utf8Env {
            flush_write: &mut flush_w,
            emit_write: &mut emit_w,
            convert_bounded: &mut conv_b,
            flush_count: &mut flush_c,
            emit_count: &mut emit_c,
        };
        let res = w35a01_utf8_to_utf32(
            src,
            0,
            &mut dst,
            Some(&mut written),
            Some(&mut read),
            &mut state,
            4 | 8 | 1,
            &mut env,
        );
        assert_eq!(res, 0);
        assert_eq!(read, 5);
        assert_eq!(written, 4);
        assert_eq!(&dst[..4], &[0x41, 0xfffd, 0x20ac, 0]);

        // Mode 2 (bounded count) and mode 6 (NUL-terminated count).
        state = 0;
        let res = w35a01_utf8_to_utf32(
            b"a\xc3\xa9",
            3,
            &mut [],
            Some(&mut written),
            Some(&mut read),
            &mut state,
            2,
            &mut env,
        );
        assert_eq!((res, read, written), (0, 3, 2));

        state = 0;
        let res = w35a01_utf8_to_utf32(
            b"a\xc3\xa9\0",
            0,
            &mut [],
            Some(&mut written),
            Some(&mut read),
            &mut state,
            6 | 8,
            &mut env,
        );
        assert_eq!((res, read, written), (0, 3, 3));

        // Zero-capacity guard when (flags & 0xa) == 8.
        state = 0;
        let res = w35a01_utf8_to_utf32(
            b"hi\0",
            0,
            &mut [],
            Some(&mut written),
            Some(&mut read),
            &mut state,
            8,
            &mut env,
        );
        assert_eq!((res, written, read), (2, 0, 0));
    }

    #[test]
    fn font_init_and_ttc_offset() {
        let mut single = [0u8; 12];
        single[..4].copy_from_slice(b"OTTO");
        assert_eq!(w35a01_font_offset_for_index(&single, 0), 0);
        assert_eq!(w35a01_font_offset_for_index(&single, 1), -1);

        let mut ttc = [0u8; 20];
        ttc[..4].copy_from_slice(b"ttcf");
        ttc[4..8].copy_from_slice(&0x0001_0000u32.to_be_bytes());
        ttc[8..12].copy_from_slice(&2u32.to_be_bytes());
        ttc[12..16].copy_from_slice(&0x20u32.to_be_bytes());
        ttc[16..20].copy_from_slice(&0x100u32.to_be_bytes());
        assert_eq!(w35a01_font_offset_for_index(&ttc, 0), 0x20);
        assert_eq!(w35a01_font_offset_for_index(&ttc, 1), 0x100);
        assert_eq!(w35a01_font_offset_for_index(&ttc, 2), -1);
        assert_eq!(w35a01_font_offset_for_index(&ttc, -1), -1);

        // Minimal synthetic SFNT with cmap, loca, head, glyf, hhea, hmtx, maxp.
        let mut font = vec![0u8; 0x160];
        font[0..4].copy_from_slice(&[0, 1, 0, 0]);
        font[4..6].copy_from_slice(&7u16.to_be_bytes());
        let tables: [(&[u8; 4], u32); 7] = [
            (b"cmap", 0x0a0),
            (b"loca", 0x0c0),
            (b"head", 0x0d0),
            (b"glyf", 0x110),
            (b"hhea", 0x120),
            (b"hmtx", 0x130),
            (b"maxp", 0x140),
        ];
        for (i, (tag, off)) in tables.iter().enumerate() {
            let rec = 0xc + i * 0x10;
            font[rec..rec + 4].copy_from_slice(*tag);
            font[rec + 8..rec + 12].copy_from_slice(&off.to_be_bytes());
        }
        // cmap: 1 table, platform 3 encoding 1 at sub-offset 0x14.
        font[0xa2..0xa4].copy_from_slice(&1u16.to_be_bytes());
        font[0xa4..0xa6].copy_from_slice(&3u16.to_be_bytes());
        font[0xa6..0xa8].copy_from_slice(&1u16.to_be_bytes());
        font[0xa8..0xac].copy_from_slice(&0x14u32.to_be_bytes());
        // head+0x32 = indexToLocFormat = 1.
        font[0x102..0x104].copy_from_slice(&1u16.to_be_bytes());
        // maxp+4 = numGlyphs = 42.
        font[0x144..0x146].copy_from_slice(&42u16.to_be_bytes());

        let mut info = W35a01FontInfo::default();
        assert!(w35a01_init_font(&font, 0, &mut info));
        assert_eq!(info.num_glyphs, 42);
        assert_eq!(info.index_map, 0xb4);
        assert_eq!(info.index_to_loc_format, 1);

        // Minimal CFF font (glyf == 0, CFF table with empty name/string/gsubr INDEXes
        // and a Top DICT specifying CharStrings offset 0x20).
        let mut otf = vec![0u8; 0x1a0];
        otf[0..4].copy_from_slice(b"OTTO");
        otf[4..6].copy_from_slice(&6u16.to_be_bytes());
        let otf_tables: [(&[u8; 4], u32); 6] = [
            (b"cmap", 0x0a0),
            (b"head", 0x0c0),
            (b"hhea", 0x100),
            (b"hmtx", 0x110),
            (b"CFF ", 0x120),
            (b"maxp", 0x180),
        ];
        for (i, (tag, off)) in otf_tables.iter().enumerate() {
            let rec = 0xc + i * 0x10;
            otf[rec..rec + 4].copy_from_slice(*tag);
            otf[rec + 8..rec + 12].copy_from_slice(&off.to_be_bytes());
        }
        otf[0xa2..0xa4].copy_from_slice(&1u16.to_be_bytes());
        otf[0xa6..0xa8].copy_from_slice(&1u16.to_be_bytes());
        otf[0xa8..0xac].copy_from_slice(&0x14u32.to_be_bytes());
        otf[0xf2..0xf4].copy_from_slice(&0u16.to_be_bytes());
        otf[0x184..0x186].copy_from_slice(&5u16.to_be_bytes());
        // CFF header at 0x120: major=1, minor=0, hdrSize=4, offSize=1.
        otf[0x120..0x124].copy_from_slice(&[1, 0, 4, 1]);
        // Name INDEX (0x124): count=0 (2 bytes).
        // Top DICT INDEX (0x126): count=1, offSize=1, off[0]=1, off[1]=4, data=[0x8b+32=0xab, 0x11]
        // (1-byte int 32 + operator 0x11 CharStrings). Wait: 32 + 0x8b = 0xab!
        otf[0x126..0x12d].copy_from_slice(&[0, 1, 1, 1, 3, 0xab, 0x11]);
        // String INDEX (0x12d): count=0; Gsubr INDEX (0x12f): count=0.
        // CharStrings INDEX at 0x120 + 32 = 0x140: count=1, offSize=1, off=[1,2], data=[0x0e]
        otf[0x140..0x146].copy_from_slice(&[0, 1, 1, 1, 2, 0x0e]);

        let mut cff_info = W35a01FontInfo::default();
        assert!(w35a01_init_font(&otf, 0, &mut cff_info));
        assert_eq!(cff_info.num_glyphs, 5);
        assert_eq!(
            cff_info.charstrings,
            W35a01FontBuf {
                offset: 0x140,
                size: 6
            }
        );
    }

    #[test]
    fn stream_tell() {
        let mut s = crate::client::W33a08Stream {
            flag_b: 1,
            base: 100,
            pos: 145,
            ..Default::default()
        };
        assert_eq!(w35a01_stream_tell(&mut s, None), 0x25);
        assert_eq!(s.flag_b, 1);

        let mut pos = 0;
        assert_eq!(w35a01_stream_tell(&mut s, Some(&mut pos)), 0);
        assert_eq!(s.flag_b, 0);
        assert_eq!(pos, 45);
    }
}
