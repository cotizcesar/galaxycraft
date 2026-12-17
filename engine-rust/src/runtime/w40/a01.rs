#![allow(unused_imports)]
use super::super::*;

// ===========================================================================
// Merged from src/wave40/agent01.rs
// ===========================================================================
// Wave 40 translation batch 01 (staging).
//
// Window: queue: 18 addresses, module `runtime.rs`.
// Translated (18): `0x00c24fc0`, `0x00c25780`, `0x00c29d60`, `0x00c2a2e0`,
// `0x00c332c0`, `0x00c3f000`, `0x00c40a90`, `0x00c40bc0`, `0x00c40e90`,
// `0x00c41bd0`, `0x00c58df0`, `0x00c5d5e0`, `0x00c5f9e0`, `0x00c76630`,
// `0x00c76650`, `0x00c784e0`, `0x00c78dc0`, `0x00c79ad0`.

/// Status pair `(code, extra)` returned by `pm_dx12` and `pm_gles` helpers
/// (`(0, 0)` on success).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct W40a01Status {
    pub code: u32,
    pub extra: u32,
}

impl W40a01Status {
    pub const OK: Self = Self { code: 0, extra: 0 };
}

/// `0x00c24fc0`: maps an engine texture/buffer format index (`0..=0xff`) to a
/// `DXGI_FORMAT` value, handling the five special cases `0x75..=0x79` directly
/// (`0x78` and `0x79` depend on `flag != 0`) and indexing `dxgi_fmt_table`
/// (`DAT_00e3b0a0`) for all other values.
pub fn w40a01_dxgi_format_lookup(fmt_index: u8, flag: i32, dxgi_fmt_table: &[u32]) -> u32 {
    match fmt_index {
        0x75 => 0x38,
        0x76 => 0x29,
        0x77 => 0x2e,
        0x78 => {
            if flag != 0 {
                0x2f
            } else {
                0x2e
            }
        }
        0x79 => {
            if flag != 0 {
                0x16
            } else {
                0x15
            }
        }
        _ => dxgi_fmt_table.get(fmt_index as usize).copied().unwrap_or(0),
    }
}

/// `0x00c25780`: translates a Windows/DXGI `HRESULT` into a `(code, extra)`
/// status pair: `0` -> `(0, 0)`, `E_OUTOFMEMORY` (`0x8007_000e`) -> `(2,
/// 0x8007_000e)`, `DXGI_ERROR_INVALID_CALL` / `DEVICE_REMOVED` / `DEVICE_HUNG` /
/// `DEVICE_RESET` / `0x887a_0020` -> `(3, hr)`, and any other `HRESULT` ->
/// `(1, hr)`.
pub fn w40a01_map_dxgi_hresult(hr: i32) -> W40a01Status {
    const E_OUTOFMEMORY: i32 = -0x7ff8_fff2;
    const DXGI_ERROR_INVALID_CALL: i32 = -0x7785_ffff;
    const DXGI_ERROR_DEVICE_REMOVED: i32 = -0x7785_fffb;
    const DXGI_ERROR_ACCESS_DENIED_OR_WAIT: i32 = -0x7785_ffe0;

    if hr < -0x7785_fff8 {
        if hr < DXGI_ERROR_DEVICE_REMOVED {
            if hr == E_OUTOFMEMORY {
                return W40a01Status {
                    code: 2,
                    extra: 0x8007_000e,
                };
            }
            if hr != DXGI_ERROR_INVALID_CALL {
                return W40a01Status {
                    code: 1,
                    extra: hr as u32,
                };
            }
        }
        W40a01Status {
            code: 3,
            extra: hr as u32,
        }
    } else if hr != DXGI_ERROR_ACCESS_DENIED_OR_WAIT {
        if hr == 0 {
            W40a01Status::OK
        } else {
            W40a01Status {
                code: 1,
                extra: hr as u32,
            }
        }
    } else {
        W40a01Status {
            code: 3,
            extra: hr as u32,
        }
    }
}

fn cleanup_com_obj_inner(
    obj: Option<(u32, &mut u32)>,
    release_com: impl FnOnce(u32),
    free_obj: impl FnOnce(u32),
) {
    if let Some((obj_id, com_ptr)) = obj {
        if *com_ptr != 0 {
            release_com(*com_ptr);
            *com_ptr = 0;
        }
        free_obj(obj_id);
    }
}

/// `0x00c29d60`: scope-exit cleanup guard for a single COM-backed object.  When
/// `active` is true and `obj` is `Some((obj_id, com_ptr))`, releases a non-zero
/// COM pointer (vtable `+8`), clears it to `0`, and returns the object to the
/// pool allocator (vtable `+0x10`).
pub fn w40a01_cleanup_com_obj(
    active: bool,
    obj: Option<(u32, &mut u32)>,
    release_com: impl FnOnce(u32),
    free_obj: impl FnOnce(u32),
) {
    if active {
        cleanup_com_obj_inner(obj, release_com, free_obj);
    }
}

/// `0x00c2a2e0`: scope-exit cleanup guard for a `0x14`-byte-strided array of
/// entries whose COM pointer sits at dword index `2` (`+8`).  When `active` is
/// true and `obj` is `Some((obj_id, entries))`, releases and zeroes each
/// non-zero COM pointer in `entries`, then frees `obj_id` (vtable `+0x10`).
pub fn w40a01_cleanup_com_array(
    active: bool,
    obj: Option<(u32, &mut [[u32; 5]])>,
    mut release_com: impl FnMut(u32),
    free_obj: impl FnOnce(u32),
) {
    if !active {
        return;
    }
    if let Some((obj_id, entries)) = obj {
        for entry in entries.iter_mut() {
            if entry[2] != 0 {
                release_com(entry[2]);
                entry[2] = 0;
            }
        }
        free_obj(obj_id);
    }
}

/// Header words (`+0x00..+0x0c`) of a `pm_dx11` view initialized by
/// `w40a01_dx11_init_view_header`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct W40a01Dx11ViewHeader {
    pub view_ptr: u32,
    pub resource_hash: u32,
    pub packed_subresources: u32,
}

