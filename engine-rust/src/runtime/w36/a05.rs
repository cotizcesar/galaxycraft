#![allow(unused_imports)]
use super::super::*;

// ===========================================================================
// Merged from src/wave36/agent05.rs
// ===========================================================================
// Wave 36 translation batch 05 (staging).
//
// Queue: 9 addresses, merge target `src/runtime.rs`.

const W36A05_TEX_FORMAT_BPP: [u32; 122] = [
    0, 1, 1, 1, 1, 1, 1, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 4, 4, 4, 4, 4, 4, 4, 4, 4,
    4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 8, 8, 8, 8, 8, 8, 8, 8, 12, 12, 12, 16, 16, 16, 8, 8, 16, 16,
    16, 16, 8, 8, 16, 16, 16, 16, 16, 16, 8, 8, 16, 16, 16, 16, 8, 8, 8, 8, 16, 16, 16, 16, 16, 16,
    16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 8, 8,
    8, 8, 8, 8, 8, 8, 2, 4, 4, 4, 8,
];

const fn w36a05_build_bz2_crc32_table() -> [u32; 256] {
    let mut table = [0u32; 256];
    let mut i = 0usize;
    while i < 256 {
        let mut c = (i as u32) << 24;
        let mut bit = 0;
        while bit < 8 {
            if (c & 0x8000_0000) != 0 {
                c = (c << 1) ^ 0x04c1_1db7;
            } else {
                c <<= 1;
            }
            bit += 1;
        }
        table[i] = c;
        i += 1;
    }
    table
}

const W36A05_BZ2_CRC32_TABLE: [u32; 256] = w36a05_build_bz2_crc32_table();

const W36A05_BZ2_RNUMS: [i32; 512] = [
    619, 720, 127, 481, 931, 816, 813, 233, 566, 247, 985, 724, 205, 454, 863, 491, 741, 242, 949,
    214, 733, 859, 335, 708, 621, 574, 73, 654, 730, 472, 419, 436, 278, 496, 867, 210, 399, 680,
    480, 51, 878, 465, 811, 169, 869, 675, 611, 697, 867, 561, 862, 687, 507, 283, 482, 129, 807,
    591, 733, 623, 150, 238, 59, 379, 684, 877, 625, 169, 643, 105, 170, 607, 520, 932, 727, 476,
    693, 425, 174, 647, 73, 122, 335, 530, 442, 853, 695, 249, 445, 515, 909, 545, 703, 919, 874,
    474, 882, 500, 594, 612, 641, 801, 220, 162, 819, 984, 589, 513, 495, 799, 161, 604, 958, 533,
    221, 400, 386, 867, 600, 782, 382, 596, 414, 171, 516, 375, 682, 485, 911, 276, 98, 553, 163,
    354, 666, 933, 424, 341, 533, 870, 227, 730, 475, 186, 263, 647, 537, 686, 600, 224, 469, 68,
    770, 919, 190, 373, 294, 822, 808, 206, 184, 943, 795, 384, 383, 461, 404, 758, 839, 887, 715,
    67, 618, 276, 204, 918, 873, 777, 604, 560, 951, 160, 578, 722, 79, 804, 96, 409, 713, 940,
    652, 934, 970, 447, 318, 353, 859, 672, 112, 785, 645, 863, 803, 350, 139, 93, 354, 99, 820,
    908, 609, 772, 154, 274, 580, 184, 79, 626, 630, 742, 653, 282, 762, 623, 680, 81, 927, 626,
    789, 125, 411, 521, 938, 300, 821, 78, 343, 175, 128, 250, 170, 774, 972, 275, 999, 639, 495,
    78, 352, 126, 857, 956, 358, 619, 580, 124, 737, 594, 701, 612, 669, 112, 134, 694, 363, 992,
    809, 743, 168, 974, 944, 375, 748, 52, 600, 747, 642, 182, 862, 81, 344, 805, 988, 739, 511,
    655, 814, 334, 249, 515, 897, 955, 664, 981, 649, 113, 974, 459, 893, 228, 433, 837, 553, 268,
    926, 240, 102, 654, 459, 51, 686, 754, 806, 760, 493, 403, 415, 394, 687, 700, 946, 670, 656,
    610, 738, 392, 760, 799, 887, 653, 978, 321, 576, 617, 626, 502, 894, 679, 243, 440, 680, 879,
    194, 572, 640, 724, 926, 56, 204, 700, 707, 151, 457, 449, 797, 195, 791, 558, 945, 679, 297,
    59, 87, 824, 713, 663, 412, 693, 342, 606, 134, 108, 571, 364, 631, 212, 174, 643, 304, 329,
    343, 97, 430, 751, 497, 314, 983, 374, 822, 928, 140, 206, 73, 263, 980, 736, 876, 478, 430,
    305, 170, 514, 364, 692, 829, 82, 855, 953, 676, 246, 369, 970, 294, 750, 807, 827, 150, 790,
    288, 923, 804, 378, 215, 828, 592, 281, 565, 555, 710, 82, 896, 831, 547, 261, 524, 462, 293,
    465, 502, 56, 661, 821, 976, 991, 658, 869, 905, 758, 745, 193, 768, 550, 608, 933, 378, 286,
    215, 979, 792, 961, 61, 688, 793, 644, 986, 403, 106, 366, 905, 644, 372, 567, 466, 434, 645,
    210, 389, 550, 919, 135, 780, 773, 635, 389, 707, 100, 626, 958, 165, 504, 920, 176, 193, 713,
    857, 265, 203, 50, 668, 108, 645, 990, 626, 197, 510, 357, 358, 850, 858, 364, 936, 638,
];

