#![allow(unused_imports)]
use super::super::*;

// ===========================================================================
// Merged from src/wave39/agent01.rs
// ===========================================================================
// Wave 39 translation batch 01 (staging).
//
// Window: queue: 20 addresses, module `runtime.rs`.
// Translated: `0x007af8a0`, `0x00c27aa0`, `0x00c27b80`, `0x00c27e10`,
// `0x00c27ea0`, `0x00c27f60`, `0x00c28060`, `0x00c2c900`, `0x00c2cb90`,
// `0x00c2ccc0`, `0x00c2ce10`, `0x00c2cf50`, `0x00c2d630`, `0x00c2dfa0`,
// `0x00c2e180`, `0x00c2f380`, `0x00c2f830`, `0x00c30ca0`, `0x00c44be0`,
// `0x00c44fd0`.

/// Shared helper for trivial `pm_gl` / `pm_dx11` resource constructors that
/// only allocate a 1-dword object holding the atomic ID from `FUN_00c12700`.
fn w39a01_alloc_id_only(next_id: impl FnOnce() -> u32) -> (u64, u32) {
    (0, next_id())
}

/// Shared HRESULT check for `pm_dx11` / `pm_dx12` creation calls: when `hr < 0`,
/// resolves `0x887a_0005` (`DXGI_ERROR_DEVICE_REMOVED`, `-0x7785_fffb`) via
/// `get_removed_reason`, notifies `on_error`, and returns `Err(hr)`.
fn w39a01_check_hr(
    hr: i32,
    get_removed_reason: impl FnOnce() -> i32,
    on_error: impl FnOnce(i32),
) -> Result<(), i32> {
    if hr < 0 {
        let resolved = if hr == -0x7785_fffb {
            get_removed_reason()
        } else {
            hr
        };
        on_error(resolved);
        return Err(resolved);
    }
    Ok(())
}

fn w39a01_read_u32_le(bytes: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes([
        bytes[offset],
        bytes[offset + 1],
        bytes[offset + 2],
        bytes[offset + 3],
    ])
}

fn w39a01_read_i32_le(bytes: &[u8], offset: usize) -> i32 {
    w39a01_read_u32_le(bytes, offset) as i32
}

fn w39a01_read_i16_le(bytes: &[u8], offset: usize) -> i16 {
    i16::from_le_bytes([bytes[offset], bytes[offset + 1]])
}

/// `0x007af8a0`: toggles the cached option byte at `+0x04` of the option
/// singleton (`FUN_007aefe0`).  Reads the current flag via `FUN_007af730`
/// (`FUN_00a8de20` readiness check + `+0x04` byte), computes `target = (cur == 0)`,
/// and publishes `target` via `FUN_007af760` (which gates enabling on all five
/// `DAT_00f30ef0..=DAT_00f30ef4` bytes being non-zero).
#[allow(clippy::too_many_arguments)]
pub fn w39a01_toggle_option_flag(
    gates: [u8; 5],
    guard_present: bool,
    obj_flag_60: &mut bool,
    is_ready: impl FnOnce() -> bool,
    read_byte4: impl FnOnce() -> u8,
    precheck: impl FnOnce(u8) -> bool,
    second_check: impl FnOnce(u8) -> bool,
    on_lock_slot: impl FnOnce(),
    on_apply: impl FnOnce(u8),
    on_commit: impl FnOnce(),
    on_cleanup: impl FnOnce(),
) -> Option<crate::client::W37a01OptionPublishOutcome> {
    let cur = crate::client::w37a01_read_option_flag(is_ready, read_byte4);
    let target = u8::from(cur == 0);
    crate::client::w37a01_publish_option_flag(
        target,
        gates,
        guard_present,
        obj_flag_60,
        precheck,
        second_check,
        on_lock_slot,
        on_apply,
        on_commit,
        on_cleanup,
    )
}

/// `0x00c27aa0`: `pm_gl`-style buffer descriptor constructor (`0x10` bytes, 4
/// dwords).  Assigns `words[0]` via `FUN_00c12700`, packs `desc[0]` (bits
/// `0..=1`), `desc[4..8]` (bits `2..=15`), `desc[8..12]` (bit `16`), and
/// `desc[16..20]` (bits `17..=28`) into `words[2]`, stores `desc[12..16]` in
/// `words[3]`, and allocates backing storage into `words[1]` when
/// `desc[0] < 2`.
pub fn w39a01_gl_create_buffer(
    desc: &[u8; 0x14],
    next_id: impl FnOnce() -> u32,
    alloc_backing: impl FnOnce(u32, u32) -> u32,
) -> (u64, [u32; 4]) {
    let id = next_id();
    let kind = u32::from(desc[0]) & 3;
    let w4 = (w39a01_read_u32_le(desc, 4) << 2) & 0xfffc;
    let w8 = (w39a01_read_u32_le(desc, 8) << 16) & 0x0001_0000;
    let w16 = (w39a01_read_u32_le(desc, 16) << 17) & 0x1ffe_0000;
    let size = w39a01_read_u32_le(desc, 12);
    let backing = if desc[0] < 2 {
        alloc_backing(size, 8)
    } else {
        0
    };
    (0, [id, backing, kind | w4 | w8 | w16, size])
}

/// `0x00c27b80`: allocates a 4-byte (`1`-dword) driver object seeded with
/// `FUN_00c12700` and returns status `0`.
pub fn w39a01_gl_create_id_object_a(next_id: impl FnOnce() -> u32) -> (u64, u32) {
    w39a01_alloc_id_only(next_id)
}

/// `0x00c27e10`: allocates a `0x18`-byte (`6`-dword) sampler/state object seeded
/// with `FUN_00c12700`, packing `desc[0]` (bits `0..=1`) and `desc[1]` (bits
/// `2..=5`) into `words[2]` and copying dwords at `+4`, `+8`, `+12` into
/// `words[3..=5]`.
pub fn w39a01_gl_create_sampler_state(
    desc: &[u8; 0x10],
    next_id: impl FnOnce() -> u32,
) -> (u64, [u32; 6]) {
    let id = next_id();
    let packed = (u32::from(desc[0]) & 3) | ((u32::from(desc[1]) << 2) & 0x3c);
    (
        0,
        [
            id,
            0,
            packed,
            w39a01_read_u32_le(desc, 4),
            w39a01_read_u32_le(desc, 8),
            w39a01_read_u32_le(desc, 12),
        ],
    )
}

/// `0x00c27ea0`: allocates a 4-byte (`1`-dword) driver object seeded with
/// `FUN_00c12700` and returns status `0`.
pub fn w39a01_gl_create_id_object_b(next_id: impl FnOnce() -> u32) -> (u64, u32) {
    w39a01_alloc_id_only(next_id)
}

