#![allow(unused_imports)]
use super::super::*;

// ===========================================================================
// Merged from src/wave37/agent04.rs
// ===========================================================================
// Wave 37 translation batch 04 (staging).
//
// Window: queue: 8 addresses, module `runtime.rs`.
// Vorbis codebook additive decode, Ogg bit-reader look, 64-bit segmented
// stream helpers, and graphics buffer/surface binding validators.

/// `0x009f94c0`: Vorbis-style VQ codebook additive decode (`decodev_add`).
/// When `book.used_entries < 1` or `out.is_empty()`, returns `0` without
/// modifying `out`.  Otherwise decodes Huffman symbols with `FUN_009f9300`
/// (`crate::runtime::w36a04_vorbis_huff_decode`) and adds `book.dim`
/// `f32` values per symbol from `book.valuelist` into `out`.  Returns `0`
/// on success or `-1` on invalid dimension or decode failure.
pub fn w37a04_vorbis_book_decodev_add(
    book: &crate::runtime::W36a04VorbisCodebook<'_>,
    out: &mut [f32],
    peek: &mut dyn FnMut(i32) -> i32,
    consume: &mut dyn FnMut(i32),
) -> i32 {
    if book.used_entries < 1 || out.is_empty() {
        return 0;
    }
    if book.dim <= 0 {
        return -1;
    }
    let dim = book.dim as usize;
    let mut i = 0usize;
    while i < out.len() {
        let sym = crate::runtime::w36a04_vorbis_huff_decode(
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
        for j in 0..dim {
            if let Some(slot) = out.get_mut(i) {
                *slot += f32::from_bits(book.valuelist[base + j]);
            }
            i += 1;
        }
    }
    0
}

const W37A04_BIT_MASKS: [u32; 33] = [
    0x0000_0000,
    0x0000_0001,
    0x0000_0003,
    0x0000_0007,
    0x0000_000f,
    0x0000_001f,
    0x0000_003f,
    0x0000_007f,
    0x0000_00ff,
    0x0000_01ff,
    0x0000_03ff,
    0x0000_07ff,
    0x0000_0fff,
    0x0000_1fff,
    0x0000_3fff,
    0x0000_7fff,
    0x0000_ffff,
    0x0001_ffff,
    0x0003_ffff,
    0x0007_ffff,
    0x000f_ffff,
    0x001f_ffff,
    0x003f_ffff,
    0x007f_ffff,
    0x00ff_ffff,
    0x01ff_ffff,
    0x03ff_ffff,
    0x07ff_ffff,
    0x0fff_ffff,
    0x1fff_ffff,
    0x3fff_ffff,
    0x7fff_ffff,
    0xffff_ffff,
];

/// `0x00aad160`: non-advancing LSB-first bit-reader peek (`oggpack_look`),
/// reading up to `count <= 32` bits from `data` at `rd` and masking with
/// `DAT_00de89a0`.  Returns `0xffff_ffff` when `count > 32` or the buffer
/// lacks enough bytes.
pub fn w37a04_bit_reader_look(
    rd: &crate::runtime::W31a70BitReader,
    data: &[u8],
    count: u32,
) -> u32 {
    if count > 0x20 {
        return 0xffff_ffff;
    }
    let total = count as i32 + rd.bit;
    if rd.len - 4 <= rd.pos {
        if rd.len - ((total + 7) >> 3) < rd.pos {
            return 0xffff_ffff;
        }
        if total == 0 {
            return 0;
        }
    }
    let byte_at = |i: usize| -> u32 { data.get(rd.cursor + i).copied().unwrap_or(0) as u32 };
    let sh = (rd.bit as u32) & 0x1f;
    let mut v = byte_at(0) >> sh;
    if total > 8 {
        v |= byte_at(1) << (8u32.wrapping_sub(sh) & 0x1f);
        if total > 0x10 {
            v |= byte_at(2) << (0x10u32.wrapping_sub(sh) & 0x1f);
            if total > 0x18 {
                v |= byte_at(3) << (0x18u32.wrapping_sub(sh) & 0x1f);
                if total > 0x20 && rd.bit != 0 {
                    v |= byte_at(4) << (0x20u32.wrapping_sub(sh) & 0x1f);
                }
            }
        }
    }
    v & W37A04_BIT_MASKS[count as usize]
}

/// `0x00b0bac0`: scans 28-byte (`[u32; 7]`) stream records from index `0`
/// while cumulative `rec[0]` sums stay strictly below `target_a + 1`,
/// returning `(index, acc_a, acc_b)`.
pub fn w37a04_stream_scan_from_zero(recs: &[[u32; 7]], target_a: u64) -> (u32, u64, u64) {
    let mut acc_a = 0u64;
    let mut acc_b = 0u64;
    let mut idx = 0u32;
    if !recs.is_empty() && (recs.len() > 1 || recs[0][0] != 0) {
        let target_plus_1 = target_a.wrapping_add(1);
        for rec in recs {
            let next_a = acc_a.wrapping_add(rec[0] as u64);
            if target_plus_1 <= next_a {
                return (idx, acc_a, acc_b);
            }
            acc_b = acc_b.wrapping_add(rec[1] as u64);
            acc_a = next_a;
            idx = idx.wrapping_add(1);
        }
    }
    (idx, acc_a, acc_b)
}

/// `0x00b0b850`: locates the record containing `state.target_a` via
/// `FUN_00b0b8f0` (`crate::runtime::w36a04_stream_find_start`) and
/// returns the remaining `(rem_a, rem_b)` span in that record relative to
/// `state.target_a` and `state.limit_b`, or `(0, 0)` if at end or aligned
/// on the record start.
pub fn w37a04_stream_remaining_in_record(
    recs: &[[u32; 7]],
    state: &mut crate::runtime::W36a04StreamCursorState,
) -> (u64, u64) {
    let (idx, acc_a, acc_b) =
        crate::runtime::w36a04_stream_find_start(recs, state, &mut |target| {
            w37a04_stream_scan_from_zero(recs, target)
        });
    if let Some(rec) = recs.get(idx as usize) {
        let delta_a = (state.target_a as u32).wrapping_sub(acc_a as u32);
        if delta_a != 0 {
            let delta_b = (state.limit_b as u32).wrapping_sub(acc_b as u32);
            return (
                rec[0].wrapping_sub(delta_a) as u64,
                rec[1].wrapping_sub(delta_b) as u64,
            );
        }
    }
    (0, 0)
}

/// `0x00b0d300`: delegates a 64-bit stream read/offset query at `offset` to
/// the child stream (`in_ECX + 0x154`) via `FUN_00ae9d00`, or returns `-1`
/// when `has_child` is `false`.
pub fn w37a04_stream_read_at_child(
    has_child: bool,
    offset: u64,
    read_child: &mut dyn FnMut(u64) -> i64,
) -> i64 {
    if has_child { read_child(offset) } else { -1 }
}

/// Graphics device capability subset (`in_ECX + 0xf8..+0x147`) shared by
/// `w37a04_validate_binding` and `w37a04_validate_buffer_binding`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct W37a04DeviceCaps {
    /// Maximum count/size for kind 2 (`in_ECX + 0xf8`).
    pub limit_f8: u32,
    /// Maximum byte size for kind 1 (`in_ECX + 0xfc`).
    pub limit_fc: u32,
    /// Offset alignment for kind 2 (`in_ECX + 0x104`).
    pub align_104: u32,
    /// Offset alignment for kind 1 (`in_ECX + 0x108`).
    pub align_108: u32,
    /// Whether kind 3 is permitted (`in_ECX + 0x147 != 0`).
    pub allow_kind3: bool,
}