/// bzip2 `DState` fields accessed by `w36a05_bz_unrle_fast`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct W36a05BzUnrleState {
    pub state_out_ch: u8,
    pub state_out_len: i32,
    pub block_randomised: bool,
    pub r_n_to_go: i32,
    pub r_t_pos: i32,
    pub block_size_100k: i32,
    pub t_pos: u32,
    pub k0: u32,
    pub nblock_used: i32,
    pub save_nblock: i32,
    pub calculated_block_crc: u32,
    pub total_out_lo32: u32,
    pub total_out_hi32: u32,
}

/// `0x00b9bdc0`: queries the OpenGL version via `w35a05_parse_gl_version`
/// (`FUN_00b9bed0`) with `fallback = 0`.
pub fn w36a05_gl_version<'a>(
    get_gl_string: impl FnOnce(u32) -> Option<&'a str>,
) -> Result<i32, ()> {
    crate::runtime::w35a05_parse_gl_version(0, get_gl_string)
}

/// `0x00b9bf70`: checks whether OpenGL extension `ext` is supported.
///
/// For `gl_version < 30`, queries `GL_EXTENSIONS` (`0x1f03`) and scans for
/// `ext` followed by `' '` or end-of-string (returning `fallback != 0` when
/// `get_gl_string` returns `None`).  For `gl_version >= 30`, queries
/// `GL_NUM_EXTENSIONS` (`0x821d`, returning `fallback != 0` when `0`) and
/// compares each `GL_EXTENSIONS` entry from `get_gl_stringi(0x1f03, i)`.
pub fn w36a05_has_gl_extension<'a>(
    ext: &str,
    fallback: u8,
    gl_version: i32,
    get_gl_string: impl FnOnce(u32) -> Option<&'a str>,
    get_num_extensions: impl FnOnce(u32) -> i32,
    mut get_gl_stringi: impl FnMut(u32, i32) -> Option<&'a str>,
) -> bool {
    if gl_version < 30 {
        let Some(ext_list) = get_gl_string(0x1f03) else {
            return fallback != 0;
        };
        let hay = ext_list.as_bytes();
        let needle = ext.as_bytes();
        if needle.is_empty() {
            return hay.is_empty() || hay[0] == b' ';
        }
        let mut start = 0usize;
        while start + needle.len() <= hay.len() {
            let Some(rel) = hay[start..].windows(needle.len()).position(|w| w == needle) else {
                break;
            };
            let after = start + rel + needle.len();
            if after == hay.len() || hay[after] == b' ' {
                return true;
            }
            start = after;
        }
        false
    } else {
        let count = get_num_extensions(0x821d);
        if count == 0 {
            return fallback != 0;
        }
        for i in 0..count {
            if let Some(item) = get_gl_stringi(0x1f03, i)
                && item.as_bytes() == ext.as_bytes()
            {
                return true;
            }
        }
        false
    }
}

/// `0x00c12ea0`: returns the byte stride / bytes-per-pixel entry for texture
/// format index `format` from the 122-entry table at `DAT_00e38ee8` (`0` if
/// `format >= 0x7a`).
pub fn w36a05_tex_format_bpp(format: u8) -> u32 {
    W36A05_TEX_FORMAT_BPP
        .get(format as usize)
        .copied()
        .unwrap_or(0)
}

