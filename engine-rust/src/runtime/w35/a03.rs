#![allow(unused_imports)]
use super::super::*;

// ===========================================================================
// Merged from src/wave35/agent03.rs
// ===========================================================================
// Wave 35 translation batch 03 (merge target: `runtime.rs`).
//
// Translated: `0x00578460`, `0x0057d1e0`, `0x0057d730`, `0x005e0720`,
// `0x0065dd40`, `0x009f00d0`, `0x009f0180`.
//
// Skipped:
// - `FUN_005bd520`: bare `rdtsc()` + noreturn `FUN_00c87420` stub.
// - `FUN_005cec00`: bare `rdtsc()` + noreturn `FUN_00c87420` stub.
// - `FUN_005e2e70`: `std::string` SSO/EH boilerplate truncated at noreturn
//   calls (`FUN_0093ec70`, `FUN_00538810`, `FUN_00c86b6e`).
// - `FUN_00628cf0`: SEH/cookie setup + `"selectedSoundtrack"` length truncated
//   at noreturn `FUN_00538810`.
// - `FUN_00899b50`: SEH array destructor glue (`FUN_00c86731` noreturn).

const W35A03_GUARD_INIT_A: u32 = 0xea28_f948;
const W35A03_GUARD_INIT_B: u32 = 0xca6e_b03f;
const W35A03_COORD_BIAS: u32 = 0xf948;
const W35A03_MANGLE_SCALE: u32 = 0xffff_fe00;

/// Decode one mangled sprite coordinate dword (`FUN_004a97c0` + `0x00f7_ef98`
/// table bytes).  Returns `(decoded, guard_b_after)`.
fn w35a03_decode_coord(
    mangled: u32,
    guard: &mut impl FnMut(&mut u32, &mut u32),
    table_word: &mut impl FnMut(usize) -> u16,
) -> (u32, u32) {
    let mut g_a = W35A03_GUARD_INIT_A;
    let mut g_b = W35A03_GUARD_INIT_B;
    guard(&mut g_a, &mut g_b);
    let lo = mangled & 0xffff;
    let t_hi = u32::from(table_word((g_b & 0xfff) as usize + 2));
    let t_lo = u32::from(table_word((g_b >> 20) as usize));
    let lhs = lo
        .wrapping_mul(2)
        .wrapping_add(t_hi.wrapping_mul(W35A03_MANGLE_SCALE));
    let rhs = (lo.wrapping_sub(t_lo) ^ (mangled >> 16)) & 0xffff;
    let decoded = (((lhs ^ rhs) << 16) | lo) ^ g_a;
    (decoded, g_b)
}

/// Final seal step shared by `0x00578460` and `0x0057d730` after `mid` is
/// masked with `guard`.
fn w35a03_seal_coord(mid: u32, g_b: u32, table_word: &mut impl FnMut(usize) -> u16) -> u32 {
    let lo = mid & 0xffff;
    let t_lo = u32::from(table_word((g_b >> 20) as usize));
    let t_hi = u32::from(table_word((g_b & 0xfff) as usize + 2));
    let lhs = lo.wrapping_sub(t_lo);
    let rhs = (lo
        .wrapping_mul(2)
        .wrapping_add(t_hi.wrapping_mul(W35A03_MANGLE_SCALE))
        ^ (mid >> 16))
        & 0xffff;
    ((lhs ^ rhs) << 16) | lo
}

/// Re-encode one mangled sprite coordinate dword (`0x00578460`).
fn w35a03_reencode_coord(
    src_mangled: u32,
    guard: &mut impl FnMut(&mut u32, &mut u32),
    table_word: &mut impl FnMut(usize) -> u16,
) -> u32 {
    let (decoded, g_b1) = w35a03_decode_coord(src_mangled, guard, table_word);
    let lo = decoded & 0xffff;
    let prev_hi = u32::from(table_word((g_b1 >> 20) as usize + 2));

    let mut g_a = W35A03_GUARD_INIT_A;
    let mut g_b = W35A03_GUARD_INIT_B;
    guard(&mut g_a, &mut g_b);
    let next_hi = u32::from(table_word((g_b >> 20) as usize + 2));
    let inner1 = (W35A03_COORD_BIAS.wrapping_sub(lo) ^ (decoded >> 16)) & 0xffff;
    let inner2 = (!lo ^ (prev_hi >> 11) ^ inner1) & 0xffff;
    let inner3 = (!lo ^ (next_hi >> 11) ^ inner2) & 0xffff;
    let mid = (((W35A03_COORD_BIAS.wrapping_sub(lo) ^ inner3) & 0xffff) << 16 | lo) ^ g_a;
    w35a03_seal_coord(mid, g_b, table_word)
}

