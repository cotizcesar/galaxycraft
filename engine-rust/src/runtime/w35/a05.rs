#![allow(unused_imports)]
use super::super::*;

// ===========================================================================
// Merged from src/wave35/agent05.rs
// ===========================================================================
// Wave 35 translation batch 05 (staging).
//
// Queue: 12 addresses, merge target `src/runtime.rs`.
// Skipped:
// - FUN_00b9bd60: OS dynamic library loader wrapper for OPENGL32 ending in non-returning exit(1).
// - FUN_00b9be30: OS dynamic library loader wrapper for libGLESv2.so.2 ending in non-returning exit(1).

/// Sub-region bounds record passed as `param_1` to `w35a05_subregion_fits_texture`.
/// Offsets in retail: `+0x08` layer, `+0x0c` mip, `+0x10` x, `+0x14` y,
/// `+0x18` z, `+0x1c` w, `+0x20` h, `+0x24` d.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct W35a05SubRegion {
    pub layer: u32,
    pub mip: u32,
    pub x: u32,
    pub y: u32,
    pub z: u32,
    pub w: u32,
    pub h: u32,
    pub d: u32,
}

/// Texture descriptor record passed as `param_2` to `w35a05_subregion_fits_texture`.
/// Offsets in retail: `+0x00` kind, `+0x0c` width, `+0x10` height,
/// `+0x14` depth, `+0x18` layers, `+0x1c` mip_count, `+0x20` flag_20.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct W35a05TexDesc {
    pub kind: u8,
    pub width: u32,
    pub height: u32,
    pub depth: u32,
    pub layers: u32,
    pub mip_count: u32,
    pub flag_20: u8,
}

/// OpenGL format/target tables and callbacks used by `w35a05_gl_upload_tex_subimage`.
pub trait W35a05GlUploadOps {
    fn bind_texture(&mut self, target: u32, handle: u32);
    fn pixel_storei(&mut self, pname: u32, param: u32);
    #[allow(clippy::too_many_arguments)]
    fn compressed_tex_sub_image_2d(
        &mut self,
        target: u32,
        level: i32,
        xoffset: i32,
        yoffset: i32,
        width: i32,
        height: i32,
        internal_format: u32,
        image_size: i32,
        data_offset: usize,
    );
    #[allow(clippy::too_many_arguments)]
    fn compressed_tex_sub_image_3d(
        &mut self,
        target: u32,
        level: i32,
        xoffset: i32,
        yoffset: i32,
        zoffset: i32,
        width: i32,
        height: i32,
        depth: i32,
        internal_format: u32,
        image_size: i32,
        data_offset: usize,
    );
    #[allow(clippy::too_many_arguments)]
    fn tex_sub_image_2d(
        &mut self,
        target: u32,
        level: i32,
        xoffset: i32,
        yoffset: i32,
        width: i32,
        height: i32,
        internal_format: u32,
        format: i32,
        data_offset: usize,
    );
    #[allow(clippy::too_many_arguments)]
    fn tex_sub_image_3d(
        &mut self,
        target: u32,
        level: i32,
        xoffset: i32,
        yoffset: i32,
        zoffset: i32,
        width: i32,
        height: i32,
        depth: i32,
        internal_format: u32,
        format: i32,
        data_offset: usize,
    );
}

/// bzip2 decompression state (`DState`) fields read/updated by `w35a05_bz_decompress`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct W35a05BzDState {
    pub strm_valid: bool,
    pub state: i32,
    pub avail_out_expect: i32,
    pub small_decompress: bool,
    pub verbosity: i32,
    pub nblock_used: i32,
    pub save_nblock: i32,
    pub stored_block_crc: u32,
    pub stored_combined_crc: u32,
    pub calculated_block_crc: u32,
    pub calculated_combined_crc: u32,
}

/// String argument passed to `w35a05_format_string_arg`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum W35a05StrArg<'a> {
    Null,
    Narrow(&'a [u8]),
    Wide(&'a [u16]),
}

/// Result produced by `w35a05_format_string_arg`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct W35a05FmtStrOut {
    pub is_wide: bool,
    pub used_null_fallback: bool,
    pub len: i32,
    pub ret: i32,
}

