#![allow(unused_imports)]
use super::super::*;

// ===========================================================================
// Merged from src/wave36/agent02.rs
// ===========================================================================
// Wave 36 translation batch 02 (target: `src/client.rs`).
//
// Translated: `0x0095ddd0`, `0x0095de50`, `0x0095de70`, `0x0095dea0`,
// `0x0095df80`, `0x0095eb80`, `0x0095ebe0`, `0x0095ec80`, `0x0095ede0`.

/// Cursor over an immutable font/CFF byte slice (`stbtt__buf` layout).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct W36a02Buf<'a> {
    pub data: &'a [u8],
    pub cursor: i32,
}

impl<'a> W36a02Buf<'a> {
    /// Creates a new buffer cursor starting at offset `0`.
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, cursor: 0 }
    }
}

fn w36a02_buf_len(buf: &W36a02Buf<'_>) -> i32 {
    i32::try_from(buf.data.len()).unwrap_or(i32::MAX)
}

fn w36a02_buf_peek8(buf: &W36a02Buf<'_>) -> u8 {
    let Ok(idx) = usize::try_from(buf.cursor) else {
        return 0;
    };
    buf.data.get(idx).copied().unwrap_or(0)
}

// Helper modeling FUN_0095ddf0: reads `n` big-endian bytes into a `u32`.
fn w36a02_buf_get(buf: &mut W36a02Buf<'_>, n: i32) -> u32 {
    let mut v = 0u32;
    for _ in 0..n {
        v = (v << 8) | (w36a02_buf_get8(buf) as u32);
    }
    v
}

fn w36a02_buf_range<'a>(buf: &W36a02Buf<'a>, offset: i32, size: i32) -> W36a02Buf<'a> {
    let total = w36a02_buf_len(buf);
    if offset >= 0 && size >= 0 && offset <= total && size <= total - offset {
        let start = offset as usize;
        let end = start + size as usize;
        W36a02Buf {
            data: &buf.data[start..end],
            cursor: 0,
        }
    } else {
        W36a02Buf {
            data: &[],
            cursor: 0,
        }
    }
}

// Helper modeling FUN_0095e060: decodes one CFF DICT integer operand.
fn w36a02_cff_int(buf: &mut W36a02Buf<'_>) -> u32 {
    let b0 = w36a02_buf_get8(buf) as u32;
    if (32..=246).contains(&b0) {
        b0.wrapping_sub(0x8b)
    } else if (247..=250).contains(&b0) {
        let b1 = w36a02_buf_get8(buf) as u32;
        b0.wrapping_mul(0x100).wrapping_sub(0xf694).wrapping_add(b1)
    } else if (251..=254).contains(&b0) {
        let b1 = w36a02_buf_get8(buf) as u32;
        0xfa94u32
            .wrapping_sub(b0.wrapping_mul(0x100))
            .wrapping_sub(b1)
    } else if b0 == 28 {
        w36a02_buf_get(buf, 2)
    } else if b0 == 29 {
        w36a02_buf_get(buf, 4)
    } else {
        0
    }
}

// Helper modeling FUN_0095e9f0: scans a CFF DICT for operator `key` and
// returns the sub-buffer of operands immediately preceding it.
fn w36a02_dict_get<'a>(buf: &mut W36a02Buf<'a>, key: i32) -> W36a02Buf<'a> {
    w36a02_buf_seek(buf, 0);
    let total = w36a02_buf_len(buf);
    let mut start = buf.cursor;
    while buf.cursor < total {
        while w36a02_buf_peek8(buf) >= 28 {
            if w36a02_buf_peek8(buf) == 30 {
                w36a02_buf_skip(buf, 1);
                while buf.cursor < total {
                    let b = w36a02_buf_get8(buf);
                    if (b & 0x0f) == 0x0f || (b & 0xf0) == 0xf0 {
                        break;
                    }
                }
            } else {
                let _ = w36a02_cff_int(buf);
            }
        }
        let op_pos = buf.cursor;
        let mut op = w36a02_buf_get8(buf) as i32;
        if op == 12 {
            op = (w36a02_buf_get8(buf) as i32) | 0x100;
        }
        if op == key {
            return w36a02_buf_range(buf, start, op_pos - start);
        }
        start = buf.cursor;
    }
    W36a02Buf {
        data: &[],
        cursor: 0,
    }
}