fn w37a04_rd32(b: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([b[off], b[off + 1], b[off + 2], b[off + 3]])
}

fn w37a04_fits_u32(offset: u32, size: u32, cap: u32) -> bool {
    size <= cap && offset <= cap - size
}

/// `0x00c1f070`: validates a 0x11-byte binding record (`kind = rec[4]`,
/// `p08` at `+8`, `p0c` at `+0xc`, `fmt = rec[0x10]`) against `caps`, calling
/// `FUN_00c12ea0` (`crate::runtime::w36a05_tex_format_bpp`) for kind 2.
pub fn w37a04_validate_binding(rec: &[u8], caps: &W37a04DeviceCaps) -> bool {
    let kind = rec[4];
    let kind_ok = match kind {
        0..=2 => true,
        3 => caps.allow_kind3,
        _ => false,
    };
    match kind {
        0 => kind_ok && (rec[8] & 3) == 0 && (rec[0xc] & 3) == 0,
        2 => {
            let fmt = rec[0x10];
            let bpp = crate::runtime::w36a05_tex_format_bpp(fmt);
            let p08 = w37a04_rd32(rec, 8);
            let p0c = w37a04_rd32(rec, 0xc);
            let aligned = (caps.align_104.wrapping_sub(1) & p08.wrapping_mul(bpp)) == 0;
            kind_ok && fmt < 0x7a && aligned && p0c <= caps.limit_f8
        }
        _ => kind_ok,
    }
}