/// Encode a plaintext 16-bit coordinate into the mangled `0x28`-byte sprite
/// dword (`0x0057d730`).
fn w35a03_encode_coord(
    coord: u32,
    guard: &mut impl FnMut(&mut u32, &mut u32),
    table_word: &mut impl FnMut(usize) -> u16,
) -> u32 {
    let lo_in = coord & 0xffff;
    let mut g_a = W35A03_GUARD_INIT_A;
    let mut g_b = W35A03_GUARD_INIT_B;
    guard(&mut g_a, &mut g_b);
    let t_hi = u32::from(table_word((g_b >> 20) as usize + 2));
    let inner = (!lo_in ^ (t_hi >> 11) ^ (lo_in >> 16)) & 0xffff;
    let mid = (((W35A03_COORD_BIAS.wrapping_sub(lo_in) ^ inner) & 0xffff) << 16 | lo_in) ^ g_a;
    w35a03_seal_coord(mid, g_b, table_word)
}

/// `0x00578460`: copy a `0x28`-byte (`[u32; 10]`) sprite record from `src`
/// into `dst`, re-encoding the mangled `(x, y)` coordinates at words `[5]`
/// (`+0x14`) and `[6]` (`+0x18`) via `guard` (`FUN_004a97c0`) and
/// `table_word` (`0x00f7_ef98` byte-offset `u16` lookup).
pub fn w35a03_copy_sprite_record(
    dst: &mut [u32; 10],
    src: &[u32; 10],
    mut guard: impl FnMut(&mut u32, &mut u32),
    mut table_word: impl FnMut(usize) -> u16,
) {
    dst[0..5].copy_from_slice(&src[0..5]);
    dst[5] = w35a03_reencode_coord(src[5], &mut guard, &mut table_word);
    dst[6] = w35a03_reencode_coord(src[6], &mut guard, &mut table_word);
    dst[7..10].copy_from_slice(&src[7..10]);
}

/// `0x0057d1e0`: pack a `0x28`-byte sprite record (`[u32; 10]`) into a
/// `0x24`-byte (`[u32; 9]`) serialized snapshot: converts `[0]`/`[1]` to
/// 1-based sprite indices (`w16a05_rec_index`), `[7]`..=`[9]` to 1-based
/// image ids (`w21a07_image_id`), copies `+0x08..+0x14` (`[2..5]`), and
/// XOR-packs the low 16 bits of `[5]` and `[6]` into word `[5]` (`+0x14` /
/// `+0x16`) using `guard` (`FUN_004a97c0`).
pub fn w35a03_pack_sprite_record(
    src: &[u32; 10],
    dst: &mut [u32; 9],
    sprite_table_base: i32,
    image_table_base: i32,
    mut guard: impl FnMut(&mut u32, &mut u32),
) {
    dst[2..5].copy_from_slice(&src[2..5]);

    let mut g_a = W35A03_GUARD_INIT_A;
    let mut g_b = W35A03_GUARD_INIT_B;
    guard(&mut g_a, &mut g_b);
    let x_lo = (src[5] as u16) ^ (g_a as u16);

    let mut g_a = W35A03_GUARD_INIT_A;
    let mut g_b = W35A03_GUARD_INIT_B;
    guard(&mut g_a, &mut g_b);
    let y_lo = (src[6] as u16) ^ (g_a as u16);
    dst[5] = u32::from(x_lo) | (u32::from(y_lo) << 16);

    dst[6] = crate::runtime::w21a07_image_id(image_table_base, src[7] as i32) as u32;
    dst[7] = crate::runtime::w21a07_image_id(image_table_base, src[8] as i32) as u32;
    dst[8] = crate::runtime::w21a07_image_id(image_table_base, src[9] as i32) as u32;
    dst[0] = crate::sim::w16a05_rec_index(src[0] as i32, sprite_table_base) as u32;
    dst[1] = crate::sim::w16a05_rec_index(src[1] as i32, sprite_table_base) as u32;
}