/// `0x00c68130`: encodes one Unicode scalar value `cp` (or a buffered trailing
/// surrogate from `state` when `*state & 0x0300_0000 != 0`) into a UTF-16
/// code unit in `out`.
///
/// Returns `0` when complete (BMP or buffered low surrogate emitted), `2` when
/// the high surrogate of a supplementary code point was written and the low
/// surrogate remains in `*state`, or `3` when `cp` is an invalid scalar value
/// (surrogate `0xd800..=0xdfff`, noncharacter `0xfdd0..=0xfdef` or
/// `0x..fffe`/`0x..ffff`, or `>= 0x11_0000`).
pub fn w36a05_encode_utf16_step(cp: u32, out: &mut u16, state: &mut u32) -> u32 {
    let cur = *state;
    if (cur & 0x0300_0000) != 0 {
        *state = cur & 0xccff_ffff;
        *out = (cur as u16 & 0x3ff) | 0xdc00;
        return 0;
    }
    if cp < 0x11_0000
        && (cp > 0xffff || (cp & 0xf800) != 0xd800)
        && (cp & 0xfffe) != 0xfffe
        && !(0xfdd0..=0xfdef).contains(&cp)
    {
        if cp > 0xffff {
            let next = (cp & 0x00ff_ffff) | (cur & 0xdd00_0000) | 0x1100_0000;
            *state = next;
            let hi_prefix = ((((next >> 16).wrapping_sub(1)) | 0xff60) << 6) as u16;
            let hi_low = ((cp & 0xfc00) >> 10) as u16;
            *out = hi_prefix | hi_low;
            return 2;
        }
        if (cp & 0xf800) != 0xd800 {
            *out = cp as u16;
            return 0;
        }
    }
    3
}

/// `0x00c78f70`: bzip2 `BZ2_bzBuffToBuffDecompress` driver.
///
/// Validates pointers/flags (`-2` on invalid `dest_valid`, `dest_len`,
/// `src_valid`, `small` not in `0..=1`, or `verbosity > 4`), initializes the
/// stream via `init` (`FUN_00c794f0`), runs `decompress` (`FUN_00c792d0`), and
/// cleans up via `end` (`FUN_00c79460`).  Updates `*dest_len` and returns `0`
/// when `decompress` returns `4`, `-7` (`BZ_UNEXPECTED_EOF`) when `decompress`
/// returns `0` with remaining output space, `-8` (`BZ_OUTBUFF_FULL`) when
/// `decompress` returns `0` with `avail_out == 0`, or the error code.
#[allow(clippy::too_many_arguments)]
pub fn w36a05_bz_buff_to_buff_decompress<S>(
    dest_valid: bool,
    dest_len: Option<&mut u32>,
    src_valid: bool,
    src_len: u32,
    small: i32,
    verbosity: u32,
    init: impl FnOnce(u32, i32) -> Result<S, i32>,
    mut decompress: impl FnMut(&mut S, u32, &mut u32) -> i32,
    end: impl FnOnce(S),
) -> i32 {
    let Some(dest_len_ref) = dest_len else {
        return -2;
    };
    if !dest_valid || !src_valid || (small != 0 && small != 1) || verbosity > 4 {
        return -2;
    }
    let mut strm = match init(verbosity, small) {
        Ok(s) => s,
        Err(rc) => return rc,
    };
    let mut avail_out = *dest_len_ref;
    let rc = decompress(&mut strm, src_len, &mut avail_out);
    end(strm);
    if rc != 0 {
        if rc != 4 {
            return rc;
        }
        *dest_len_ref = dest_len_ref.wrapping_sub(avail_out);
        return 0;
    }
    if avail_out != 0 { -7 } else { -8 }
}

fn w36a05_next_rand_byte(s: &mut W36a05BzUnrleState, tt: &[u32], limit: u32) -> Option<u32> {
    if s.t_pos >= limit {
        return None;
    }
    let entry = *tt.get(s.t_pos as usize)?;
    s.t_pos = entry >> 8;
    if s.r_n_to_go == 0 {
        s.r_n_to_go = W36A05_BZ2_RNUMS[(s.r_t_pos as usize) & 0x1ff];
        s.r_t_pos = s.r_t_pos.wrapping_add(1);
        if s.r_t_pos == 0x200 {
            s.r_t_pos = 0;
        }
    }
    s.r_n_to_go = s.r_n_to_go.wrapping_sub(1);
    Some((entry & 0xff) ^ ((s.r_n_to_go == 1) as u32))
}

#[inline]
fn w36a05_crc_push(crc: u32, byte: u8) -> u32 {
    (crc << 8) ^ W36A05_BZ2_CRC32_TABLE[((crc >> 24) ^ (byte as u32)) as usize]
}

