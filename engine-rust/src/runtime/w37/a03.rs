#![allow(unused_imports)]
use super::super::*;

// ===========================================================================
// Merged from src/wave37/agent03.rs
// ===========================================================================
// Wave 37 translation batch 03 (staging).
//
// Window: queue: 8 addresses, module `runtime.rs`.
//
// Translated (7):
// - `0x006c3080` -> `w37a03_mark_footprint_cells`
// - `0x007a44e0` -> `w37a03_utf32_to_utf16_count`
// - `0x007a4620` -> `w37a03_utf32_to_utf16_copy`
// - `0x007a4fa0` -> `w37a03_flush_utf8_to_utf16_replacement`
// - `0x0092ffd0` -> `w37a03_bz_decompress_ok`
// - `0x00988590` -> `w37a03_channel_set_position`
// - `0x009f9490` -> `w37a03_vorbis_book_decode`
//
// Skipped (1):
// - `FUN_009a3280`: truncated jump-table warning over opaque byte table
//   `UNK_009a347c` plus `FUN_00c86e10` reading unspecified `in_XMM0_Da`.

/// One `0x18`-byte grid cell at `param_1 + 0xe4 + idx * 0x18` used by
/// [`w37a03_mark_footprint_cells`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct W37a03GridCell {
    /// Descriptor table index at cell offset `+0x00` (`param_1 + 0xe4`).
    pub entry_id: u16,
    /// Redirect cell index at cell offset `+0x02` (`param_1 + 0xe6`), followed
    /// when `(flags & 0x10) != 0`.
    pub redirect_idx: u16,
    /// Cell flags word at cell offset `+0x04` (`param_1 + 0xe8`).
    pub flags: u16,
}

/// Footprint dimensions (`+0x1c` width, `+0x20` height) from the `0x3c`-stride
/// table at `*(param_1 + 8)`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct W37a03GridFootprint {
    /// Width in grid cells (`+0x1c`).
    pub width: f32,
    /// Height in grid cells (`+0x20`).
    pub height: f32,
}

/// `0x006c3080`: marks footprint cells in `cells` for the `width` x `height`
/// rectangle starting at `(x, y)` using `map_stride` (`u16` at
/// `(DAT_00f063cc ^ 0x10fae560) + 0xe4`).
///
/// Does nothing when `!enabled` (`*param_1 == 0`) or `height == 0`.  For each
/// cell in the rectangle, follows one level of indirection to `redirect_idx`
/// when `(cell.flags & 0x10) != 0`, looks up `(fp.width, fp.height)` for
/// `cell.entry_id`, and sets `target.flags = (target.flags & !1) | 4` across
/// the footprint using row stride `grid_stride` (`*(u16 *)(param_1 + 0xdc)`).
#[allow(clippy::too_many_arguments)]
pub fn w37a03_mark_footprint_cells(
    enabled: bool,
    map_stride: u16,
    grid_stride: u16,
    cells: &mut [W37a03GridCell],
    footprints: &[W37a03GridFootprint],
    x: i32,
    y: i32,
    width: u32,
    height: u32,
) {
    if !enabled || height == 0 {
        return;
    }
    let map_w = u32::from(map_stride);
    let grid_w = usize::from(grid_stride);
    let base_x = x as u32;
    let base_y = y as u32;

    for dy in 0..height {
        for dx in 0..width {
            let mut cell_idx = map_w
                .wrapping_mul(dy.wrapping_add(base_y))
                .wrapping_add(dx)
                .wrapping_add(base_x) as usize;
            let Some(mut cell) = cells.get(cell_idx).copied() else {
                continue;
            };
            if ((cell.flags & 0xff) >> 4 & 1) != 0 {
                cell_idx = usize::from(cell.redirect_idx);
                let Some(redirected) = cells.get(cell_idx).copied() else {
                    continue;
                };
                cell = redirected;
            }
            let Some(fp) = footprints.get(usize::from(cell.entry_id)) else {
                continue;
            };
            if 0.0 < fp.height {
                let mut row = 0u32;
                loop {
                    if 0.0 < fp.width {
                        let mut col = 0u32;
                        loop {
                            let target_idx = grid_w
                                .wrapping_mul(row as usize)
                                .wrapping_add(col as usize)
                                .wrapping_add(cell_idx);
                            if let Some(target) = cells.get_mut(target_idx) {
                                target.flags = (target.flags & 0xfffe) | 4;
                            }
                            col = col.wrapping_add(1);
                            if ((col as f64) as f32) >= fp.width {
                                break;
                            }
                        }
                    }
                    row = row.wrapping_add(1);
                    if ((row as f64) as f32) >= fp.height {
                        break;
                    }
                }
            }
        }
    }
}