fn w35a05_parse_c_int(s: &[u8]) -> Option<(i32, usize)> {
    let mut i = 0;
    while i < s.len() && s[i].is_ascii_whitespace() {
        i += 1;
    }
    if i >= s.len() {
        return None;
    }
    let neg = match s[i] {
        b'-' => {
            i += 1;
            true
        }
        b'+' => {
            i += 1;
            false
        }
        _ => false,
    };
    if i >= s.len() {
        return None;
    }
    let (radix, start) =
        if s[i] == b'0' && i + 1 < s.len() && (s[i + 1] == b'x' || s[i + 1] == b'X') {
            (16u32, i + 2)
        } else if s[i] == b'0' {
            (8u32, i)
        } else {
            (10u32, i)
        };
    let mut val: u32 = 0;
    let mut digits = 0usize;
    let mut p = start;
    while p < s.len() {
        let Some(d) = (s[p] as char).to_digit(radix) else {
            break;
        };
        val = val.wrapping_mul(radix).wrapping_add(d);
        digits += 1;
        p += 1;
    }
    if digits == 0 {
        return None;
    }
    let signed = if neg {
        (val as i32).wrapping_neg()
    } else {
        val as i32
    };
    Some((signed, p))
}

/// `0x00b9bed0`: queries `GL_VERSION` (`0x1f02`) via `get_gl_string`, skips any
/// non-digit prefix, parses `%i.%i` as `major * 10 + minor`, and returns
/// `Ok(fallback)` when `get_gl_string` returns `None`.  Returns `Err(())`
/// when the string cannot be interpreted as two `%i` components (where retail
/// logs and exits).
pub fn w35a05_parse_gl_version<'a>(
    fallback: i32,
    get_gl_string: impl FnOnce(u32) -> Option<&'a str>,
) -> Result<i32, ()> {
    let Some(ver) = get_gl_string(0x1f02) else {
        return Ok(fallback);
    };
    let bytes = ver.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() && !bytes[i].is_ascii_digit() {
        i += 1;
    }
    let (major, used1) = w35a05_parse_c_int(&bytes[i..]).ok_or(())?;
    let rest = &bytes[i + used1..];
    if rest.first().copied() != Some(b'.') {
        return Err(());
    }
    let (minor, _) = w35a05_parse_c_int(&rest[1..]).ok_or(())?;
    Ok(major.wrapping_mul(10).wrapping_add(minor))
}

/// `0x00c20e70`: validates that sub-region `sub` fits inside mip level `sub.mip`
/// of texture descriptor `tex` (with cubemap kinds 6 and 7 multiplying layer
/// count by 6, and `tex.flag_20 == 0`).
pub fn w35a05_subregion_fits_texture(sub: &W35a05SubRegion, tex: &W35a05TexDesc) -> bool {
    let shift = sub.mip & 0x1f;
    let mip_w = (tex.width >> shift).max(1);
    let mip_h = (tex.height >> shift).max(1);
    let mip_d = (tex.depth >> shift).max(1);
    let layers = if tex.kind == 6 || tex.kind == 7 {
        tex.layers.wrapping_mul(6)
    } else {
        tex.layers
    };
    tex.flag_20 == 0
        && sub.y <= mip_h
        && sub.x <= mip_w
        && sub.z <= mip_d
        && sub.layer < layers
        && sub.mip < tex.mip_count
        && sub.w <= mip_w.wrapping_sub(sub.x)
        && sub.h <= mip_h.wrapping_sub(sub.y)
        && sub.d <= mip_d.wrapping_sub(sub.z)
}

/// `0x00c27480`: forwards `[param_1, param_4, param_2, param_3, 0x14]` to
/// `w34a50_call_59e890f9` (FUN_00c811e0).
pub fn w35a05_call_59e890f9_with_20(
    hooks: &mut crate::runtime::W34a50Hooks,
    cached: &mut Option<usize>,
    param_1: u32,
    param_2: u32,
    param_3: u32,
    param_4: u32,
    call: &mut dyn FnMut(usize, [u32; 5]) -> i32,
) -> i32 {
    crate::runtime::w34a50_call_59e890f9(
        hooks,
        cached,
        [param_1, param_4, param_2, param_3, 0x14],
        call,
    )
}

