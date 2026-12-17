#![allow(unused_imports)]
use super::super::*;

// ===========================================================================
// Merged from src/wave35/agent02.rs
// ===========================================================================
// Wave 35 translation batch 02 (staging).
//
// Window: queue: 12 addresses, module `runtime.rs`.
//
// Skipped:
// - `FUN_00562d20`: jump-table branches `0`, `6`, `7` and `default` unrecovered
//   by Ghidra (`FUN_00562e48` tail with missing string pointers).
// - `FUN_00574a70`: body truncated at non-returning `FUN_00c87420` /
//   `FUN_00952b40("Invalid RLE")` (`523` bytes vs `100` decompiled).
// - `FUN_00603780`: unrecovered stack/register arguments to `FUN_00a8fc10`,
//   `FUN_009767d0`, and `FUN_00a8bfe0` (`local_30..uStack_1c` uninitialized).

/// `0x00561680`: clears bit 31 of the `u32` at `+0x30` in `obj` (the inner
/// record returned by `FUN_00609780`), computes `delta = screen_height - 1`
/// (`FUN_007b42b0`), runs `FUN_0087ca50` (`w34a40_offset_block`) twice on
/// `obj`, and invokes `finish` (`FUN_00918560`).
pub fn w35a02_clear_flag_and_apply_height_offset(
    obj: &mut [u8],
    screen_height: i32,
    finish: impl FnOnce(),
) -> [(u32, u32); 2] {
    let w = u32::from_le_bytes([obj[0x30], obj[0x31], obj[0x32], obj[0x33]]) & 0x7fff_ffff;
    obj[0x30..0x34].copy_from_slice(&w.to_le_bytes());
    let pairs = w35a02_apply_height_offset_twice(obj, screen_height);
    finish();
    pairs
}

/// `0x005616c0`: updates the `+0x400`/`+0x401` state bytes on `this` and
/// applies height-offset blocks on transition.
///
/// When `flag` is non-zero, calls `on_enable` (`FUN_0087b850`) and clears
/// `flag_401`.  Otherwise, if `flag_400 != 0 && flag_401 == 0`, calls
/// `on_disable` (`FUN_0087b620`), runs `FUN_0087ca50` twice with
/// `screen_height - 1` (`FUN_007b42b0`), and sets `flag_401 = 1`; then sets
/// `flag_400 = 1`.
pub fn w35a02_toggle_visibility_state(
    obj: &mut [u8],
    flag_400: &mut u8,
    flag_401: &mut u8,
    flag: u8,
    screen_height: i32,
    on_enable: impl FnOnce(),
    on_disable: impl FnOnce(),
) -> Option<[(u32, u32); 2]> {
    if flag != 0 {
        on_enable();
        *flag_401 = 0;
        return None;
    }
    let mut pairs = None;
    if *flag_400 != 0 && *flag_401 == 0 {
        on_disable();
        pairs = Some(w35a02_apply_height_offset_twice(obj, screen_height));
        *flag_401 = 1;
    }
    *flag_400 = 1;
    pairs
}

/// `0x00561830`: computes `delta = screen_height - 1` (`FUN_007b42b0`) and
/// invokes `FUN_0087ca50` (`w34a40_offset_block`) twice on `obj`.
pub fn w35a02_apply_height_offset_twice(obj: &mut [u8], screen_height: i32) -> [(u32, u32); 2] {
    let delta = screen_height.wrapping_sub(1) as i16;
    let first = crate::runtime::w34a40_offset_block(obj, delta);
    let second = crate::runtime::w34a40_offset_block(obj, delta);
    [first, second]
}

fn w35a02_guarded_word(
    probe: &mut impl FnMut(&mut u32, &mut u32),
    table_lo: &impl Fn(usize) -> u16,
    table_hi: &impl Fn(usize) -> u16,
) -> u32 {
    let mut local_c: u32 = 0xea28_f948;
    let mut local_8: u32 = 0xca6e_b03f;
    probe(&mut local_c, &mut local_8);
    let hi_top = table_hi((local_8 >> 20) as usize) as u32;
    let u1 = ((!(hi_top >> 11) ^ 0xffff_f948) << 16) ^ local_c;
    let lo16 = u1 & 0xffff;
    let idx_lo = (local_8 >> 20) as usize;
    let idx_hi = (local_8 & 0x0fff) as usize;
    let sub = lo16.wrapping_sub(table_lo(idx_lo) as u32);
    let hi_term = lo16
        .wrapping_mul(2)
        .wrapping_add((table_hi(idx_hi) as u32).wrapping_mul(0xffff_fe00))
        ^ (u1 >> 16);
    ((sub ^ (hi_term & 0xffff)) << 16) | lo16
}