/// `0x00c1f110`: validates a 0x14-byte resource binding record `rec` against
/// a 0x14-byte descriptor `desc`, required flag mask `want`, and `caps`,
/// modeling `FUN_00c1ebe0` range checks and `FUN_00c12ea0` texel byte size.
pub fn w37a04_validate_buffer_binding(
    rec: &[u8],
    desc: &[u8],
    want: u32,
    caps: &W37a04DeviceCaps,
) -> bool {
    let p00 = w37a04_rd32(rec, 0);
    let kind = rec[4];
    let p08 = w37a04_rd32(rec, 8);
    let p0c = w37a04_rd32(rec, 0xc);
    let desc_flags = w37a04_rd32(desc, 4);
    let cap = w37a04_rd32(desc, 0xc);

    let kind_ok = match kind {
        0..=2 => true,
        3 => caps.allow_kind3,
        _ => false,
    };
    let base_ok = kind_ok && (desc_flags & want) != 0 && p00 != 0;

    match kind {
        0 => {
            base_ok
                && (p08 & 3) == 0
                && (p0c & 3) == 0
                && w37a04_fits_u32(p08, p0c, cap)
                && ((desc_flags >> 4) & 1) != 0
        }
        1 => {
            let stride = w37a04_rd32(desc, 0x10);
            let scaled_off = p08.wrapping_mul(stride);
            let scaled_size = p0c.wrapping_mul(stride);
            let aligned = (caps.align_108.wrapping_sub(1) & scaled_off) == 0;
            base_ok
                && stride != 0
                && aligned
                && w37a04_fits_u32(scaled_off, scaled_size, cap)
                && scaled_size <= caps.limit_fc
                && ((desc_flags >> 5) & 1) != 0
        }
        2 => {
            let fmt = rec[0x10];
            let bpp = crate::runtime::w36a05_tex_format_bpp(fmt);
            let scaled_off = p08.wrapping_mul(bpp);
            let scaled_size = p0c.wrapping_mul(bpp);
            let aligned = (caps.align_104.wrapping_sub(1) & scaled_off) == 0;
            base_ok
                && fmt < 0x7a
                && aligned
                && w37a04_fits_u32(scaled_off, scaled_size, cap)
                && p0c <= caps.limit_f8
                && ((desc_flags >> 6) & 1) != 0
        }
        3 => base_ok && p08 < cap && (p08 & 0xff) == 0 && ((desc_flags >> 8) & 1) != 0,
        _ => false,
    }
}