/// `0x00c332c0`: initializes a `pm_dx11` view header (`+0x00` view pointer,
/// `+0x04` Murmur3 `fmix32` hash of the underlying `ID3D11Resource` obtained via
/// vtable `+0x1c` and released via `+8`, `+0x08` packed mip/slice range keeping
/// bits `30..=31`).
#[allow(clippy::too_many_arguments)]
pub fn w40a01_dx11_init_view_header(
    header: &mut W40a01Dx11ViewHeader,
    view_ptr: u32,
    first_mip: u32,
    mip_count: i32,
    first_slice: u32,
    slice_count: i32,
    get_resource: impl FnOnce(u32) -> u32,
    release_resource: impl FnOnce(u32),
) {
    let res_ptr = if view_ptr != 0 {
        let r = get_resource(view_ptr);
        release_resource(r);
        r
    } else {
        0
    };
    header.view_ptr = view_ptr;

    let mut h = ((res_ptr >> 16) ^ res_ptr).wrapping_mul(0x85eb_ca6b);
    h = ((h >> 13) ^ h).wrapping_mul(0xc2b2_ae35);
    header.resource_hash = (h >> 16) ^ h;

    let last_mip = (mip_count.wrapping_sub(1) as u32).wrapping_add(first_mip) & 0xf;
    let last_slice = (slice_count.wrapping_sub(1) as u32).wrapping_add(first_slice) & 0x7ff;
    header.packed_subresources = (((((last_slice << 11) | (first_slice & 0x7ff)) << 4) | last_mip)
        << 4)
        | (header.packed_subresources & 0xc000_0000)
        | (first_mip & 0xf);
}

/// Texture-view descriptor fields (`+0x04..+0x18`) populated with source
/// texture defaults by `w40a01_fill_tex_view_defaults`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct W40a01TexViewDesc {
    pub kind: u8,
    pub format: u8,
    pub mip_start: i32,
    pub mip_count: i32,
    pub first_slice: i32,
    pub slice_count: i32,
}

/// `0x00c3f000`: fills sentinel fields in a texture-view descriptor from the
/// source texture's packed dword at `+4` (`kind` `9` -> `info & 0xf`, `format`
/// `b'z'` (`0x7a`) -> `(info >> 4) & 0x7f`, `mip_count == 0` ->
/// `(info >> 28) - mip_start + 1`, `slice_count == 0` -> array size `(1` for
/// kind `8`, else `((info >> 17) & 0x7ff) + 1)`, multiplied by `6` for cube
/// kinds `6`/`7`, minus `first_slice`).
pub fn w40a01_fill_tex_view_defaults(desc: &mut W40a01TexViewDesc, packed_tex_info: u32) {
    let tex_kind = (packed_tex_info & 0xf) as u8;
    if desc.kind == 9 {
        desc.kind = tex_kind;
    }
    if desc.format == b'z' {
        desc.format = ((packed_tex_info >> 4) & 0x7f) as u8;
    }
    if desc.mip_count == 0 {
        desc.mip_count = (packed_tex_info >> 0x1c)
            .wrapping_sub(desc.mip_start as u32)
            .wrapping_add(1) as i32;
    }
    if desc.slice_count == 0 {
        let mut total_slices = if tex_kind == 8 {
            1i32
        } else {
            (((packed_tex_info >> 17) & 0x7ff) as i32).wrapping_add(1)
        };
        if tex_kind == 6 || tex_kind == 7 {
            total_slices = total_slices.wrapping_mul(6);
        }
        desc.slice_count = total_slices.wrapping_sub(desc.first_slice);
    }
}

/// `0x00c40a90`: mutex-locked (`FUN_00a0bc70`/`FUN_00a0bc80` on `device + 0x5a0`)
/// scope-exit cleanup guard for a single COM-backed object.  Releases any
/// non-zero COM pointer at `+4`, clears it, and frees `obj_id` (vtable `+0x10`).
pub fn w40a01_locked_cleanup_com_obj(
    active: bool,
    obj: Option<(u32, &mut u32)>,
    lock: impl FnOnce(),
    release_com: impl FnOnce(u32),
    free_obj: impl FnOnce(u32),
    unlock: impl FnOnce(),
) {
    if !active {
        return;
    }
    lock();
    cleanup_com_obj_inner(obj, release_com, free_obj);
    unlock();
}

/// `0x00c40bc0`: mutex-locked (`FUN_00a0bc70`/`FUN_00a0bc80` on `device + 0x5a0`)
/// scope-exit cleanup guard that returns `alloc_ptr` (`+8`) via the slab
/// allocator (`FUN_00c5f9e0`) and frees `obj_id` (vtable `+0x10`).
pub fn w40a01_locked_cleanup_single_alloc(
    active: bool,
    obj: Option<(u32, u32)>,
    lock: impl FnOnce(),
    free_alloc: impl FnOnce(u32),
    free_obj: impl FnOnce(u32),
    unlock: impl FnOnce(),
) {
    if !active {
        return;
    }
    lock();
    if let Some((obj_id, alloc_ptr)) = obj {
        free_alloc(alloc_ptr);
        free_obj(obj_id);
    }
    unlock();
}

/// `0x00c40e90`: mutex-locked (`FUN_00a0bc70`/`FUN_00a0bc80` on `device + 0x5a0`)
/// scope-exit cleanup guard that returns both allocations (`+0x0c` and `+0x18`)
/// via the slab allocator (`FUN_00c5f9e0`) and frees `obj_id` (vtable `+0x10`).
pub fn w40a01_locked_cleanup_dual_alloc(
    active: bool,
    obj: Option<(u32, u32, u32)>,
    lock: impl FnOnce(),
    mut free_alloc: impl FnMut(u32),
    free_obj: impl FnOnce(u32),
    unlock: impl FnOnce(),
) {
    if !active {
        return;
    }
    lock();
    if let Some((obj_id, alloc_a, alloc_b)) = obj {
        free_alloc(alloc_a);
        free_alloc(alloc_b);
        free_obj(obj_id);
    }
    unlock();
}

/// Allocated DX12 CPU/GPU descriptor handle pair produced by
/// `w40a01_dx12_alloc_descriptors`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct W40a01Dx12DescriptorAlloc {
    pub cpu_handle: u32,
    pub cpu_block_token: u32,
    pub gpu_handle: u64,
    pub gpu_block_token: u32,
}

/// `0x00c41bd0`: allocates `count` contiguous descriptors from a DX12
/// descriptor heap (`FUN_00c5f610`), invoking `reclaim` (`FUN_00c4ec80`) and
/// retrying once on initial failure, then offsets `cpu_base` (`+0x68`) and
/// 64-bit `gpu_base` (`+0x70/+0x74`) by `block_index * stride` (`+0x94`).
pub fn w40a01_dx12_alloc_descriptors(
    count: u32,
    param_4: u32,
    stride: u32,
    cpu_base: u32,
    gpu_base: u64,
    mut try_alloc: impl FnMut(u32, u32, u32) -> Option<(u32, u32)>,
    reclaim: impl FnOnce(),
) -> Option<W40a01Dx12DescriptorAlloc> {
    let (block_token, block_index) = match try_alloc(count, 1, param_4) {
        Some(pair) => pair,
        None => {
            reclaim();
            try_alloc(count, 1, param_4)?
        }
    };

    let byte_offset = block_index.wrapping_mul(stride);
    Some(W40a01Dx12DescriptorAlloc {
        cpu_handle: cpu_base.wrapping_add(byte_offset),
        cpu_block_token: block_token,
        gpu_handle: gpu_base.wrapping_add(byte_offset as u64),
        gpu_block_token: block_token,
    })
}

