#![allow(unused_imports)]
use super::super::*;

// ===========================================================================
// Merged from src/wave37/agent05.rs
// ===========================================================================
// Wave 37 translation batch 05 (staging).
//
// Window: queue: 8 addresses, module `runtime.rs`.
// Translated: `0x00c21520`, `0x00c55fd0`, `0x00c562b0`, `0x00c79460`,
// `0x00c794f0`, `0x00c9a9c2`, `0x00c9ad76`, `0x00c9f914`.

/// OpenGL texture-readback callbacks invoked by `w37a05_gl_read_tex_pixels`.
pub trait W37a05GlReadbackOps {
    fn acquire_fbo(&mut self, target: u32, tex_handle: u32, level: i32) -> u32;
    fn bind_framebuffer(&mut self, target: u32, fbo: u32);
    fn pixel_storei(&mut self, pname: u32, param: u32);
    #[allow(clippy::too_many_arguments)]
    fn read_pixels(
        &mut self,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        format: u32,
        ty: u32,
        data_offset: usize,
    );
}

/// OpenGL buffer-view descriptor returned by `w37a05_gl_create_buffer_view`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct W37a05GlBufferView {
    pub id: u32,
    pub target_or_handle: u32,
    pub offset_or_tex: u32,
    pub byte_size: u32,
    pub tex_buf: u32,
}

/// OpenGL texture-buffer callbacks invoked by `w37a05_gl_create_buffer_view`.
pub trait W37a05GlBufferViewOps {
    fn gen_texture(&mut self) -> u32;
    fn bind_texture(&mut self, target: u32, tex: u32);
    fn tex_buffer_range(
        &mut self,
        target: u32,
        internal_format: u32,
        buffer: u32,
        offset: u32,
        size: u32,
    );
}

/// bzip2 decompression stream internal state (`DState`) initialized by
/// `w37a05_bz_decompress_init` and torn down by `w37a05_bz_decompress_end`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct W37a05BzDecompressState<T> {
    pub strm_linked: bool,
    pub state: i32,
    pub bs_buff: u32,
    pub bs_live: i32,
    pub small_decompress: u8,
    pub curr_block_no: i32,
    pub verbosity: u32,
    pub tt: Option<T>,
    pub ll16: Option<T>,
    pub ll4: Option<T>,
    pub calculated_combined_crc: u32,
}

/// bzip2 stream wrapper (`bz_stream`) used by `w37a05_bz_decompress_init` and
/// `w37a05_bz_decompress_end`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct W37a05BzStream<T> {
    pub total_in_lo32: u32,
    pub total_in_hi32: u32,
    pub total_out_lo32: u32,
    pub total_out_hi32: u32,
    pub state: Option<W37a05BzDecompressState<T>>,
    pub has_custom_alloc: bool,
    pub has_custom_free: bool,
}

/// Result of `w37a05_format_counted_string_arg`: text pointer, unit length,
/// and whether the units are UTF-16 (`wide`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct W37a05FormatStrOut {
    pub text: u32,
    pub len: u32,
    pub wide: bool,
}

/// Result of `w37a05_format_wide_char_arg`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct W37a05WideCharArgOut {
    pub len: u32,
    pub wide: bool,
    pub error: bool,
}

/// `0x00c21520`: validates a buffer sub-range `[offset, offset + size)` against
/// `capacity`, checking `active && enabled`, `kind < 2`, and alignment to the
/// element stride for format `9` (`kind == 0`, 2 bytes) or `0x17` (`kind != 0`,
/// 4 bytes) via `FUN_00c12ea0`.
pub fn w37a05_buffer_range_valid(
    active: bool,
    capacity: u32,
    size: u32,
    offset: u32,
    kind: u8,
    enabled: bool,
) -> bool {
    let fmt = if kind == 0 { 9 } else { 0x17 };
    let align_mask = crate::runtime::w36a05_tex_format_bpp(fmt).wrapping_sub(1);
    active
        && enabled
        && kind < 2
        && capacity >= offset
        && (capacity - offset) >= size
        && (size & align_mask) == 0
}