/// `0x0057d730`: update a sprite's mangled `(x, y)` coordinates (`+0x14`,
/// `+0x18`).  Returns early without side effects if both `(x as i16)` and
/// `(y as i16)` already match the decoded coordinates.  Otherwise encodes the
/// new coordinates, moves the sprite between `0..=0xff` row buckets when
/// `get_bucket` changes (`unlink_bucket` = `FUN_00577210`, `link_bucket` =
/// `FUN_005771a0`), and sets bit `1` on every `W16a05Node` in the child
/// list (`+0x20`).
#[allow(clippy::too_many_arguments)]
pub fn w35a03_set_sprite_pos(
    x_mangled: &mut u32,
    y_mangled: &mut u32,
    new_x: u32,
    new_y: u32,
    child_head: Option<usize>,
    nodes: &mut [crate::sim::W16a05Node],
    mut guard: impl FnMut(&mut u32, &mut u32),
    mut table_word: impl FnMut(usize) -> u16,
    mut get_bucket: impl FnMut(u32, u32) -> u32,
    mut unlink_bucket: impl FnMut(u32),
    mut link_bucket: impl FnMut(u32),
) {
    let (cur_x, _) = w35a03_decode_coord(*x_mangled, &mut guard, &mut table_word);
    if (cur_x as i16) == (new_x as i16) {
        let (cur_y, _) = w35a03_decode_coord(*y_mangled, &mut guard, &mut table_word);
        if (cur_y as i16) == (new_y as i16) {
            return;
        }
    }

    let old_bucket = get_bucket(*x_mangled, *y_mangled);
    *x_mangled = w35a03_encode_coord(new_x, &mut guard, &mut table_word);
    *y_mangled = w35a03_encode_coord(new_y, &mut guard, &mut table_word);
    let new_bucket = get_bucket(*x_mangled, *y_mangled);

    if old_bucket != new_bucket {
        if old_bucket > 0xff || new_bucket > 0xff {
            return;
        }
        unlink_bucket(old_bucket);
        link_bucket(new_bucket);
    }

    let mut cur = child_head;
    while let Some(i) = cur {
        nodes[i].flags |= 1;
        cur = nodes[i].next;
    }
}

/// Tag `0x4155_5352` (`"AUSR"`) matched by `0x005e0720`.
pub const W35A03_AUSR_TAG: u32 = 0x4155_5352;

/// `0x005e0720`: scan `services` calling `service_tag` (`vtable+0xc`) until
/// [`W35A03_AUSR_TAG`] is found (or the slice ends), query its `i32` metric
/// (`FUN_0084b900`), and classify into `0..=3` against `[lo, hi]`
/// (`in_ECX + 8`, `in_ECX + 0xc`).
pub fn w35a03_classify_ausr_metric(
    services: &[u32],
    lo: i32,
    hi: i32,
    mut service_tag: impl FnMut(u32) -> u32,
    mut query_metric: impl FnMut(Option<u32>) -> i32,
) -> u8 {
    let matched = services
        .iter()
        .copied()
        .find(|&svc| service_tag(svc) == W35A03_AUSR_TAG);
    let val = query_metric(matched);
    if val < 1 {
        0
    } else if val < hi {
        u8::from(lo <= val).wrapping_add(1)
    } else {
        3
    }
}

/// Item state updated in the trailing loop of `0x0065dd40`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct W35a03TileItem {
    pub handle: u32,
    pub dirty: u32,
    pub loaded: u8,
}