/// GLES sampler creation descriptor (`param_2`) consumed by
/// `w40a01_gles_init_sampler`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct W40a01GlesSamplerDesc {
    pub min_filter: u8,
    pub mag_filter: u8,
    pub mip_filter: u8,
    pub compare_mode: u8,
    pub wrap_s: u8,
    pub wrap_t: u8,
    pub wrap_r: u8,
    pub max_anisotropy: u32,
    pub compare_func: u8,
    pub border_color: u8,
    pub min_lod: f32,
    pub max_lod: f32,
}

/// Lookup tables (`DAT_00e3eeb4`, `DAT_00e3eec4`, `DAT_00e3eedc`,
/// `DAT_00e3eecc`, `DAT_00e3eef0`, `DAT_00e3ee40`) used by
/// `w40a01_gles_init_sampler`.
#[derive(Debug, Clone, Copy)]
pub struct W40a01GlesSamplerTables<'a> {
    pub min_filter: &'a [u32],
    pub mag_filter: &'a [u32],
    pub wrap: &'a [u32],
    pub compare_mode: &'a [u32],
    pub compare_func: &'a [u32],
    pub border_color: &'a [[f32; 4]],
}

/// GLES sampler parameter callbacks (`DAT_013d3964`, `DAT_013d3974`,
/// `DAT_013d397c`, `DAT_013d3980`) used by `w40a01_gles_init_sampler`.
pub trait W40a01GlesSamplerOps {
    fn gen_sampler(&mut self) -> u32;
    fn sampler_parameter_i(&mut self, sampler: u32, pname: u32, param: u32);
    fn sampler_parameter_f(&mut self, sampler: u32, pname: u32, param: f32);
    fn sampler_parameter_fv(&mut self, sampler: u32, pname: u32, params: &[f32; 4]);
}

/// `0x00c58df0`: generates a GL sampler object (`glGenSamplers`) and configures
/// min/mag filters (or `GL_LINEAR_MIPMAP_LINEAR` `0x2703` / `GL_LINEAR` `0x2601`
/// and optional `GL_TEXTURE_MAX_ANISOTROPY_EXT` `0x84fe` when `max_anisotropy >=
/// 2` and `(device_flags_30 & 4) != 0`), LOD bounds (`0x813a`/`0x813b`), wrap
/// modes (`0x2802`/`0x2803`/`0x8072`), compare mode/func (`0x884c`/`0x884d`),
/// and border color (`0x1004`), returning `W40a01Status::OK`.
pub fn w40a01_gles_init_sampler(
    desc: &W40a01GlesSamplerDesc,
    device_flags_30: u8,
    tables: &W40a01GlesSamplerTables<'_>,
    ops: &mut impl W40a01GlesSamplerOps,
    sampler_out: &mut u32,
) -> W40a01Status {
    let sampler = ops.gen_sampler();
    *sampler_out = sampler;

    if desc.max_anisotropy < 2 {
        let min_idx = (desc.min_filter as usize) + (desc.mip_filter as usize) * 2;
        let min_val = tables.min_filter.get(min_idx).copied().unwrap_or(0);
        ops.sampler_parameter_i(sampler, 0x2801, min_val);
        let mag_val = tables
            .mag_filter
            .get(desc.mag_filter as usize)
            .copied()
            .unwrap_or(0);
        ops.sampler_parameter_i(sampler, 0x2800, mag_val);
    } else {
        ops.sampler_parameter_i(sampler, 0x2801, 0x2703);
        ops.sampler_parameter_i(sampler, 0x2800, 0x2601);
        if (device_flags_30 & 4) != 0 {
            ops.sampler_parameter_i(sampler, 0x84fe, desc.max_anisotropy);
        }
    }

    ops.sampler_parameter_f(sampler, 0x813a, desc.min_lod);
    ops.sampler_parameter_f(sampler, 0x813b, desc.max_lod);
    ops.sampler_parameter_i(
        sampler,
        0x2802,
        tables.wrap.get(desc.wrap_s as usize).copied().unwrap_or(0),
    );
    ops.sampler_parameter_i(
        sampler,
        0x2803,
        tables.wrap.get(desc.wrap_t as usize).copied().unwrap_or(0),
    );
    ops.sampler_parameter_i(
        sampler,
        0x8072,
        tables.wrap.get(desc.wrap_r as usize).copied().unwrap_or(0),
    );
    ops.sampler_parameter_i(
        sampler,
        0x884c,
        tables
            .compare_mode
            .get(desc.compare_mode as usize)
            .copied()
            .unwrap_or(0),
    );
    ops.sampler_parameter_i(
        sampler,
        0x884d,
        tables
            .compare_func
            .get(desc.compare_func as usize)
            .copied()
            .unwrap_or(0),
    );
    let border = tables
        .border_color
        .get(desc.border_color as usize)
        .copied()
        .unwrap_or([0.0; 4]);
    ops.sampler_parameter_fv(sampler, 0x1004, &border);

    W40a01Status::OK
}

/// Swap-chain resource handles (`+0x44`, `+0x48`, `+0x4c`) managed by
/// `w40a01_gles_resize_swapchain`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct W40a01GlesSwapChain {
    pub texture: u32,
    pub rt_view: u32,
    pub rw_view: u32,
}

/// Callbacks invoked by `w40a01_gles_resize_swapchain` (`0x00c5d5e0`).
pub trait W40a01GlesSwapChainOps {
    fn resize_surface(&mut self, swapchain: &mut W40a01GlesSwapChain, desc: u32);
    fn release_texture(&mut self, texture: u32);
    fn release_rt_view(&mut self, rt_view: u32);
    fn free_rw_view(&mut self, rw_view: u32);
    fn create_swapchain_texture(
        &mut self,
        swapchain: &mut W40a01GlesSwapChain,
        desc: u32,
    ) -> W40a01Status;
}

/// `0x00c5d5e0`: `pm_gles::Device::UpdateSwapChain`.  Updates the underlying
/// platform swap-chain surface (`FUN_00c62740`), releases the previous texture
/// (`+0x44`, `FUN_00c5a090`), render-target view (`+0x48`, `FUN_00c59df0`), and
/// optional RW texture view (`+0x4c`, pool free vtable `+0x10`), clears all
/// three fields, and recreates them via `FUN_00c59360`.
pub fn w40a01_gles_resize_swapchain(
    swapchain: &mut W40a01GlesSwapChain,
    desc: u32,
    ops: &mut impl W40a01GlesSwapChainOps,
) -> W40a01Status {
    ops.resize_surface(swapchain, desc);
    ops.release_texture(swapchain.texture);
    ops.release_rt_view(swapchain.rt_view);
    if swapchain.rw_view != 0 {
        ops.free_rw_view(swapchain.rw_view);
    }
    swapchain.texture = 0;
    swapchain.rt_view = 0;
    swapchain.rw_view = 0;
    ops.create_swapchain_texture(swapchain, desc)
}