/// `0x00c55fd0`: acquires an FBO (`FUN_00c5ae20`) for `(target, tex_handle,
/// level)`, binds `GL_FRAMEBUFFER` (`0x8d40`), configures `GL_PACK_ROW_LENGTH`
/// (`0xd02`) from `readback[1] / bpp` (`FUN_00c12ea0`), and invokes
/// `glReadPixels` into `buf_base + readback[0]`.
pub fn w37a05_gl_read_tex_pixels(
    buf_base: usize,
    tex_handle: u32,
    tex_flags: u32,
    readback: &[i32; 9],
    target_table: &[u32],
    fmt_table: &[(u32, u32)],
    gl: &mut impl W37a05GlReadbackOps,
) {
    const GL_FRAMEBUFFER: u32 = 0x8d40;
    const GL_PACK_ROW_LENGTH: u32 = 0xd02;

    let target = target_table
        .get((tex_flags & 0xf) as usize)
        .copied()
        .unwrap_or(0);
    let fbo = gl.acquire_fbo(target, tex_handle, readback[3]);
    gl.bind_framebuffer(GL_FRAMEBUFFER, fbo);

    let fmt = ((tex_flags >> 4) & 0x7f) as u8;
    let bpp = crate::runtime::w36a05_tex_format_bpp(fmt).max(1);
    gl.pixel_storei(GL_PACK_ROW_LENGTH, (readback[1] as u32) / bpp);

    let (gl_fmt, gl_type) = fmt_table.get(fmt as usize).copied().unwrap_or((0, 0));
    let data_offset = buf_base.wrapping_add(readback[0] as usize);
    gl.read_pixels(
        readback[4],
        readback[5],
        readback[7],
        readback[8],
        gl_fmt,
        gl_type,
        data_offset,
    );
}

/// `0x00c562b0`: allocates and initializes a 5-dword GL buffer-view descriptor
/// with an atomic id (`FUN_00c12700`), computing byte offsets/sizes for mode `0`
/// (raw), mode `1` (element-stride scaled by `(flags >> 17) & 0xfff`), or mode
/// `2` (`GL_TEXTURE_BUFFER` `0x8c2a` via `glTexBufferRange` and format lookup
/// `FUN_00c12ea0`).
#[allow(clippy::too_many_arguments)]
pub fn w37a05_gl_create_buffer_view(
    source: Option<(u32, u32)>,
    mode: i8,
    offset: u32,
    size: u32,
    format: u8,
    internal_fmt_table: &[u32],
    next_id: impl FnOnce() -> u32,
    gl: &mut impl W37a05GlBufferViewOps,
) -> W37a05GlBufferView {
    const GL_TEXTURE_BUFFER: u32 = 0x8c2a;

    let (handle, stride) = match source {
        Some((h, flags)) => (h, (flags >> 17) & 0xfff),
        None => (0, 0),
    };
    let mut view = W37a05GlBufferView {
        id: next_id(),
        target_or_handle: 0,
        offset_or_tex: 0,
        byte_size: 0,
        tex_buf: 0,
    };

    match mode {
        0 => {
            view.target_or_handle = handle;
            view.offset_or_tex = offset;
            view.byte_size = size;
        }
        1 => {
            view.target_or_handle = handle;
            view.offset_or_tex = offset.wrapping_mul(stride);
            view.byte_size = size.wrapping_mul(stride);
        }
        2 => {
            let bpp = crate::runtime::w36a05_tex_format_bpp(format);
            let gl_internal = internal_fmt_table
                .get(format as usize)
                .copied()
                .unwrap_or(0);
            view.target_or_handle = GL_TEXTURE_BUFFER;
            view.offset_or_tex = 0;
            if handle != 0 {
                let tex = gl.gen_texture();
                view.tex_buf = tex;
                gl.bind_texture(GL_TEXTURE_BUFFER, tex);
                gl.tex_buffer_range(
                    GL_TEXTURE_BUFFER,
                    gl_internal,
                    handle,
                    offset.wrapping_mul(bpp),
                    size.wrapping_mul(bpp),
                );
                view.offset_or_tex = tex;
            }
        }
        _ => {}
    }

    view
}