/// `0x00c27f60`: allocates a `0x10`-byte (`4`-dword) texture descriptor seeded
/// with `FUN_00c12700`.  Packs `(width - 1, height - 1)` into `words[1]`,
/// kind/format/flags/depth-or-layers/mips into `words[2]` (selecting `+0x14`
/// when `desc[0] == 8` and `+0x18` otherwise), and `+0x20`/`+0x04`/`+0x34`/
/// `+0x35` into `words[3]`.
pub fn w39a01_gl_create_texture_desc(
    desc: &[u8; 0x36],
    next_id: impl FnOnce() -> u32,
) -> (u64, [u32; 4]) {
    let id = next_id();
    let w_m1 = w39a01_read_i16_le(desc, 0x0c).wrapping_sub(1) as u16 as u32;
    let h_m1 = w39a01_read_i16_le(desc, 0x10).wrapping_sub(1) as u16 as u32;
    let word1 = w_m1 | (h_m1 << 16);

    let depth_or_layers = if desc[0] == 8 {
        w39a01_read_i32_le(desc, 0x14)
    } else {
        w39a01_read_i32_le(desc, 0x18)
    };
    let mips = w39a01_read_i32_le(desc, 0x1c);
    let word2 = (u32::from(desc[0]) & 0x0f)
        | ((u32::from(desc[8]) << 4) & 0x07f0)
        | ((u32::from(desc[9]) << 11) & 0x0001_f800)
        | (((depth_or_layers.wrapping_sub(1) as u32).wrapping_mul(0x0002_0000)) & 0x0ffe_0000)
        | ((mips.wrapping_sub(1) as u32).wrapping_mul(0x1000_0000));

    let word3 = (u32::from(desc[0x20]) & 7)
        | ((w39a01_read_u32_le(desc, 4) << 3) & 0xf8)
        | ((u32::from(desc[0x34]) << 8) & 0x0100)
        | ((u32::from(desc[0x35]) << 9) & 0x0200);

    (0, [id, word1, word2, word3])
}

/// `0x00c28060`: allocates an 8-byte (`2`-dword) wrapper holding
/// `(FUN_00c12700(), first_word)` and returns status `0`.
pub fn w39a01_gl_create_u32_object(
    first_word: u32,
    next_id: impl FnOnce() -> u32,
) -> (u64, [u32; 2]) {
    (0, [next_id(), first_word])
}

/// Buffer-view creation request shared by `0x00c2c900` (`pm_dx11` SRV) and
/// `0x00c2dfa0` (`pm_dx11` UAV).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct W39a01Dx11BufferViewDesc {
    /// Underlying resource handle (`0` when unbound/null).
    pub resource: u32,
    /// View kind (`0` = raw, `1` = structured, `2` = typed).
    pub kind: u8,
    /// Element/byte offset (`param_2[2]`).
    pub first_elem: u32,
    /// Element/byte count (`param_2[3]`).
    pub num_elems: u32,
    /// Format table index (`param_2[4]` low byte, used when `kind == 2`).
    pub fmt_index: u8,
}

#[allow(clippy::too_many_arguments)]
fn w39a01_dx11_create_buffer_view_common(
    desc: W39a01Dx11BufferViewDesc,
    raw_dim: u32,
    dxgi_fmt_table: &[u32],
    next_id: impl FnOnce() -> u32,
    create_view: impl FnOnce(u32, &[u32; 6]) -> Result<u32, i32>,
    get_removed_reason: impl FnOnce() -> i32,
    on_error: impl FnOnce(i32),
    init_view: impl FnOnce(u32, u32, u32, u32, u32),
) -> Result<(u32, u8), i32> {
    let id = next_id();
    let mut d3d_desc = [0u32; 6];
    let mut stored_fmt = 0u8;

    match desc.kind {
        0 => {
            d3d_desc[0] = 0x27;
            d3d_desc[1] = raw_dim;
            d3d_desc[2] = desc.first_elem >> 2;
            d3d_desc[3] = desc.num_elems >> 2;
            d3d_desc[4] = 1;
        }
        1 => {
            d3d_desc[0] = 0;
            d3d_desc[1] = 1;
            d3d_desc[2] = desc.first_elem;
            d3d_desc[3] = desc.num_elems;
        }
        2 => {
            stored_fmt = desc.fmt_index;
            d3d_desc[0] = dxgi_fmt_table
                .get(desc.fmt_index as usize)
                .copied()
                .unwrap_or(0);
            d3d_desc[1] = 1;
            d3d_desc[2] = desc.first_elem;
            d3d_desc[3] = desc.num_elems;
        }
        _ => {}
    }

    let handle = if desc.resource != 0 {
        let hr = create_view(desc.resource, &d3d_desc);
        match hr {
            Ok(h) => h,
            Err(code) => {
                w39a01_check_hr(code, get_removed_reason, on_error)?;
                0
            }
        }
    } else {
        0
    };

    init_view(handle, 0, 1, 0, 1);
    Ok((id, stored_fmt))
}

/// `0x00c2c900`: `pm_dx11::Device::CreateBufferView` (SRV).  Builds the
/// `D3D11_SHADER_RESOURCE_VIEW_DESC` for kind `0` (raw, `DXGI_FORMAT` `0x27`,
/// `BUFFEREX` `11`, offsets `>> 2`), kind `1` (structured, `0`, `BUFFER` `1`), or
/// kind `2` (`DAT_00e3b0a0[fmt_index]`, `BUFFER` `1`), invokes vtable `+0x1c`
/// when `resource != 0`, and initializes the `0x10`-byte view via `FUN_00c332c0`.
#[allow(clippy::too_many_arguments)]
pub fn w39a01_dx11_create_buffer_srv(
    desc: W39a01Dx11BufferViewDesc,
    dxgi_fmt_table: &[u32],
    next_id: impl FnOnce() -> u32,
    create_srv: impl FnOnce(u32, &[u32; 6]) -> Result<u32, i32>,
    get_removed_reason: impl FnOnce() -> i32,
    on_error: impl FnOnce(i32),
    init_view: impl FnOnce(u32, u32, u32, u32, u32),
) -> Result<u32, i32> {
    let (id, _) = w39a01_dx11_create_buffer_view_common(
        desc,
        0x0b,
        dxgi_fmt_table,
        next_id,
        create_srv,
        get_removed_reason,
        on_error,
        init_view,
    )?;
    Ok(id)
}