/// `0x00c274a0`: forwards `[param_1, param_4, param_2, param_3, 0x10]` to
/// `w34a50_call_d4e26bbf` (FUN_00c812b0).
pub fn w35a05_call_d4e26bbf_with_16(
    hooks: &mut crate::runtime::W34a50Hooks,
    cached: &mut Option<usize>,
    param_1: u32,
    param_2: u32,
    param_3: u32,
    param_4: u32,
    call: &mut dyn FnMut(usize, [u32; 5]) -> i32,
) -> i32 {
    crate::runtime::w34a50_call_d4e26bbf(
        hooks,
        cached,
        [param_1, param_4, param_2, param_3, 0x10],
        call,
    )
}

/// `0x00c27880`: forwards `[this_field_04, param_1 as u32, param_2, param_3]`
/// to `w34a50_call_7aaf7a04` (FUN_00c81380).
pub fn w35a05_call_7aaf7a04_member(
    hooks: &mut crate::runtime::W34a50Hooks,
    cached: &mut Option<usize>,
    this_field_04: u32,
    param_1: u8,
    param_2: u32,
    param_3: u32,
    call: &mut dyn FnMut(usize, [u32; 4]) -> i32,
) -> i32 {
    crate::runtime::w34a50_call_7aaf7a04(
        hooks,
        cached,
        [this_field_04, param_1 as u32, param_2, param_3],
        call,
    )
}

/// `0x00c55d50`: binds a GL texture, configures `GL_UNPACK_ROW_LENGTH` (`0xcf2`)
/// from the row stride divided by the per-format unit size, and dispatches
/// compressed (`gl_fmt == 0`) or uncompressed 2D/3D sub-image upload for
/// cube map (`0x8513`), 2D (`0xde1`), 3D (`0x806f`), or 2D/cube array
/// (`0x8c1a` / `0x9009`) targets.
#[allow(clippy::too_many_arguments)]
pub fn w35a05_gl_upload_tex_subimage(
    buf_base: usize,
    tex_handle: u32,
    tex_flags: u32,
    upload: &[i32; 10],
    fmt_table: &[(u32, i32)],
    target_table: &[u32],
    cube_faces: &[u32],
    bpp_table: &[u32],
    block_table: &[i32],
    gl: &mut impl W35a05GlUploadOps,
) {
    let fmt = ((tex_flags >> 4) & 0x7f) as u8;
    let (gl_internal, gl_fmt) = fmt_table.get(fmt as usize).copied().unwrap_or((0, 0));
    let data_offset = buf_base.wrapping_add(upload[0] as usize);
    let width = upload[7];
    let height = upload[8];
    let level = upload[3];
    let depth = upload[9];
    let target = target_table
        .get((tex_flags & 0xf) as usize)
        .copied()
        .unwrap_or(0);
    gl.bind_texture(target, tex_handle);
    let x = upload[4];
    let y = upload[5];
    let z = upload[6];
    let bpp = bpp_table.get(fmt as usize).copied().unwrap_or(1).max(1);
    gl.pixel_storei(0xcf2, (upload[1] as u32) / bpp);
    if gl_fmt == 0 {
        let blk = crate::runtime::w34a47_block_size(fmt, width, block_table);
        let image_size = crate::runtime::w34a47_rows_size(fmt, blk, height as u32);
        match target {
            0x8513 => {
                let face = cube_faces.get(upload[2] as usize).copied().unwrap_or(0);
                gl.compressed_tex_sub_image_2d(
                    face,
                    level,
                    x,
                    y,
                    width,
                    height,
                    gl_internal,
                    image_size,
                    data_offset,
                );
            }
            0xde1 => {
                gl.compressed_tex_sub_image_2d(
                    0xde1,
                    level,
                    x,
                    y,
                    width,
                    height,
                    gl_internal,
                    image_size,
                    data_offset,
                );
            }
            0x806f => {
                gl.compressed_tex_sub_image_3d(
                    0x806f,
                    level,
                    x,
                    y,
                    z,
                    width,
                    height,
                    depth,
                    gl_internal,
                    image_size,
                    data_offset,
                );
            }
            0x8c1a | 0x9009 => {
                gl.compressed_tex_sub_image_3d(
                    target,
                    level,
                    x,
                    y,
                    upload[2],
                    width,
                    height,
                    1,
                    gl_internal,
                    image_size,
                    data_offset,
                );
            }
            _ => {}
        }
    } else {
        match target {
            0x8513 => {
                let face = cube_faces.get(upload[2] as usize).copied().unwrap_or(0);
                gl.tex_sub_image_2d(
                    face,
                    level,
                    x,
                    y,
                    width,
                    height,
                    gl_internal,
                    gl_fmt,
                    data_offset,
                );
            }
            0xde1 => {
                gl.tex_sub_image_2d(
                    0xde1,
                    level,
                    x,
                    y,
                    width,
                    height,
                    gl_internal,
                    gl_fmt,
                    data_offset,
                );
            }
            0x806f => {
                gl.tex_sub_image_3d(
                    0x806f,
                    level,
                    x,
                    y,
                    z,
                    width,
                    height,
                    depth,
                    gl_internal,
                    gl_fmt,
                    data_offset,
                );
            }
            0x8c1a | 0x9009 => {
                gl.tex_sub_image_3d(
                    target,
                    level,
                    x,
                    y,
                    upload[2],
                    width,
                    height,
                    1,
                    gl_internal,
                    gl_fmt,
                    data_offset,
                );
            }
            _ => {}
        }
    }
}