/// `0x0095ddd0`: reads the next byte from `buf` and advances `cursor` by 1,
/// returning `0` when `cursor` is at or past the end of `buf.data`.
pub fn w36a02_buf_get8(buf: &mut W36a02Buf<'_>) -> u8 {
    let Ok(idx) = usize::try_from(buf.cursor) else {
        return 0;
    };
    let Some(&byte) = buf.data.get(idx) else {
        return 0;
    };
    buf.cursor = buf.cursor.saturating_add(1);
    byte
}

/// `0x0095de50`: seeks `buf.cursor` to `offset`, clamping out-of-range offsets
/// (`offset < 0` or `offset > buf.data.len()`) to `buf.data.len()`.
pub fn w36a02_buf_seek(buf: &mut W36a02Buf<'_>, offset: i32) {
    let total = w36a02_buf_len(buf);
    buf.cursor = if (0..=total).contains(&offset) {
        offset
    } else {
        total
    };
}

/// `0x0095de70`: advances `buf.cursor` by `delta` bytes, clamping out-of-range
/// positions to `buf.data.len()`.
pub fn w36a02_buf_skip(buf: &mut W36a02Buf<'_>, delta: i32) {
    let target = buf.cursor.wrapping_add(delta);
    w36a02_buf_seek(buf, target);
}

/// `0x0095dea0`: parses a CFF INDEX structure starting at `buf.cursor`,
/// advances `buf.cursor` past the entire INDEX, and returns a sub-buffer
/// spanning the INDEX bytes.
pub fn w36a02_cff_get_index<'a>(buf: &mut W36a02Buf<'a>) -> W36a02Buf<'a> {
    let start = buf.cursor;
    let hi = w36a02_buf_get8(buf) as u16;
    let lo = w36a02_buf_get8(buf) as u16;
    let count = (hi << 8) | lo;
    if count != 0 {
        let offsize = w36a02_buf_get8(buf) as i32;
        w36a02_buf_skip(buf, (count as i32).wrapping_mul(offsize));
        let last_off = w36a02_buf_get(buf, offsize) as i32;
        w36a02_buf_skip(buf, last_off.wrapping_sub(1));
    }
    let len = buf.cursor.wrapping_sub(start);
    w36a02_buf_range(buf, start, len)
}

/// `0x0095df80`: returns the `index`-th entry of the CFF INDEX contained in
/// `buf`, or an empty buffer if the offset/length is out of range.
pub fn w36a02_cff_index_get<'a>(mut buf: W36a02Buf<'a>, index: i32) -> W36a02Buf<'a> {
    w36a02_buf_seek(&mut buf, 0);
    let hi = w36a02_buf_get8(&mut buf) as i32;
    let lo = w36a02_buf_get8(&mut buf) as i32;
    let count = (hi << 8) | lo;
    let offsize = w36a02_buf_get8(&mut buf) as i32;
    w36a02_buf_skip(&mut buf, index.wrapping_mul(offsize));
    let start = w36a02_buf_get(&mut buf, offsize) as i32;
    let end = w36a02_buf_get(&mut buf, offsize) as i32;
    let offset = (count + 1)
        .wrapping_mul(offsize)
        .wrapping_add(start)
        .wrapping_add(2);
    let size = end.wrapping_sub(start);
    w36a02_buf_range(&buf, offset, size)
}

/// `0x0095eb80`: finds CFF DICT operator `key` in `buf` and decodes up to
/// `out.len()` integer operands into `out`.
pub fn w36a02_dict_get_ints(buf: &mut W36a02Buf<'_>, key: i32, out: &mut [u32]) {
    let mut operands = w36a02_dict_get(buf, key);
    let total = w36a02_buf_len(&operands);
    for slot in out.iter_mut() {
        if total <= operands.cursor {
            return;
        }
        *slot = w36a02_cff_int(&mut operands);
    }
}

/// `0x0095ebe0`: searches the SFNT table directory at `fontstart` in `data` for
/// the 4-byte `tag` and returns its big-endian offset, or `0` if absent.
pub fn w36a02_find_table(data: &[u8], fontstart: usize, tag: &[u8; 4]) -> u32 {
    let Some(off4) = fontstart.checked_add(4) else {
        return 0;
    };
    let Some(off5) = fontstart.checked_add(5) else {
        return 0;
    };
    let (Some(&hi), Some(&lo)) = (data.get(off4), data.get(off5)) else {
        return 0;
    };
    let num_tables = u16::from_be_bytes([hi, lo]) as usize;
    let Some(mut tabledir) = fontstart.checked_add(12) else {
        return 0;
    };
    for _ in 0..num_tables {
        let Some(end) = tabledir.checked_add(16) else {
            return 0;
        };
        let Some(entry) = data.get(tabledir..end) else {
            return 0;
        };
        if &entry[0..4] == tag {
            return u32::from_be_bytes([entry[8], entry[9], entry[10], entry[11]]);
        }
        tabledir = end;
    }
    0
}