/// `0x00c2cb90`: allocates a `0x20`-byte (`8`-dword) `pm_dx11` state/context
/// object seeded with `FUN_00c12700`, storing `device_handle` (`[1]`),
/// `allocator_handle` (`[2]`), `8` (`[4]`), and `1.0f32` (`0x3f80_0000`, `[7]`).
pub fn w39a01_dx11_create_context_obj(
    device_handle: u32,
    allocator_handle: u32,
    next_id: impl FnOnce() -> u32,
) -> (u64, [u32; 8]) {
    (
        0,
        [
            next_id(),
            device_handle,
            allocator_handle,
            0,
            8,
            0,
            0,
            0x3f80_0000,
        ],
    )
}

/// `0x00c2ccc0`: allocates a `0x10`-byte (`4`-dword) view-alias object seeded
/// with `FUN_00c12700`.  When `target` is `Some((com_ptr, w2, w3))`, invokes
/// `add_ref(com_ptr)` if `com_ptr != 0` and copies `(com_ptr, w2, w3)` into
/// `words[1..=3]`.
pub fn w39a01_dx11_create_target_view_ref(
    target: Option<(u32, u32, u32)>,
    next_id: impl FnOnce() -> u32,
    add_ref: impl FnOnce(u32),
) -> (u64, [u32; 4]) {
    let id = next_id();
    match target {
        Some((com_ptr, w2, w3)) => {
            if com_ptr != 0 {
                add_ref(com_ptr);
            }
            (0, [id, com_ptr, w2, w3])
        }
        None => (0, [id, 0, 0, 0]),
    }
}

/// `0x00c2ce10`: allocates a `0x20`-byte (`8`-dword) `pm_dx11` fence object
/// seeded with `FUN_00c12700`, invokes `ID3D11Device5::CreateFence(0)`
/// (vtable `+0x60`), resolves `0x887a_0005` via `get_removed_reason` on error,
/// and forwards the created fence handle to `on_context_attach` (vtable `+0x70`).
pub fn w39a01_dx11_create_fence(
    next_id: impl FnOnce() -> u32,
    create_fence: impl FnOnce(u64) -> Result<u32, i32>,
    get_removed_reason: impl FnOnce() -> i32,
    on_error: impl FnOnce(i32),
    on_context_attach: impl FnOnce(u32),
    on_cleanup: impl FnOnce(),
) -> Result<[u32; 8], i32> {
    let id = next_id();
    let res = match create_fence(0) {
        Ok(fence_handle) => {
            on_context_attach(fence_handle);
            Ok([id, fence_handle, 0, 0, 0, 0, 0, 0])
        }
        Err(hr) => {
            w39a01_check_hr(hr, get_removed_reason, on_error)?;
            unreachable!()
        }
    };
    on_cleanup();
    res
}

/// Descriptor layout constructed by [`w39a01_dx11_create_descriptor_table`]
/// (`0x00c2cf50`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct W39a01Dx11DescriptorTable {
    pub id: u32,
    /// `total_items` 3-dword entries (`entries[i][0]` initialized to `0`).
    pub entries: Vec<[u32; 3]>,
    /// Per-group `(running_offset, item_count)` spans.
    pub spans: Vec<(u32, u32)>,
}

/// `0x00c2cf50`: allocates and initializes a descriptor-table block seeded with
/// `FUN_00c12700` for `groups` (`12`-byte `[u32; 3]` items whose third dword is
/// the group element count).  Sums all element counts into `entries.len()`,
/// zeroes `entries[i][0]`, and records `(running_offset, count)` spans.
pub fn w39a01_dx11_create_descriptor_table(
    groups: &[[u32; 3]],
    next_id: impl FnOnce() -> u32,
) -> (u64, W39a01Dx11DescriptorTable) {
    let mut total_items = 0u32;
    for g in groups {
        total_items = total_items.wrapping_add(g[2]);
    }
    let id = next_id();
    let entries = vec![[0u32; 3]; total_items as usize];
    let mut spans = Vec::with_capacity(groups.len());
    let mut offset = 0u32;
    for g in groups {
        spans.push((offset, g[2]));
        offset = offset.wrapping_add(g[2]);
    }
    (0, W39a01Dx11DescriptorTable { id, entries, spans })
}

/// `0x00c2d630`: allocates a 4-byte (`1`-dword) driver object seeded with
/// `FUN_00c12700` and returns status `0`.
pub fn w39a01_dx11_create_id_object(next_id: impl FnOnce() -> u32) -> (u64, u32) {
    w39a01_alloc_id_only(next_id)
}

/// `0x00c2dfa0`: `pm_dx11::Device::CreateBufferUav` (UAV).  Builds the
/// `D3D11_UNORDERED_ACCESS_VIEW_DESC` for kind `0` (raw, `0x27`, `BUFFER` `1`,
/// offsets `>> 2`, flags `1`), kind `1` (structured, `0`, `BUFFER` `1`), or
/// kind `2` (`DAT_00e3b0a0[fmt_index]`, `BUFFER` `1`, storing `fmt_index` at
/// `+0x10`), invokes vtable `+0x20` when `resource != 0`, and initializes via
/// `FUN_00c332c0`.
#[allow(clippy::too_many_arguments)]
pub fn w39a01_dx11_create_buffer_uav(
    desc: W39a01Dx11BufferViewDesc,
    dxgi_fmt_table: &[u32],
    next_id: impl FnOnce() -> u32,
    create_uav: impl FnOnce(u32, &[u32; 5]) -> Result<u32, i32>,
    get_removed_reason: impl FnOnce() -> i32,
    on_error: impl FnOnce(i32),
    init_view: impl FnOnce(u32, u32, u32, u32, u32),
) -> Result<(u32, u8), i32> {
    w39a01_dx11_create_buffer_view_common(
        desc,
        1,
        dxgi_fmt_table,
        next_id,
        |res, full| create_uav(res, &[full[0], full[1], full[2], full[3], full[4]]),
        get_removed_reason,
        on_error,
        init_view,
    )
}