/// `0x00c792d0`: bzip2 `BZ2_bzDecompress` driver loop.  Validates stream
/// linkage (`-2` on invalid), rejects idle state `1` (`-1`), runs RLE output
/// (`unrle_fast` / `unrle_small`) and verifies block/combined CRCs (`-4` on
/// mismatch, `0` when more output needed, `4` at stream end), and drives
/// `handle_decompress` for states `> 9`.
pub fn w35a05_bz_decompress(
    dstate: Option<&mut W35a05BzDState>,
    mut unrle_fast: impl FnMut(&mut W35a05BzDState) -> bool,
    mut unrle_small: impl FnMut(&mut W35a05BzDState) -> bool,
    mut handle_decompress: impl FnMut(&mut W35a05BzDState) -> i32,
) -> i32 {
    let Some(s) = dstate else {
        return -2;
    };
    if !s.strm_valid {
        return -2;
    }
    let mut state = s.state;
    loop {
        if state == 1 {
            return -1;
        }
        if state == 2 {
            let corrupt = if !s.small_decompress {
                unrle_fast(s)
            } else {
                unrle_small(s)
            };
            if corrupt {
                return -4;
            }
            if s.nblock_used != s.save_nblock + 1 || s.avail_out_expect != 0 {
                return 0;
            }
            s.calculated_block_crc = !s.calculated_block_crc;
            if s.calculated_block_crc != s.stored_block_crc {
                return -4;
            }
            s.state = 0xe;
            s.calculated_combined_crc =
                s.calculated_combined_crc.rotate_left(1) ^ s.calculated_block_crc;
            state = 0xe;
        }
        if state > 9 {
            let rc = handle_decompress(s);
            if rc == 4 {
                if s.calculated_combined_crc != s.stored_combined_crc {
                    return -4;
                }
                return 4;
            }
            state = s.state;
            if state != 2 {
                return rc;
            }
        } else {
            return -1;
        }
    }
}