/// `0x00577950`: zeroes each 10-dword (`0x28`-byte) record in `records` and
/// initializes words `5` (`+0x14`) and `6` (`+0x18`) via `probe`
/// (`FUN_004a97c0`) and `table_lo`/`table_hi` (`DAT_00f7ef98`/`DAT_00f7ef9a`).
pub fn w35a02_init_guarded_records(
    records: &mut [[u32; 10]],
    mut probe: impl FnMut(&mut u32, &mut u32),
    table_lo: impl Fn(usize) -> u16,
    table_hi: impl Fn(usize) -> u16,
) {
    for rec in records.iter_mut() {
        *rec = [0; 10];
        rec[5] = w35a02_guarded_word(&mut probe, &table_lo, &table_hi);
        rec[6] = w35a02_guarded_word(&mut probe, &table_lo, &table_hi);
    }
}

/// `0x005781c0`: initializes the guarded `u32` pair `(word_14, word_18)` at
/// `+0x14` and `+0x18` via `probe` (`FUN_004a97c0`) and `table_lo`/`table_hi`
/// (`DAT_00f7ef98`/`DAT_00f7ef9a`).
pub fn w35a02_init_guarded_pair(
    word_14: &mut u32,
    word_18: &mut u32,
    mut probe: impl FnMut(&mut u32, &mut u32),
    table_lo: impl Fn(usize) -> u16,
    table_hi: impl Fn(usize) -> u16,
) {
    *word_14 = w35a02_guarded_word(&mut probe, &table_lo, &table_hi);
    *word_18 = w35a02_guarded_word(&mut probe, &table_lo, &table_hi);
}

/// `0x009ae800`: adjusts a base pointer (`-0x1c` offset), records the callback
/// slot (`+0x18`) and SSE flag (`+0x13c`, via `FUN_004bb260`), then iterates
/// `entries` (stride `0x30`, reading the `u32` at `+8` of each) and invokes
/// `dispatch(index, entry_arg)` (vtable `+0x34`).  Returns the first non-zero
/// status or `0`.
pub fn w35a02_init_subsystem_entries(
    slot_18: u32,
    out_global: &mut u32,
    sse_flag: &mut bool,
    cpuid_features: u32,
    entries: &[[u8; 0x30]],
    count: i32,
    mut dispatch: impl FnMut(i32, u32) -> i32,
) -> i32 {
    *out_global = slot_18;
    *sse_flag = crate::client::w34a05_cpu_has_sse(cpuid_features) != 0;
    if count > 0 {
        for i in 0..count {
            let rec = &entries[i as usize];
            let arg = u32::from_le_bytes([rec[8], rec[9], rec[10], rec[11]]);
            let rc = dispatch(i, arg);
            if rc != 0 {
                return rc;
            }
        }
    }
    0
}

fn w35a02_rd_i16(buf: &[u8], off: usize) -> i16 {
    i16::from_le_bytes([buf[off], buf[off + 1]])
}

fn w35a02_rd_i32(buf: &[u8], off: usize) -> i32 {
    i32::from_le_bytes([buf[off], buf[off + 1], buf[off + 2], buf[off + 3]])
}

fn w35a02_rd_f32(buf: &[u8], off: usize) -> f32 {
    f32::from_le_bytes([buf[off], buf[off + 1], buf[off + 2], buf[off + 3]])
}

fn w35a02_wr_f32(buf: &mut [u8], off: usize, v: f32) {
    buf[off..off + 4].copy_from_slice(&v.to_le_bytes());
}

fn w35a02_rd_i24(buf: &[u8], off0: usize, off1: usize, off2: usize) -> i32 {
    let raw = ((buf[off2] as u32) << 16) | ((buf[off1] as u32) << 8) | (buf[off0] as u32);
    ((raw << 8) as i32) >> 8
}

