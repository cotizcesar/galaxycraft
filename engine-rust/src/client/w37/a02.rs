#![allow(unused_imports)]
use super::super::*;

// ===========================================================================
// Merged from src/wave37/agent02.rs
// ===========================================================================
// Wave 37 translation batch 02 (staging, target: `src/client.rs`).
//
// Translated: `0x0057b5b0`, `0x0057b5f0`, `0x005974c0`, `0x00597510`,
// `0x0095e060`, `0x0095e1d0`, `0x0095e9f0`, `0x00c68220`.

/// Node linkage for the intrusive binary search tree manipulated by
/// `w37a02_bst_rotate_left` and `w37a02_bst_rotate_right` (offsets `+0x00`
/// parent, `+0x04` left, `+0x08` right).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct W37a02TreeNode {
    pub parent: Option<usize>,
    pub left: Option<usize>,
    pub right: Option<usize>,
}

/// `0x0057b5b0`: when the sprite's primary image (`+0x1c -> +0x08`) has an
/// entry in the LO slot-3 table (`DAT_00f88150`), spawns overlay images for
/// LO slot `3` over ranges `0..=8` (`flag = false`) and `0x10..=0x18`
/// (`flag = true`) with base image id `0x143` via `FUN_0057e330`.
pub fn w37a02_spawn_lo_slot3_overlays(
    image_id: u16,
    has_lo_slot3: impl FnOnce(u16) -> bool,
    mut spawn_lo: impl FnMut(u32, i32, i32, i32, bool),
) {
    if has_lo_slot3(image_id) {
        spawn_lo(3, 0, 8, 0x143, false);
        spawn_lo(3, 0x10, 0x18, 0x143, true);
    }
}

/// `0x0057b5f0`: when the sprite's primary image (`+0x1c -> +0x08`) has an
/// entry in the LO slot-4 table (`DAT_00f890f0`), spawns overlay images for
/// LO slot `4` over ranges `0..=8` (`flag = false`) and `0x10..=0x18`
/// (`flag = true`) with base image id `0x143` via `FUN_0057e330`.
pub fn w37a02_spawn_lo_slot4_overlays(
    image_id: u16,
    has_lo_slot4: impl FnOnce(u16) -> bool,
    mut spawn_lo: impl FnMut(u32, i32, i32, i32, bool),
) {
    if has_lo_slot4(image_id) {
        spawn_lo(4, 0, 8, 0x143, false);
        spawn_lo(4, 0x10, 0x18, 0x143, true);
    }
}

/// `0x005974c0`: rotates `node` left around its right child in a tree whose
/// root handle is `root`.  Returns `false` without mutating the tree if
/// `node` is out of bounds or lacks a valid right child.
pub fn w37a02_bst_rotate_left(
    nodes: &mut [W37a02TreeNode],
    root: &mut Option<usize>,
    node: usize,
) -> bool {
    let Some(pivot) = nodes.get(node).and_then(|n| n.right) else {
        return false;
    };
    if pivot >= nodes.len() {
        return false;
    }
    let beta = nodes[pivot].left;
    nodes[node].right = beta;
    if let Some(b) = beta
        && b < nodes.len()
    {
        nodes[b].parent = Some(node);
    }
    let parent = nodes[node].parent;
    nodes[pivot].parent = parent;
    if *root == Some(node) {
        *root = Some(pivot);
    } else if let Some(p) = parent
        && p < nodes.len()
    {
        if nodes[p].left == Some(node) {
            nodes[p].left = Some(pivot);
        } else {
            nodes[p].right = Some(pivot);
        }
    }
    nodes[pivot].left = Some(node);
    nodes[node].parent = Some(pivot);
    true
}