/// Allocation header node (`0x20` bytes) tracked by `W40a01SlabAllocator`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct W40a01SlabNode {
    pub prev: Option<usize>,
    pub next: Option<usize>,
    pub slab: usize,
    pub size: u32,
    pub magic: u32,
}

/// Backing slab descriptor tracked by `W40a01SlabAllocator`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct W40a01Slab {
    pub addr_key: u32,
    pub capacity: u32,
    pub used: u32,
    pub head: Option<usize>,
}

/// Slab/pool allocator state modified by `w40a01_slab_free` (`0x00c5f9e0`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct W40a01SlabAllocator {
    pub keep_empty: bool,
    pub best_slab: Option<usize>,
    pub free_head: Option<usize>,
    pub free_tail: Option<usize>,
    pub used_bytes: u32,
    pub active_node_bytes: u32,
    pub bad_free_count: u32,
    pub slabs: Vec<W40a01Slab>,
    pub nodes: Vec<W40a01SlabNode>,
}

/// `0x00c5f9e0`: mutex-locked (`FUN_00a0bc70`/`FUN_00a0bc80` on `+4`) slab
/// allocator `free`.  Ignores `None`; if `node.magic != 0xc001_c0de`,
/// increments `bad_free_count` (`+0x60`).  Otherwise subtracts `node.size` from
/// allocator and slab `used_bytes`, stamps `0xdead_dead` at `+0x1c`, unlinks
/// `node` from `slab.head` (`+0x18`), pushes it onto the free-node tail
/// (`+0x38`/`+0x3c`), decrements `active_node_bytes` (`+0x58`) by `0x20`, and
/// either reclaims an empty slab (`FUN_00c5f960` when `!keep_empty`) or updates
/// `best_slab` (`+0x2c`) to whichever slab has more free bytes (ties broken by
/// lower `addr_key`).
pub fn w40a01_slab_free(
    alloc: &mut W40a01SlabAllocator,
    block: Option<usize>,
    lock: impl FnOnce(),
    free_slab: impl FnOnce(usize),
    unlock: impl FnOnce(),
) {
    const LIVE_MAGIC: u32 = 0xc001_c0de;
    const DEAD_MAGIC: u32 = 0xdead_dead;

    let Some(idx) = block else {
        return;
    };
    lock();

    if alloc.nodes[idx].magic == LIVE_MAGIC {
        let slab_idx = alloc.nodes[idx].slab;
        let size = alloc.nodes[idx].size;
        let prev = alloc.nodes[idx].prev;
        let next = alloc.nodes[idx].next;

        alloc.used_bytes = alloc.used_bytes.wrapping_sub(size);
        alloc.slabs[slab_idx].used = alloc.slabs[slab_idx].used.wrapping_sub(size);
        alloc.nodes[idx].magic = DEAD_MAGIC;

        if let Some(n) = next {
            alloc.nodes[n].prev = prev;
        }
        if let Some(p) = prev {
            alloc.nodes[p].next = next;
        } else {
            alloc.slabs[slab_idx].head = next;
        }
        alloc.nodes[idx].next = None;

        if let Some(tail) = alloc.free_tail {
            alloc.nodes[tail].next = Some(idx);
        }
        alloc.free_tail = Some(idx);
        if alloc.free_head.is_none() {
            alloc.free_head = Some(idx);
        }
        alloc.active_node_bytes = alloc.active_node_bytes.wrapping_sub(0x20);

        if alloc.slabs[slab_idx].head.is_none() && !alloc.keep_empty {
            free_slab(slab_idx);
        } else if let Some(best_idx) = alloc.best_slab {
            let best_free = alloc.slabs[best_idx]
                .capacity
                .wrapping_sub(alloc.slabs[best_idx].used);
            let slab_free = alloc.slabs[slab_idx]
                .capacity
                .wrapping_sub(alloc.slabs[slab_idx].used);
            if best_free < slab_free
                || (slab_free == best_free
                    && alloc.slabs[slab_idx].addr_key < alloc.slabs[best_idx].addr_key)
            {
                alloc.best_slab = Some(slab_idx);
            }
        }
    } else {
        alloc.bad_free_count = alloc.bad_free_count.wrapping_add(1);
    }

    unlock();
}

/// `0x00c76630`: zlib `inflateInit_`.  Tail-calls `inflateInit2_`
/// (`FUN_00c764d0`) with `window_bits = 15` (`0xf`).
pub fn w40a01_zlib_inflate_init<W>(
    strm: Option<&mut crate::runtime::W39a02ZlibStream<W>>,
    version: Option<&[u8]>,
    stream_size: i32,
    alloc_state: impl FnOnce(u32, u32) -> bool,
    free_buf: impl FnMut(W),
    inflate_reset: impl FnOnce(&mut crate::runtime::W39a02ZlibStream<W>) -> i32,
    free_state: impl FnMut(crate::runtime::W39a02ZlibInflateState<W>),
) -> i32 {
    crate::runtime::w39a02_zlib_inflate_init2(
        strm,
        0xf,
        version,
        stream_size,
        alloc_state,
        free_buf,
        inflate_reset,
        free_state,
    )
}

/// zlib `inflate_state` fields validated and reset by `w40a01_zlib_inflate_reset`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct W40a01ZlibInflateState {
    pub strm_id: u32,
    pub mode: u32,
    pub last: u32,
    pub wrap: u32,
    pub havedict: u32,
    pub dmax: u32,
    pub total: u32,
    pub head: u32,
    pub wsize: u32,
    pub whave: u32,
    pub wnext: u32,
    pub hold: u32,
    pub bits: u32,
    pub lencode_off: usize,
    pub distcode_off: usize,
    pub next_off: usize,
    pub sane: i32,
    pub back: i32,
}

/// zlib `z_stream` wrapper used by `w40a01_zlib_inflate_reset`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct W40a01ZlibStream {
    pub id: u32,
    pub total_in: u32,
    pub total_out: u32,
    pub msg: Option<&'static str>,
    pub state: Option<W40a01ZlibInflateState>,
    pub has_zalloc: bool,
    pub has_zfree: bool,
    pub adler: u32,
}