/// `0x009d6bc0`: converts `length` interleaved audio samples between PCM
/// formats `1..=4` (`i8`, `i16`, `i24`, `i32`) and `f32` (`5`), scaling by
/// `scale`.  At least one of `dst_format` or `src_format` must be `5`;
/// otherwise returns `0xf`.  `has_sse` selects the `FUN_004bb7b0` fast path
/// (`FUN_004bb260`) when `dst_format == 2 && src_format == 5`.
#[allow(clippy::too_many_arguments)]
pub fn w35a02_convert_audio_samples(
    dst: &mut [u8],
    src: &[u8],
    dst_format: u32,
    src_format: i32,
    length: u32,
    dst_step: usize,
    src_step: usize,
    scale: f32,
    has_sse: bool,
) -> u32 {
    let n = length as usize;
    if dst_format == 5 {
        match src_format {
            1 => {
                let s = scale * 0.0078125_f32;
                for i in 0..n {
                    let v = (src[i * src_step] as i8 as i32 as f32) * s;
                    w35a02_wr_f32(dst, i * dst_step * 4, v);
                }
            }
            2 => {
                let s = scale * 3.0517578e-05_f32;
                for i in 0..n {
                    let v = (w35a02_rd_i16(src, i * src_step * 2) as i32 as f32) * s;
                    w35a02_wr_f32(dst, i * dst_step * 4, v);
                }
            }
            3 => {
                for i in 0..n {
                    let base = i * src_step * 3;
                    let raw = w35a02_rd_i24(src, base, base + src_step, base + src_step * 2);
                    let v = (raw as f32) * scale * 1.1920929e-07_f32;
                    w35a02_wr_f32(dst, i * dst_step * 4, v);
                }
            }
            4 => {
                let s = scale * 4.656613e-10_f32;
                for i in 0..n {
                    let v = (w35a02_rd_i32(src, i * src_step * 4) as f32) * s;
                    w35a02_wr_f32(dst, i * dst_step * 4, v);
                }
            }
            5 => {
                for i in 0..n {
                    let v = w35a02_rd_f32(src, i * src_step * 4) * scale;
                    w35a02_wr_f32(dst, i * dst_step * 4, v);
                }
            }
            _ => {}
        }
        return 0;
    }

    if src_format != 5 {
        return 0xf;
    }

    match dst_format {
        1 => {
            let s = scale * 128.0_f32;
            for i in 0..n {
                let x = (w35a02_rd_f32(src, i * src_step * 4) * s) as i32;
                dst[i * dst_step] = x.clamp(-0x80, 0x7f) as i8 as u8;
            }
        }
        2 => {
            let s = scale * 32768.0_f32;
            let _ = has_sse;
            for i in 0..n {
                let x = (w35a02_rd_f32(src, i * src_step * 4) * s) as i32;
                let c = x.clamp(-0x8000, 0x7fff) as i16;
                let off = i * dst_step * 2;
                dst[off..off + 2].copy_from_slice(&c.to_le_bytes());
            }
        }
        3 => {
            for i in 0..n {
                let x = (w35a02_rd_f32(src, i * src_step * 4) * scale * 8388608.0_f32) as i32;
                let c = x.clamp(-0x80_0000, 0x7f_ffff);
                let off = i * dst_step * 3;
                dst[off] = c as u8;
                dst[off + 1] = (c >> 8) as u8;
                dst[off + 2] = (c >> 16) as u8;
            }
        }
        4 => {
            let s = scale * 2_147_483_648.0_f32;
            for i in 0..n {
                let f = w35a02_rd_f32(src, i * src_step * 4) * s;
                let c = if f < -2_147_483_648.0_f32 {
                    i32::MIN + 1
                } else if f > 2_147_483_648.0_f32 {
                    i32::MAX
                } else {
                    f as i32
                };
                let off = i * dst_step * 4;
                dst[off..off + 4].copy_from_slice(&c.to_le_bytes());
            }
        }
        5 => {
            for i in 0..n {
                let f = w35a02_rd_f32(src, i * src_step * 4) * scale;
                w35a02_wr_f32(dst, i * dst_step * 4, f.clamp(-1.0, 1.0));
            }
        }
        _ => {}
    }
    0
}