/// `0x00c79460`: bzip2 `BZ2_bzDecompressEnd`.  Validates stream and backlinked
/// `DState` (`-2` on invalid), frees any allocated `tt`, `ll16`, and `ll4`
/// buffers plus `DState` itself, clears `strm.state`, and returns `0`.
pub fn w37a05_bz_decompress_end<T>(
    strm: Option<&mut W37a05BzStream<T>>,
    mut free_buf: impl FnMut(T),
    free_state: impl FnOnce(W37a05BzDecompressState<T>),
) -> i32 {
    let Some(s) = strm else {
        return -2;
    };
    match s.state.as_ref() {
        Some(d) if d.strm_linked => {}
        _ => return -2,
    }
    let mut dstate = s.state.take().expect("checked above");
    if let Some(tt) = dstate.tt.take() {
        free_buf(tt);
    }
    if let Some(ll16) = dstate.ll16.take() {
        free_buf(ll16);
    }
    if let Some(ll4) = dstate.ll4.take() {
        free_buf(ll4);
    }
    free_state(dstate);
    0
}

/// `0x00c794f0`: bzip2 `BZ2_bzDecompressInit`.  Validates `strm`, `small`
/// (`0..=1`), and `verbosity` (`<= 4`, returning `-2` on failure), installs
/// default allocator/free callbacks (`FUN_00c784c0`/`FUN_00c79900`) when unset,
/// allocates `0xfa74` bytes (`-3` on failure), resets stream byte totals, and
/// initializes `DState` at state `10` (`BZ_X_MAGIC_1`).
pub fn w37a05_bz_decompress_init<T>(
    strm: Option<&mut W37a05BzStream<T>>,
    verbosity: u32,
    small: i32,
    alloc_state: impl FnOnce(u32, u32) -> bool,
) -> i32 {
    let Some(s) = strm else {
        return -2;
    };
    if (small != 0 && small != 1) || verbosity > 4 {
        return -2;
    }
    if !s.has_custom_alloc {
        s.has_custom_alloc = true;
    }
    if !s.has_custom_free {
        s.has_custom_free = true;
    }
    if !alloc_state(0xfa74, 1) {
        return -3;
    }
    s.total_in_lo32 = 0;
    s.total_in_hi32 = 0;
    s.total_out_lo32 = 0;
    s.total_out_hi32 = 0;
    s.state = Some(W37a05BzDecompressState {
        strm_linked: true,
        state: 10,
        bs_buff: 0,
        bs_live: 0,
        small_decompress: small as u8,
        curr_block_no: 0,
        verbosity,
        tt: None,
        ll16: None,
        ll4: None,
        calculated_combined_crc: 0,
    });
    0
}

/// `0x00c9a9c2`: CRT wide-output counted-string format argument handler.
/// Missing or null arguments fall back to `null_ptr` (`"(null)"`, length `6`,
/// `wide = false`); otherwise checks `FUN_00c98de6` and halves the `u16` byte
/// length when `wide` holds.
pub fn w37a05_format_counted_string_arg(
    arg: Option<(u16, u32)>,
    null_ptr: u32,
    flags: u32,
    arg1: u32,
    spec: u16,
    mode: i32,
) -> W37a05FormatStrOut {
    match arg {
        Some((byte_len, data)) if data != 0 => {
            let is_wide = crate::runtime::w36a05_format_is_wide(flags, arg1, spec, mode);
            W37a05FormatStrOut {
                text: data,
                len: if is_wide {
                    u32::from(byte_len >> 1)
                } else {
                    u32::from(byte_len)
                },
                wide: is_wide,
            }
        }
        _ => W37a05FormatStrOut {
            text: null_ptr,
            len: 6,
            wide: false,
        },
    }
}