/// `0x00c2e180`: `pm_dx11::Device::CreateTextureUav`.  Maps `desc[1]` low byte
/// (`kind`) to `D3D11_UAV_DIMENSION` (`0->2`, `1->3`, `2->4`, `3|6|7->5`,
/// `8->8`) and `desc[1]` byte 1 (`fmt_index`) via `DAT_00e3b0a0`, builds the
/// 5-dword `D3D11_UNORDERED_ACCESS_VIEW_DESC`, calls vtable `+0x20` when
/// `resource != 0`, and initializes the view via `FUN_00c332c0`.
#[allow(clippy::too_many_arguments)]
pub fn w39a01_dx11_create_texture_uav(
    resource: u32,
    desc: &[u32; 7],
    dxgi_fmt_table: &[u32],
    next_id: impl FnOnce() -> u32,
    create_uav: impl FnOnce(u32, &[u32; 5]) -> Result<u32, i32>,
    get_removed_reason: impl FnOnce() -> i32,
    on_error: impl FnOnce(i32),
    on_bad_kind: impl FnOnce(),
    init_view: impl FnOnce(u32, u32, u32, u32, u32),
    on_cleanup: impl FnOnce(),
) -> Result<(u32, u8), i32> {
    let id = next_id();
    let kind = (desc[1] & 0xff) as u8;
    let fmt_index = ((desc[1] >> 8) & 0xff) as u8;
    let fmt = dxgi_fmt_table.get(fmt_index as usize).copied().unwrap_or(0);
    let mip_slice = desc[2];
    let first_slice = desc[4];
    let slice_count = desc[5];

    let mut uav_desc = [fmt, 0, mip_slice, 0, 0];
    match kind {
        0 => uav_desc[1] = 2,
        1 => {
            uav_desc[1] = 3;
            uav_desc[3] = first_slice;
            uav_desc[4] = slice_count;
        }
        2 => uav_desc[1] = 4,
        3 | 6 | 7 => {
            uav_desc[1] = 5;
            uav_desc[3] = first_slice;
            uav_desc[4] = slice_count;
        }
        8 => {
            uav_desc[1] = 8;
            uav_desc[3] = first_slice;
            uav_desc[4] = 0xffff_ffff;
        }
        _ => {
            on_bad_kind();
            return Err(-1);
        }
    }

    let handle = if resource != 0 {
        match create_uav(resource, &uav_desc) {
            Ok(h) => h,
            Err(hr) => {
                let res = w39a01_check_hr(hr, get_removed_reason, on_error);
                on_cleanup();
                res?;
                unreachable!()
            }
        }
    } else {
        0
    };

    init_view(handle, mip_slice, 1, first_slice, slice_count);
    Ok((id, fmt_index))
}

/// One `0x0c`-byte item inside a tag-`0` table passed to
/// [`w39a01_dx11_create_pipeline_layout`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct W39a01Dx11BindingRange {
    pub kind: u8,
    pub slot: u8,
    pub word2: u32,
    pub count: u32,
}

/// One `0x10`-byte table group passed to
/// [`w39a01_dx11_create_pipeline_layout`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum W39a01Dx11LayoutGroup<'a> {
    /// Tag `0`: list of `0x0c`-byte binding ranges.
    Ranges(&'a [W39a01Dx11BindingRange]),
    /// Tag `1`: single inline constant/push entry `(byte4, word8)`.
    Inline { slot: u8, word2: u32 },
    /// Any other tag emits `0` sub-entries.
    Empty,
}

/// One `0x14`-byte sub-entry built by [`w39a01_dx11_create_pipeline_layout`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct W39a01Dx11LayoutSubEntry {
    pub binding_type: u32,
    pub slot: u8,
    pub word2: u32,
    pub count: u32,
    pub offset: u32,
}

/// One `0x14`-byte static sampler slot built by
/// [`w39a01_dx11_create_pipeline_layout`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct W39a01Dx11StaticSampler {
    pub byte_20: u8,
    pub word_24: u32,
    pub handle: u32,
}

/// Complete pipeline-layout descriptor returned by
/// [`w39a01_dx11_create_pipeline_layout`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct W39a01Dx11PipelineLayout {
    pub id: u32,
    pub table_offsets: Vec<u8>,
    pub sub_entries: Vec<W39a01Dx11LayoutSubEntry>,
    pub samplers: Vec<W39a01Dx11StaticSampler>,
}