fn w35a02_read_pcm_sample(src: &[u8], src_format: u32, sample_idx: usize) -> f32 {
    match src_format {
        1 => (src[sample_idx] as i8 as i32 as f32) * 0.0078125_f32,
        2 => (w35a02_rd_i16(src, sample_idx * 2) as i32 as f32) * 3.0517578e-05_f32,
        3 => {
            let off = sample_idx * 3;
            (w35a02_rd_i24(src, off, off + 1, off + 2) as f32) * 1.1920929e-07_f32
        }
        4 => (w35a02_rd_i32(src, sample_idx * 4) as f32) * f32::from_bits(0xb000_0000),
        5 => w35a02_rd_f32(src, sample_idx * 4),
        _ => 0.0,
    }
}

/// `0x009eaed0`: linear PCM/float resampler using 32.32 unsigned fixed-point
/// position `pos` (low 32 bits = fraction widened via `DAT_00d33180`, high
/// 32 bits = frame index) and step `delta`.  Supports `src_format` `1..=5`
/// (`i8`, `i16`, `i24`, `i32` with the shipped `-2^-31` scale, `f32`) across
/// `channels` interleaved channels.
pub fn w35a02_resample_audio_linear(
    dst: &mut [f32],
    length: u32,
    src: &[u8],
    src_format: u32,
    pos: &mut u64,
    delta: u64,
    channels: i32,
) {
    if src_format.wrapping_sub(1) >= 5 {
        return;
    }
    let ch_count = channels.max(0) as usize;
    let mut out_idx = 0usize;
    for _ in 0..length {
        let frac = ((*pos as u32 as f64) * 2.3283064e-10_f64) as f32;
        let frame = (*pos >> 32) as usize;
        for ch in 0..ch_count {
            let s0 = w35a02_read_pcm_sample(src, src_format, frame * ch_count + ch);
            let s1 = w35a02_read_pcm_sample(src, src_format, (frame + 1) * ch_count + ch);
            dst[out_idx] = s1 * frac + s0 * (1.0 - frac);
            out_idx += 1;
        }
        *pos = pos.wrapping_add(delta);
    }
}

/// `0x00c67c30`: one step of the UTF-8 to UTF-16 streaming transcoder.
///
/// If no pending trailing surrogate is buffered in `state`
/// (`state & 0x0300_0000 == 0`), feeds `byte` to `w34a04_utf8_step`
/// (`FUN_00c67c80`).  If that returns non-zero (`1` needs more bytes, `3`
/// error), returns that status.  Otherwise packs the decoded code point into
/// the low 24 bits of `state` and calls `encode_utf16` (`FUN_00c68130`).
pub fn w35a02_utf8_to_utf16_step(
    byte: u8,
    out_utf16: &mut u16,
    state: &mut u32,
    encode_utf16: impl FnOnce(u32, &mut u16, &mut u32) -> u32,
) -> u32 {
    let mut u = *state;
    if u & 0x0300_0000 == 0 {
        let mut cp = 0u32;
        let rc = crate::client::w34a04_utf8_step(byte, &mut cp, state);
        if rc != 0 {
            return rc;
        }
        *state ^= (*state ^ cp) & 0x00ff_ffff;
        u = *state;
    }
    encode_utf16(u & 0x00ff_ffff, out_utf16, state)
}

#[cfg(test)]
mod tests_wave35_agent02 {
    use super::*;