/// `0x00c76650`: zlib `inflateReset` (with inlined `inflateStateCheck` and
/// `inflateResetKeep`).  Returns `-2` if `strm`, `zalloc`/`zfree`, or backlink
/// is missing or `mode - 0x3f34 >= 0x20`; otherwise clears stream totals,
/// window counters, bit buffer, and code-table cursors (`0x14d`), sets `mode =
/// 0x3f34` (`HEAD`), `dmax = 0x8000`, `sane = 1`, `back = -1`, and returns `0`.
pub fn w40a01_zlib_inflate_reset(strm: Option<&mut W40a01ZlibStream>) -> i32 {
    let Some(s) = strm else {
        return -2;
    };
    if !s.has_zalloc || !s.has_zfree {
        return -2;
    }
    let Some(st) = s.state.as_mut() else {
        return -2;
    };
    if st.strm_id != s.id || st.mode.wrapping_sub(0x3f34) >= 0x20 {
        return -2;
    }

    st.wsize = 0;
    st.whave = 0;
    st.wnext = 0;
    st.total = 0;

    s.total_out = 0;
    s.total_in = 0;
    s.msg = None;
    if st.wrap != 0 {
        s.adler = st.wrap & 1;
    }
    st.mode = 0x3f34;
    st.next_off = 0x14d;
    st.distcode_off = 0x14d;
    st.lencode_off = 0x14d;
    st.last = 0;
    st.havedict = 0;
    st.dmax = 0x8000;
    st.head = 0;
    st.hold = 0;
    st.bits = 0;
    st.sane = 1;
    st.back = -1;
    0
}

/// `0x00c784e0`: zlib `zcfree(_opaque, ptr)` wrapper that forwards `ptr` to
/// `free` (`FUN_00c94330` -> `w31a138_free`).
pub fn w40a01_zlib_zcfree(
    _opaque: usize,
    ptr: u32,
    heap_free: impl FnOnce(u32) -> bool,
    last_error: u32,
) -> Option<u32> {
    crate::runtime::w31a138_free(ptr, heap_free, last_error)
}

/// bzip2 compression internal state subset used by `w40a01_bz_buff_to_buff_compress`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct W40a01BzCompressState {
    pub strm_linked: bool,
    pub mode: i32,
    pub avail_in_expect: u32,
    pub state_out_pos: i32,
    pub num_z: i32,
}

/// bzip2 `bz_stream` wrapper used by `w40a01_bz_buff_to_buff_compress`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct W40a01BzCompressStream {
    pub avail_in: u32,
    pub avail_out: u32,
    pub has_source: bool,
    pub has_dest: bool,
    pub state: Option<W40a01BzCompressState>,
}

/// Callbacks invoked by `w40a01_bz_buff_to_buff_compress` (`0x00c78dc0`).
pub trait W40a01BzCompressOps {
    fn compress_init(
        &mut self,
        strm: &mut W40a01BzCompressStream,
        block_size_100k: i32,
        verbosity: u32,
        work_factor: u32,
    ) -> i32;
    fn handle_compress(&mut self, strm: &mut W40a01BzCompressStream) -> bool;
    fn isempty_rl(&mut self, state: &mut W40a01BzCompressState) -> bool;
    fn compress_end(&mut self, strm: &mut W40a01BzCompressStream);
}

/// `0x00c78dc0`: bzip2 `BZ2_bzBuffToBuffCompress`.  Validates buffers,
/// `block_size_100k` (`1..=9`), `verbosity <= 4`, and `work_factor <= 250`
/// (`-2` on failure; `0` defaults to `30`), runs `BZ2_bzCompressInit`
/// (`FUN_00c790f0`), drives the finishing pass (`handle_compress`
/// `FUN_00c79920` and `isempty_RL` `FUN_00c79ab0`), updates `*dest_len`, cleans
/// up via `BZ2_bzCompressEnd` (`FUN_00c79070`), and returns `0` (`BZ_OK`), `-8`
/// (`BZ_OUTBUFF_FULL`), `-1` (`BZ_SEQUENCE_ERROR`), or `-2` (`BZ_PARAM_ERROR`).
#[allow(clippy::too_many_arguments)]
pub fn w40a01_bz_buff_to_buff_compress(
    has_dest: bool,
    dest_len: Option<&mut u32>,
    has_source: bool,
    source_len: u32,
    block_size_100k: i32,
    verbosity: u32,
    work_factor: u32,
    ops: &mut impl W40a01BzCompressOps,
) -> i32 {
    let Some(dlen) = dest_len else {
        return -2;
    };
    if !has_dest
        || !has_source
        || !(1..=9).contains(&block_size_100k)
        || verbosity > 4
        || work_factor > 0xfa
    {
        return -2;
    }

    let wf = if work_factor == 0 { 0x1e } else { work_factor };
    let mut strm = W40a01BzCompressStream {
        avail_in: 0,
        avail_out: 0,
        has_source: false,
        has_dest: false,
        state: None,
    };

    let init_err = ops.compress_init(&mut strm, block_size_100k, verbosity, wf);
    if init_err != 0 {
        return init_err;
    }

    strm.avail_out = *dlen;
    strm.has_dest = true;
    strm.has_source = true;
    strm.avail_in = source_len;

    let Some(state) = strm.state.as_mut() else {
        ops.compress_end(&mut strm);
        return -2;
    };
    if !state.strm_linked {
        ops.compress_end(&mut strm);
        return -2;
    }

    match state.mode {
        2 | 4 => {
            if state.mode == 2 {
                state.avail_in_expect = source_len;
                state.mode = 4;
            }
            if state.avail_in_expect == strm.avail_in && ops.handle_compress(&mut strm) {
                let mut done = false;
                if let Some(st) = strm.state.as_mut()
                    && st.avail_in_expect == 0
                    && ops.isempty_rl(st)
                    && st.state_out_pos <= st.num_z
                {
                    st.mode = 1;
                    done = true;
                }
                if done {
                    *dlen = dlen.wrapping_sub(strm.avail_out);
                    ops.compress_end(&mut strm);
                    0
                } else {
                    ops.compress_end(&mut strm);
                    -8
                }
            } else {
                ops.compress_end(&mut strm);
                -1
            }
        }
        1 | 3 => {
            ops.compress_end(&mut strm);
            -1
        }
        _ => {
            ops.compress_end(&mut strm);
            0
        }
    }
}

/// bzip2 per-block `EState` fields reset by `w40a01_bz_prepare_new_block`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct W40a01BzBlockState {
    pub nblock: i32,
    pub num_z: i32,
    pub state_out_pos: i32,
    pub in_use: [u8; 256],
    pub block_crc: u32,
    pub block_no: i32,
}