/// `0x00597510`: rotates `node` right around its left child in a tree whose
/// root handle is `root`.  Returns `false` without mutating the tree if
/// `node` is out of bounds or lacks a valid left child.
pub fn w37a02_bst_rotate_right(
    nodes: &mut [W37a02TreeNode],
    root: &mut Option<usize>,
    node: usize,
) -> bool {
    let Some(pivot) = nodes.get(node).and_then(|n| n.left) else {
        return false;
    };
    if pivot >= nodes.len() {
        return false;
    }
    let beta = nodes[pivot].right;
    nodes[node].left = beta;
    if let Some(b) = beta
        && b < nodes.len()
    {
        nodes[b].parent = Some(node);
    }
    let parent = nodes[node].parent;
    nodes[pivot].parent = parent;
    if *root == Some(node) {
        *root = Some(pivot);
    } else if let Some(p) = parent
        && p < nodes.len()
    {
        if nodes[p].right == Some(node) {
            nodes[p].right = Some(pivot);
        } else {
            nodes[p].left = Some(pivot);
        }
    }
    nodes[pivot].right = Some(node);
    nodes[node].parent = Some(pivot);
    true
}

fn w37a02_buf_peek8(buf: &crate::client::W36a02Buf<'_>) -> u8 {
    let Ok(idx) = usize::try_from(buf.cursor) else {
        return 0;
    };
    buf.data.get(idx).copied().unwrap_or(0)
}

/// `0x0095e060`: decodes one CFF DICT integer operand from `buf` (`stbtt__cff_int`).
pub fn w37a02_cff_int(buf: &mut crate::client::W36a02Buf<'_>) -> u32 {
    let b0 = u32::from(crate::client::w36a02_buf_get8(buf));
    if (0x20..=0xf6).contains(&b0) {
        b0.wrapping_sub(0x8b)
    } else if (0xf7..=0xfa).contains(&b0) {
        let b1 = u32::from(crate::client::w36a02_buf_get8(buf));
        b0.wrapping_mul(0x100).wrapping_sub(0xf694).wrapping_add(b1)
    } else if (0xfb..=0xfe).contains(&b0) {
        let b1 = u32::from(crate::client::w36a02_buf_get8(buf));
        0xfa94_u32
            .wrapping_sub(b0.wrapping_mul(0x100))
            .wrapping_sub(b1)
    } else if b0 == 0x1c {
        let b1 = u32::from(crate::client::w36a02_buf_get8(buf));
        let b2 = u32::from(crate::client::w36a02_buf_get8(buf));
        (b1 << 8) | b2
    } else if b0 == 0x1d {
        let b1 = u32::from(crate::client::w36a02_buf_get8(buf));
        let b2 = u32::from(crate::client::w36a02_buf_get8(buf));
        let b3 = u32::from(crate::client::w36a02_buf_get8(buf));
        let b4 = u32::from(crate::client::w36a02_buf_get8(buf));
        (b1 << 24) | (b2 << 16) | (b3 << 8) | b4
    } else {
        0
    }
}

/// `0x0095e9f0`: scans a CFF DICT in `buf` from offset `0` for operator `key`
/// (with `0x0c` two-byte operators encoded as `0x100 | second_byte`) and
/// returns the operand slice immediately preceding it, or an empty buffer if
/// absent (`stbtt__dict_get`).
pub fn w37a02_dict_get<'a>(
    buf: &mut crate::client::W36a02Buf<'a>,
    key: u32,
) -> crate::client::W36a02Buf<'a> {
    crate::client::w36a02_buf_seek(buf, 0);
    let total = i32::try_from(buf.data.len()).unwrap_or(i32::MAX);
    let mut start = buf.cursor;
    while buf.cursor < total {
        while w37a02_buf_peek8(buf) >= 0x1c {
            if w37a02_buf_peek8(buf) == 0x1e {
                crate::client::w36a02_buf_skip(buf, 1);
                while buf.cursor < total {
                    let b = crate::client::w36a02_buf_get8(buf);
                    if (b & 0x0f) == 0x0f || (b & 0xf0) == 0xf0 {
                        break;
                    }
                }
            } else {
                let _ = w37a02_cff_int(buf);
            }
        }
        let op_pos = buf.cursor;
        let mut op = u32::from(crate::client::w36a02_buf_get8(buf));
        if op == 0x0c {
            op = u32::from(crate::client::w36a02_buf_get8(buf)) | 0x100;
        }
        if op == key {
            if let (Ok(s), Ok(e)) = (usize::try_from(start), usize::try_from(op_pos))
                && s <= e
                && e <= buf.data.len()
            {
                return crate::client::W36a02Buf {
                    data: &buf.data[s..e],
                    cursor: 0,
                };
            }
            return crate::client::W36a02Buf {
                data: &[],
                cursor: 0,
            };
        }
        start = buf.cursor;
    }
    crate::client::W36a02Buf {
        data: &[],
        cursor: 0,
    }
}