    #[test]
    fn height_offset_helpers_and_visibility_toggle() {
        let mut obj = vec![0u8; 0x70];
        obj[0x30..0x34].copy_from_slice(&0x8000_0015u32.to_le_bytes());
        obj[0x3c] = 0x0e;
        obj[0x60..0x62].copy_from_slice(&10u16.to_le_bytes());
        obj[4..8].copy_from_slice(&5u32.to_le_bytes());
        obj[10..12].copy_from_slice(&3u16.to_le_bytes());

        let mut finished = false;
        let pairs = w35a02_clear_flag_and_apply_height_offset(&mut obj, 480, || finished = true);
        assert!(finished);
        assert_eq!(
            u32::from_le_bytes(obj[0x30..0x34].try_into().unwrap()),
            0x15
        );
        assert_eq!(u16::from_le_bytes(obj[0x64..0x66].try_into().unwrap()), 489);
        assert_eq!(pairs[0], (5, 0x0003_01e4));
        assert_eq!(pairs[1], (5, 0x0003_01e4));

        let mut f400 = 0u8;
        let mut f401 = 1u8;
        let mut enabled = 0;
        let mut disabled = 0;
        // flag != 0 -> enable path clears f401 and does not modify f400
        assert!(
            w35a02_toggle_visibility_state(
                &mut obj,
                &mut f400,
                &mut f401,
                1,
                480,
                || enabled += 1,
                || disabled += 1,
            )
            .is_none()
        );
        assert_eq!((enabled, disabled, f400, f401), (1, 0, 0, 0));

        // flag == 0 with f400 == 0 -> sets f400 = 1 without disable
        assert!(
            w35a02_toggle_visibility_state(
                &mut obj,
                &mut f400,
                &mut f401,
                0,
                480,
                || enabled += 1,
                || disabled += 1,
            )
            .is_none()
        );
        assert_eq!((enabled, disabled, f400, f401), (1, 0, 1, 0));

        // flag == 0 with f400 == 1 && f401 == 0 -> runs disable + offset twice
        let res = w35a02_toggle_visibility_state(
            &mut obj,
            &mut f400,
            &mut f401,
            0,
            240,
            || enabled += 1,
            || disabled += 1,
        );
        assert!(res.is_some());
        assert_eq!((enabled, disabled, f400, f401), (1, 1, 1, 1));
        assert_eq!(u16::from_le_bytes(obj[0x64..0x66].try_into().unwrap()), 249);
    }

    #[test]
    fn guarded_record_and_pair_init() {
        let mut recs = [[0xffff_ffffu32; 10]; 2];
        let mut calls = 0u32;
        let probe = |c: &mut u32, l: &mut u32| {
            calls += 1;
            *c ^= calls;
            *l = (*l).wrapping_add(0x0010_0001);
        };
        let lo = |i: usize| (i as u16).wrapping_mul(3);
        let hi = |i: usize| (i as u16).wrapping_mul(7).wrapping_add(0x0800);

        w35a02_init_guarded_records(&mut recs, probe, lo, hi);
        assert_eq!(calls, 4);
        assert_eq!(recs[0][..5], [0; 5]);
        assert_eq!(recs[0][7..10], [0; 3]);

        let mut w14 = 0u32;
        let mut w18 = 0u32;
        let mut pair_calls = 0u32;
        w35a02_init_guarded_pair(
            &mut w14,
            &mut w18,
            |c, l| {
                pair_calls += 1;
                *c ^= pair_calls;
                *l = (*l).wrapping_add(0x0010_0001);
            },
            lo,
            hi,
        );
        assert_eq!(w14, recs[0][5]);
        assert_eq!(w18, recs[0][6]);
    }

    #[test]
    fn subsystem_entries_dispatch_and_early_exit() {
        let mut entries = [[0u8; 0x30]; 3];
        entries[0][8..12].copy_from_slice(&10u32.to_le_bytes());
        entries[1][8..12].copy_from_slice(&20u32.to_le_bytes());
        entries[2][8..12].copy_from_slice(&30u32.to_le_bytes());

        let mut global = 0u32;
        let mut sse = false;
        let mut seen = Vec::new();
        let rc = w35a02_init_subsystem_entries(
            0x1234,
            &mut global,
            &mut sse,
            0x0200_0000,
            &entries,
            3,
            |idx, arg| {
                seen.push((idx, arg));
                if idx == 1 { -5 } else { 0 }
            },
        );
        assert_eq!(rc, -5);
        assert_eq!(global, 0x1234);
        assert!(sse);
        assert_eq!(seen, vec![(0, 10), (1, 20)]);

        let rc_empty = w35a02_init_subsystem_entries(
            9,
            &mut global,
            &mut sse,
            0,
            &entries,
            0,
            |_, _| unreachable!(),
        );
        assert_eq!(rc_empty, 0);
        assert!(!sse);
    }