/// `0x00c7e880`: bzip2 `BZ2_blockSort` driver.  For `nblock >= 10000`, clamps
/// `work_factor` to `1..=100`, computes `budget = ((wf - 1) / 3) * nblock`,
/// runs `main_sort`, and falls back to `fallback_sort` if `budget < 0`.  Then
/// locates `ptr[i] == 0` as `orig_ptr`, returning `Err(())` if absent (retail
/// panic `FUN_00c795e0`).
pub fn w35a05_bz_block_sort(
    ptr: &mut [i32],
    nblock: i32,
    work_factor: i32,
    verbosity: i32,
    main_sort: impl FnOnce(&mut [i32], i32, i32, &mut i32),
    fallback_sort: impl FnOnce(&mut [i32], i32, i32),
) -> Result<i32, ()> {
    let mut use_fallback = true;
    if nblock > 9999 {
        let wf = work_factor.clamp(1, 100);
        let mut budget = ((wf - 1) / 3).wrapping_mul(nblock);
        main_sort(ptr, nblock, verbosity, &mut budget);
        if budget >= 0 {
            use_fallback = false;
        }
    }
    if use_fallback {
        fallback_sort(ptr, nblock, verbosity);
    }
    if nblock > 0 {
        let limit = (nblock as usize).min(ptr.len());
        for (i, &v) in ptr[..limit].iter().enumerate() {
            if v == 0 {
                return Ok(i as i32);
            }
        }
    }
    Err(())
}

/// `0x00c9b20b`: formats a `%s` / `%ls` string argument, clamping precision
/// `-1` to `0x7fff_ffff`, selecting narrow vs wide via `is_wide_fn`,
/// substituting `"(null)"` on null pointers, and measuring up to `max_len`
/// units via `w34a54_count_mb_chars` (narrow) or NUL-terminated UTF-16 length
/// (wide).
#[allow(clippy::too_many_arguments)]
pub fn w35a05_format_string_arg(
    flags: u32,
    arg1: u32,
    spec: u16,
    mode: i32,
    precision: i32,
    arg: W35a05StrArg<'_>,
    is_wide_fn: impl FnOnce(u32, u32, u16, i32) -> bool,
    is_lead: impl Fn(u8) -> bool,
) -> W35a05FmtStrOut {
    let max_len = if precision == -1 {
        0x7fff_ffff
    } else {
        precision
    };
    let wide_mode = is_wide_fn(flags, arg1, spec, mode);
    if !wide_mode {
        let (bytes, used_null) = match arg {
            W35a05StrArg::Null => (b"(null)".as_slice(), true),
            W35a05StrArg::Narrow(s) => (s, false),
            W35a05StrArg::Wide(_) => (&[][..], false),
        };
        let len = crate::runtime::w34a54_count_mb_chars(bytes, 0, max_len, is_lead);
        W35a05FmtStrOut {
            is_wide: false,
            used_null_fallback: used_null,
            len,
            ret: 1,
        }
    } else {
        const WIDE_NULL: [u16; 6] = [
            b'(' as u16,
            b'n' as u16,
            b'u' as u16,
            b'l' as u16,
            b'l' as u16,
            b')' as u16,
        ];
        let (units, used_null) = match arg {
            W35a05StrArg::Null => (&WIDE_NULL[..], true),
            W35a05StrArg::Wide(w) => (w, false),
            W35a05StrArg::Narrow(_) => (&[][..], false),
        };
        let limit = max_len.max(0) as usize;
        let len = units.iter().take(limit).take_while(|&&c| c != 0).count() as i32;
        W35a05FmtStrOut {
            is_wide: true,
            used_null_fallback: used_null,
            len,
            ret: 1,
        }
    }
}

/// `0x00c9fa56`: increments `count` by 1 and, if `limit == 0 || *count <= limit`,
/// reads the next byte from `buf` at `*pos` via `w34a54_next_byte`.  Returns
/// that byte (`0..=255`) or clears the low byte on EOF or when past `limit`.
pub fn w35a05_read_bounded_byte(buf: &[u8], pos: &mut usize, limit: u64, count: &mut u64) -> u32 {
    *count = count.wrapping_add(1);
    if limit == 0 || *count <= limit {
        let ch = crate::runtime::w34a54_next_byte(buf, pos);
        if ch != 0xffff_ffff {
            return ch;
        }
        return ch & 0xffff_ff00;
    }
    let u1 = (limit as u32) | ((limit >> 32) as u32);
    u1 & 0xffff_ff00
}

#[cfg(test)]
mod tests_wave35_agent05 {
    use super::*;