/// `0x00c79ad0`: bzip2 `prepare_new_block` (`init_RL` helper).  Resets
/// `nblock` (`+0x44`), `num_z` (`+0x4c`), `state_out_pos` (`+0x50`) to `0`,
/// sets `block_crc` (`+0x260`) to `0xffff_ffff`, zeroes all `256` bytes of
/// `in_use` (`+0x58..+0x158`), and increments `block_no` (`+0x26c`).
pub fn w40a01_bz_prepare_new_block(state: &mut W40a01BzBlockState) {
    state.nblock = 0;
    state.num_z = 0;
    state.state_out_pos = 0;
    state.block_crc = 0xffff_ffff;
    state.in_use.fill(0);
    state.block_no = state.block_no.wrapping_add(1);
}

#[cfg(test)]
mod tests_wave40_agent01 {
    use super::*;

    #[test]
    fn dxgi_format_lookup_special_cases_and_table() {
        let table = [10u32, 20, 30, 40];
        assert_eq!(w40a01_dxgi_format_lookup(0x75, 0, &table), 0x38);
        assert_eq!(w40a01_dxgi_format_lookup(0x76, 1, &table), 0x29);
        assert_eq!(w40a01_dxgi_format_lookup(0x77, 0, &table), 0x2e);
        assert_eq!(w40a01_dxgi_format_lookup(0x78, 0, &table), 0x2e);
        assert_eq!(w40a01_dxgi_format_lookup(0x78, 1, &table), 0x2f);
        assert_eq!(w40a01_dxgi_format_lookup(0x79, 0, &table), 0x15);
        assert_eq!(w40a01_dxgi_format_lookup(0x79, -1, &table), 0x16);
        assert_eq!(w40a01_dxgi_format_lookup(2, 0, &table), 30);
    }

    #[test]
    fn map_dxgi_hresult_classifies_all_branches() {
        assert_eq!(w40a01_map_dxgi_hresult(0), W40a01Status::OK);
        assert_eq!(
            w40a01_map_dxgi_hresult(-0x7ff8_fff2),
            W40a01Status {
                code: 2,
                extra: 0x8007_000e,
            }
        );
        for code in [
            -0x7785_ffff,
            -0x7785_fffb,
            -0x7785_fffa,
            -0x7785_fff9,
            -0x7785_ffe0,
        ] {
            assert_eq!(
                w40a01_map_dxgi_hresult(code),
                W40a01Status {
                    code: 3,
                    extra: code as u32,
                }
            );
        }
        assert_eq!(
            w40a01_map_dxgi_hresult(-0x7ff8_fff1),
            W40a01Status {
                code: 1,
                extra: 0x8007_000f,
            }
        );
        assert_eq!(
            w40a01_map_dxgi_hresult(-0x7785_fff8),
            W40a01Status {
                code: 1,
                extra: 0x887a_0008,
            }
        );
    }

    #[test]
    fn cleanup_com_obj_and_array_guards() {
        let mut com = 0x1234u32;
        let log = std::cell::RefCell::new(Vec::new());
        w40a01_cleanup_com_obj(
            false,
            Some((7, &mut com)),
            |c| log.borrow_mut().push(("rel", c)),
            |o| log.borrow_mut().push(("free", o)),
        );
        assert_eq!(com, 0x1234);
        assert!(log.borrow().is_empty());

        w40a01_cleanup_com_obj(
            true,
            Some((7, &mut com)),
            |c| log.borrow_mut().push(("rel", c)),
            |o| log.borrow_mut().push(("free", o)),
        );
        assert_eq!(com, 0);
        assert_eq!(*log.borrow(), vec![("rel", 0x1234), ("free", 7)]);

        let mut entries = [[1, 2, 0x100, 4, 5], [1, 2, 0, 4, 5], [1, 2, 0x200, 4, 5]];
        let arr_log = std::cell::RefCell::new(Vec::new());
        w40a01_cleanup_com_array(
            true,
            Some((99, &mut entries)),
            |c| arr_log.borrow_mut().push(("rel", c)),
            |o| arr_log.borrow_mut().push(("free", o)),
        );
        assert_eq!(entries[0][2], 0);
        assert_eq!(entries[2][2], 0);
        assert_eq!(
            *arr_log.borrow(),
            vec![("rel", 0x100), ("rel", 0x200), ("free", 99)]
        );
    }

    #[test]
    fn dx11_init_view_header_hashes_and_packs_bits() {
        let mut hdr = W40a01Dx11ViewHeader {
            view_ptr: 0,
            resource_hash: 0,
            packed_subresources: 0xc000_0000,
        };
        let mut released = 0u32;
        w40a01_dx11_init_view_header(
            &mut hdr,
            0x1000,
            2,
            3,
            5,
            4,
            |_| 0x0012_3456,
            |r| released = r,
        );
        assert_eq!(hdr.view_ptr, 0x1000);
        assert_eq!(released, 0x0012_3456);
        // Murmur3 fmix32(0x0012_3456)
        let mut expected_h = ((0x0012_3456u32 >> 16) ^ 0x0012_3456u32).wrapping_mul(0x85eb_ca6b);
        expected_h = ((expected_h >> 13) ^ expected_h).wrapping_mul(0xc2b2_ae35);
        expected_h ^= expected_h >> 16;
        assert_eq!(hdr.resource_hash, expected_h);
        // top 2 bits preserved, first_mip=2, last_mip=4, first_slice=5, last_slice=8
        assert_eq!(hdr.packed_subresources & 0xc000_0000, 0xc000_0000);
        assert_eq!(hdr.packed_subresources & 0xf, 2);
        assert_eq!((hdr.packed_subresources >> 4) & 0xf, 4);
        assert_eq!((hdr.packed_subresources >> 8) & 0x7ff, 5);
        assert_eq!((hdr.packed_subresources >> 19) & 0x7ff, 8);
    }

    #[test]
    fn fill_tex_view_defaults_handles_cube_and_3d() {
        // kind=7 (cube array), fmt=0x1c, array_size-1=2 -> 3*6=18, mip_levels-1=4 -> 5 mips
        let packed_cube = (4u32 << 28) | (2u32 << 17) | (0x1cu32 << 4) | 7u32;
        let mut d = W40a01TexViewDesc {
            kind: 9,
            format: b'z',
            mip_start: 1,
            mip_count: 0,
            first_slice: 6,
            slice_count: 0,
        };
        w40a01_fill_tex_view_defaults(&mut d, packed_cube);
        assert_eq!(d.kind, 7);
        assert_eq!(d.format, 0x1c);
        assert_eq!(d.mip_count, 4);
        assert_eq!(d.slice_count, 12);

        // kind=8 ignores array_size field and treats total_slices as 1
        let packed_3d = (3u32 << 28) | (10u32 << 17) | (0x20u32 << 4) | 8u32;
        let mut d3 = W40a01TexViewDesc {
            kind: 9,
            format: b'z',
            mip_start: 0,
            mip_count: 0,
            first_slice: 0,
            slice_count: 0,
        };
        w40a01_fill_tex_view_defaults(&mut d3, packed_3d);
        assert_eq!(d3.kind, 8);
        assert_eq!(d3.mip_count, 4);
        assert_eq!(d3.slice_count, 1);
    }