/// `0x00c9ad76`: CRT wide-output single-character format argument handler.
/// When `FUN_00c98de6` indicates wide mode, stores `value` directly into
/// `*out_unit`; otherwise converts `[value as u8, 0]` via `mbtowc`
/// (`FUN_00caeacc`), setting `error = true` if `mbtowc` returns `< 0`.
pub fn w37a05_format_wide_char_arg(
    out_unit: &mut u16,
    value: u16,
    flags: u32,
    arg1: u32,
    spec: u16,
    mode: i32,
    mbtowc: impl FnOnce(&mut u16, &[u8; 2]) -> i32,
) -> W37a05WideCharArgOut {
    let is_wide = crate::runtime::w36a05_format_is_wide(flags, arg1, spec, mode);
    let mut error = false;
    if is_wide {
        *out_unit = value;
    } else {
        let mb = [value as u8, 0];
        if mbtowc(out_unit, &mb) < 0 {
            error = true;
        }
    }
    W37a05WideCharArgOut {
        len: 1,
        wide: true,
        error,
    }
}

/// `0x00c9f914`: ungets `*cur_ch` (`FUN_00ca03a4`), clears `*cur_ch` to `0`,
/// and checks whether the stream position matches `saved_pos` (`FUN_00c9fe21`).
pub fn w37a05_rewind_and_check_stream(
    cur_ch: &mut u8,
    saved_pos: (u32, u32),
    unget_char: impl FnOnce(i8),
    check_pos: impl FnOnce(u32, u32) -> bool,
) -> bool {
    unget_char(*cur_ch as i8);
    *cur_ch = 0;
    check_pos(saved_pos.0, saved_pos.1)
}

#[cfg(test)]
mod tests_wave37_agent05 {
    use super::*;

    #[test]
    fn buffer_range_valid_checks_alignment_and_bounds() {
        // kind 0 -> fmt 9 (bpp 2, mask 1); kind 1 -> fmt 0x17 (bpp 4, mask 3).
        assert!(w37a05_buffer_range_valid(true, 64, 6, 58, 0, true));
        assert!(!w37a05_buffer_range_valid(true, 64, 5, 58, 0, true));
        assert!(w37a05_buffer_range_valid(true, 64, 8, 56, 1, true));
        assert!(!w37a05_buffer_range_valid(true, 64, 6, 56, 1, true));
        assert!(!w37a05_buffer_range_valid(true, 64, 4, 62, 1, true));
        assert!(!w37a05_buffer_range_valid(true, 64, 4, 68, 1, true));
        assert!(!w37a05_buffer_range_valid(true, 64, 4, 0, 2, true));
        assert!(!w37a05_buffer_range_valid(false, 64, 4, 0, 1, true));
        assert!(!w37a05_buffer_range_valid(true, 64, 4, 0, 1, false));
    }

    #[derive(Default)]
    struct MockReadback {
        bound: Option<(u32, u32)>,
        pack_row_len: Option<(u32, u32)>,
        read: Option<(i32, i32, i32, i32, u32, u32, usize)>,
        fbo_args: Option<(u32, u32, i32)>,
    }

    impl W37a05GlReadbackOps for MockReadback {
        fn acquire_fbo(&mut self, target: u32, tex_handle: u32, level: i32) -> u32 {
            self.fbo_args = Some((target, tex_handle, level));
            42
        }

        fn bind_framebuffer(&mut self, target: u32, fbo: u32) {
            self.bound = Some((target, fbo));
        }

        fn pixel_storei(&mut self, pname: u32, param: u32) {
            self.pack_row_len = Some((pname, param));
        }

        fn read_pixels(
            &mut self,
            x: i32,
            y: i32,
            width: i32,
            height: i32,
            format: u32,
            ty: u32,
            data_offset: usize,
        ) {
            self.read = Some((x, y, width, height, format, ty, data_offset));
        }
    }