    #[test]
    fn gl_version_parsing() {
        assert_eq!(w35a05_parse_gl_version(21, |_| None), Ok(21));
        assert_eq!(
            w35a05_parse_gl_version(0, |_| Some("OpenGL ES 3.2 NVIDIA 550.0")),
            Ok(32)
        );
        assert_eq!(w35a05_parse_gl_version(0, |_| Some("4.6.0")), Ok(46));
        assert_eq!(w35a05_parse_gl_version(0, |_| Some("0x4.010")), Ok(48));
        assert_eq!(w35a05_parse_gl_version(0, |_| Some("no digits")), Err(()));
        assert_eq!(w35a05_parse_gl_version(0, |_| Some("3")), Err(()));
    }

    #[test]
    fn subregion_bounds() {
        let tex = W35a05TexDesc {
            kind: 6,
            width: 16,
            height: 8,
            depth: 1,
            layers: 2,
            mip_count: 5,
            flag_20: 0,
        };
        let ok = W35a05SubRegion {
            layer: 11,
            mip: 2,
            x: 1,
            y: 1,
            z: 0,
            w: 3,
            h: 1,
            d: 1,
        };
        assert!(w35a05_subregion_fits_texture(&ok, &tex));

        let mut bad = ok;
        bad.layer = 12;
        assert!(!w35a05_subregion_fits_texture(&bad, &tex));

        let mut bad_w = ok;
        bad_w.w = 4;
        assert!(!w35a05_subregion_fits_texture(&bad_w, &tex));

        let mut flagged = tex;
        flagged.flag_20 = 1;
        assert!(!w35a05_subregion_fits_texture(&ok, &flagged));
    }

    #[test]
    fn trampoline_forwarders() {
        let mut gate = || 0;
        let mut res = |id: u32| Some(id as usize);
        let mut hooks = crate::runtime::W34a50Hooks {
            counter: 0,
            gate: &mut gate,
            resolve: Some(&mut res),
            pre: None,
            post: None,
        };
        let mut c59 = None;
        let mut c_d4 = None;
        let mut c7a = None;
        let mut got5a = [0u32; 5];
        let mut call5a = |_: usize, a: [u32; 5]| {
            got5a = a;
            a[4] as i32
        };
        assert_eq!(
            w35a05_call_59e890f9_with_20(&mut hooks, &mut c59, 1, 2, 3, 4, &mut call5a),
            0x14
        );
        assert_eq!(got5a, [1, 4, 2, 3, 0x14]);

        let mut got5b = [0u32; 5];
        let mut call5b = |_: usize, a: [u32; 5]| {
            got5b = a;
            a[4] as i32
        };
        assert_eq!(
            w35a05_call_d4e26bbf_with_16(&mut hooks, &mut c_d4, 5, 6, 7, 8, &mut call5b),
            0x10
        );
        assert_eq!(got5b, [5, 8, 6, 7, 0x10]);

        let mut got4 = [0u32; 4];
        let mut call4 = |_: usize, a: [u32; 4]| {
            got4 = a;
            99
        };
        assert_eq!(
            w35a05_call_7aaf7a04_member(&mut hooks, &mut c7a, 0xaa, 0xbb, 0xcc, 0xdd, &mut call4),
            99
        );
        assert_eq!(got4, [0xaa, 0xbb, 0xcc, 0xdd]);
    }

    #[derive(Default)]
    struct MockGl {
        bound: Option<(u32, u32)>,
        row_len: Option<u32>,
        calls: Vec<&'static str>,
        last_size: i32,
        last_target: u32,
        last_offset: usize,
    }