/// `0x00c2f380`: builds a `pm_dx11` pipeline-layout object seeded with
/// `FUN_00c12700`.  Flattens `groups` into `0x14`-byte sub-entries (mapping
/// range kinds `0..=2` via `table_a`, `3..=5` via `table_b`, `6` to `0x15`, and
/// tag-`1` inline entries to `0x19 + feature_flag_4000000`), records the
/// `groups.len() + 1` cumulative byte offsets, and compiles each `0x28`-byte
/// static sampler via `FUN_00c2f6c0`.
#[allow(clippy::too_many_arguments)]
pub fn w39a01_dx11_create_pipeline_layout(
    groups: &[W39a01Dx11LayoutGroup<'_>],
    sampler_descs: &[[u8; 0x28]],
    feature_flag_4000000: bool,
    table_a: &[u32],
    table_b: &[u32],
    next_id: impl FnOnce() -> u32,
    mut create_sampler: impl FnMut(&[u8; 0x28]) -> Result<u32, (i32, i32)>,
    on_cleanup: impl FnOnce(),
) -> Result<W39a01Dx11PipelineLayout, (i32, i32)> {
    let id = next_id();
    let mut table_offsets = Vec::with_capacity(groups.len() + 1);
    let mut sub_entries = Vec::new();

    for group in groups {
        table_offsets.push(sub_entries.len() as u8);
        match *group {
            W39a01Dx11LayoutGroup::Ranges(ranges) => {
                let mut local_offset = 0u32;
                for r in ranges {
                    let binding_type = match r.kind {
                        0..=2 => table_a.get(r.slot as usize).copied().unwrap_or(0),
                        3..=5 => table_b.get(r.slot as usize).copied().unwrap_or(0),
                        6 => 0x15,
                        _ => 0,
                    };
                    sub_entries.push(W39a01Dx11LayoutSubEntry {
                        binding_type,
                        slot: r.slot,
                        word2: r.word2,
                        count: r.count,
                        offset: local_offset,
                    });
                    local_offset = local_offset.wrapping_add(r.count);
                }
            }
            W39a01Dx11LayoutGroup::Inline { slot, word2 } => {
                sub_entries.push(W39a01Dx11LayoutSubEntry {
                    binding_type: u32::from(feature_flag_4000000) + 0x19,
                    slot,
                    word2,
                    count: 1,
                    offset: 0xffff_ffff,
                });
            }
            W39a01Dx11LayoutGroup::Empty => {}
        }
    }
    table_offsets.push(sub_entries.len() as u8);

    let mut samplers = Vec::with_capacity(sampler_descs.len());
    for raw in sampler_descs {
        let byte_20 = raw[0x20];
        let word_24 = w39a01_read_u32_le(raw, 0x24);
        match create_sampler(raw) {
            Ok(handle) => samplers.push(W39a01Dx11StaticSampler {
                byte_20,
                word_24,
                handle,
            }),
            Err(err) => {
                on_cleanup();
                return Err(err);
            }
        }
    }

    on_cleanup();
    Ok(W39a01Dx11PipelineLayout {
        id,
        table_offsets,
        sub_entries,
        samplers,
    })
}

/// `0x00c2f830`: allocates an 8-byte (`2`-dword) `pm_dx11` sampler object seeded
/// with `FUN_00c12700`, invokes `FUN_00c2f6c0` to build the native sampler
/// handle into `words[1]`, and returns `Ok([id, handle])` or cleans up and
/// returns `Err((code, sub))` on failure.
pub fn w39a01_dx11_create_sampler(
    next_id: impl FnOnce() -> u32,
    create_sampler: impl FnOnce() -> Result<u32, (i32, i32)>,
) -> Result<[u32; 2], (i32, i32)> {
    let id = next_id();
    let handle = create_sampler()?;
    Ok([id, handle])
}

/// `0x00c30ca0`: `pm_dx11::Device::CreateTextureView` (SRV).  Maps format via
/// `FUN_00c24fc0(((desc[2] & 0xff) << 24) | ((desc[1] >> 8) & 0xff_ffff), 0)`,
/// populates the 6-dword `D3D11_SHADER_RESOURCE_VIEW_DESC` (`0->2`, `1->3`,
/// `2->4`, `3->5`, `4->6`, `5->7`, `6->9`, `7->10` with `desc[5] / 6`, `8->8`),
/// calls vtable `+0x1c` when `resource != 0`, and initializes via `FUN_00c332c0`.
#[allow(clippy::too_many_arguments)]
pub fn w39a01_dx11_create_texture_srv(
    resource: u32,
    desc: &[u32; 7],
    next_id: impl FnOnce() -> u32,
    map_format: impl FnOnce(u32, u32) -> u32,
    create_srv: impl FnOnce(u32, &[u32; 6]) -> Result<u32, i32>,
    get_removed_reason: impl FnOnce() -> i32,
    on_error: impl FnOnce(i32),
    init_view: impl FnOnce(u32, u32, u32, u32, u32),
) -> Result<u32, i32> {
    let id = next_id();
    let fmt_key = ((desc[2] & 0xff) << 24) | ((desc[1] >> 8) & 0x00ff_ffff);
    let dxgi_fmt = map_format(fmt_key, 0);
    let kind = (desc[1] & 0xff) as u8;
    let mip_or_slice = desc[2];
    let mip_or_count = desc[3];
    let extra_lo = desc[4];
    let extra_hi = desc[5];

    let mut srv = [dxgi_fmt, 0, 0, 0, 0, 0];
    let write_tail = match kind {
        0 => {
            srv[1] = 2;
            true
        }
        1 => {
            srv[1] = 3;
            srv[4] = extra_lo;
            srv[5] = extra_hi;
            true
        }
        2 => {
            srv[1] = 4;
            true
        }
        3 => {
            srv[1] = 5;
            srv[4] = extra_lo;
            srv[5] = extra_hi;
            true
        }
        4 => {
            srv[1] = 6;
            false
        }
        5 => {
            srv[1] = 7;
            srv[2] = extra_lo;
            srv[3] = extra_hi;
            false
        }
        6 => {
            srv[1] = 9;
            true
        }
        7 => {
            srv[1] = 10;
            srv[4] = extra_lo;
            srv[5] = extra_hi / 6;
            true
        }
        8 => {
            srv[1] = 8;
            true
        }
        _ => false,
    };
    if write_tail {
        srv[2] = mip_or_slice;
        srv[3] = mip_or_count;
    }

    let handle = if resource != 0 {
        match create_srv(resource, &srv) {
            Ok(h) => h,
            Err(hr) => {
                w39a01_check_hr(hr, get_removed_reason, on_error)?;
                unreachable!()
            }
        }
    } else {
        0
    };

    init_view(handle, mip_or_slice, mip_or_count, extra_lo, extra_hi);
    Ok(id)
}

/// Source buffer metadata passed to [`w39a01_dx12_create_buffer_view`]
/// (`0x00c44be0`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct W39a01Dx12SourceBuffer {
    pub resource: u32,
    /// 64-bit GPU virtual address (`+0x08..+0x10`), used for raytracing AS views (`kind == 3`).
    pub gpu_va: u64,
    /// Packed flags dword at `+0x10`; bits `17..=28` (`>> 17 & 0xfff`) hold element stride.
    pub flags_10: u32,
}

/// `D3D12_SHADER_RESOURCE_VIEW_DESC` built by [`w39a01_dx12_create_buffer_view`]
/// (`0x00c44be0`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct W39a01Dx12BufferSrvDesc {
    pub format: u32,
    pub view_dimension: u32,
    pub shader_4_component_mapping: u32,
    pub first_element_or_va: u64,
    pub num_elements: u32,
    pub structure_byte_stride: u32,
    pub flags: u32,
}

/// `0x00c44be0`: `pm_dx12::Device::CreateBufferView`.  Locks mutex `+0x5a0`,
/// assigns `words[0]` via `FUN_00c12700`, allocates a descriptor via
/// `FUN_00c41bd0` (reporting `"AllocDescriptors Failed"` on failure), constructs
/// the `D3D12_SHADER_RESOURCE_VIEW_DESC` with default mapping `0x1688` for
/// kind `0` (raw), `1` (structured), `2` (typed via `DAT_00e3b0a0`), or `3`
/// (`D3D12_SRV_DIMENSION_RAYTRACING_ACCELERATION_STRUCTURE` `11` with
/// `gpu_va + offset` and `resource = 0`), and invokes `CreateShaderResourceView`
/// (vtable `+0x48`).
#[allow(clippy::too_many_arguments)]
pub fn w39a01_dx12_create_buffer_view(
    source: Option<W39a01Dx12SourceBuffer>,
    kind: u8,
    offset: u32,
    count: u32,
    fmt_index: u8,
    dxgi_fmt_table: &[u32],
    lock: impl FnOnce(),
    unlock: impl FnOnce(),
    next_id: impl FnOnce() -> u32,
    alloc_descriptors: impl FnOnce(u32) -> Option<u32>,
    on_alloc_failed: impl FnOnce(),
    create_srv: impl FnOnce(u32, &W39a01Dx12BufferSrvDesc, u32),
) -> Result<(u32, u32, bool), ()> {
    lock();
    let id = next_id();
    let (mut resource, gpu_va, stride) = match source {
        Some(s) => (s.resource, s.gpu_va, (s.flags_10 >> 17) & 0x0fff),
        None => (0, 0, 0),
    };

    let Some(cpu_handle) = alloc_descriptors(1) else {
        on_alloc_failed();
        unlock();
        return Err(());
    };

    let mut srv = W39a01Dx12BufferSrvDesc {
        format: 0,
        view_dimension: 0,
        shader_4_component_mapping: 0x1688,
        first_element_or_va: 0,
        num_elements: 0,
        structure_byte_stride: 0,
        flags: 0,
    };

    match kind {
        0 => {
            srv.format = 0x27;
            srv.view_dimension = 1;
            srv.first_element_or_va = u64::from(offset >> 2);
            srv.num_elements = count >> 2;
            srv.flags = 1;
        }
        1 => {
            srv.format = 0;
            srv.view_dimension = 1;
            srv.first_element_or_va = u64::from(offset);
            srv.num_elements = count;
            srv.structure_byte_stride = stride;
        }
        2 => {
            srv.format = dxgi_fmt_table.get(fmt_index as usize).copied().unwrap_or(0);
            srv.view_dimension = 1;
            srv.first_element_or_va = u64::from(offset);
            srv.num_elements = count;
        }
        3 => {
            srv.format = 0;
            srv.view_dimension = 0x0b;
            srv.first_element_or_va = gpu_va.wrapping_add(u64::from(offset));
            resource = 0;
        }
        _ => {}
    }

    create_srv(resource, &srv, cpu_handle);
    unlock();
    Ok((id, cpu_handle, source.is_some()))
}