/// `0x0065dd40`: collect `cv5` MegaTile indices from two `width * height`
/// tile grids (`grid_a`, `grid_b`), append `0` and the 16 extra tile ids,
/// sort and deduplicate, then open the tile stream (`flags = 0x40`,
/// `buf_size = 0x0040_0000`), read the 8-byte header, dispatch to
/// zero-dim/DDS/stream loader (`0x0010_0000` flag), and mark `items` loaded.
/// Returns `Err("Premature end of stream")` if the 8-byte header read fails.
#[allow(clippy::too_many_arguments)]
pub fn w35a03_load_map_tiles(
    out_dims: &mut [i32; 2],
    grid_a: &[u16],
    grid_b: &[u16],
    width: usize,
    height: usize,
    dim_x: i32,
    dim_y: i32,
    cv5_bytes: &[u8],
    extra16: &[u16; 16],
    items: &mut [W35a03TileItem],
    mut pre_open: impl FnMut(),
    mut open_stream: impl FnMut(i32, i32, u32, u32) -> bool,
    mut read_chunk: impl FnMut(&mut [u8]) -> usize,
    mut load_pages: impl FnMut(),
    mut load_dds: impl FnMut(&[u16], &[u8; 8]),
    mut load_stream: impl FnMut(&[u16], &[u8; 8]),
    mut on_item: impl FnMut(usize),
    mut post_close: impl FnMut(),
) -> Result<Vec<u16>, &'static str> {
    out_dims[0] = dim_x;
    out_dims[1] = dim_y;

    let read_cv5 = |w: u16| -> u16 {
        let idx = (((w as usize >> 4) & 0x7ff) * 0x1a) + (w as usize & 0xf);
        let off = 0x14 + idx * 2;
        u16::from_le_bytes([cv5_bytes[off], cv5_bytes[off + 1]])
    };

    let cells = width.saturating_mul(height);
    let mut tiles = Vec::with_capacity(cells * 2 + 17);
    for i in 0..cells {
        tiles.push(read_cv5(grid_a[i]));
        tiles.push(read_cv5(grid_b[i]));
    }
    tiles.push(0);
    tiles.extend_from_slice(extra16);

    tiles.sort_unstable();
    tiles.dedup();

    pre_open();
    if open_stream(dim_x, dim_y, 0x40, 0x0040_0000) {
        let mut hdr = [0u8; 8];
        let mut total = read_chunk(&mut hdr);
        while (total & 7) != 0 {
            let n = read_chunk(&mut hdr[total..]);
            if n == 0 {
                return Err("Premature end of stream");
            }
            total += n;
        }
        if total < 8 {
            return Err("Premature end of stream");
        }
        let flags = u32::from_le_bytes([hdr[4], hdr[5], hdr[6], hdr[7]]);
        if (flags & 0x0010_0000) == 0 {
            if dim_x == 0 {
                load_pages();
            } else {
                load_dds(&tiles, &hdr);
            }
        } else {
            load_stream(&tiles, &hdr);
        }
        for (i, item) in items.iter_mut().enumerate() {
            on_item(i);
            item.dirty = 0;
            item.loaded = 1;
        }
    }
    post_close();
    Ok(tiles)
}

/// `0x009f00d0`: write every `u16` in `words` using `write_u16` (modelling
/// `FUN_00ca41af(..., 2, 1, ctx)`).  Returns `0` when all elements return `1`,
/// or `0x16` (`EINVAL`) on the first failure.
pub fn w35a03_write_u16_slice(words: &[u16], mut write_u16: impl FnMut(u16) -> i32) -> u32 {
    for &w in words {
        if write_u16(w) != 1 {
            return 0x16;
        }
    }
    0
}

/// `0x009f0180`: advance an Ogg/Vorbis-style bit cursor (`[endbyte, endbit,
/// field2, ptr, storage]`) by `bits`.  On overrun (`storage - ceil(total/8)
/// < endbyte`), zeroes `ptr`, sets `endbyte = storage`, and sets `endbit = 1`.
pub fn w35a03_bit_advance(state: &mut [i32; 5], bits: i32) {
    let total = (bits as u32).wrapping_add(state[1] as u32);
    let limit = state[4].wrapping_sub((total.wrapping_add(7) as i32) >> 3);
    if limit < state[0] {
        state[3] = 0;
        state[0] = state[4];
        state[1] = 1;
        return;
    }
    let adv = ((total.wrapping_add(((total as i32) >> 31) as u32 & 7)) as i32) >> 3;
    state[3] = state[3].wrapping_add(adv);
    state[0] = adv.wrapping_add(state[0]);
    state[1] = (total & 7) as i32;
}

#[cfg(test)]
mod tests_wave35_agent03 {
    use super::*;

    fn test_guard(a: &mut u32, b: &mut u32) {
        *a ^= 0x1234_5678;
        *b ^= 0x0fed_cba9;
    }

    fn test_table(off: usize) -> u16 {
        ((off as u32).wrapping_mul(0x9e37) ^ 0x5a5a) as u16
    }