    impl W35a05GlUploadOps for MockGl {
        fn bind_texture(&mut self, target: u32, handle: u32) {
            self.bound = Some((target, handle));
        }
        fn pixel_storei(&mut self, pname: u32, param: u32) {
            if pname == 0xcf2 {
                self.row_len = Some(param);
            }
        }
        fn compressed_tex_sub_image_2d(
            &mut self,
            target: u32,
            _level: i32,
            _x: i32,
            _y: i32,
            _w: i32,
            _h: i32,
            _ifmt: u32,
            image_size: i32,
            data_offset: usize,
        ) {
            self.calls.push("c2d");
            self.last_target = target;
            self.last_size = image_size;
            self.last_offset = data_offset;
        }
        fn compressed_tex_sub_image_3d(
            &mut self,
            target: u32,
            _level: i32,
            _x: i32,
            _y: i32,
            _z: i32,
            _w: i32,
            _h: i32,
            _d: i32,
            _ifmt: u32,
            image_size: i32,
            data_offset: usize,
        ) {
            self.calls.push("c3d");
            self.last_target = target;
            self.last_size = image_size;
            self.last_offset = data_offset;
        }
        fn tex_sub_image_2d(
            &mut self,
            target: u32,
            _level: i32,
            _x: i32,
            _y: i32,
            _w: i32,
            _h: i32,
            _ifmt: u32,
            _fmt: i32,
            data_offset: usize,
        ) {
            self.calls.push("2d");
            self.last_target = target;
            self.last_offset = data_offset;
        }
        fn tex_sub_image_3d(
            &mut self,
            target: u32,
            _level: i32,
            _x: i32,
            _y: i32,
            _z: i32,
            _w: i32,
            _h: i32,
            _d: i32,
            _ifmt: u32,
            _fmt: i32,
            data_offset: usize,
        ) {
            self.calls.push("3d");
            self.last_target = target;
            self.last_offset = data_offset;
        }
    }

    #[test]
    fn gl_upload_compressed_and_uncompressed() {
        let mut fmt_table = vec![(0u32, 0i32); 0x40];
        fmt_table[0x39] = (0x83f0, 0);
        fmt_table[1] = (0x8058, 0x1908);
        let target_table = [0xde1, 0x8513, 0x8c1a];
        let cube_faces = [0x8515, 0x8516];
        let mut bpp_table = vec![1u32; 0x40];
        bpp_table[0x39] = 8;
        bpp_table[1] = 4;
        let mut block_table = vec![0i32; 0x40];
        block_table[0x39] = 8;

        let upload = [16, 32, 1, 0, 0, 0, 0, 5, 5, 1];
        let mut gl = MockGl::default();
        w35a05_gl_upload_tex_subimage(
            100,
            77,
            (0x39 << 4) | 1,
            &upload,
            &fmt_table,
            &target_table,
            &cube_faces,
            &bpp_table,
            &block_table,
            &mut gl,
        );
        assert_eq!(gl.bound, Some((0x8513, 77)));
        assert_eq!(gl.row_len, Some(4));
        assert_eq!(gl.calls, ["c2d"]);
        assert_eq!(gl.last_target, 0x8516);
        assert_eq!(gl.last_size, 32);
        assert_eq!(gl.last_offset, 116);

        let mut gl2 = MockGl::default();
        w35a05_gl_upload_tex_subimage(
            200,
            88,
            (1 << 4) | 2,
            &upload,
            &fmt_table,
            &target_table,
            &cube_faces,
            &bpp_table,
            &block_table,
            &mut gl2,
        );
        assert_eq!(gl2.row_len, Some(8));
        assert_eq!(gl2.calls, ["3d"]);
        assert_eq!(gl2.last_target, 0x8c1a);
        assert_eq!(gl2.last_offset, 216);
    }

    #[test]
    fn bz_decompress_crc_and_states() {
        assert_eq!(w35a05_bz_decompress(None, |_| false, |_| false, |_| 0), -2);
        let mut s = W35a05BzDState {
            strm_valid: true,
            state: 2,
            avail_out_expect: 0,
            small_decompress: false,
            verbosity: 0,
            nblock_used: 10,
            save_nblock: 9,
            stored_block_crc: !0x1234_5678,
            stored_combined_crc: 0u32.rotate_left(1) ^ !0x1234_5678,
            calculated_block_crc: 0x1234_5678,
            calculated_combined_crc: 0,
        };
        let rc = w35a05_bz_decompress(
            Some(&mut s),
            |_| false,
            |_| true,
            |st| {
                assert_eq!(st.state, 0xe);
                4
            },
        );
        assert_eq!(rc, 4);

        s.state = 2;
        s.calculated_block_crc = 0x1234_5678;
        s.stored_combined_crc ^= 1;
        assert_eq!(
            w35a05_bz_decompress(Some(&mut s), |_| false, |_| false, |_| 4),
            -4
        );

        s.state = 1;
        assert_eq!(
            w35a05_bz_decompress(Some(&mut s), |_| false, |_| false, |_| 4),
            -1
        );
    }