/// `0x00c44fd0`: `pm_dx12::Device::CreateCmdPool`.  Locks mutex `+0x5a0`,
/// assigns `words[0]` via `FUN_00c12700`, maps `kind` through `cmd_type_table`
/// (`DAT_00e3cee8`), invokes `CreateCommandAllocator` (vtable `+0x24`),
/// resolves `0x887a_0005` via `get_removed_reason` on failure, and unlocks.
#[allow(clippy::too_many_arguments)]
pub fn w39a01_dx12_create_cmd_pool(
    kind_index: usize,
    cmd_type_table: &[u32],
    lock: impl FnOnce(),
    unlock: impl FnOnce(),
    next_id: impl FnOnce() -> u32,
    create_command_allocator: impl FnOnce(u32) -> Result<u32, i32>,
    get_removed_reason: impl FnOnce() -> i32,
    on_error: impl FnOnce(i32),
    on_cleanup: impl FnOnce(),
) -> Result<[u32; 2], i32> {
    lock();
    let id = next_id();
    let cmd_list_type = cmd_type_table.get(kind_index).copied().unwrap_or(0);
    let res = match create_command_allocator(cmd_list_type) {
        Ok(handle) => Ok([id, handle]),
        Err(hr) => {
            w39a01_check_hr(hr, get_removed_reason, on_error)?;
            unreachable!()
        }
    };
    on_cleanup();
    unlock();
    res
}

#[cfg(test)]
mod tests_wave39_agent01 {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn toggle_option_flag_paths() {
        let mut flag_60 = false;
        // Gate blocked when current byte4 == 0 -> target == 1.
        let blocked = w39a01_toggle_option_flag(
            [1, 1, 0, 1, 1],
            false,
            &mut flag_60,
            || true,
            || 0,
            |_| panic!("precheck must not run when gated"),
            |_| panic!("second_check must not run when gated"),
            || panic!(),
            |_| panic!(),
            || panic!(),
            || panic!(),
        );
        assert_eq!(blocked, None);
        assert!(!flag_60);

        // Current byte4 != 0 -> target == 0 bypasses zero gates and applies 0.
        let applied = RefCell::new(Vec::new());
        let ok = w39a01_toggle_option_flag(
            [0, 0, 0, 0, 0],
            true,
            &mut flag_60,
            || true,
            || 1,
            |v| {
                assert_eq!(v, 0);
                true
            },
            |v| {
                assert_eq!(v, 0);
                false
            },
            || applied.borrow_mut().push("lock"),
            |v| {
                assert_eq!(v, 0);
                applied.borrow_mut().push("apply");
            },
            || applied.borrow_mut().push("commit"),
            || applied.borrow_mut().push("cleanup"),
        )
        .unwrap();
        assert_eq!(ok.state, 2);
        assert!(ok.applied_variant);
        assert!(flag_60);
        assert_eq!(*applied.borrow(), vec!["apply", "commit", "cleanup"]);

        // Not ready -> cur = 0 -> target = 1, gates pass, guard lock path taken.
        flag_60 = false;
        let locked = w39a01_toggle_option_flag(
            [1, 1, 1, 1, 1],
            true,
            &mut flag_60,
            || false,
            || 1,
            |v| {
                assert_eq!(v, 1);
                false
            },
            |_| unreachable!(),
            || {},
            |_| unreachable!(),
            || {},
            || {},
        )
        .unwrap();
        assert_eq!(locked.state, 1);
        assert!(locked.locked_slot_24);
        assert!(flag_60);
    }

    #[test]
    fn gl_buffer_and_id_and_sampler_and_u32() {
        let mut desc = [0u8; 0x14];
        desc[0] = 1; // < 2 -> allocates backing
        desc[4..8].copy_from_slice(&0x1234u32.to_le_bytes());
        desc[8..12].copy_from_slice(&1u32.to_le_bytes());
        desc[12..16].copy_from_slice(&0x400u32.to_le_bytes());
        desc[16..20].copy_from_slice(&0x20u32.to_le_bytes());
        let mut alloc_args = None;
        let (rc, words) = w39a01_gl_create_buffer(
            &desc,
            || 77,
            |sz, align| {
                alloc_args = Some((sz, align));
                0xdead_beef
            },
        );
        assert_eq!(rc, 0);
        assert_eq!(alloc_args, Some((0x400, 8)));
        assert_eq!(
            words,
            [
                77,
                0xdead_beef,
                1 | ((0x1234 << 2) & 0xfffc) | 0x0001_0000 | ((0x20 << 17) & 0x1ffe_0000),
                0x400
            ]
        );

        desc[0] = 2; // >= 2 -> no backing allocation
        let (_, words2) = w39a01_gl_create_buffer(&desc, || 78, |_, _| panic!("must not alloc"));
        assert_eq!(words2[1], 0);
        assert_eq!(words2[2] & 3, 2);

        assert_eq!(w39a01_gl_create_id_object_a(|| 10), (0, 10));
        assert_eq!(w39a01_gl_create_id_object_b(|| 11), (0, 11));
        assert_eq!(w39a01_dx11_create_id_object(|| 12), (0, 12));
        assert_eq!(
            w39a01_gl_create_u32_object(0x55aa, || 13),
            (0, [13, 0x55aa])
        );

        let mut sdesc = [0u8; 0x10];
        sdesc[0] = 0xfe;
        sdesc[1] = 0xab;
        sdesc[4..8].copy_from_slice(&11u32.to_le_bytes());
        sdesc[8..12].copy_from_slice(&22u32.to_le_bytes());
        sdesc[12..16].copy_from_slice(&33u32.to_le_bytes());
        assert_eq!(
            w39a01_gl_create_sampler_state(&sdesc, || 14),
            (0, [14, 0, 2 | ((0x0b << 2) & 0x3c), 11, 22, 33])
        );
    }