/// `0x0095ec80`: looks up the Private DICT (`key = 18`) in `fontdict`, reads
/// the Local Subrs offset (`key = 19`) from that Private DICT inside `cff`,
/// and returns the Local Subrs INDEX slice (or an empty buffer if missing).
pub fn w36a02_get_subrs<'a>(mut cff: W36a02Buf<'a>, mut fontdict: W36a02Buf<'_>) -> W36a02Buf<'a> {
    let mut private_loc = [0u32; 2];
    w36a02_dict_get_ints(&mut fontdict, 18, &mut private_loc);
    if private_loc[1] == 0 || private_loc[0] == 0 {
        return W36a02Buf {
            data: &[],
            cursor: 0,
        };
    }
    let mut pdict = w36a02_buf_range(&cff, private_loc[1] as i32, private_loc[0] as i32);
    let mut subrsoff = [0u32; 1];
    w36a02_dict_get_ints(&mut pdict, 19, &mut subrsoff);
    if subrsoff[0] == 0 {
        return W36a02Buf {
            data: &[],
            cursor: 0,
        };
    }
    let target = (private_loc[1] as i32).wrapping_add(subrsoff[0] as i32);
    w36a02_buf_seek(&mut cff, target);
    w36a02_cff_get_index(&mut cff)
}

/// `0x0095ede0`: returns `true` when `font` begins with a recognized SFNT,
/// TrueType, or OpenType header tag.
pub fn w36a02_is_font(font: &[u8]) -> bool {
    let Some(tag) = font.get(0..4) else {
        return false;
    };
    matches!(
        tag,
        b"1\0\0\0" | b"typ1" | b"OTTO" | b"\x00\x01\x00\x00" | b"true"
    )
}

#[cfg(test)]
mod tests_wave36_agent02 {
    use super::*;

    #[test]
    fn buf_cursor_ops() {
        let mut buf = W36a02Buf::new(&[0x10, 0x20, 0x30]);
        assert_eq!(w36a02_buf_get8(&mut buf), 0x10);
        assert_eq!(buf.cursor, 1);

        w36a02_buf_skip(&mut buf, 1);
        assert_eq!(buf.cursor, 2);
        assert_eq!(w36a02_buf_get8(&mut buf), 0x30);
        assert_eq!(w36a02_buf_get8(&mut buf), 0);
        assert_eq!(buf.cursor, 3);

        w36a02_buf_seek(&mut buf, -5);
        assert_eq!(buf.cursor, 3);
        w36a02_buf_seek(&mut buf, 10);
        assert_eq!(buf.cursor, 3);
        w36a02_buf_seek(&mut buf, 1);
        assert_eq!(buf.cursor, 1);
        assert_eq!(w36a02_buf_get8(&mut buf), 0x20);
        w36a02_buf_skip(&mut buf, -5);
        assert_eq!(buf.cursor, 3);
    }

    #[test]
    fn cff_index_get_and_span() {
        // Two-entry CFF INDEX: count=2, offsize=1, offsets=[1, 3, 6], payloads="ab", "cde", plus trailing byte 0xff.
        let raw = [
            0x00, 0x02, 0x01, 1, 3, 6, b'a', b'b', b'c', b'd', b'e', 0xff,
        ];
        let mut buf = W36a02Buf::new(&raw);
        let idx = w36a02_cff_get_index(&mut buf);
        assert_eq!(idx.data, &raw[..11]);
        assert_eq!(buf.cursor, 11);

        let e0 = w36a02_cff_index_get(idx, 0);
        assert_eq!(e0.data, b"ab");
        let e1 = w36a02_cff_index_get(idx, 1);
        assert_eq!(e1.data, b"cde");
        let e_oob = w36a02_cff_index_get(idx, -1);
        assert!(e_oob.data.is_empty());

        // Empty INDEX (count = 0) consumes only the 2-byte count.
        let empty_raw = [0x00, 0x00, 0xaa];
        let mut empty_buf = W36a02Buf::new(&empty_raw);
        let empty_idx = w36a02_cff_get_index(&mut empty_buf);
        assert_eq!(empty_idx.data, &[0x00, 0x00]);
        assert_eq!(empty_buf.cursor, 2);
    }