    #[test]
    fn bz_block_sort_paths() {
        let mut ptr = [3, 1, 0, 2];
        let mut ran_main = false;
        let mut ran_fb = false;
        let res = w35a05_bz_block_sort(
            &mut ptr,
            4,
            30,
            0,
            |_, _, _, _| ran_main = true,
            |_, _, _| ran_fb = true,
        );
        assert_eq!(res, Ok(2));
        assert!(!ran_main && ran_fb);

        let mut big = vec![1; 10_000];
        big[77] = 0;
        let mut budget_seen = 0;
        let mut fb_after_exhaust = false;
        let res2 = w35a05_bz_block_sort(
            &mut big,
            10_000,
            300,
            0,
            |_, _, _, b| {
                budget_seen = *b;
                *b = -1;
            },
            |_, _, _| fb_after_exhaust = true,
        );
        assert_eq!(budget_seen, 33 * 10_000);
        assert!(fb_after_exhaust);
        assert_eq!(res2, Ok(77));

        let mut missing = [1, 2, 3];
        assert_eq!(
            w35a05_bz_block_sort(&mut missing, 3, 1, 0, |_, _, _, _| {}, |_, _, _| {}),
            Err(())
        );
    }

    #[test]
    fn format_string_arg_narrow_and_wide() {
        let out_n = w35a05_format_string_arg(
            0,
            0,
            b's' as u16,
            0,
            -1,
            W35a05StrArg::Null,
            |_, _, _, _| false,
            |_| false,
        );
        assert_eq!(
            out_n,
            W35a05FmtStrOut {
                is_wide: false,
                used_null_fallback: true,
                len: 6,
                ret: 1,
            }
        );

        let out_n_str = w35a05_format_string_arg(
            0,
            0,
            b's' as u16,
            0,
            3,
            W35a05StrArg::Narrow(b"hello\0"),
            |_, _, _, _| false,
            |_| false,
        );
        assert_eq!(
            out_n_str,
            W35a05FmtStrOut {
                is_wide: false,
                used_null_fallback: false,
                len: 3,
                ret: 1,
            }
        );

        let out_w_null = w35a05_format_string_arg(
            0,
            0,
            b's' as u16,
            1,
            -1,
            W35a05StrArg::Null,
            |_, _, _, _| true,
            |_| false,
        );
        assert_eq!(
            out_w_null,
            W35a05FmtStrOut {
                is_wide: true,
                used_null_fallback: true,
                len: 6,
                ret: 1,
            }
        );

        let out_w = w35a05_format_string_arg(
            0,
            0,
            b's' as u16,
            1,
            4,
            W35a05StrArg::Wide(&[b'a' as u16, b'b' as u16, 0, b'c' as u16]),
            |_, _, _, _| true,
            |_| false,
        );
        assert_eq!(
            out_w,
            W35a05FmtStrOut {
                is_wide: true,
                used_null_fallback: false,
                len: 2,
                ret: 1,
            }
        );
    }

    #[test]
    fn bounded_byte_reader() {
        let buf = b"ab";
        let mut pos = 0;
        let mut count = 0;
        assert_eq!(
            w35a05_read_bounded_byte(buf, &mut pos, 2, &mut count),
            b'a' as u32
        );
        assert_eq!(
            w35a05_read_bounded_byte(buf, &mut pos, 2, &mut count),
            b'b' as u32
        );
        assert_eq!(w35a05_read_bounded_byte(buf, &mut pos, 2, &mut count), 0);

        let mut pos2 = 0;
        let mut count2 = 0;
        assert_eq!(
            w35a05_read_bounded_byte(b"x", &mut pos2, 0, &mut count2),
            b'x' as u32
        );
        assert_eq!(
            w35a05_read_bounded_byte(b"x", &mut pos2, 0, &mut count2),
            0xffff_ff00
        );
    }
}