    #[test]
    fn gl_texture_desc_packing() {
        let mut tdesc = [0u8; 0x36];
        tdesc[0] = 8; // 3D -> uses +0x14 for depth
        tdesc[4..8].copy_from_slice(&5u32.to_le_bytes());
        tdesc[8] = 0x2a;
        tdesc[9] = 0x15;
        tdesc[0x0c..0x0e].copy_from_slice(&256i16.to_le_bytes());
        tdesc[0x10..0x12].copy_from_slice(&128i16.to_le_bytes());
        tdesc[0x14..0x18].copy_from_slice(&16i32.to_le_bytes());
        tdesc[0x18..0x1c].copy_from_slice(&4i32.to_le_bytes());
        tdesc[0x1c..0x20].copy_from_slice(&6i32.to_le_bytes());
        tdesc[0x20] = 3;
        tdesc[0x34] = 1;
        tdesc[0x35] = 0;

        let (rc, w) = w39a01_gl_create_texture_desc(&tdesc, || 99);
        assert_eq!(rc, 0);
        assert_eq!(w[0], 99);
        assert_eq!(w[1], 255 | (127 << 16));
        assert_eq!(w[2] & 0x0f, 8);
        assert_eq!((w[2] >> 4) & 0x7f, 0x2a);
        assert_eq!((w[2] >> 11) & 0x3f, 0x15);
        assert_eq!((w[2] >> 17) & 0x07ff, 15);
        assert_eq!(w[2] >> 28, 5);
        assert_eq!(w[3], 3 | (5 << 3) | 0x100);

        tdesc[0] = 2; // non-3D -> uses +0x18 for layers
        let (_, w2) = w39a01_gl_create_texture_desc(&tdesc, || 100);
        assert_eq!((w2[2] >> 17) & 0x07ff, 3);
    }

    #[test]
    fn dx11_buffer_views_and_context_and_target_ref() {
        let fmts = [0u32, 0x1c, 0x29];
        let mut captured = None;
        let mut init_args = None;
        let id = w39a01_dx11_create_buffer_srv(
            W39a01Dx11BufferViewDesc {
                resource: 0xaa,
                kind: 0,
                first_elem: 16,
                num_elems: 64,
                fmt_index: 2,
            },
            &fmts,
            || 5,
            |res, d| {
                captured = Some((res, *d));
                Ok(0x501)
            },
            || unreachable!(),
            |_| unreachable!(),
            |h, a, b, c, d| init_args = Some((h, a, b, c, d)),
        )
        .unwrap();
        assert_eq!(id, 5);
        assert_eq!(captured, Some((0xaa, [0x27, 11, 4, 16, 1, 0])));
        assert_eq!(init_args, Some((0x501, 0, 1, 0, 1)));

        let (uav_id, stored_fmt) = w39a01_dx11_create_buffer_uav(
            W39a01Dx11BufferViewDesc {
                resource: 0,
                kind: 2,
                first_elem: 3,
                num_elems: 9,
                fmt_index: 2,
            },
            &fmts,
            || 6,
            |_, _| panic!("must not call create_uav when resource == 0"),
            || unreachable!(),
            |_| unreachable!(),
            |h, _, _, _, _| assert_eq!(h, 0),
        )
        .unwrap();
        assert_eq!((uav_id, stored_fmt), (6, 2));

        let mut reported = None;
        let err = w39a01_dx11_create_buffer_srv(
            W39a01Dx11BufferViewDesc {
                resource: 1,
                kind: 1,
                first_elem: 0,
                num_elems: 8,
                fmt_index: 0,
            },
            &fmts,
            || 7,
            |_, _| Err(-0x7785_fffb),
            || -0x7785_fff9,
            |e| reported = Some(e),
            |_, _, _, _, _| unreachable!(),
        )
        .unwrap_err();
        assert_eq!(err, -0x7785_fff9);
        assert_eq!(reported, Some(-0x7785_fff9));

        assert_eq!(
            w39a01_dx11_create_context_obj(0x11, 0x22, || 8),
            (0, [8, 0x11, 0x22, 0, 8, 0, 0, 0x3f80_0000])
        );

        let mut add_ref_arg = None;
        assert_eq!(
            w39a01_dx11_create_target_view_ref(
                Some((0x33, 44, 55)),
                || 9,
                |p| add_ref_arg = Some(p)
            ),
            (0, [9, 0x33, 44, 55])
        );
        assert_eq!(add_ref_arg, Some(0x33));
        assert_eq!(
            w39a01_dx11_create_target_view_ref(None, || 10, |_| panic!()),
            (0, [10, 0, 0, 0])
        );
    }

    #[test]
    fn dx11_fence_and_descriptor_table() {
        let mut attached = None;
        let mut cleaned = false;
        let obj = w39a01_dx11_create_fence(
            || 21,
            |init| {
                assert_eq!(init, 0);
                Ok(0xf00)
            },
            || unreachable!(),
            |_| unreachable!(),
            |h| attached = Some(h),
            || cleaned = true,
        )
        .unwrap();
        assert_eq!(obj, [21, 0xf00, 0, 0, 0, 0, 0, 0]);
        assert_eq!(attached, Some(0xf00));
        assert!(cleaned);

        // Exercise >8 groups to verify unrolled sum and span offsets.
        let groups = [
            [0, 0, 2],
            [0, 0, 3],
            [0, 0, 1],
            [0, 0, 4],
            [0, 0, 0],
            [0, 0, 2],
            [0, 0, 5],
            [0, 0, 1],
            [0, 0, 3],
            [0, 0, 2],
            [0, 0, 1],
        ];
        let (rc, tbl) = w39a01_dx11_create_descriptor_table(&groups, || 30);
        assert_eq!(rc, 0);
        assert_eq!(tbl.id, 30);
        assert_eq!(tbl.entries.len(), 24);
        assert_eq!(tbl.spans.len(), 11);
        assert_eq!(tbl.spans[0], (0, 2));
        assert_eq!(tbl.spans[4], (10, 0));
        assert_eq!(tbl.spans[10], (23, 1));
    }