/// `0x00c79b10`: bzip2 `unRLE_obuf_to_output_FAST`.
///
/// Expands RLE-encoded BWT entries from `tt` into `out[*out_pos..]`, updating
/// `s.calculated_block_crc`, `s.total_out_lo32` / `s.total_out_hi32`, and
/// `*out_pos`.  Returns `true` on corrupt stream bounds (`t_pos >=
/// block_size_100k * 100_000` or `nblock_used > save_nblock + 1`), or `false`
/// when output space is exhausted or the block finishes.
pub fn w36a05_bz_unrle_fast(
    s: &mut W36a05BzUnrleState,
    tt: &[u32],
    out: &mut [u8],
    out_pos: &mut usize,
) -> bool {
    if s.block_randomised {
        loop {
            loop {
                if *out_pos >= out.len() {
                    return false;
                }
                if s.state_out_len == 0 {
                    break;
                }
                out[*out_pos] = s.state_out_ch;
                *out_pos += 1;
                s.calculated_block_crc = w36a05_crc_push(s.calculated_block_crc, s.state_out_ch);
                s.state_out_len = s.state_out_len.wrapping_sub(1);
                s.total_out_lo32 = s.total_out_lo32.wrapping_add(1);
                if s.total_out_lo32 == 0 {
                    s.total_out_hi32 = s.total_out_hi32.wrapping_add(1);
                }
            }
            let cur_used = s.nblock_used;
            let end_used = s.save_nblock.wrapping_add(1);
            if cur_used == end_used {
                return false;
            }
            if cur_used >= end_used {
                return true;
            }
            let limit = (s.block_size_100k as u32).wrapping_mul(100_000);
            s.state_out_ch = s.k0 as u8;
            s.state_out_len = 1;
            let Some(b1) = w36a05_next_rand_byte(s, tt, limit) else {
                return true;
            };
            s.nblock_used = cur_used.wrapping_add(1);
            if cur_used.wrapping_add(1) != end_used {
                if b1 != s.k0 {
                    s.k0 = b1;
                } else {
                    s.state_out_len = 2;
                    let Some(b2) = w36a05_next_rand_byte(s, tt, limit) else {
                        return true;
                    };
                    s.nblock_used = cur_used.wrapping_add(2);
                    if cur_used.wrapping_add(2) != end_used {
                        if b2 != s.k0 {
                            s.k0 = b2;
                        } else {
                            s.state_out_len = 3;
                            let Some(b3) = w36a05_next_rand_byte(s, tt, limit) else {
                                return true;
                            };
                            s.nblock_used = cur_used.wrapping_add(3);
                            if cur_used.wrapping_add(3) != end_used {
                                if b3 != s.k0 {
                                    s.k0 = b3;
                                } else {
                                    let Some(b4) = w36a05_next_rand_byte(s, tt, limit) else {
                                        return true;
                                    };
                                    s.nblock_used = cur_used.wrapping_add(4);
                                    s.state_out_len = b4.wrapping_add(4) as i32;
                                    let Some(b5) = w36a05_next_rand_byte(s, tt, limit) else {
                                        return true;
                                    };
                                    s.nblock_used = cur_used.wrapping_add(5);
                                    s.k0 = b5;
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    let mut c_state_out_len = s.state_out_len;
    let mut c_state_out_ch = s.state_out_ch;
    let mut c_crc = s.calculated_block_crc;
    let mut c_t_pos = s.t_pos;
    let mut c_k0 = s.k0;
    let mut c_nblock_used = s.nblock_used;
    let s_save_nblock_plus1 = s.save_nblock.wrapping_add(1);
    let limit = (s.block_size_100k as u32).wrapping_mul(100_000);
    let start_pos = *out_pos;
    let mut pos = start_pos;
    let end_pos = out.len();

    let flush_and_return = |s: &mut W36a05BzUnrleState,
                            out_pos: &mut usize,
                            pos: usize,
                            c_state_out_ch: u8,
                            c_state_out_len: i32,
                            c_nblock_used: i32,
                            c_k0: u32,
                            c_crc: u32,
                            c_t_pos: u32| {
        let written = (pos - start_pos) as u32;
        let old_lo = s.total_out_lo32;
        let new_lo = old_lo.wrapping_add(written);
        s.total_out_lo32 = new_lo;
        if new_lo < old_lo {
            s.total_out_hi32 = s.total_out_hi32.wrapping_add(1);
        }
        s.state_out_ch = c_state_out_ch;
        s.state_out_len = c_state_out_len;
        s.nblock_used = c_nblock_used;
        s.k0 = c_k0;
        s.calculated_block_crc = c_crc;
        s.t_pos = c_t_pos;
        *out_pos = pos;
        false
    };

    loop {
        if c_state_out_len >= 1 {
            while c_state_out_len > 1 {
                if pos >= end_pos {
                    return flush_and_return(
                        s,
                        out_pos,
                        pos,
                        c_state_out_ch,
                        c_state_out_len,
                        c_nblock_used,
                        c_k0,
                        c_crc,
                        c_t_pos,
                    );
                }
                out[pos] = c_state_out_ch;
                pos += 1;
                c_crc = w36a05_crc_push(c_crc, c_state_out_ch);
                c_state_out_len -= 1;
            }
            if pos >= end_pos {
                return flush_and_return(
                    s,
                    out_pos,
                    pos,
                    c_state_out_ch,
                    1,
                    c_nblock_used,
                    c_k0,
                    c_crc,
                    c_t_pos,
                );
            }
            out[pos] = c_state_out_ch;
            pos += 1;
            c_crc = w36a05_crc_push(c_crc, c_state_out_ch);
        }

        loop {
            if c_nblock_used > s_save_nblock_plus1 {
                return true;
            }
            if c_nblock_used == s_save_nblock_plus1 {
                return flush_and_return(
                    s,
                    out_pos,
                    pos,
                    c_state_out_ch,
                    0,
                    c_nblock_used,
                    c_k0,
                    c_crc,
                    c_t_pos,
                );
            }
            c_state_out_ch = c_k0 as u8;
            if c_t_pos >= limit {
                return true;
            }
            let Some(&e1) = tt.get(c_t_pos as usize) else {
                return true;
            };
            c_t_pos = e1 >> 8;
            let b1 = e1 & 0xff;
            c_nblock_used = c_nblock_used.wrapping_add(1);
            if b1 != c_k0 || c_nblock_used == s_save_nblock_plus1 {
                c_k0 = b1;
                if pos >= end_pos {
                    return flush_and_return(
                        s,
                        out_pos,
                        pos,
                        c_state_out_ch,
                        1,
                        c_nblock_used,
                        c_k0,
                        c_crc,
                        c_t_pos,
                    );
                }
                out[pos] = c_state_out_ch;
                pos += 1;
                c_crc = w36a05_crc_push(c_crc, c_state_out_ch);
                continue;
            }

            c_state_out_len = 2;
            if c_t_pos >= limit {
                return true;
            }
            let Some(&e2) = tt.get(c_t_pos as usize) else {
                return true;
            };
            c_t_pos = e2 >> 8;
            c_nblock_used = c_nblock_used.wrapping_add(1);
            if c_nblock_used != s_save_nblock_plus1 {
                let b2 = e2 & 0xff;
                if b2 != c_k0 {
                    c_k0 = b2;
                    break;
                }
                c_state_out_len = 3;
                if c_t_pos >= limit {
                    return true;
                }
                let Some(&e3) = tt.get(c_t_pos as usize) else {
                    return true;
                };
                c_t_pos = e3 >> 8;
                c_nblock_used = c_nblock_used.wrapping_add(1);
                if c_nblock_used != s_save_nblock_plus1 {
                    let b3 = e3 & 0xff;
                    if b3 != c_k0 {
                        c_k0 = b3;
                        break;
                    }
                    if c_t_pos >= limit {
                        return true;
                    }
                    let Some(&e4) = tt.get(c_t_pos as usize) else {
                        return true;
                    };
                    let len_tpos = e4 >> 8;
                    c_state_out_len = ((e4 & 0xff) + 4) as i32;
                    if len_tpos >= limit {
                        return true;
                    }
                    let Some(&e5) = tt.get(len_tpos as usize) else {
                        return true;
                    };
                    c_t_pos = e5 >> 8;
                    c_nblock_used = c_nblock_used.wrapping_add(2);
                    c_k0 = e5 & 0xff;
                }
            }
            break;
        }
    }
}

/// `0x00c9319c`: CRT `wcsnlen` across UTF-16 code units.
///
/// Returns the index of the first `0` code unit in `units[..max_len.min(units.len())]`,
/// or `max_len.min(units.len())` if none is found (scalar, SSE2, and AVX2 paths
/// in the binary compute the same length).
pub fn w36a05_wcsnlen(units: &[u16], max_len: usize) -> usize {
    let limit = max_len.min(units.len());
    units[..limit].iter().position(|&u| u == 0).unwrap_or(limit)
}

/// `0x00c98de6`: CRT format-conversion wide-character predicate.
///
/// Returns `false` for `mode == 2`, `true` for `mode` in `{3, 12, 13}`, and
/// `(spec != b'c' as u16 && spec != b's' as u16) ^ ((flags & 4) != 0)` otherwise.
pub fn w36a05_format_is_wide(flags: u32, _arg1: u32, spec: u16, mode: i32) -> bool {
    match mode {
        2 => false,
        3 | 12 | 13 => true,
        _ => (spec != b'c' as u16 && spec != b's' as u16) ^ ((flags & 4) != 0),
    }
}

/// `0x00c9ef0e`: UCRT floating-point scanner for `"INF"` / `"INFINITY"`
/// (case-insensitive ASCII).
///
/// Reads via `next_byte`, pushes back one lookahead byte via `unget_byte`,
/// and invokes `rewind_and_check` (`FUN_00c9f914`) when a prefix fails or
/// `"INF"` is not followed by full `"INITY"`.  Returns `3` for valid
/// `"INF"`/`"INFINITY"` and `7` on mismatch.
pub fn w36a05_scan_infinity<S>(
    stream: &mut S,
    cur_ch: &mut u8,
    mut next_byte: impl FnMut(&mut S) -> u8,
    mut unget_byte: impl FnMut(&mut S, u8),
    mut rewind_and_check: impl FnMut(&mut S, &mut u8) -> bool,
) -> u8 {
    const INF_UPPER: &[u8; 3] = b"INF";
    const INF_LOWER: &[u8; 3] = b"inf";
    const INITY_UPPER: &[u8; 5] = b"INITY";
    const INITY_LOWER: &[u8; 5] = b"inity";

    let mut i = 0usize;
    while *cur_ch == INF_UPPER[i] || *cur_ch == INF_LOWER[i] {
        let ch = next_byte(stream);
        i += 1;
        *cur_ch = ch;
        if i == 3 {
            unget_byte(stream, ch);
            *cur_ch = next_byte(stream);
            let mut j = 0usize;
            while *cur_ch == INITY_UPPER[j] || *cur_ch == INITY_LOWER[j] {
                let ch2 = next_byte(stream);
                j += 1;
                *cur_ch = ch2;
                if j == 5 {
                    unget_byte(stream, ch2);
                    return 3;
                }
            }
            return if rewind_and_check(stream, cur_ch) {
                3
            } else {
                7
            };
        }
    }
    rewind_and_check(stream, cur_ch);
    7
}

#[cfg(test)]
mod tests_wave36_agent05 {
    use super::*;

    #[test]
    fn gl_version_and_extensions() {
        assert_eq!(w36a05_gl_version(|_| None), Ok(0));
        assert_eq!(w36a05_gl_version(|_| Some("OpenGL 4.5")), Ok(45));

        assert!(!w36a05_has_gl_extension(
            "GL_ARB_sync",
            0,
            21,
            |_| Some("GL_ARB_sync_ex GL_ARB_sync2"),
            |_| 0,
            |_, _| None,
        ));
        assert!(w36a05_has_gl_extension(
            "GL_ARB_sync",
            0,
            21,
            |_| Some("GL_ARB_sync_ex GL_ARB_sync"),
            |_| 0,
            |_, _| None,
        ));
        assert!(w36a05_has_gl_extension(
            "GL_ARB_sync",
            1,
            21,
            |_| None,
            |_| 0,
            |_, _| None,
        ));
        assert!(w36a05_has_gl_extension(
            "GL_KHR_debug",
            0,
            32,
            |_| None,
            |_| 2,
            |_, i| match i {
                0 => Some("GL_ARB_sync"),
                1 => Some("GL_KHR_debug"),
                _ => None,
            },
        ));
        assert!(w36a05_has_gl_extension(
            "GL_KHR_debug",
            1,
            32,
            |_| None,
            |_| 0,
            |_, _| None,
        ));
    }

    #[test]
    fn tex_format_bpp_table() {
        assert_eq!(w36a05_tex_format_bpp(0), 0);
        assert_eq!(w36a05_tex_format_bpp(1), 1);
        assert_eq!(w36a05_tex_format_bpp(9), 2);
        assert_eq!(w36a05_tex_format_bpp(23), 4);
        assert_eq!(w36a05_tex_format_bpp(51), 12);
        assert_eq!(w36a05_tex_format_bpp(121), 8);
        assert_eq!(w36a05_tex_format_bpp(122), 0);
    }

    #[test]
    fn encode_utf16_step_bmp_surrogates_and_errors() {
        let mut out = 0u16;
        let mut state = 0u32;

        // BMP character
        assert_eq!(
            w36a05_encode_utf16_step(b'A' as u32, &mut out, &mut state),
            0
        );
        assert_eq!(out, b'A' as u16);

        // Supplementary plane U+1F600 -> 0xD83D, 0xDE00
        assert_eq!(w36a05_encode_utf16_step(0x1f600, &mut out, &mut state), 2);
        assert_eq!(out, 0xd83d);
        assert_eq!(w36a05_encode_utf16_step(0, &mut out, &mut state), 0);
        assert_eq!(out, 0xde00);
        assert_eq!(state & 0x0300_0000, 0);

        // Invalid surrogates, noncharacters, and out-of-range
        assert_eq!(w36a05_encode_utf16_step(0xd800, &mut out, &mut state), 3);
        assert_eq!(w36a05_encode_utf16_step(0xfdd0, &mut out, &mut state), 3);
        assert_eq!(w36a05_encode_utf16_step(0xfffe, &mut out, &mut state), 3);
        assert_eq!(w36a05_encode_utf16_step(0x11_0000, &mut out, &mut state), 3);
    }

    #[test]
    fn bz_buff_to_buff_decompress_outcomes() {
        let mut len = 100u32;
        assert_eq!(
            w36a05_bz_buff_to_buff_decompress(
                false,
                Some(&mut len),
                true,
                10,
                0,
                0,
                |_, _| Ok(()),
                |_, _, _| 4,
                |_| {},
            ),
            -2
        );
        assert_eq!(
            w36a05_bz_buff_to_buff_decompress(
                true,
                Some(&mut len),
                true,
                10,
                2,
                0,
                |_, _| Ok(()),
                |_, _, _| 4,
                |_| {},
            ),
            -2
        );
        assert_eq!(
            w36a05_bz_buff_to_buff_decompress(
                true,
                Some(&mut len),
                true,
                10,
                0,
                5,
                |_, _| Ok(()),
                |_, _, _| 4,
                |_| {},
            ),
            -2
        );

        let mut len = 100u32;
        assert_eq!(
            w36a05_bz_buff_to_buff_decompress(
                true,
                Some(&mut len),
                true,
                10,
                1,
                4,
                |_, _| Ok(()),
                |_, _, avail| {
                    *avail = 35;
                    4
                },
                |_| {},
            ),
            0
        );
        assert_eq!(len, 65);

        let mut len = 50u32;
        assert_eq!(
            w36a05_bz_buff_to_buff_decompress(
                true,
                Some(&mut len),
                true,
                10,
                0,
                0,
                |_, _| Ok(()),
                |_, _, avail| {
                    *avail = 10;
                    0
                },
                |_| {},
            ),
            -7
        );

        let mut len = 50u32;
        assert_eq!(
            w36a05_bz_buff_to_buff_decompress(
                true,
                Some(&mut len),
                true,
                10,
                0,
                0,
                |_, _| Ok(()),
                |_, _, avail| {
                    *avail = 0;
                    0
                },
                |_| {},
            ),
            -8
        );
    }

    #[test]
    fn bz_unrle_fast_non_random_and_randomised() {
        // Non-randomised RLE run: 'A', 'A', 'A', 'A', count=2 -> 6 copies of 'A', then 'B'.
        // BWT chain: k0='A', tt[0]=(1<<8)|'A', tt[1]=(2<<8)|'A', tt[2]=(3<<8)|'A',
        // tt[3]=(4<<8)|2, tt[4]=(5<<8)|'B', save_nblock=5 (6 bytes total BWT).
        let tt = [
            (1u32 << 8) | (b'A' as u32),
            (2u32 << 8) | (b'A' as u32),
            (3u32 << 8) | (b'A' as u32),
            (4u32 << 8) | 2u32,
            (5u32 << 8) | (b'B' as u32),
            (6u32 << 8),
        ];
        let mut st = W36a05BzUnrleState {
            state_out_ch: 0,
            state_out_len: 0,
            block_randomised: false,
            r_n_to_go: 0,
            r_t_pos: 0,
            block_size_100k: 1,
            t_pos: 0,
            k0: b'A' as u32,
            nblock_used: 1,
            save_nblock: 6,
            calculated_block_crc: 0xffff_ffff,
            total_out_lo32: 0,
            total_out_hi32: 0,
        };
        let mut out = [0u8; 4];
        let mut pos = 0usize;
        assert!(!w36a05_bz_unrle_fast(&mut st, &tt, &mut out, &mut pos));
        assert_eq!(&out[..pos], b"AAAA");
        assert_eq!(st.total_out_lo32, 4);

        let mut out2 = [0u8; 8];
        let mut pos2 = 0usize;
        assert!(!w36a05_bz_unrle_fast(&mut st, &tt, &mut out2, &mut pos2));
        assert_eq!(&out2[..pos2], b"AAB");
        assert_eq!(st.total_out_lo32, 7);

        // Randomised path flips LSB when r_n_to_go reaches 1.
        // W36A05_BZ2_RNUMS[0] == 619, so set r_n_to_go = 2 -> after decrement becomes 1 -> XOR 1.
        let tt_rand = [(1u32 << 8) | (b'C' as u32), (2u32 << 8)];
        let mut st_rand = W36a05BzUnrleState {
            state_out_ch: 0,
            state_out_len: 0,
            block_randomised: true,
            r_n_to_go: 2,
            r_t_pos: 0,
            block_size_100k: 1,
            t_pos: 0,
            k0: b'X' as u32,
            nblock_used: 1,
            save_nblock: 2,
            calculated_block_crc: 0xffff_ffff,
            total_out_lo32: 0,
            total_out_hi32: 0,
        };
        let mut out_r = [0u8; 4];
        let mut pos_r = 0usize;
        assert!(!w36a05_bz_unrle_fast(
            &mut st_rand,
            &tt_rand,
            &mut out_r,
            &mut pos_r
        ));
        assert_eq!(&out_r[..pos_r], &[b'X', b'C' ^ 1]);

        // Corrupt t_pos >= block_size_100k * 100_000
        st_rand.t_pos = 100_000;
        st_rand.nblock_used = 0;
        st_rand.state_out_len = 0;
        assert!(w36a05_bz_unrle_fast(
            &mut st_rand,
            &tt_rand,
            &mut out_r,
            &mut pos_r
        ));
    }

    #[test]
    fn wcsnlen_and_format_is_wide() {
        let s = [b'h' as u16, b'i' as u16, 0, b'x' as u16];
        assert_eq!(w36a05_wcsnlen(&s, 10), 2);
        assert_eq!(w36a05_wcsnlen(&s, 1), 1);
        assert_eq!(w36a05_wcsnlen(&[1, 2, 3], 10), 3);

        assert!(!w36a05_format_is_wide(4, 0, b's' as u16, 2));
        assert!(w36a05_format_is_wide(0, 0, b's' as u16, 3));
        assert!(w36a05_format_is_wide(0, 0, b's' as u16, 12));
        assert!(w36a05_format_is_wide(0, 0, b's' as u16, 13));
        assert!(w36a05_format_is_wide(4, 0, b's' as u16, 0));
        assert!(!w36a05_format_is_wide(0, 0, b's' as u16, 0));
        assert!(w36a05_format_is_wide(0, 0, b'S' as u16, 0));
        assert!(!w36a05_format_is_wide(4, 0, b'S' as u16, 0));
    }

    #[test]
    fn scan_infinity_cases() {
        let run = |input: &[u8], save_count: usize| -> (u8, usize, u8) {
            let mut state = (0usize, 0usize);
            let mut cur = input.first().copied().unwrap_or(0);
            if !input.is_empty() {
                state = (1, 1);
            }
            let rc = w36a05_scan_infinity(
                &mut state,
                &mut cur,
                |(pos, count)| {
                    let b = input.get(*pos).copied().unwrap_or(0);
                    *pos += 1;
                    *count += 1;
                    b
                },
                |(pos, count), b| {
                    if *pos > 0 && b != 0 {
                        *pos -= 1;
                    }
                    *count = count.saturating_sub(1);
                },
                |(pos, count), c| {
                    if *pos > 0 && *c != 0 {
                        *pos -= 1;
                    }
                    *count = count.saturating_sub(1);
                    *c = 0;
                    *count == save_count
                },
            );
            (rc, state.0, cur)
        };

        // "INF " with saved count after "INF" == 3
        assert_eq!(run(b"INF ", 3), (3, 3, 0));
        // "infinity!"
        assert_eq!(run(b"infinity!", 3), (3, 8, b'!'));
        // Partial "INFIN!" fails INITY after consuming "IN" (count != 3)
        assert_eq!(run(b"INFIN!", 3), (7, 5, 0));
        // Non-match "IX"
        assert_eq!(run(b"IX", 0), (7, 1, 0));
    }
}