    #[test]
    fn gl_read_tex_pixels_dispatches_fbo_and_readpixels() {
        let mut gl = MockReadback::default();
        // target index 1 -> 0x8513; format 23 -> bpp 4.
        let tex_flags = 1 | (23 << 4);
        let readback = [0x100, 64, 0, 2, 4, 8, 0, 16, 12];
        let targets = [0xde1, 0x8513];
        let mut fmts = vec![(0, 0); 24];
        fmts[23] = (0x1908, 0x1401);

        w37a05_gl_read_tex_pixels(0x2000, 77, tex_flags, &readback, &targets, &fmts, &mut gl);

        assert_eq!(gl.fbo_args, Some((0x8513, 77, 2)));
        assert_eq!(gl.bound, Some((0x8d40, 42)));
        assert_eq!(gl.pack_row_len, Some((0xd02, 16)));
        assert_eq!(gl.read, Some((4, 8, 16, 12, 0x1908, 0x1401, 0x2100)));
    }

    #[derive(Default)]
    struct MockBufView {
        next_tex: u32,
        bound: Option<(u32, u32)>,
        range: Option<(u32, u32, u32, u32, u32)>,
    }

    impl W37a05GlBufferViewOps for MockBufView {
        fn gen_texture(&mut self) -> u32 {
            self.next_tex += 1;
            self.next_tex + 100
        }

        fn bind_texture(&mut self, target: u32, tex: u32) {
            self.bound = Some((target, tex));
        }

        fn tex_buffer_range(
            &mut self,
            target: u32,
            internal_format: u32,
            buffer: u32,
            offset: u32,
            size: u32,
        ) {
            self.range = Some((target, internal_format, buffer, offset, size));
        }
    }

    #[test]
    fn gl_create_buffer_view_modes() {
        let mut gl = MockBufView::default();
        let mut fmts = vec![0u32; 24];
        fmts[23] = 0x8058;

        // Mode 0: direct offsets
        let v0 =
            w37a05_gl_create_buffer_view(Some((9, 5 << 17)), 0, 12, 32, 23, &fmts, || 1, &mut gl);
        assert_eq!(
            v0,
            W37a05GlBufferView {
                id: 1,
                target_or_handle: 9,
                offset_or_tex: 12,
                byte_size: 32,
                tex_buf: 0,
            }
        );

        // Mode 1: stride-multiplied offsets
        let v1 =
            w37a05_gl_create_buffer_view(Some((9, 12 << 17)), 1, 3, 4, 23, &fmts, || 2, &mut gl);
        assert_eq!(
            v1,
            W37a05GlBufferView {
                id: 2,
                target_or_handle: 9,
                offset_or_tex: 36,
                byte_size: 48,
                tex_buf: 0,
            }
        );

        // Mode 2: GL_TEXTURE_BUFFER with format 23 (bpp 4)
        let v2 = w37a05_gl_create_buffer_view(Some((15, 0)), 2, 5, 10, 23, &fmts, || 3, &mut gl);
        assert_eq!(
            v2,
            W37a05GlBufferView {
                id: 3,
                target_or_handle: 0x8c2a,
                offset_or_tex: 101,
                byte_size: 0,
                tex_buf: 101,
            }
        );
        assert_eq!(gl.bound, Some((0x8c2a, 101)));
        assert_eq!(gl.range, Some((0x8c2a, 0x8058, 15, 20, 40)));
    }