    #[test]
    fn copy_sprite_roundtrip_and_set_pos() {
        let mut rec = [
            1,
            2,
            0x1122_3344,
            0x5566_7788,
            0x99aa_bbcc,
            0,
            0,
            10,
            20,
            30,
        ];
        let mut nodes = [
            crate::sim::W16a05Node {
                next: Some(1),
                kind: 0,
                flags: 2,
            },
            crate::sim::W16a05Node {
                next: None,
                kind: 0,
                flags: 0,
            },
        ];
        let mut unlinked = Vec::new();
        let mut linked = Vec::new();

        // Set initial coordinates (100, 250) on a fresh record (encoded 0 != 100).
        let (mut mx, mut my) = (rec[5], rec[6]);
        w35a03_set_sprite_pos(
            &mut mx,
            &mut my,
            100,
            250,
            Some(0),
            &mut nodes,
            test_guard,
            test_table,
            |x, _| x & 3,
            |b| unlinked.push(b),
            |b| linked.push(b),
        );
        rec[5] = mx;
        rec[6] = my;
        assert_eq!(nodes[0].flags, 3);
        assert_eq!(nodes[1].flags, 1);

        // No-op when setting identical (100, 250) again.
        nodes[0].flags = 0;
        nodes[1].flags = 0;
        w35a03_set_sprite_pos(
            &mut mx,
            &mut my,
            100,
            250,
            Some(0),
            &mut nodes,
            test_guard,
            test_table,
            |_, _| 99,
            |b| unlinked.push(b),
            |b| linked.push(b),
        );
        assert_eq!(nodes[0].flags, 0);
        assert_eq!(nodes[1].flags, 0);

        // Copy record preserves decoded (100, 250) and non-coord words.
        let mut copied = [0u32; 10];
        w35a03_copy_sprite_record(&mut copied, &rec, test_guard, test_table);
        assert_eq!(copied[0..5], rec[0..5]);
        assert_eq!(copied[7..10], rec[7..10]);
        let (dx, _) = w35a03_decode_coord(copied[5], &mut test_guard, &mut test_table);
        let (dy, _) = w35a03_decode_coord(copied[6], &mut test_guard, &mut test_table);
        assert_eq!(dx as i16, 100);
        assert_eq!(dy as i16, 250);

        // Bucket > 0xff skips unlink/link and child marking.
        let prev_u = unlinked.len();
        w35a03_set_sprite_pos(
            &mut mx,
            &mut my,
            101,
            250,
            Some(0),
            &mut nodes,
            test_guard,
            test_table,
            |x, _| if x == rec[5] { 1 } else { 0x100 },
            |b| unlinked.push(b),
            |b| linked.push(b),
        );
        assert_eq!(unlinked.len(), prev_u);
        assert_eq!(nodes[0].flags, 0);
    }

    #[test]
    fn pack_sprite_record_fields() {
        let src = [
            0x1050,
            0,
            0xaaaa,
            0xbbbb,
            0xcccc,
            0x0001_0010,
            0x0002_0020,
            0x2080,
            0,
            0x20c0,
        ];
        let mut dst = [0u32; 9];
        w35a03_pack_sprite_record(&src, &mut dst, 0x1000, 0x2000, test_guard);
        let mut ga = W35A03_GUARD_INIT_A;
        let mut gb = W35A03_GUARD_INIT_B;
        test_guard(&mut ga, &mut gb);
        assert_eq!(dst[0], 3); // (0x1050 - 0x1000)/0x28 + 1
        assert_eq!(dst[1], 0);
        assert_eq!(dst[2..5], [0xaaaa, 0xbbbb, 0xcccc]);
        let exp_x = 0x0010u16 ^ (ga as u16);
        let exp_y = 0x0020u16 ^ (ga as u16);
        assert_eq!(dst[5], u32::from(exp_x) | (u32::from(exp_y) << 16));
        assert_eq!(dst[6], 3); // (0x2080 - 0x2000)>>6 + 1
        assert_eq!(dst[7], 0);
        assert_eq!(dst[8], 4);
    }