/// `0x0095e1d0`: resolves the CID font dictionary for `glyph_index` via
/// `fdselect` (format `0` direct table or format `3` range table, `+0x6c`),
/// fetches that dictionary from `fontdicts` (`+0x60` via `FUN_0095df80`), and
/// returns its Local Subrs INDEX slice inside `cff` (`+0x30` via `FUN_0095ec80`).
pub fn w37a02_cid_get_glyph_subrs<'a>(
    cff: crate::client::W36a02Buf<'a>,
    fontdicts: crate::client::W36a02Buf<'_>,
    mut fdselect: crate::client::W36a02Buf<'_>,
    glyph_index: i32,
) -> crate::client::W36a02Buf<'a> {
    crate::client::w36a02_buf_seek(&mut fdselect, 0);
    let fmt = crate::client::w36a02_buf_get8(&mut fdselect);
    let mut fdselector: i32 = -1;
    if fmt == 0 {
        crate::client::w36a02_buf_skip(&mut fdselect, glyph_index);
        fdselector = i32::from(crate::client::w36a02_buf_get8(&mut fdselect));
    } else if fmt == 3 {
        let nranges = (i32::from(crate::client::w36a02_buf_get8(&mut fdselect)) << 8)
            | i32::from(crate::client::w36a02_buf_get8(&mut fdselect));
        let mut start = (i32::from(crate::client::w36a02_buf_get8(&mut fdselect)) << 8)
            | i32::from(crate::client::w36a02_buf_get8(&mut fdselect));
        for _ in 0..nranges {
            let v = i32::from(crate::client::w36a02_buf_get8(&mut fdselect));
            let end = (i32::from(crate::client::w36a02_buf_get8(&mut fdselect)) << 8)
                | i32::from(crate::client::w36a02_buf_get8(&mut fdselect));
            if glyph_index >= start && glyph_index < end {
                fdselector = v;
                break;
            }
            start = end;
        }
    }
    let fontdict = crate::client::w36a02_cff_index_get(fontdicts, fdselector);
    crate::client::w36a02_get_subrs(cff, fontdict)
}

/// `0x00c68220`: validates a single UTF-32 code point `cp`.  When `cp` is a
/// valid Unicode scalar value (`< 0x11_0000`, non-surrogate, `(cp & 0xfffe) !=
/// 0xfffe`, and outside `0xfdd0..=0xfdef`), writes `*out = cp` and returns `0`;
/// otherwise leaves `*out` unchanged and returns `3`.
pub fn w37a02_validate_utf32_scalar(cp: u32, out: &mut u32) -> u32 {
    if cp < 0x11_0000
        && (cp > 0xffff || (cp & 0xf800) != 0xd800)
        && (cp & 0xfffe) != 0xfffe
        && !(0xfdd0..=0xfdef).contains(&cp)
    {
        *out = cp;
        0
    } else {
        3
    }
}

#[cfg(test)]
mod tests_wave37_agent02 {
    use super::*;