    #[test]
    fn bz_decompress_init_and_end_lifecycle() {
        let mut strm: W37a05BzStream<u32> = W37a05BzStream {
            total_in_lo32: 9,
            total_in_hi32: 1,
            total_out_lo32: 8,
            total_out_hi32: 2,
            state: None,
            has_custom_alloc: false,
            has_custom_free: false,
        };

        assert_eq!(
            w37a05_bz_decompress_init::<u32>(None, 0, 0, |_, _| true),
            -2
        );
        assert_eq!(
            w37a05_bz_decompress_init(Some(&mut strm), 5, 0, |_, _| true),
            -2
        );
        assert_eq!(
            w37a05_bz_decompress_init(Some(&mut strm), 0, 2, |_, _| true),
            -2
        );
        assert_eq!(
            w37a05_bz_decompress_init(Some(&mut strm), 0, 0, |_, _| false),
            -3
        );

        let mut alloc_args = (0, 0);
        let rc = w37a05_bz_decompress_init(Some(&mut strm), 2, 1, |sz, n| {
            alloc_args = (sz, n);
            true
        });
        assert_eq!(rc, 0);
        assert_eq!(alloc_args, (0xfa74, 1));
        assert!(strm.has_custom_alloc && strm.has_custom_free);
        assert_eq!(
            (
                strm.total_in_lo32,
                strm.total_in_hi32,
                strm.total_out_lo32,
                strm.total_out_hi32
            ),
            (0, 0, 0, 0)
        );
        let d = strm.state.as_mut().unwrap();
        assert_eq!(d.state, 10);
        assert_eq!(d.verbosity, 2);
        assert_eq!(d.small_decompress, 1);
        d.tt = Some(11);
        d.ll16 = Some(22);
        d.ll4 = Some(33);

        let mut freed = Vec::new();
        let mut freed_state = false;
        assert_eq!(
            w37a05_bz_decompress_end(Some(&mut strm), |b| freed.push(b), |_| freed_state = true,),
            0
        );
        assert_eq!(freed, vec![11, 22, 33]);
        assert!(freed_state);
        assert!(strm.state.is_none());
        assert_eq!(
            w37a05_bz_decompress_end(Some(&mut strm), |_| {}, |_| {}),
            -2
        );
    }

    #[test]
    fn format_counted_string_and_wide_char() {
        // Missing / null pointer falls back to "(null)" length 6.
        let fallback = w37a05_format_counted_string_arg(None, 0x1234, 0, 0, b'Z' as u16, 0);
        assert_eq!(
            fallback,
            W37a05FormatStrOut {
                text: 0x1234,
                len: 6,
                wide: false,
            }
        );

        // Mode 3 -> wide=true -> byte_len halved.
        let wide =
            w37a05_format_counted_string_arg(Some((12, 0x5678)), 0x1234, 0, 0, b'Z' as u16, 3);
        assert_eq!(
            wide,
            W37a05FormatStrOut {
                text: 0x5678,
                len: 6,
                wide: true,
            }
        );

        // Mode 2 -> wide=false -> byte_len preserved.
        let narrow =
            w37a05_format_counted_string_arg(Some((12, 0x5678)), 0x1234, 0, 0, b'Z' as u16, 2);
        assert_eq!(
            narrow,
            W37a05FormatStrOut {
                text: 0x5678,
                len: 12,
                wide: false,
            }
        );

        // Wide char arg: mode 3 writes u16 directly; mode 2 calls mbtowc.
        let mut out = 0u16;
        let r_w = w37a05_format_wide_char_arg(&mut out, 0x3042, 0, 0, b'c' as u16, 3, |_, _| -1);
        assert_eq!(out, 0x3042);
        assert!(!r_w.error && r_w.wide && r_w.len == 1);

        let r_n_ok =
            w37a05_format_wide_char_arg(&mut out, 0x0041, 0, 0, b'c' as u16, 2, |dst, mb| {
                assert_eq!(mb, &[0x41, 0]);
                *dst = 0x0041;
                1
            });
        assert_eq!(out, 0x0041);
        assert!(!r_n_ok.error);

        let r_n_err =
            w37a05_format_wide_char_arg(&mut out, 0x0080, 0, 0, b'c' as u16, 2, |_, _| -1);
        assert!(r_n_err.error && r_n_err.wide && r_n_err.len == 1);
    }

    #[test]
    fn rewind_and_check_stream_ungets_and_clears_ch() {
        let mut ch = b'X';
        let mut ungot = None;
        let matched = w37a05_rewind_and_check_stream(
            &mut ch,
            (10, 0),
            |c| ungot = Some(c),
            |lo, hi| lo == 10 && hi == 0,
        );
        assert!(matched);
        assert_eq!(ch, 0);
        assert_eq!(ungot, Some(b'X' as i8));
    }
}