/// `0x00c1f380`: validates a 0x34-byte draw/geometry command record `rec`
/// against four buffer capacities (`cap2`..=`cap5` at `+0xc` of each target
/// buffer descriptor), using `FUN_00c12ea0` for format byte sizes.
pub fn w37a04_validate_draw_record(rec: &[u8], cap2: u32, cap3: u32, cap4: u32, cap5: u32) -> bool {
    let kind = rec[0];
    let flags_04 = w37a04_rd32(rec, 4);
    let p08 = w37a04_rd32(rec, 8);
    let p0c = w37a04_rd32(rec, 0xc);
    let p10 = w37a04_rd32(rec, 0x10);
    let base_ok = (flags_04 & 1) == flags_04 && kind < 2;

    if kind == 0 {
        let p14 = w37a04_rd32(rec, 0x14);
        let fmt_18 = rec[0x18];
        let bpp1 = crate::runtime::w36a05_tex_format_bpp(fmt_18);
        let fmt_ok = matches!(fmt_18, 0x1b | 0x1e | 0x2d | 0x2f | 0x32 | 0x35);
        let mut ok = base_ok
            && p08 != 0
            && fmt_18 < 0x7a
            && fmt_ok
            && (bpp1.wrapping_sub(1) & p0c) == 0
            && w37a04_fits_u32(p0c, p14.wrapping_mul(p10), cap2);

        let count_for_part3 = if w37a04_rd32(rec, 0x1c) == 0 {
            p10
        } else {
            let p20 = w37a04_rd32(rec, 0x20);
            let p24 = w37a04_rd32(rec, 0x24);
            let flag_28 = rec[0x28];
            let idx_fmt = if flag_28 == 0 { 9 } else { 0x17 };
            let bpp2 = crate::runtime::w36a05_tex_format_bpp(idx_fmt);
            ok = ok
                && flag_28 < 2
                && (p20 & bpp2.wrapping_sub(1)) == 0
                && w37a04_fits_u32(p20, p24.wrapping_mul(bpp2), cap3);
            p24
        };

        if w37a04_rd32(rec, 0x2c) == 0 {
            ok
        } else {
            let p30 = w37a04_rd32(rec, 0x30);
            let size3 = (count_for_part3 / 3).wrapping_mul(0x30);
            ok && (p30 & 0x1f) == 0 && w37a04_fits_u32(p30, size3, cap4)
        }
    } else if kind == 1 {
        let size = p10.wrapping_mul(0x18);
        base_ok && p08 != 0 && (p0c & 7) == 0 && w37a04_fits_u32(p0c, size, cap5)
    } else {
        false
    }
}

#[cfg(test)]
mod tests_wave37_agent04 {
    use super::*;