    #[test]
    fn spawn_lo_slot3_and_slot4() {
        let mut calls3 = Vec::new();
        w37a02_spawn_lo_slot3_overlays(
            0x2a,
            |id| id == 0x2a,
            |slot, start, end, base, flag| calls3.push((slot, start, end, base, flag)),
        );
        assert_eq!(
            calls3,
            vec![(3, 0, 8, 0x143, false), (3, 0x10, 0x18, 0x143, true)]
        );

        let mut calls4 = Vec::new();
        w37a02_spawn_lo_slot4_overlays(
            0x2a,
            |_| false,
            |slot, start, end, base, flag| calls4.push((slot, start, end, base, flag)),
        );
        assert!(calls4.is_empty());

        w37a02_spawn_lo_slot4_overlays(
            0x2b,
            |id| id == 0x2b,
            |slot, start, end, base, flag| calls4.push((slot, start, end, base, flag)),
        );
        assert_eq!(
            calls4,
            vec![(4, 0, 8, 0x143, false), (4, 0x10, 0x18, 0x143, true)]
        );
    }

    #[test]
    fn bst_rotate_left_and_right_roundtrip() {
        // Tree: 0 is root, left=1, right=2; 2 has left=3, right=4.
        let mut nodes = vec![
            W37a02TreeNode {
                parent: None,
                left: Some(1),
                right: Some(2),
            },
            W37a02TreeNode {
                parent: Some(0),
                left: None,
                right: None,
            },
            W37a02TreeNode {
                parent: Some(0),
                left: Some(3),
                right: Some(4),
            },
            W37a02TreeNode {
                parent: Some(2),
                left: None,
                right: None,
            },
            W37a02TreeNode {
                parent: Some(2),
                left: None,
                right: None,
            },
        ];
        let original = nodes.clone();
        let mut root = Some(0);

        assert!(w37a02_bst_rotate_left(&mut nodes, &mut root, 0));
        assert_eq!(root, Some(2));
        assert_eq!(nodes[2].parent, None);
        assert_eq!(nodes[2].left, Some(0));
        assert_eq!(nodes[0].parent, Some(2));
        assert_eq!(nodes[0].right, Some(3));
        assert_eq!(nodes[3].parent, Some(0));

        assert!(w37a02_bst_rotate_right(&mut nodes, &mut root, 2));
        assert_eq!(root, Some(0));
        assert_eq!(nodes, original);

        // Missing child returns false without modifying anything.
        assert!(!w37a02_bst_rotate_left(&mut nodes, &mut root, 1));
        assert!(!w37a02_bst_rotate_right(&mut nodes, &mut root, 1));
        assert_eq!(nodes, original);
    }

    #[test]
    fn bst_rotate_updates_non_root_parent_branch() {
        // 0 -> left=1, 1 -> right=2, 2 -> left=3
        let mut nodes = vec![
            W37a02TreeNode {
                parent: None,
                left: Some(1),
                right: None,
            },
            W37a02TreeNode {
                parent: Some(0),
                left: None,
                right: Some(2),
            },
            W37a02TreeNode {
                parent: Some(1),
                left: Some(3),
                right: None,
            },
            W37a02TreeNode {
                parent: Some(2),
                left: None,
                right: None,
            },
        ];
        let mut root = Some(0);
        assert!(w37a02_bst_rotate_left(&mut nodes, &mut root, 1));
        assert_eq!(root, Some(0));
        assert_eq!(nodes[0].left, Some(2));
        assert_eq!(nodes[2].parent, Some(0));
        assert_eq!(nodes[2].left, Some(1));
        assert_eq!(nodes[1].right, Some(3));
        assert_eq!(nodes[3].parent, Some(1));

        assert!(w37a02_bst_rotate_right(&mut nodes, &mut root, 2));
        assert_eq!(nodes[0].left, Some(1));
        assert_eq!(nodes[1].right, Some(2));
    }