    #[test]
    fn dict_get_ints_and_subrs() {
        // CFF DICT encoding:
        // - real operand (0x1e, nibbles 0x1a, 0x2f) followed by operator 5
        // - two ints: 139 + (-107) => 32 => -107; Wait: use small positive ints:
        //   139 + 10 = 149 (0x95), 247 + b1: (247-247)*256 + 10 + 108 -> let's test:
        //   byte 0x8b -> 0, byte 0x8f -> 4, byte 0xef -> 100, byte 0xf7 0x00 -> 108,
        //   byte 0xfb 0x00 -> -108, 0x1c 0x01 0x00 -> 256, 0x1d 0x00 0x00 0x02 0x00 -> 512.
        let dict = [
            0x1e, 0x1a, 0x2f, 5, // real operand + op 5 (skipped)
            0x8f, 0xef, 0xf7, 0x00, 0xfb, 0x00, 0x1c, 0x01, 0x00, 0x1d, 0x00, 0x00, 0x02, 0x00, 12,
            7, // escaped operator 0x107
            0x91, 18, // single int 6 + op 18
        ];
        let mut dbuf = W36a02Buf::new(&dict);
        let mut out = [0u32; 6];
        w36a02_dict_get_ints(&mut dbuf, 0x107, &mut out);
        assert_eq!(out, [4, 100, 108, (-108i32) as u32, 256, 512]);

        let mut short_out = [99u32; 3];
        w36a02_dict_get_ints(&mut dbuf, 18, &mut short_out);
        assert_eq!(short_out, [6, 99, 99]);

        // Build a synthetic CFF buffer with Private DICT at offset 4 (len 3) and Local Subrs INDEX at offset 4 + 6 = 10.
        // Private DICT at 4..7: int 6 (0x91), op 19 (Subrs = 0x13) -> subrsoff = 6.
        // Local Subrs INDEX at 10..17: count=1, offsize=1, offsets=[1, 3], payload="xy".
        let mut cff = [0u8; 20];
        cff[4..7].copy_from_slice(&[0x91, 19, 0x00]);
        cff[10..17].copy_from_slice(&[0x00, 0x01, 0x01, 1, 3, b'x', b'y']);

        // FontDICT: Private size=3 (0x8e), offset=4 (0x8f), op=18.
        let fontdict = [0x8e, 0x8f, 18];
        let subrs = w36a02_get_subrs(W36a02Buf::new(&cff), W36a02Buf::new(&fontdict));
        assert_eq!(subrs.data, &[0x00, 0x01, 0x01, 1, 3, b'x', b'y']);
        assert_eq!(w36a02_cff_index_get(subrs, 0).data, b"xy");

        // Missing Private DICT -> empty.
        let missing = w36a02_get_subrs(W36a02Buf::new(&cff), W36a02Buf::new(&[0x8b, 0x8b, 18]));
        assert!(missing.data.is_empty());
    }

    #[test]
    fn find_table_and_is_font() {
        assert!(w36a02_is_font(b"1\0\0\0rest"));
        assert!(w36a02_is_font(b"typ1rest"));
        assert!(w36a02_is_font(b"OTTOrest"));
        assert!(w36a02_is_font(b"\x00\x01\x00\x00rest"));
        assert!(w36a02_is_font(b"truerest"));
        assert!(!w36a02_is_font(b"OTTP"));
        assert!(!w36a02_is_font(b"OTT"));

        // SFNT header at fontstart = 4 with 2 tables: "head" @ 0x100, "CFF " @ 0x2345.
        let mut sfnt = vec![0u8; 4 + 12 + 32];
        sfnt[4 + 4..4 + 6].copy_from_slice(&2u16.to_be_bytes());
        let e0 = 4 + 12;
        sfnt[e0..e0 + 4].copy_from_slice(b"head");
        sfnt[e0 + 8..e0 + 12].copy_from_slice(&0x100u32.to_be_bytes());
        let e1 = e0 + 16;
        sfnt[e1..e1 + 4].copy_from_slice(b"CFF ");
        sfnt[e1 + 8..e1 + 12].copy_from_slice(&0x2345u32.to_be_bytes());

        assert_eq!(w36a02_find_table(&sfnt, 4, b"head"), 0x100);
        assert_eq!(w36a02_find_table(&sfnt, 4, b"CFF "), 0x2345);
        assert_eq!(w36a02_find_table(&sfnt, 4, b"cmap"), 0);
        assert_eq!(w36a02_find_table(&sfnt[..20], 4, b"CFF "), 0);
    }
}