    #[test]
    fn locked_cleanup_guards_order_operations() {
        let events = std::cell::RefCell::new(Vec::new());
        let mut com = 55u32;
        w40a01_locked_cleanup_com_obj(
            true,
            Some((1, &mut com)),
            || events.borrow_mut().push("lock"),
            |_| events.borrow_mut().push("release_com"),
            |_| events.borrow_mut().push("free_obj"),
            || events.borrow_mut().push("unlock"),
        );
        assert_eq!(com, 0);
        assert_eq!(
            *events.borrow(),
            vec!["lock", "release_com", "free_obj", "unlock"]
        );

        events.borrow_mut().clear();
        w40a01_locked_cleanup_single_alloc(
            true,
            Some((2, 20)),
            || events.borrow_mut().push("lock"),
            |_| events.borrow_mut().push("free_alloc"),
            |_| events.borrow_mut().push("free_obj"),
            || events.borrow_mut().push("unlock"),
        );
        assert_eq!(
            *events.borrow(),
            vec!["lock", "free_alloc", "free_obj", "unlock"]
        );

        events.borrow_mut().clear();
        w40a01_locked_cleanup_dual_alloc(
            true,
            Some((3, 30, 31)),
            || events.borrow_mut().push("lock"),
            |p| {
                if p == 30 {
                    events.borrow_mut().push("free_a");
                } else {
                    events.borrow_mut().push("free_b");
                }
            },
            |_| events.borrow_mut().push("free_obj"),
            || events.borrow_mut().push("unlock"),
        );
        assert_eq!(
            *events.borrow(),
            vec!["lock", "free_a", "free_b", "free_obj", "unlock"]
        );
    }

    #[test]
    fn dx12_alloc_descriptors_retries_after_reclaim_and_computes_gpu_carry() {
        let mut attempts = 0u32;
        let mut reclaimed = false;
        let out = w40a01_dx12_alloc_descriptors(
            4,
            0,
            0x20,
            0x1000,
            0x0000_0001_ffff_fff0,
            |_, _, _| {
                attempts += 1;
                if attempts == 1 { None } else { Some((77, 2)) }
            },
            || reclaimed = true,
        )
        .unwrap();
        assert!(reclaimed);
        assert_eq!(attempts, 2);
        assert_eq!(out.cpu_handle, 0x1040);
        assert_eq!(out.cpu_block_token, 77);
        assert_eq!(out.gpu_handle, 0x0000_0002_0000_0030);
        assert_eq!(out.gpu_block_token, 77);
    }

    #[test]
    fn gles_init_sampler_handles_aniso_and_non_aniso_paths() {
        struct MockOps(Vec<(u32, u32)>, Vec<(u32, f32)>, [f32; 4]);
        impl W40a01GlesSamplerOps for MockOps {
            fn gen_sampler(&mut self) -> u32 {
                12
            }
            fn sampler_parameter_i(&mut self, _s: u32, pname: u32, param: u32) {
                self.0.push((pname, param));
            }
            fn sampler_parameter_f(&mut self, _s: u32, pname: u32, param: f32) {
                self.1.push((pname, param));
            }
            fn sampler_parameter_fv(&mut self, _s: u32, _pname: u32, params: &[f32; 4]) {
                self.2 = *params;
            }
        }
        let tables = W40a01GlesSamplerTables {
            min_filter: &[0x2600, 0x2601, 0x2700, 0x2701],
            mag_filter: &[0x2600, 0x2601],
            wrap: &[0x2901, 0x812f],
            compare_mode: &[0, 0x884e],
            compare_func: &[0x0207, 0x0201],
            border_color: &[[0.0, 0.0, 0.0, 1.0]],
        };
        let desc = W40a01GlesSamplerDesc {
            min_filter: 1,
            mag_filter: 0,
            mip_filter: 1,
            compare_mode: 1,
            wrap_s: 0,
            wrap_t: 1,
            wrap_r: 1,
            max_anisotropy: 8,
            compare_func: 1,
            border_color: 0,
            min_lod: -1.0,
            max_lod: 10.0,
        };
        let mut ops = MockOps(Vec::new(), Vec::new(), [0.0; 4]);
        let mut out = 0;
        let st = w40a01_gles_init_sampler(&desc, 4, &tables, &mut ops, &mut out);
        assert_eq!(st, W40a01Status::OK);
        assert_eq!(out, 12);
        assert!(ops.0.contains(&(0x2801, 0x2703)));
        assert!(ops.0.contains(&(0x2800, 0x2601)));
        assert!(ops.0.contains(&(0x84fe, 8)));
        assert_eq!(ops.1, vec![(0x813a, -1.0), (0x813b, 10.0)]);
        assert_eq!(ops.2, [0.0, 0.0, 0.0, 1.0]);
    }