    #[test]
    fn cff_int_decodes_all_encodings() {
        // 1-byte: 0x8b -> 0, 0x20 -> -107 (wrapping u32), 0xf6 -> +107
        // 2-byte positive: 0xf7 0x00 -> +108, 0xfa 0xff -> +1131
        // 2-byte negative: 0xfb 0x00 -> -108, 0xfe 0xff -> -1131
        // 3-byte (0x1c): 0x1c 0x12 0x34 -> 0x1234
        // 5-byte (0x1d): 0x1d 0x01 0x02 0x03 0x04 -> 0x0102_0304
        // Invalid byte (0x00): -> 0
        let data = [
            0x8b, 0x20, 0xf6, 0xf7, 0x00, 0xfa, 0xff, 0xfb, 0x00, 0xfe, 0xff, 0x1c, 0x12, 0x34,
            0x1d, 0x01, 0x02, 0x03, 0x04, 0x00,
        ];
        let mut buf = crate::client::W36a02Buf::new(&data);
        assert_eq!(w37a02_cff_int(&mut buf), 0);
        assert_eq!(w37a02_cff_int(&mut buf), (-107i32) as u32);
        assert_eq!(w37a02_cff_int(&mut buf), 107);
        assert_eq!(w37a02_cff_int(&mut buf), 108);
        assert_eq!(w37a02_cff_int(&mut buf), 1131);
        assert_eq!(w37a02_cff_int(&mut buf), (-108i32) as u32);
        assert_eq!(w37a02_cff_int(&mut buf), (-1131i32) as u32);
        assert_eq!(w37a02_cff_int(&mut buf), 0x1234);
        assert_eq!(w37a02_cff_int(&mut buf), 0x0102_0304);
        assert_eq!(w37a02_cff_int(&mut buf), 0);
    }

    #[test]
    fn dict_get_skips_bcd_real_and_finds_two_byte_ops() {
        // Entry 1: BCD real (0x1e 0x12 0x3f) + op 0x05
        // Entry 2: int 0x8d (2) + int 0x95 (10) + two-byte op 0x0c 0x07 (key 0x107)
        // Entry 3: int 0x8c (1) + op 0x12
        let dict = [0x1e, 0x12, 0x3f, 0x05, 0x8d, 0x95, 0x0c, 0x07, 0x8c, 0x12];
        let mut buf = crate::client::W36a02Buf::new(&dict);

        let sub = w37a02_dict_get(&mut buf, 0x107);
        assert_eq!(sub.data, &[0x8d, 0x95]);

        let sub2 = w37a02_dict_get(&mut buf, 0x12);
        assert_eq!(sub2.data, &[0x8c]);

        let missing = w37a02_dict_get(&mut buf, 0x13);
        assert!(missing.data.is_empty());
    }

    fn build_cff_index(entries: &[&[u8]]) -> Vec<u8> {
        let mut out = Vec::new();
        let count = entries.len() as u16;
        out.extend_from_slice(&count.to_be_bytes());
        if count == 0 {
            return out;
        }
        out.push(1); // offsize = 1
        let mut off = 1u8;
        out.push(off);
        for e in entries {
            off = off.checked_add(e.len() as u8).expect("small test index");
            out.push(off);
        }
        for e in entries {
            out.extend_from_slice(e);
        }
        out
    }