fn w37a03_initial_utf_status(state: u32) -> u32 {
    if (state & 0x0c00_0000) == 0 {
        if (state & 0x0300_0000) != 0 { 2 } else { 0 }
    } else {
        1
    }
}

fn w37a03_step_utf_prefix(state: &mut u32) -> u32 {
    let bit31 = if (*state & 0x0c00_0000) == 0 {
        0x8000_0000
    } else {
        0
    };
    let next = bit31 | (*state & 0x7fff_ffff);
    *state = next;
    next
}

/// Models `FUN_007a5020` (flush pending `U+FFFD` replacement count for a UTF-32
/// source when bit `0x4000_0000` is set in `state`).
fn w37a03_flush_utf32_to_utf16_count(
    src_pos: &mut usize,
    count: &mut usize,
    state: &mut u32,
    flags: u32,
) -> u32 {
    let saved = *state;
    *state = saved & 0x3fff_ffff;
    let mut rep_pos = 0usize;
    let rc = w37a03_utf32_to_utf16_count(&[0xfffd], &mut rep_pos, count, state, flags);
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

/// Models `FUN_007a50a0` (flush pending `U+FFFD` replacement output into UTF-16
/// `dst` for a UTF-32 source when bit `0x4000_0000` is set in `state`).
fn w37a03_flush_utf32_to_utf16_write(
    src_pos: &mut usize,
    dst: &mut [u16],
    dst_pos: &mut usize,
    state: &mut u32,
    flags: u32,
) -> u32 {
    let saved = *state;
    *state = saved & 0x3fff_ffff;
    let mut rep_pos = 0usize;
    let rc = w37a03_utf32_to_utf16_copy(&[0xfffd], &mut rep_pos, dst, dst_pos, state, flags);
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

/// `0x007a44e0`: counts UTF-16 code units produced by encoding UTF-32 scalars
/// in `src[*src_pos..]` via `FUN_00c68130` (`w36a05_encode_utf16_step`),
/// flushing any pending `U+FFFD` (`FUN_007a5020`) when bit `0x4000_0000` is set
/// in `state`.  Invalid scalars return `3` when `(flags & 1) == 0`, or count
/// `U+FFFD` when `(flags & 1) != 0`.
pub fn w37a03_utf32_to_utf16_count(
    src: &[u32],
    src_pos: &mut usize,
    count: &mut usize,
    state: &mut u32,
    flags: u32,
) -> u32 {
    let mut status = w37a03_initial_utf_status(*state);
    if ((*state & 0x4000_0000) != 0 && {
        status = w37a03_flush_utf32_to_utf16_count(src_pos, count, state, flags);
        status != 0
    }) || *src_pos >= src.len()
    {
        return status;
    }

    loop {
        w37a03_step_utf_prefix(state);
        let mut dummy = 0u16;
        let step = crate::runtime::w36a05_encode_utf16_step(src[*src_pos], &mut dummy, state);
        status = if step == 3 {
            if (flags & 1) == 0 {
                return 3;
            }
            let saved = *state;
            *state = saved & 0x3fff_ffff;
            let mut rep_pos = 0usize;
            let rep = w37a03_utf32_to_utf16_count(&[0xfffd], &mut rep_pos, count, state, flags);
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

/// `0x007a4620`: encodes UTF-32 scalars in `src[*src_pos..]` into UTF-16 code
/// units in `dst[*dst_pos..]` via `FUN_00c68130` (`w36a05_encode_utf16_step`),
/// flushing any pending `U+FFFD` (`FUN_007a50a0`) when bit `0x4000_0000` is set
/// in `state`.  Returns `0` on completion, `2` if `dst` is full, or `3` on an
/// invalid scalar when `(flags & 1) == 0`.
pub fn w37a03_utf32_to_utf16_copy(
    src: &[u32],
    src_pos: &mut usize,
    dst: &mut [u16],
    dst_pos: &mut usize,
    state: &mut u32,
    flags: u32,
) -> u32 {
    let mut status = w37a03_initial_utf_status(*state);
    if ((*state & 0x4000_0000) != 0 && {
        status = w37a03_flush_utf32_to_utf16_write(src_pos, dst, dst_pos, state, flags);
        status != 0
    }) || *src_pos >= src.len()
    {
        return status;
    }

    loop {
        let prev = w37a03_step_utf_prefix(state);
        let mut code_unit = 0u16;
        let step = crate::runtime::w36a05_encode_utf16_step(src[*src_pos], &mut code_unit, state);
        status = if step == 3 {
            if (flags & 1) == 0 {
                return 3;
            }
            let lead = *state >> 31;
            *state &= 0x3fff_ffff;
            let mut rep_pos = 0usize;
            let rep =
                w37a03_utf32_to_utf16_copy(&[0xfffd], &mut rep_pos, dst, dst_pos, state, flags);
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
                dst[*dst_pos] = code_unit;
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

/// `0x007a4fa0`: flushes a pending `U+FFFD` replacement code unit into UTF-16
/// `dst[*dst_pos..]` for a byte-addressed UTF-8 source (`*src_pos += 1` when
/// bit 31 was set in `*state`), preserving bit `0x4000_0000` if `dst` is full.
pub fn w37a03_flush_utf8_to_utf16_replacement(
    src_pos: &mut usize,
    dst: &mut [u16],
    dst_pos: &mut usize,
    state: &mut u32,
    flags: u32,
) -> u32 {
    let saved = *state;
    *state = saved & 0x3fff_ffff;
    let mut rep_pos = 0usize;
    let rc = w37a03_utf32_to_utf16_copy(&[0xfffd], &mut rep_pos, dst, dst_pos, state, flags);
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

/// `0x0092ffd0`: invokes `BZ2_bzBuffToBuffDecompress` (`FUN_00c78f70` /
/// `w36a05_bz_buff_to_buff_decompress`) with `small = 0, verbosity = 0` and
/// returns `true` iff decompression succeeds (`rc == 0`).
#[allow(clippy::too_many_arguments)]
pub fn w37a03_bz_decompress_ok<S>(
    dest_valid: bool,
    dest_len: Option<&mut u32>,
    src_valid: bool,
    src_len: u32,
    init: impl FnOnce(u32, i32) -> Result<S, i32>,
    decompress: impl FnMut(&mut S, u32, &mut u32) -> i32,
    end: impl FnOnce(S),
) -> bool {
    crate::runtime::w36a05_bz_buff_to_buff_decompress(
        dest_valid, dest_len, src_valid, src_len, 0, 0, init, decompress, end,
    ) == 0
}

/// `0x00988590`: sets a channel/stream position (`FUN_009a22a0(target, pos, 2)`),
/// queries the resulting PCM position (`FUN_009a1f80(&mut pos, 2)`), stores
/// it into `cached_pos` (`+0x28`), and invokes optional completion hook
/// `on_updated` (`+0x144`).  Returns `0x14` early if `!has_stream`
/// (`*(*(this + 0x48) + 0x110) == 0`).
pub fn w37a03_channel_set_position(
    has_stream: bool,
    target: i32,
    pos: u32,
    cached_pos: &mut u32,
    mut set_pos: impl FnMut(i32, u32, u32) -> u32,
    mut query_pos: impl FnMut(&mut u32, u32),
    on_updated: Option<&mut dyn FnMut()>,
) -> u32 {
    if !has_stream {
        return 0x14;
    }
    let rc = set_pos(target, pos, 2);
    let mut queried = pos;
    query_pos(&mut queried, 2);
    *cached_pos = queried;
    if let Some(cb) = on_updated {
        cb();
    }
    rc
}

/// `0x009f9490`: decodes one Vorbis codebook symbol via `FUN_009f9300`
/// (`w36a04_vorbis_huff_decode`) when `book.used_entries > 0` and maps it
/// through `dec_index` (`*(book + 0x18)`).  Returns `u32::MAX` when empty or
/// on decode failure.
pub fn w37a03_vorbis_book_decode(
    book: &crate::runtime::W36a04VorbisCodebook<'_>,
    dec_index: &[u32],
    peek: &mut dyn FnMut(i32) -> i32,
    consume: &mut dyn FnMut(i32),
) -> u32 {
    if book.used_entries > 0 {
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
        if (sym as i32) >= 0 {
            return dec_index.get(sym as usize).copied().unwrap_or(u32::MAX);
        }
    }
    u32::MAX
}

#[cfg(test)]
mod tests_wave37_agent03 {
    use super::*;

    #[test]
    fn mark_footprint_cells_handles_disabled_direct_and_redirected() {
        let footprints = [
            W37a03GridFootprint {
                width: 2.0,
                height: 2.0,
            },
            W37a03GridFootprint {
                width: 1.5,
                height: 1.0,
            },
        ];
        let mut cells = vec![
            W37a03GridCell {
                entry_id: 0,
                redirect_idx: 0,
                flags: 0x0003,
            };
            16
        ];
        // Disabled -> no changes.
        w37a03_mark_footprint_cells(false, 4, 4, &mut cells, &footprints, 0, 0, 1, 1);
        assert!(cells.iter().all(|c| c.flags == 0x0003));

        // Cell (1, 1) = index 5 redirects to index 0 (entry 1 -> 2x1 cells at 0 and 1).
        cells[5] = W37a03GridCell {
            entry_id: 0,
            redirect_idx: 0,
            flags: 0x0011,
        };
        cells[0].entry_id = 1;
        w37a03_mark_footprint_cells(true, 4, 4, &mut cells, &footprints, 1, 1, 1, 1);
        assert_eq!(cells[0].flags, (0x0003 & !1) | 4);
        assert_eq!(cells[1].flags, (0x0003 & !1) | 4);
        assert_eq!(cells[4].flags, 0x0003);
        assert_eq!(cells[5].flags, 0x0011);
    }

    #[test]
    fn utf32_to_utf16_count_and_copy_handle_surrogates_and_replacement() {
        let src = [0x0041u32, 0x1_0400, 0xd800, 0x0042];

        // Strict mode rejects invalid scalar `0xd800` with status 3.
        let mut src_pos = 0usize;
        let mut count = 0usize;
        let mut state = 0u32;
        assert_eq!(
            w37a03_utf32_to_utf16_count(&src, &mut src_pos, &mut count, &mut state, 0),
            3
        );
        assert_eq!(src_pos, 2);
        assert_eq!(count, 3);

        // Replacement mode (`flags & 1 != 0`) counts `U+FFFD` and finishes.
        src_pos = 0;
        count = 0;
        state = 0;
        assert_eq!(
            w37a03_utf32_to_utf16_count(&src, &mut src_pos, &mut count, &mut state, 1),
            0
        );
        assert_eq!(src_pos, 4);
        assert_eq!(count, 5);

        // Copy with small buffer splits across calls and flushes pending U+FFFD.
        let mut dst = [0u16; 3];
        src_pos = 0;
        let mut dst_pos = 0usize;
        state = 0;
        assert_eq!(
            w37a03_utf32_to_utf16_copy(&src, &mut src_pos, &mut dst, &mut dst_pos, &mut state, 1),
            2
        );
        assert_eq!(dst, [0x0041, 0xd801, 0xdc00]);
        assert_eq!(src_pos, 2);
        assert_ne!(state & 0x4000_0000, 0);

        let mut dst2 = [0u16; 4];
        let mut dst_pos2 = 0usize;
        assert_eq!(
            w37a03_utf32_to_utf16_copy(&src, &mut src_pos, &mut dst2, &mut dst_pos2, &mut state, 1),
            0
        );
        assert_eq!(&dst2[..dst_pos2], &[0xfffd, 0x0042]);
        assert_eq!(src_pos, 4);
    }

    #[test]
    fn flush_utf8_to_utf16_replacement_advances_byte_pos_when_bit31_set() {
        let mut src_pos = 10usize;
        let mut dst = [0u16; 2];
        let mut dst_pos = 0usize;
        let mut state = 0xc000_0000u32;
        assert_eq!(
            w37a03_flush_utf8_to_utf16_replacement(
                &mut src_pos,
                &mut dst,
                &mut dst_pos,
                &mut state,
                1,
            ),
            0
        );
        assert_eq!(src_pos, 11);
        assert_eq!(dst_pos, 1);
        assert_eq!(dst[0], 0xfffd);
        assert_eq!(state & 0x4000_0000, 0);

        // Full destination preserves bit 0x4000_0000 and bit 31.
        let mut full_dst = [0u16; 0];
        let mut full_pos = 0usize;
        let mut state2 = 0xc000_0000u32;
        assert_eq!(
            w37a03_flush_utf8_to_utf16_replacement(
                &mut src_pos,
                &mut full_dst,
                &mut full_pos,
                &mut state2,
                1,
            ),
            2
        );
        assert_eq!(src_pos, 11);
        assert_eq!(state2 & 0xc000_0000, 0xc000_0000);
    }

    #[test]
    fn bz_decompress_ok_checks_zero_return() {
        let mut out_len = 64u32;
        let ok = w37a03_bz_decompress_ok(
            true,
            Some(&mut out_len),
            true,
            16,
            |v, s| {
                assert_eq!((v, s), (0, 0));
                Ok(())
            },
            |_, src_len, avail| {
                assert_eq!(src_len, 16);
                *avail -= 12;
                4
            },
            |()| {},
        );
        assert!(ok);
        assert_eq!(out_len, 12);

        let mut err_len = 64u32;
        let fail = w37a03_bz_decompress_ok(
            true,
            Some(&mut err_len),
            true,
            16,
            |_, _| Ok(()),
            |_, _, _| -4,
            |()| {},
        );
        assert!(!fail);
    }

    #[test]
    fn channel_set_position_handles_missing_and_present_stream() {
        let mut cached = 99u32;
        let mut called = false;
        assert_eq!(
            w37a03_channel_set_position(
                false,
                -1,
                1234,
                &mut cached,
                |_, _, _| unreachable!(),
                |_, _| unreachable!(),
                Some(&mut || called = true),
            ),
            0x14
        );
        assert_eq!(cached, 99);
        assert!(!called);

        let rc = w37a03_channel_set_position(
            true,
            3,
            500,
            &mut cached,
            |t, p, unit| {
                assert_eq!((t, p, unit), (3, 500, 2));
                0
            },
            |p, unit| {
                assert_eq!((*p, unit), (500, 2));
                *p = 512;
            },
            Some(&mut || called = true),
        );
        assert_eq!(rc, 0);
        assert_eq!(cached, 512);
        assert!(called);
    }

    #[test]
    fn vorbis_book_decode_maps_symbol_or_returns_max() {
        let valuelist = [];
        let codes = [0u32, 0x8000_0000];
        let lens = [1i8, 1i8];
        let lookup = [1u32, 2u32];
        let dec_index = [10u32, 42u32];
        let book = crate::runtime::W36a04VorbisCodebook {
            dim: 1,
            used_entries: 2,
            valuelist: &valuelist,
            codes: &codes,
            lens: &lens,
            lookup: &lookup,
            lookup_bits: 1,
            max_bits: 1,
        };
        let mut bits = 1i32;
        let mut consumed = 0i32;
        let sym = w37a03_vorbis_book_decode(
            &book,
            &dec_index,
            &mut |n| {
                assert_eq!(n, 1);
                bits
            },
            &mut |n| consumed += n,
        );
        assert_eq!(sym, 42);
        assert_eq!(consumed, 1);

        bits = -1;
        assert_eq!(
            w37a03_vorbis_book_decode(&book, &dec_index, &mut |_| bits, &mut |_| {}),
            u32::MAX
        );
        let empty_book = crate::runtime::W36a04VorbisCodebook {
            used_entries: 0,
            ..book
        };
        assert_eq!(
            w37a03_vorbis_book_decode(&empty_book, &dec_index, &mut |_| -1, &mut |_| {}),
            u32::MAX
        );
    }
}