    #[test]
    fn gles_resize_swapchain_releases_old_and_recreates() {
        struct MockSc(Vec<&'static str>);
        impl W40a01GlesSwapChainOps for MockSc {
            fn resize_surface(&mut self, _sc: &mut W40a01GlesSwapChain, _desc: u32) {
                self.0.push("resize");
            }
            fn release_texture(&mut self, _t: u32) {
                self.0.push("rel_tex");
            }
            fn release_rt_view(&mut self, _r: u32) {
                self.0.push("rel_rt");
            }
            fn free_rw_view(&mut self, _rw: u32) {
                self.0.push("free_rw");
            }
            fn create_swapchain_texture(
                &mut self,
                sc: &mut W40a01GlesSwapChain,
                _desc: u32,
            ) -> W40a01Status {
                self.0.push("create");
                sc.texture = 99;
                W40a01Status::OK
            }
        }
        let mut sc = W40a01GlesSwapChain {
            texture: 10,
            rt_view: 20,
            rw_view: 30,
        };
        let mut ops = MockSc(Vec::new());
        let st = w40a01_gles_resize_swapchain(&mut sc, 1, &mut ops);
        assert_eq!(st, W40a01Status::OK);
        assert_eq!(sc.texture, 99);
        assert_eq!(sc.rt_view, 0);
        assert_eq!(sc.rw_view, 0);
        assert_eq!(
            ops.0,
            vec!["resize", "rel_tex", "rel_rt", "free_rw", "create"]
        );
    }

    #[test]
    fn slab_free_unlinks_updates_best_slab_and_tracks_bad_frees() {
        let mut alloc = W40a01SlabAllocator {
            keep_empty: false,
            best_slab: Some(1),
            free_head: None,
            free_tail: None,
            used_bytes: 96,
            active_node_bytes: 0x60,
            bad_free_count: 0,
            slabs: vec![
                W40a01Slab {
                    addr_key: 100,
                    capacity: 128,
                    used: 64,
                    head: Some(0),
                },
                W40a01Slab {
                    addr_key: 200,
                    capacity: 128,
                    used: 32,
                    head: Some(2),
                },
            ],
            nodes: vec![
                W40a01SlabNode {
                    prev: None,
                    next: Some(1),
                    slab: 0,
                    size: 32,
                    magic: 0xc001_c0de,
                },
                W40a01SlabNode {
                    prev: Some(0),
                    next: None,
                    slab: 0,
                    size: 32,
                    magic: 0xc001_c0de,
                },
                W40a01SlabNode {
                    prev: None,
                    next: None,
                    slab: 1,
                    size: 32,
                    magic: 0xc001_c0de,
                },
            ],
        };

        let mut freed_slabs = Vec::new();
        w40a01_slab_free(&mut alloc, Some(0), || {}, |s| freed_slabs.push(s), || {});
        assert_eq!(alloc.nodes[0].magic, 0xdead_dead);
        assert_eq!(alloc.slabs[0].head, Some(1));
        assert_eq!(alloc.slabs[0].used, 32);
        assert_eq!(alloc.used_bytes, 64);
        assert_eq!(alloc.active_node_bytes, 0x40);
        // Both slabs now have 96 free bytes; slab 0 has lower addr_key (100 < 200).
        assert_eq!(alloc.best_slab, Some(0));

        // Double free increments bad_free_count.
        w40a01_slab_free(&mut alloc, Some(0), || {}, |s| freed_slabs.push(s), || {});
        assert_eq!(alloc.bad_free_count, 1);

        // Freeing the sole node in slab 1 reclaims slab 1.
        w40a01_slab_free(&mut alloc, Some(2), || {}, |s| freed_slabs.push(s), || {});
        assert_eq!(freed_slabs, vec![1]);
    }

    #[test]
    fn zlib_inflate_init_and_reset_validate_and_clear_state() {
        let mut w39_strm = crate::runtime::W39a02ZlibStream::<u32> {
            msg: Some("stale"),
            state: None,
            has_custom_alloc: false,
            has_custom_free: false,
        };
        let err = w40a01_zlib_inflate_init(
            Some(&mut w39_strm),
            Some(b"1.2.11"),
            0x38,
            |_, _| true,
            |_| {},
            |s| {
                assert_eq!(s.state.as_ref().map(|st| st.wbits), Some(15));
                0
            },
            |_| {},
        );
        assert_eq!(err, 0);

        let mut strm = W40a01ZlibStream {
            id: 7,
            total_in: 100,
            total_out: 200,
            msg: Some("err"),
            has_zalloc: true,
            has_zfree: true,
            adler: 99,
            state: Some(W40a01ZlibInflateState {
                strm_id: 7,
                mode: 0x3f40,
                last: 1,
                wrap: 3,
                havedict: 1,
                dmax: 1,
                total: 50,
                head: 9,
                wsize: 32,
                whave: 16,
                wnext: 8,
                hold: 0xff,
                bits: 7,
                lencode_off: 0,
                distcode_off: 0,
                next_off: 0,
                sane: 0,
                back: 3,
            }),
        };
        assert_eq!(w40a01_zlib_inflate_reset(Some(&mut strm)), 0);
        let st = strm.state.unwrap();
        assert_eq!(st.mode, 0x3f34);
        assert_eq!(st.dmax, 0x8000);
        assert_eq!(st.next_off, 0x14d);
        assert_eq!(st.sane, 1);
        assert_eq!(st.back, -1);
        assert_eq!(strm.adler, 1);
        assert_eq!(strm.total_in, 0);
        assert_eq!(strm.msg, None);

        strm.has_zfree = false;
        assert_eq!(w40a01_zlib_inflate_reset(Some(&mut strm)), -2);
    }

    #[test]
    fn zlib_zcfree_delegates_to_free() {
        assert_eq!(w40a01_zlib_zcfree(0, 0, |_| false, 5), None);
        assert_eq!(w40a01_zlib_zcfree(0, 0x1000, |_| true, 5), None);
        assert_eq!(w40a01_zlib_zcfree(0, 0x1000, |_| false, 5), Some(5));
    }

    #[test]
    fn bz_buff_to_buff_compress_and_prepare_new_block() {
        struct MockBz {
            ended: bool,
        }
        impl W40a01BzCompressOps for MockBz {
            fn compress_init(
                &mut self,
                strm: &mut W40a01BzCompressStream,
                _block_size_100k: i32,
                _verbosity: u32,
                wf: u32,
            ) -> i32 {
                assert_eq!(wf, 30);
                strm.state = Some(W40a01BzCompressState {
                    strm_linked: true,
                    mode: 2,
                    avail_in_expect: 0,
                    state_out_pos: 0,
                    num_z: 0,
                });
                0
            }
            fn handle_compress(&mut self, strm: &mut W40a01BzCompressStream) -> bool {
                let st = strm.state.as_mut().unwrap();
                st.avail_in_expect = 0;
                st.state_out_pos = 12;
                st.num_z = 12;
                strm.avail_out = strm.avail_out.saturating_sub(12);
                true
            }
            fn isempty_rl(&mut self, _state: &mut W40a01BzCompressState) -> bool {
                true
            }
            fn compress_end(&mut self, _strm: &mut W40a01BzCompressStream) {
                self.ended = true;
            }
        }

        let mut dlen = 64u32;
        let mut ops = MockBz { ended: false };
        assert_eq!(
            w40a01_bz_buff_to_buff_compress(true, Some(&mut dlen), true, 10, 0, 0, 0, &mut ops),
            -2
        );
        assert_eq!(
            w40a01_bz_buff_to_buff_compress(true, Some(&mut dlen), true, 10, 5, 0, 0, &mut ops),
            0
        );
        assert!(ops.ended);
        assert_eq!(dlen, 12);

        let mut block = W40a01BzBlockState {
            nblock: 100,
            num_z: 50,
            state_out_pos: 20,
            in_use: [1; 256],
            block_crc: 0x1234_5678,
            block_no: 2,
        };
        w40a01_bz_prepare_new_block(&mut block);
        assert_eq!((block.nblock, block.num_z, block.state_out_pos), (0, 0, 0));
        assert_eq!(block.block_crc, 0xffff_ffff);
        assert!(block.in_use.iter().all(|&b| b == 0));
        assert_eq!(block.block_no, 3);
    }
}