    #[test]
    fn cid_get_glyph_subrs_format0_and_format3() {
        // Build synthetic CFF buffer:
        // [0..20]: Local Subrs INDEX for FD 0 (entry "A")
        // [20..40]: Private DICT for FD 0 -> key 19 (subrsoff = 10 -> at offset 10 in CFF)
        //Wait: offset of subrs is relative to Private DICT start!
        // Put Private DICT at offset 0, Local Subrs INDEX right after it!
        // Private DICT: int(subrsoff) + op 19 (0x13).
        // Let's encode subrsoff = 3 (0x8e = 3 + 139 = 142) if Private DICT is 3 bytes: [0x8e, 0x13] is 2 bytes!
        // So subrsoff = 2 -> 0x8d, 0x13 (2 bytes), Local Subrs INDEX starts at offset 2!
        let mut cff = vec![0x00]; // non-zero offset for Private DICT 0
        // Private DICT 0 at offset 1..3: subrsoff = 2, op = 19
        cff.extend_from_slice(&[0x8d, 0x13]);
        // Local Subrs INDEX 0 at offset 3..
        cff.extend_from_slice(&build_cff_index(&[b"subr0"]));

        let pdict1_off = cff.len() as u8; // fits in 1-byte CFF int (<= 107)
        // Private DICT 1 at offset pdict1_off..pdict1_off+2: subrsoff = 2, op = 19
        cff.extend_from_slice(&[0x8d, 0x13]);
        cff.extend_from_slice(&build_cff_index(&[b"subr1"]));

        // FontDict 0: key 18 (Private): size = 2 (0x8d), offset = 1 (0x8c), op = 18 (0x12)
        let fd0 = [0x8d, 0x8c, 0x12];
        // FontDict 1: key 18 (Private): size = 2 (0x8d), offset = pdict1_off, op = 18 (0x12)
        let fd1 = [0x8d, pdict1_off.wrapping_add(0x8b), 0x12];
        let fontdicts_bytes = build_cff_index(&[&fd0, &fd1]);

        let cff_buf = crate::client::W36a02Buf::new(&cff);
        let fontdicts = crate::client::W36a02Buf::new(&fontdicts_bytes);

        // Format 0 FDSelect: [0, fd_for_g0=0, fd_for_g1=1]
        let fdsel_fmt0 = [0x00, 0x00, 0x01];
        let subrs0 = w37a02_cid_get_glyph_subrs(
            cff_buf,
            fontdicts,
            crate::client::W36a02Buf::new(&fdsel_fmt0),
            0,
        );
        assert_eq!(
            crate::client::w36a02_cff_index_get(subrs0, 0).data,
            b"subr0"
        );
        let subrs1 = w37a02_cid_get_glyph_subrs(
            cff_buf,
            fontdicts,
            crate::client::W36a02Buf::new(&fdsel_fmt0),
            1,
        );
        assert_eq!(
            crate::client::w36a02_cff_index_get(subrs1, 0).data,
            b"subr1"
        );

        // Format 3 FDSelect: fmt=3, nranges=2, start=0,
        // range0: fd=0, end=5; range1: fd=1, end=10
        let fdsel_fmt3 = [
            0x03, 0x00, 0x02, 0x00, 0x00, 0x00, 0x00, 0x05, 0x01, 0x00, 0x0a,
        ];
        let r_g4 = w37a02_cid_get_glyph_subrs(
            cff_buf,
            fontdicts,
            crate::client::W36a02Buf::new(&fdsel_fmt3),
            4,
        );
        assert_eq!(crate::client::w36a02_cff_index_get(r_g4, 0).data, b"subr0");
        let r_g5 = w37a02_cid_get_glyph_subrs(
            cff_buf,
            fontdicts,
            crate::client::W36a02Buf::new(&fdsel_fmt3),
            5,
        );
        assert_eq!(crate::client::w36a02_cff_index_get(r_g5, 0).data, b"subr1");
        // Out-of-range glyph returns empty subrs buffer.
        let r_oob = w37a02_cid_get_glyph_subrs(
            cff_buf,
            fontdicts,
            crate::client::W36a02Buf::new(&fdsel_fmt3),
            10,
        );
        assert!(r_oob.data.is_empty());
    }

    #[test]
    fn validate_utf32_scalar_boundaries() {
        let mut out = 0x1234_5678;
        assert_eq!(w37a02_validate_utf32_scalar(0, &mut out), 0);
        assert_eq!(out, 0);
        assert_eq!(w37a02_validate_utf32_scalar(0xd7ff, &mut out), 0);
        assert_eq!(out, 0xd7ff);
        assert_eq!(w37a02_validate_utf32_scalar(0xe000, &mut out), 0);
        assert_eq!(out, 0xe000);
        assert_eq!(w37a02_validate_utf32_scalar(0x10_fffd, &mut out), 0);
        assert_eq!(out, 0x10_fffd);

        // Surrogates, noncharacters, and out-of-range values fail with 3.
        out = 0x99;
        for bad in [
            0xd800, 0xdfff, 0xfdd0, 0xfdef, 0xfffe, 0xffff, 0x10_fffe, 0x10_ffff, 0x11_0000,
        ] {
            assert_eq!(w37a02_validate_utf32_scalar(bad, &mut out), 3);
            assert_eq!(out, 0x99);
        }
    }
}