    #[test]
    fn dx11_texture_views_and_pipeline_layout_and_sampler() {
        let fmts = [0u32, 0x1c, 0x3d];
        let mut uav_seen = None;
        let (uid, fidx) = w39a01_dx11_create_texture_uav(
            0x77,
            &[0, 0x0208, 2, 1, 3, 5, 0], // kind=8 (3D), fmt=2
            &fmts,
            || 40,
            |_, d| {
                uav_seen = Some(*d);
                Ok(0x901)
            },
            || unreachable!(),
            |_| unreachable!(),
            || unreachable!(),
            |h, a, b, c, d| assert_eq!((h, a, b, c, d), (0x901, 2, 1, 3, 5)),
            || unreachable!(),
        )
        .unwrap();
        assert_eq!((uid, fidx), (40, 2));
        assert_eq!(uav_seen, Some([0x3d, 8, 2, 3, 0xffff_ffff]));

        // Texture SRV cubearray divides slice count by 6, whereas kind 5 skips tail overwrite.
        let mut srv_seen = None;
        let srv_id = w39a01_dx11_create_texture_srv(
            0x88,
            &[0, 0x0207, 1, 4, 2, 18, 0],
            || 41,
            |key, zero| {
                assert_eq!(key, (1 << 24) | 2);
                assert_eq!(zero, 0);
                0x57
            },
            |_, d| {
                srv_seen = Some(*d);
                Ok(0x902)
            },
            || unreachable!(),
            |_| unreachable!(),
            |h, a, b, c, d| assert_eq!((h, a, b, c, d), (0x902, 1, 4, 2, 18)),
        )
        .unwrap();
        assert_eq!(srv_id, 41);
        assert_eq!(srv_seen, Some([0x57, 10, 1, 4, 2, 3]));

        let mut srv_ms = None;
        w39a01_dx11_create_texture_srv(
            0x89,
            &[0, 0x0105, 9, 9, 12, 24, 0],
            || 42,
            |_, _| 0x1c,
            |_, d| {
                srv_ms = Some(*d);
                Ok(0x903)
            },
            || unreachable!(),
            |_| unreachable!(),
            |_, _, _, _, _| {},
        )
        .unwrap();
        assert_eq!(srv_ms, Some([0x1c, 7, 12, 24, 0, 0]));

        let table_a = [100, 101];
        let table_b = [200, 201];
        let ranges = [
            W39a01Dx11BindingRange {
                kind: 1,
                slot: 1,
                word2: 7,
                count: 3,
            },
            W39a01Dx11BindingRange {
                kind: 4,
                slot: 0,
                word2: 8,
                count: 2,
            },
            W39a01Dx11BindingRange {
                kind: 6,
                slot: 0,
                word2: 9,
                count: 1,
            },
        ];
        let groups = [
            W39a01Dx11LayoutGroup::Ranges(&ranges),
            W39a01Dx11LayoutGroup::Empty,
            W39a01Dx11LayoutGroup::Inline {
                slot: 2,
                word2: 0x33,
            },
        ];
        let mut sraw = [0u8; 0x28];
        sraw[0x20] = 5;
        sraw[0x24..0x28].copy_from_slice(&0x1234_5678u32.to_le_bytes());
        let mut cleaned_layout = false;
        let layout = w39a01_dx11_create_pipeline_layout(
            &groups,
            &[sraw],
            true,
            &table_a,
            &table_b,
            || 50,
            |_| Ok(0x777),
            || cleaned_layout = true,
        )
        .unwrap();
        assert!(cleaned_layout);
        assert_eq!(layout.id, 50);
        assert_eq!(layout.table_offsets, vec![0, 3, 3, 4]);
        assert_eq!(layout.sub_entries[0].binding_type, 101);
        assert_eq!(layout.sub_entries[1].offset, 3);
        assert_eq!(layout.sub_entries[2].binding_type, 0x15);
        assert_eq!(layout.sub_entries[3].binding_type, 0x1a);
        assert_eq!(layout.sub_entries[3].offset, 0xffff_ffff);
        assert_eq!(
            layout.samplers,
            vec![W39a01Dx11StaticSampler {
                byte_20: 5,
                word_24: 0x1234_5678,
                handle: 0x777,
            }]
        );

        assert_eq!(
            w39a01_dx11_create_sampler(|| 51, || Ok(0x888)),
            Ok([51, 0x888])
        );
        assert_eq!(
            w39a01_dx11_create_sampler(|| 52, || Err((-1, 2))),
            Err((-1, 2))
        );
    }

    #[test]
    fn dx12_buffer_view_and_cmd_pool() {
        let fmts = [0u32, 0x1c];
        let mut locked = 0;
        let mut unlocked = 0;
        let mut srv_seen = None;
        let ok = w39a01_dx12_create_buffer_view(
            Some(W39a01Dx12SourceBuffer {
                resource: 0x444,
                gpu_va: 0x0001_ffff_ffff_fff0,
                flags_10: 0x0020 << 17,
            }),
            3,
            0x20,
            0,
            0,
            &fmts,
            || locked += 1,
            || unlocked += 1,
            || 60,
            |n| {
                assert_eq!(n, 1);
                Some(0xabc0)
            },
            || unreachable!(),
            |res, d, cpu| srv_seen = Some((res, *d, cpu)),
        )
        .unwrap();
        assert_eq!(ok, (60, 0xabc0, true));
        assert_eq!((locked, unlocked), (1, 1));
        let (res, d, cpu) = srv_seen.unwrap();
        assert_eq!(res, 0); // raytracing AS sets resource = 0
        assert_eq!(cpu, 0xabc0);
        assert_eq!(d.view_dimension, 0x0b);
        assert_eq!(d.shader_4_component_mapping, 0x1688);
        assert_eq!(d.first_element_or_va, 0x0002_0000_0000_0010);

        let mut alloc_failed = false;
        let fail = w39a01_dx12_create_buffer_view(
            None,
            0,
            8,
            16,
            0,
            &fmts,
            || locked += 1,
            || unlocked += 1,
            || 61,
            |_| None,
            || alloc_failed = true,
            |_, _, _| unreachable!(),
        );
        assert_eq!(fail, Err(()));
        assert!(alloc_failed);
        assert_eq!((locked, unlocked), (2, 2));

        let cmd_types = [0, 2, 3];
        let mut l2 = 0;
        let mut u2 = 0;
        let mut c2 = 0;
        let pool = w39a01_dx12_create_cmd_pool(
            1,
            &cmd_types,
            || l2 += 1,
            || u2 += 1,
            || 70,
            |ty| {
                assert_eq!(ty, 2);
                Ok(0xcafe)
            },
            || unreachable!(),
            |_| unreachable!(),
            || c2 += 1,
        )
        .unwrap();
        assert_eq!(pool, [70, 0xcafe]);
        assert_eq!((l2, u2, c2), (1, 1, 1));
    }
}