    #[test]
    fn audio_sample_conversion_roundtrip_and_errors() {
        let mut dst = [0u8; 8];
        assert_eq!(
            w35a02_convert_audio_samples(&mut dst, &[0; 8], 2, 1, 2, 1, 1, 1.0, false),
            0xf
        );

        // i8 -> f32 -> i8
        let src_i8 = [0x80u8, 0x7fu8];
        let mut f_buf = [0u8; 8];
        assert_eq!(
            w35a02_convert_audio_samples(&mut f_buf, &src_i8, 5, 1, 2, 1, 1, 1.0, false),
            0
        );
        assert_eq!(w35a02_rd_f32(&f_buf, 0), -1.0);
        assert!((w35a02_rd_f32(&f_buf, 4) - 127.0 / 128.0).abs() < 1e-6);

        let mut out_i8 = [0u8; 2];
        assert_eq!(
            w35a02_convert_audio_samples(&mut out_i8, &f_buf, 1, 5, 2, 1, 1, 1.0, false),
            0
        );
        assert_eq!(out_i8, [0x80, 0x7f]);

        // f32 -> i16 (clamped) and i24
        let over = [-2.0_f32, 2.0_f32];
        let over_bytes: Vec<u8> = over.iter().flat_map(|f| f.to_le_bytes()).collect();
        let mut out_i16 = [0u8; 4];
        assert_eq!(
            w35a02_convert_audio_samples(&mut out_i16, &over_bytes, 2, 5, 2, 1, 1, 1.0, true),
            0
        );
        assert_eq!(w35a02_rd_i16(&out_i16, 0), i16::MIN);
        assert_eq!(w35a02_rd_i16(&out_i16, 2), i16::MAX);

        let mut out_i24 = [0u8; 6];
        assert_eq!(
            w35a02_convert_audio_samples(&mut out_i24, &over_bytes, 3, 5, 2, 1, 1, 1.0, false),
            0
        );
        assert_eq!(&out_i24[0..3], &[0x00, 0x00, 0x80]);
        assert_eq!(&out_i24[3..6], &[0xff, 0xff, 0x7f]);
    }

    #[test]
    fn audio_linear_resampler_mono_and_stereo() {
        // Mono f32 midpoint interpolation
        let src_f32: Vec<u8> = [0.0_f32, 1.0_f32, 3.0_f32]
            .iter()
            .flat_map(|f| f.to_le_bytes())
            .collect();
        let mut out = [0.0_f32; 2];
        let mut pos = 0x0000_0000_8000_0000u64; // frame 0.5
        let delta = 0x0000_0001_0000_0000u64; // +1.0 frame
        w35a02_resample_audio_linear(&mut out, 2, &src_f32, 5, &mut pos, delta, 1);
        assert!((out[0] - 0.5).abs() < 1e-6);
        assert!((out[1] - 2.0).abs() < 1e-6);
        assert_eq!(pos, 0x0000_0002_8000_0000);

        // Stereo i16 quarter-step
        let src_i16: Vec<u8> = [0i16, 16384i16, 32767i16, 0i16]
            .iter()
            .flat_map(|s| s.to_le_bytes())
            .collect();
        let mut out_st = [0.0_f32; 2];
        let mut pos_st = 0x0000_0000_4000_0000u64; // 0.25
        w35a02_resample_audio_linear(&mut out_st, 1, &src_i16, 2, &mut pos_st, delta, 2);
        assert!((out_st[0] - 0.25 * (32767.0 / 32768.0)).abs() < 1e-5);
        assert!((out_st[1] - 0.75 * 0.5).abs() < 1e-5);
    }

    #[test]
    fn utf8_to_utf16_step_handles_ascii_and_pending_surrogate() {
        let mut out = 0u16;
        let mut state = 0u32;
        let rc = w35a02_utf8_to_utf16_step(b'A', &mut out, &mut state, |cp, dst, _| {
            *dst = cp as u16;
            0
        });
        assert_eq!(rc, 0);
        assert_eq!(out, b'A' as u16);

        // Multi-byte lead byte asks for more bytes before calling encode_utf16
        let mut state_mb = 0u32;
        let rc_lead = w35a02_utf8_to_utf16_step(0xc3, &mut out, &mut state_mb, |_, _, _| {
            unreachable!("incomplete UTF-8 sequence must not emit UTF-16");
        });
        assert_eq!(rc_lead, 1);

        // Buffered surrogate in state skips UTF-8 step
        let mut state_sur = 0x1101_0000u32;
        let mut called_with = None;
        let rc_sur = w35a02_utf8_to_utf16_step(0xff, &mut out, &mut state_sur, |cp, dst, st| {
            called_with = Some(cp);
            *st &= 0xccff_ffff;
            *dst = 0xdc00 | (cp as u16 & 0x3ff);
            0
        });
        assert_eq!(rc_sur, 0);
        assert_eq!(called_with, Some(0x01_0000));
        assert_eq!(out, 0xdc00);
    }
}