    fn test_codebook<'a>(
        dim: i32,
        used_entries: i32,
        valuelist: &'a [u32],
        codes: &'a [u32],
        lens: &'a [i8],
        lookup: &'a [u32],
    ) -> crate::runtime::W36a04VorbisCodebook<'a> {
        crate::runtime::W36a04VorbisCodebook {
            dim,
            used_entries,
            valuelist,
            codes,
            lens,
            lookup,
            lookup_bits: 1,
            max_bits: 1,
        }
    }

    #[test]
    fn vorbis_book_decodev_add_dims_and_errors() {
        // 1-bit symbols: bit 0 -> entry 1 (0), bit 1 -> entry 2 (1)
        let codes = [0u32, 0x8000_0000];
        let lens = [1i8, 1];
        let lookup = [1u32, 2];

        // dim = 3 (Duff's device path < 9)
        let vals3 = [
            1.5f32.to_bits(),
            (-2.0f32).to_bits(),
            0.25f32.to_bits(),
            4.0f32.to_bits(),
            0.5f32.to_bits(),
            (-1.0f32).to_bits(),
        ];
        let book3 = test_codebook(3, 2, &vals3, &codes, &lens, &lookup);
        let bits = [0i32, 1];
        let pos = std::cell::Cell::new(0usize);
        let mut out3 = [10.0f32, 20.0, 30.0, 1.0, 2.0, 3.0];
        let rc = w37a04_vorbis_book_decodev_add(
            &book3,
            &mut out3,
            &mut |_| bits.get(pos.get()).copied().unwrap_or(-1),
            &mut |_| pos.set(pos.get() + 1),
        );
        assert_eq!(rc, 0);
        assert_eq!(out3, [11.5, 18.0, 30.25, 5.0, 2.5, 2.0]);

        // dim = 10 (loop path >= 9)
        let mut vals10 = vec![0u32; 20];
        for (i, slot) in vals10[10..20].iter_mut().enumerate() {
            *slot = ((i + 1) as f32).to_bits();
        }
        let book10 = test_codebook(10, 2, &vals10, &codes, &lens, &lookup);
        let mut out10 = [0.5f32; 10];
        let p2 = std::cell::Cell::new(0usize);
        assert_eq!(
            w37a04_vorbis_book_decodev_add(
                &book10,
                &mut out10,
                &mut |_| if p2.get() == 0 { 1 } else { -1 },
                &mut |_| p2.set(p2.get() + 1),
            ),
            0
        );
        assert_eq!(out10[0], 1.5);
        assert_eq!(out10[9], 10.5);

        // EOF mid-decode returns -1; unused codebook returns 0 unchanged
        let mut out_eof = [7.0f32; 6];
        assert_eq!(
            w37a04_vorbis_book_decodev_add(&book3, &mut out_eof, &mut |_| -1, &mut |_| {}),
            -1
        );
        let unused = test_codebook(3, 0, &vals3, &codes, &lens, &lookup);
        assert_eq!(
            w37a04_vorbis_book_decodev_add(&unused, &mut out_eof, &mut |_| -1, &mut |_| {}),
            0
        );
        assert_eq!(out_eof, [7.0; 6]);
    }

    #[test]
    fn bit_reader_look_reads_without_advancing() {
        let data = [0b1011_0101u8, 0b1101_1010, 0x3c, 0x4d, 0x5e];
        let rd = crate::runtime::W31a70BitReader {
            pos: 0,
            bit: 0,
            cursor: 0,
            len: data.len() as i32,
        };
        assert_eq!(w37a04_bit_reader_look(&rd, &data, 0), 0);
        assert_eq!(w37a04_bit_reader_look(&rd, &data, 4), 0b0101);
        assert_eq!(w37a04_bit_reader_look(&rd, &data, 12), 0xa_b5);
        assert_eq!(w37a04_bit_reader_look(&rd, &data, 32), 0x4d3c_dab5);
        assert_eq!(w37a04_bit_reader_look(&rd, &data, 33), 0xffff_ffff);

        let rd_unaligned = crate::runtime::W31a70BitReader {
            pos: 0,
            bit: 4,
            cursor: 0,
            len: data.len() as i32,
        };
        assert_eq!(
            w37a04_bit_reader_look(&rd_unaligned, &data, 32),
            0xe4d3_cdab
        );

        let rd_near_end = crate::runtime::W31a70BitReader {
            pos: 3,
            bit: 4,
            cursor: 3,
            len: 5,
        };
        assert_eq!(w37a04_bit_reader_look(&rd_near_end, &data, 12), 0x5e4);
        assert_eq!(w37a04_bit_reader_look(&rd_near_end, &data, 13), 0xffff_ffff);
    }

    #[test]
    fn stream_scan_remaining_and_child_read() {
        let recs = [
            [10, 100, 0, 0, 0, 0, 0],
            [20, 200, 0, 0, 0, 0, 0],
            [30, 300, 0, 0, 0, 0, 0],
        ];
        assert_eq!(w37a04_stream_scan_from_zero(&recs, 0), (0, 0, 0));
        assert_eq!(w37a04_stream_scan_from_zero(&recs, 10), (1, 10, 100));
        assert_eq!(w37a04_stream_scan_from_zero(&recs, 29), (1, 10, 100));
        assert_eq!(w37a04_stream_scan_from_zero(&recs, 60), (3, 60, 600));

        let mut st = crate::runtime::W36a04StreamCursorState {
            target_a: 15,
            limit_b: 140,
            cursor_idx: 0,
            acc_a: 0,
            acc_b: 0,
        };
        // Finds record 1 (starts at a=10, b=100): delta_a=5, delta_b=40 => rem=(15, 160)
        assert_eq!(w37a04_stream_remaining_in_record(&recs, &mut st), (15, 160));
        // Aligned on record boundary (delta_a == 0) returns (0, 0)
        st.target_a = 10;
        assert_eq!(w37a04_stream_remaining_in_record(&recs, &mut st), (0, 0));

        assert_eq!(
            w37a04_stream_read_at_child(false, 42, &mut |off| off as i64),
            -1
        );
        assert_eq!(
            w37a04_stream_read_at_child(true, 42, &mut |off| (off * 2) as i64),
            84
        );
    }

    #[test]
    fn graphics_binding_and_draw_validators() {
        let caps = W37a04DeviceCaps {
            limit_f8: 1024,
            limit_fc: 2048,
            align_104: 16,
            align_108: 8,
            allow_kind3: true,
        };

        // kind 0 (4-byte align), kind 2 (tex format bpp * p08 align + limit_f8), kind 3
        let mut bind = [0u8; 0x11];
        bind[4] = 0;
        bind[8..0xc].copy_from_slice(&8u32.to_le_bytes());
        bind[0xc..0x10].copy_from_slice(&12u32.to_le_bytes());
        assert!(w37a04_validate_binding(&bind, &caps));
        bind[8] = 9;
        assert!(!w37a04_validate_binding(&bind, &caps));

        bind[4] = 2;
        bind[8..0xc].copy_from_slice(&4u32.to_le_bytes());
        bind[0xc..0x10].copy_from_slice(&512u32.to_le_bytes());
        bind[0x10] = 0x1b; // bpp = 4 -> 4 * 4 = 16 aligned to align_104=16
        assert!(w37a04_validate_binding(&bind, &caps));
        bind[0x10] = 0x7a; // out of format table
        assert!(!w37a04_validate_binding(&bind, &caps));

        bind[4] = 3;
        assert!(w37a04_validate_binding(&bind, &caps));
        assert!(!w37a04_validate_binding(
            &bind,
            &W37a04DeviceCaps {
                allow_kind3: false,
                ..caps
            }
        ));

        // buffer binding validator
        let mut rec = [0u8; 0x14];
        rec[0..4].copy_from_slice(&1u32.to_le_bytes());
        rec[4] = 1;
        rec[8..0xc].copy_from_slice(&2u32.to_le_bytes());
        rec[0xc..0x10].copy_from_slice(&16u32.to_le_bytes());
        let mut desc = [0u8; 0x14];
        desc[4..8].copy_from_slice(&((1u32 << 5) | 1).to_le_bytes());
        desc[0xc..0x10].copy_from_slice(&512u32.to_le_bytes());
        desc[0x10..0x14].copy_from_slice(&12u32.to_le_bytes()); // 2*12=24 (%8==0), 16*12=192 <= 512
        assert!(w37a04_validate_buffer_binding(&rec, &desc, 1, &caps));
        rec[4] = 3;
        rec[8..0xc].copy_from_slice(&256u32.to_le_bytes());
        desc[4..8].copy_from_slice(&((1u32 << 8) | 1).to_le_bytes());
        assert!(w37a04_validate_buffer_binding(&rec, &desc, 1, &caps));

        // draw record kind 0 (with part2 + part3) and kind 1
        let mut draw = [0u8; 0x34];
        draw[0] = 0;
        draw[4..8].copy_from_slice(&1u32.to_le_bytes());
        draw[8..0xc].copy_from_slice(&1u32.to_le_bytes());
        draw[0xc..0x10].copy_from_slice(&16u32.to_le_bytes()); // aligned to bpp(0x1b)=4
        draw[0x10..0x14].copy_from_slice(&6u32.to_le_bytes()); // p10
        draw[0x14..0x18].copy_from_slice(&8u32.to_le_bytes()); // p14 -> 48 bytes
        draw[0x18] = 0x1b;
        draw[0x1c..0x20].copy_from_slice(&1u32.to_le_bytes()); // has_part2
        draw[0x20..0x24].copy_from_slice(&4u32.to_le_bytes()); // p20 (aligned to 2)
        draw[0x24..0x28].copy_from_slice(&9u32.to_le_bytes()); // p24 (9*2=18; 9/3*0x30=144)
        draw[0x28] = 0; // index fmt 9 (bpp=2)
        draw[0x2c..0x30].copy_from_slice(&1u32.to_le_bytes()); // has_part3
        draw[0x30..0x34].copy_from_slice(&32u32.to_le_bytes()); // p30 (32-aligned)
        assert!(w37a04_validate_draw_record(&draw, 64, 32, 176, 0));
        draw[0x18] = 0x1c; // invalid switch format
        assert!(!w37a04_validate_draw_record(&draw, 64, 32, 176, 0));

        let mut draw1 = [0u8; 0x34];
        draw1[0] = 1;
        draw1[4..8].copy_from_slice(&0u32.to_le_bytes());
        draw1[8..0xc].copy_from_slice(&1u32.to_le_bytes());
        draw1[0xc..0x10].copy_from_slice(&16u32.to_le_bytes());
        draw1[0x10..0x14].copy_from_slice(&4u32.to_le_bytes()); // 4*0x18 = 96
        assert!(w37a04_validate_draw_record(&draw1, 0, 0, 0, 112));
        assert!(!w37a04_validate_draw_record(&draw1, 0, 0, 0, 111));
    }
}