    #[test]
    fn classify_ausr_metric_tiers() {
        let svcs = [10, 20, 30];
        let tag = |s: u32| if s == 20 { W35A03_AUSR_TAG } else { 0 };
        assert_eq!(w35a03_classify_ausr_metric(&svcs, 10, 50, tag, |_| 0), 0);
        assert_eq!(
            w35a03_classify_ausr_metric(&svcs, 10, 50, tag, |m| {
                assert_eq!(m, Some(20));
                9
            }),
            1
        );
        assert_eq!(w35a03_classify_ausr_metric(&svcs, 10, 50, tag, |_| 10), 2);
        assert_eq!(w35a03_classify_ausr_metric(&svcs, 10, 50, tag, |_| 50), 3);
        assert_eq!(
            w35a03_classify_ausr_metric(&[10], 10, 50, tag, |m| {
                assert_eq!(m, None);
                -5
            }),
            0
        );
    }

    #[test]
    fn load_map_tiles_collects_sorts_dedups_and_dispatches() {
        let mut cv5 = vec![0u8; 0x14 + 0x1a * 4 * 2];
        let mut set_cv5 = |grp: usize, sub: usize, val: u16| {
            let off = 0x14 + (grp * 0x1a + sub) * 2;
            cv5[off..off + 2].copy_from_slice(&val.to_le_bytes());
        };
        set_cv5(0, 1, 30);
        set_cv5(1, 2, 10);
        set_cv5(0, 2, 30);
        set_cv5(1, 3, 20);
        let grid_a = [0x0001, 0x0002];
        let grid_b = [0x0012, 0x0013];
        let extra = [5u16; 16];
        let mut dims = [0; 2];
        let mut items = [W35a03TileItem::default(); 2];
        let mut dds_called = false;
        let mut closed = false;
        let mut chunks = [[1u8, 2, 3].as_slice(), [4u8, 0, 0, 0, 0].as_slice()].into_iter();

        let tiles = w35a03_load_map_tiles(
            &mut dims,
            &grid_a,
            &grid_b,
            2,
            1,
            64,
            32,
            &cv5,
            &extra,
            &mut items,
            || {},
            |x, y, f, bs| {
                assert_eq!((x, y, f, bs), (64, 32, 0x40, 0x0040_0000));
                true
            },
            |dst| {
                let c = chunks.next().unwrap_or(&[]);
                dst[..c.len()].copy_from_slice(c);
                c.len()
            },
            || unreachable!(),
            |t, h| {
                dds_called = true;
                assert_eq!(t, &[0, 5, 10, 20, 30]);
                assert_eq!(h, &[1, 2, 3, 4, 0, 0, 0, 0]);
            },
            |_, _| unreachable!(),
            |_| {},
            || closed = true,
        )
        .unwrap();
        assert_eq!(tiles, vec![0, 5, 10, 20, 30]);
        assert_eq!(dims, [64, 32]);
        assert!(dds_called);
        assert!(closed);
        assert!(items.iter().all(|it| it.dirty == 0 && it.loaded == 1));

        // Truncated stream yields Err.
        let err = w35a03_load_map_tiles(
            &mut dims,
            &grid_a,
            &grid_b,
            1,
            1,
            0,
            0,
            &cv5,
            &extra,
            &mut [],
            || {},
            |_, _, _, _| true,
            |_| 0,
            || {},
            |_, _| {},
            |_, _| {},
            |_| {},
            || {},
        );
        assert_eq!(err, Err("Premature end of stream"));
    }

    #[test]
    fn write_u16_slice_and_bit_advance() {
        let mut written = Vec::new();
        assert_eq!(
            w35a03_write_u16_slice(&[1, 2, 3], |w| {
                written.push(w);
                1
            }),
            0
        );
        assert_eq!(written, vec![1, 2, 3]);
        assert_eq!(
            w35a03_write_u16_slice(&[1, 2], |w| if w == 2 { 0 } else { 1 }),
            0x16
        );

        let mut st = [0, 3, 0, 100, 10];
        w35a03_bit_advance(&mut st, 13); // total = 16 -> +2 bytes, bit 0
        assert_eq!(st, [2, 0, 0, 102, 10]);

        let mut st_over = [9, 0, 0, 109, 10];
        w35a03_bit_advance(&mut st_over, 9); // 10 - ceil(9/8)=8 < 9 -> overrun
        assert_eq!(st_over, [10, 1, 0, 0, 10]);
    }
}
