#![allow(unused_imports)]
use super::super::*;

// ===========================================================================
// Merged from src/wave39/agent02.rs
// ===========================================================================
// Wave 39 translation batch 02 (staging).
//
// Window: queue: 17 addresses, module `runtime.rs`.
// Translated (16): `0x00c45650`, `0x00c45ef0`, `0x00c46740`, `0x00c46a30`,
// `0x00c4b960`, `0x00c56090`, `0x00c567d0`, `0x00c56cb0`, `0x00c58650`,
// `0x00c58b60`, `0x00c58be0`, `0x00c58f50`, `0x00c59360`, `0x00c59590`,
// `0x00c764d0`, `0x00c790f0`.
// Skipped (1): `FUN_00c59040` (success path truncated by non-returning call
// `FUN_005426e0`; error-log arguments also unrecovered).

/// Status pair `(code, extra)` returned by `pm_dx12` and `pm_gles` device
/// creation methods (`(0, 0)` on success).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct W39a02Status {
    pub code: u32,
    pub extra: u32,
}

impl W39a02Status {
    pub const OK: Self = Self { code: 0, extra: 0 };
}

/// DX12 buffer-view descriptor built by `w39a02_dx12_create_buffer_view` (`0x00c45650`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct W39a02Dx12BufferView {
    pub id: u32,
    pub field_04: u32,
    pub field_08: u32,
    pub field_0c: u32,
    pub field_10: u32,
    pub field_14: u32,
}

/// Source buffer fields (`+0x18..+0x28`) copied into a DX12 buffer view when
/// the view kind is `0`, `1`, or `2`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct W39a02Dx12BufferSource {
    pub field_18: u32,
    pub field_1c: u32,
    pub field_20: u32,
    pub field_24: u32,
}

/// `0x00c45650`: `pm_dx12::Device::CreateBufferView`.  Acquires an atomic id
/// (`FUN_00c12700`) and allocates a `0x18`-byte buffer-view descriptor; when
/// `kind` is `0`, `1`, or `2`, copies the four dwords at `+0x18..+0x28` of the
/// source buffer into words `1`, `2`, `4`, and `5` while leaving word `3` zero.
pub fn w39a02_dx12_create_buffer_view(
    kind: i32,
    source: Option<W39a02Dx12BufferSource>,
    next_id: impl FnOnce() -> u32,
) -> (W39a02Status, W39a02Dx12BufferView) {
    let mut view = W39a02Dx12BufferView {
        id: next_id(),
        field_04: 0,
        field_08: 0,
        field_0c: 0,
        field_10: 0,
        field_14: 0,
    };
    if matches!(kind, 0..=2)
        && let Some(src) = source
    {
        view.field_04 = src.field_18;
        view.field_08 = src.field_1c;
        view.field_10 = src.field_20;
        view.field_14 = src.field_24;
    }
    (W39a02Status::OK, view)
}

/// DX12 GPU fence descriptor (`0x10` bytes) created by `w39a02_dx12_create_gpu_fence`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct W39a02Dx12GpuFence {
    pub id: u32,
    pub handle: u32,
    pub reserved_08: u32,
    pub reserved_0c: u32,
}

/// Callbacks invoked by `w39a02_dx12_create_gpu_fence` (`0x00c45ef0`).
pub trait W39a02Dx12FenceOps {
    fn lock(&mut self);
    fn unlock(&mut self);
    fn create_fence(&mut self) -> Result<u32, i32>;
    fn get_device_removed_reason(&mut self) -> i32;
    fn map_hresult(&mut self, hr: i32) -> (u32, u32);
    fn report_error(
        &mut self,
        fn_name: &'static str,
        err: (u32, u32),
        msg: &'static str,
    ) -> W39a02Status;
    fn cleanup_guard(&mut self);
}

/// `0x00c45ef0`: `pm_dx12::Device::CreateGpuFence`.  Locks the device mutex
/// (`+0x5a0`), allocates a `0x10`-byte fence with an atomic id (`FUN_00c12700`),
/// calls `ID3D12Device::CreateFence`, queries `GetDeviceRemovedReason` when
/// `hr == -0x7785_fffb` (`DXGI_ERROR_DEVICE_REMOVED`), translates negative
/// HRESULTs via `FUN_00c25780` into `"CreateFence Failed"`, and unlocks.
pub fn w39a02_dx12_create_gpu_fence(
    next_id: impl FnOnce() -> u32,
    ops: &mut impl W39a02Dx12FenceOps,
) -> Result<W39a02Dx12GpuFence, W39a02Status> {
    const DXGI_ERROR_DEVICE_REMOVED: i32 = -0x7785_fffb;

    ops.lock();
    let id = next_id();
    let res = match ops.create_fence() {
        Ok(handle) => {
            ops.cleanup_guard();
            Ok(W39a02Dx12GpuFence {
                id,
                handle,
                reserved_08: 0,
                reserved_0c: 0,
            })
        }
        Err(mut hr) => {
            if hr == DXGI_ERROR_DEVICE_REMOVED {
                hr = ops.get_device_removed_reason();
            }
            let mapped = ops.map_hresult(hr);
            let status = ops.report_error(
                "pm_dx12::Device::CreateGpuFence",
                mapped,
                "CreateFence Failed",
            );
            ops.cleanup_guard();
            Err(status)
        }
    };
    ops.unlock();
    res
}

/// `D3D12_UNORDERED_ACCESS_VIEW_DESC` buffer form built by `w39a02_dx12_create_rw_buffer_view`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct W39a02Dx12BufferUavDesc {
    pub format: u32,
    pub view_dimension: u32,
    pub first_element: u64,
    pub num_elements: u32,
    pub structure_byte_stride: u32,
    pub counter_offset_in_bytes: u64,
    pub flags: u64,
}

/// DX12 RW buffer view descriptor (`0x28` bytes) returned by `w39a02_dx12_create_rw_buffer_view`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct W39a02Dx12RwBufferView {
    pub id: u32,
    pub resource_handle: u32,
    pub cpu_descriptor: u32,
    pub gpu_descriptor: u32,
    pub format_byte: u8,
    pub ref_target: u32,
}

/// Callbacks for `w39a02_dx12_create_rw_buffer_view` (`0x00c46740`).
pub trait W39a02Dx12RwBufferViewOps {
    fn lock(&mut self);
    fn unlock(&mut self);
    fn alloc_descriptor(&mut self) -> Option<u32>;
    fn create_uav(&mut self, resource_handle: u32, desc: &W39a02Dx12BufferUavDesc, cpu_desc: u32);
    fn copy_descriptor(&mut self, dst_desc: u32, src_desc: u32);
    fn report_error(&mut self, fn_name: &'static str, code: u32, msg: &'static str)
    -> W39a02Status;
    fn cleanup_guard(&mut self);
}

/// `0x00c46740`: `pm_dx12::Device::CreateRWBufferView`.  Allocates a CPU UAV
/// descriptor (`FUN_00c41bd0`), populates a `D3D12_UNORDERED_ACCESS_VIEW_DESC`
/// for mode `0` (raw `R32_TYPELESS` `0x27`, dword-shifted offset/count,
/// `FLAG_RAW = 1`), `1` (structured with `(flags >> 17) & 0xfff` stride), or
/// `2` (typed format lookup), calls `CreateUnorderedAccessView`, allocates and
/// copies to a shader-visible descriptor, and links the source buffer ref (`+0x18`).
#[allow(clippy::too_many_arguments)]
pub fn w39a02_dx12_create_rw_buffer_view(
    source: Option<(u32, u32, u32)>,
    mode: i8,
    offset: u32,
    size: u32,
    format: u8,
    dxgi_fmt_table: &[u32],
    next_id: impl FnOnce() -> u32,
    ops: &mut impl W39a02Dx12RwBufferViewOps,
) -> Result<W39a02Dx12RwBufferView, W39a02Status> {
    ops.lock();
    let id = next_id();
    let (resource_handle, stride_from_buf, ref_target) = match source {
        Some((handle, flags, ref_ptr)) => (handle, (flags >> 17) & 0xfff, ref_ptr),
        None => (0, 0, 0),
    };

    let Some(cpu_descriptor) = ops.alloc_descriptor() else {
        let status = ops.report_error(
            "pm_dx12::Device::CreateRWBufferView",
            2,
            "AllocDescriptors Failed",
        );
        ops.cleanup_guard();
        ops.unlock();
        return Err(status);
    };

    let mut uav = W39a02Dx12BufferUavDesc {
        format: 0,
        view_dimension: 1,
        first_element: 0,
        num_elements: 0,
        structure_byte_stride: 0,
        counter_offset_in_bytes: 0,
        flags: 0,
    };
    let mut format_byte = 0u8;
    match mode {
        0 => {
            uav.format = 0x27;
            uav.first_element = (offset >> 2) as u64;
            uav.num_elements = size >> 2;
            uav.flags = 1;
        }
        1 => {
            uav.first_element = offset as u64;
            uav.num_elements = size;
            uav.structure_byte_stride = stride_from_buf;
        }
        2 => {
            format_byte = format;
            uav.format = dxgi_fmt_table.get(format as usize).copied().unwrap_or(0);
            uav.first_element = offset as u64;
            uav.num_elements = size;
        }
        _ => {}
    }

    ops.create_uav(resource_handle, &uav, cpu_descriptor);

    let Some(gpu_descriptor) = ops.alloc_descriptor() else {
        let status = ops.report_error(
            "pm_dx12::Device::CreateRWBufferView",
            2,
            "AllocDescriptors Failed",
        );
        ops.cleanup_guard();
        ops.unlock();
        return Err(status);
    };

    ops.copy_descriptor(gpu_descriptor, cpu_descriptor);
    ops.cleanup_guard();
    ops.unlock();

    Ok(W39a02Dx12RwBufferView {
        id,
        resource_handle,
        cpu_descriptor,
        gpu_descriptor,
        format_byte,
        ref_target,
    })
}

/// `D3D12_UNORDERED_ACCESS_VIEW_DESC` texture form built by `w39a02_dx12_create_rw_texture_view`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct W39a02Dx12TextureUavDesc {
    pub format: u32,
    pub view_dimension: u32,
    pub mip_slice: u32,
    pub first_slice: u32,
    pub slice_count: u32,
    pub plane_slice: u32,
}

/// DX12 RW texture view descriptor (`0x28` bytes) returned by `w39a02_dx12_create_rw_texture_view`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct W39a02Dx12RwTextureView {
    pub id: u32,
    pub resource_handle: u32,
    pub cpu_descriptor: u32,
    pub gpu_descriptor: u32,
    pub format_byte: u8,
    pub ref_target: u32,
}

/// Callbacks for `w39a02_dx12_create_rw_texture_view` (`0x00c46a30`).
pub trait W39a02Dx12RwTextureViewOps {
    fn lock(&mut self);
    fn unlock(&mut self);
    fn retain_texture(&mut self, tex_id: u32);
    fn alloc_descriptor(&mut self) -> Option<u32>;
    fn create_uav(&mut self, resource_handle: u32, desc: &W39a02Dx12TextureUavDesc, cpu_desc: u32);
    fn copy_descriptor(&mut self, dst_desc: u32, src_desc: u32);
    fn report_error(
        &mut self,
        fn_name: &'static str,
        code: u32,
        arg: u32,
        msg: &'static str,
    ) -> W39a02Status;
    fn cleanup_guard(&mut self);
}

/// `0x00c46a30`: `pm_dx12::Device::CreateRWTextureView`.  Validates texture
/// type (`0`->dim 2, `1`->dim 3, `2`->dim 4, `3|6|7`->dim 5, `8`->dim 8 with
/// `WSize = -1`), maps format byte `(flags >> 8) & 0xff`, allocates CPU and
/// shader-visible descriptors via `FUN_00c41bd0`, and emits the DX12 UAV.
#[allow(clippy::too_many_arguments)]
pub fn w39a02_dx12_create_rw_texture_view(
    source: Option<(u32, u32, u32)>,
    flags: u32,
    mip_slice: u32,
    first_slice: u32,
    slice_count: u32,
    dxgi_fmt_table: &[u32],
    next_id: impl FnOnce() -> u32,
    ops: &mut impl W39a02Dx12RwTextureViewOps,
) -> Result<W39a02Dx12RwTextureView, W39a02Status> {
    ops.lock();
    let (resource_handle, ref_target) = match source {
        Some((tex_id, handle, ref_ptr)) => {
            ops.retain_texture(tex_id);
            (handle, ref_ptr)
        }
        None => (0, 0),
    };
    let id = next_id();
    let format_byte = ((flags >> 8) & 0xff) as u8;

    let Some(cpu_descriptor) = ops.alloc_descriptor() else {
        let status = ops.report_error(
            "pm_dx12::Device::CreateRWTextureView",
            2,
            0,
            "AllocDescriptors Failed",
        );
        ops.cleanup_guard();
        ops.unlock();
        return Err(status);
    };

    let tex_type = flags & 0xff;
    let mut uav = W39a02Dx12TextureUavDesc {
        format: dxgi_fmt_table
            .get(format_byte as usize)
            .copied()
            .unwrap_or(0),
        view_dimension: 0,
        mip_slice,
        first_slice: 0,
        slice_count: 0,
        plane_slice: 0,
    };
    match tex_type {
        0 => uav.view_dimension = 2,
        1 => {
            uav.view_dimension = 3;
            uav.first_slice = first_slice;
            uav.slice_count = slice_count;
        }
        2 => uav.view_dimension = 4,
        3 | 6 | 7 => {
            uav.view_dimension = 5;
            uav.first_slice = first_slice;
            uav.slice_count = slice_count;
        }
        8 => {
            uav.view_dimension = 8;
            uav.first_slice = first_slice;
            uav.slice_count = 0xffff_ffff;
        }
        _ => {
            let status = ops.report_error(
                "pm_dx12::Device::CreateRWTextureView",
                1,
                tex_type,
                "Invalid texture type: %u",
            );
            ops.cleanup_guard();
            ops.unlock();
            return Err(status);
        }
    }

    ops.create_uav(resource_handle, &uav, cpu_descriptor);

    let Some(gpu_descriptor) = ops.alloc_descriptor() else {
        let status = ops.report_error(
            "pm_dx12::Device::CreateRWTextureView",
            2,
            0,
            "AllocDescriptors Failed",
        );
        ops.cleanup_guard();
        ops.unlock();
        return Err(status);
    };

    ops.copy_descriptor(gpu_descriptor, cpu_descriptor);
    ops.cleanup_guard();
    ops.unlock();

    Ok(W39a02Dx12RwTextureView {
        id,
        resource_handle,
        cpu_descriptor,
        gpu_descriptor,
        format_byte,
        ref_target,
    })
}

/// `D3D12_SHADER_RESOURCE_VIEW_DESC` built by `w39a02_dx12_create_texture_view`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct W39a02Dx12SrvDesc {
    pub format: u32,
    pub view_dimension: u32,
    pub shader_4_component_mapping: u32,
    pub words: [u32; 6],
}

/// DX12 SRV texture view descriptor (`0x10` bytes) returned by `w39a02_dx12_create_texture_view`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct W39a02Dx12TextureView {
    pub id: u32,
    pub descriptor: u32,
    pub reserved_08: u32,
    pub ref_target: u32,
}

/// Callbacks for `w39a02_dx12_create_texture_view` (`0x00c4b960`).
pub trait W39a02Dx12TextureViewOps {
    fn lock(&mut self);
    fn unlock(&mut self);
    fn retain_texture(&mut self, tex_id: u32);
    fn alloc_descriptor(&mut self) -> Option<u32>;
    fn map_srv_format(&mut self, packed_fmt_and_mip: u32) -> u32;
    fn create_srv(&mut self, resource_handle: u32, desc: &W39a02Dx12SrvDesc, cpu_desc: u32);
    fn report_error(
        &mut self,
        fn_name: &'static str,
        code: u32,
        arg: u32,
        msg: &'static str,
    ) -> W39a02Status;
    fn cleanup_guard(&mut self);
}

/// `0x00c4b960`: `pm_dx12::Device::CreateTextureView`.  Maps texture type `0..=8`
/// to `D3D12_SRV_DIMENSION` (`2, 3, 4, 5, 6, 7, 9, 10, 8`; cube arrays divide
/// slice count by `6`), sets `Shader4ComponentMapping = 0x1688`, resolves format
/// via `FUN_00c24fc0(((mip_start & 0xff) << 24) | ((flags >> 8) & 0xff_ffff), 0)`,
/// and creates the DX12 shader-resource view.
#[allow(clippy::too_many_arguments)]
pub fn w39a02_dx12_create_texture_view(
    source: Option<(u32, u32, u32)>,
    flags: u32,
    mip_start: u32,
    mip_count: u32,
    first_slice: u32,
    slice_count: u32,
    next_id: impl FnOnce() -> u32,
    ops: &mut impl W39a02Dx12TextureViewOps,
) -> Result<W39a02Dx12TextureView, W39a02Status> {
    ops.lock();
    let (resource_handle, ref_target) = match source {
        Some((tex_id, handle, ref_ptr)) => {
            ops.retain_texture(tex_id);
            (handle, ref_ptr)
        }
        None => (0, 0),
    };
    let id = next_id();

    let Some(descriptor) = ops.alloc_descriptor() else {
        let status = ops.report_error(
            "pm_dx12::Device::CreateTextureView",
            2,
            0,
            "AllocDescriptors Failed",
        );
        ops.unlock();
        return Err(status);
    };

    let packed_fmt = ((mip_start & 0xff) << 24) | ((flags >> 8) & 0x00ff_ffff);
    let mut srv = W39a02Dx12SrvDesc {
        format: ops.map_srv_format(packed_fmt),
        view_dimension: 0,
        shader_4_component_mapping: 0x1688,
        words: [0; 6],
    };

    let tex_type = flags & 0xff;
    match tex_type {
        0 => {
            srv.view_dimension = 2;
            srv.words[0] = mip_start;
            srv.words[1] = mip_count;
        }
        1 => {
            srv.view_dimension = 3;
            srv.words[0] = mip_start;
            srv.words[1] = mip_count;
            srv.words[2] = first_slice;
            srv.words[3] = slice_count;
        }
        2 => {
            srv.view_dimension = 4;
            srv.words[0] = mip_start;
            srv.words[1] = mip_count;
        }
        3 => {
            srv.view_dimension = 5;
            srv.words[0] = mip_start;
            srv.words[1] = mip_count;
            srv.words[2] = first_slice;
            srv.words[3] = slice_count;
        }
        4 => srv.view_dimension = 6,
        5 => {
            srv.view_dimension = 7;
            srv.words[0] = first_slice;
            srv.words[1] = slice_count;
        }
        6 => {
            srv.view_dimension = 9;
            srv.words[0] = mip_start;
            srv.words[1] = mip_count;
        }
        7 => {
            srv.view_dimension = 10;
            srv.words[0] = mip_start;
            srv.words[1] = mip_count;
            srv.words[2] = first_slice;
            srv.words[3] = slice_count / 6;
        }
        8 => {
            srv.view_dimension = 8;
            srv.words[0] = mip_start;
            srv.words[1] = mip_count;
        }
        _ => {
            let status = ops.report_error(
                "pm_dx12::Device::CreateTextureView",
                1,
                tex_type,
                "Invalid texture type: %u",
            );
            ops.cleanup_guard();
            ops.unlock();
            return Err(status);
        }
    }

    ops.create_srv(resource_handle, &srv, descriptor);
    ops.cleanup_guard();
    ops.unlock();

    Ok(W39a02Dx12TextureView {
        id,
        descriptor,
        reserved_08: 0,
        ref_target,
    })
}

/// GL buffer descriptor (`0x14` bytes) created by `w39a02_gles_create_buffer`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct W39a02GlesBuffer {
    pub id: u32,
    pub gl_handle: u32,
    pub packed_flags: u32,
    pub byte_size: u32,
    pub cpu_backing: u32,
}

/// Callbacks for `w39a02_gles_create_buffer` (`0x00c56090`).
pub trait W39a02GlesBufferOps {
    fn alloc_cpu_buffer(&mut self, byte_size: u32) -> u32;
    fn gen_buffer(&mut self) -> u32;
    fn bind_buffer(&mut self, target: u32, handle: u32);
    fn buffer_data(&mut self, target: u32, byte_size: u32, usage: u32);
    fn report_error(
        &mut self,
        fn_name: &'static str,
        usage: u32,
        msg: &'static str,
    ) -> W39a02Status;
}

/// `0x00c56090`: `pm_gles::Device::CreateBuffer`.  Packs buffer kind (`0..3`),
/// usage (`<< 2`), flag bit (`<< 16`), and stride (`<< 17`) into `packed_flags`.
/// For `kind < 2` allocates a CPU staging buffer; otherwise selects the GL
/// target (`0x8893`, `0x8892`, `0x8a11`, `0x8f3f`, `0x8f37`, `0x8f36`, or
/// `0x90d2`), generates/binds the buffer, and allocates immutable storage via
/// `glBufferData(target, size, null, 0x88e6)`.
pub fn w39a02_gles_create_buffer(
    kind: u8,
    usage: u32,
    flag_bit: u32,
    byte_size: u32,
    stride: u32,
    next_id: impl FnOnce() -> u32,
    ops: &mut impl W39a02GlesBufferOps,
) -> Result<W39a02GlesBuffer, W39a02Status> {
    let mut packed_flags = (kind as u32) & 3;
    packed_flags = (usage.wrapping_shl(2) ^ packed_flags) & 0xfffc ^ packed_flags;
    packed_flags = (flag_bit.wrapping_shl(16) ^ packed_flags) & 0x1_0000 ^ packed_flags;
    packed_flags = (stride.wrapping_shl(17) ^ packed_flags) & 0x1ffe_0000 ^ packed_flags;

    let id = next_id();
    let mut buf = W39a02GlesBuffer {
        id,
        gl_handle: 0,
        packed_flags,
        byte_size,
        cpu_backing: 0,
    };

    if kind < 2 {
        buf.cpu_backing = ops.alloc_cpu_buffer(byte_size);
        return Ok(buf);
    }

    let target = if (usage & 1) != 0 {
        0x8893
    } else if (usage & 2) != 0 {
        0x8892
    } else if (usage & 4) != 0 {
        0x8a11
    } else if (usage & 8) != 0 {
        0x8f3f
    } else if (usage & 0x800) != 0 {
        0x8f37
    } else if (usage & 0x1000) != 0 {
        0x8f36
    } else if (usage & 0x600) != 0 {
        0x90d2
    } else {
        return Err(ops.report_error(
            "pm_gles::Device::CreateBuffer",
            usage,
            "Unsupported buffer usage: %x",
        ));
    };

    let handle = ops.gen_buffer();
    buf.gl_handle = handle;
    ops.bind_buffer(target, handle);
    ops.buffer_data(target, byte_size, 0x88e6);
    Ok(buf)
}

/// `0x00c567d0`: allocates and zero-initializes an 8-dword (`0x20`-byte)
/// `pm_gles` object header whose first dword is the next atomic id
/// (`FUN_00c12700`).
pub fn w39a02_gles_alloc_obj_32(next_id: impl FnOnce() -> u32) -> (W39a02Status, [u32; 8]) {
    let mut obj = [0u32; 8];
    obj[0] = next_id();
    (W39a02Status::OK, obj)
}

/// `0x00c56cb0`: allocates and zero-initializes a 2-dword (`8`-byte) `pm_gles`
/// object header whose first dword is the next atomic id (`FUN_00c12700`).
pub fn w39a02_gles_alloc_obj_8(next_id: impl FnOnce() -> u32) -> (W39a02Status, [u32; 2]) {
    (W39a02Status::OK, [next_id(), 0])
}

/// GL RW texture view (`0x10` bytes) created by `w39a02_gles_create_rw_texture_view`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct W39a02GlesRwTextureView {
    pub id: u32,
    pub target: u32,
    pub gl_handle: u32,
    pub reserved_0c: u32,
}

/// `0x00c58650`: `pm_gles::Device::CreateRWTextureView`.  Retains the source
/// texture when present (`FUN_00c3f000`), allocates a `0x10`-byte view with
/// atomic id (`FUN_00c12700`), maps `flags & 0xff` through the GL texture
/// target table (`DAT_00e3ee90`), and copies the texture's GL handle (`+4`).
pub fn w39a02_gles_create_rw_texture_view(
    source: Option<(u32, u32)>,
    flags: u32,
    target_table: &[u32],
    mut retain_texture: impl FnMut(u32),
    next_id: impl FnOnce() -> u32,
) -> (W39a02Status, W39a02GlesRwTextureView) {
    let gl_handle = match source {
        Some((tex_id, handle)) => {
            retain_texture(tex_id);
            handle
        }
        None => 0,
    };
    let target = target_table
        .get((flags & 0xff) as usize)
        .copied()
        .unwrap_or(0);
    (
        W39a02Status::OK,
        W39a02GlesRwTextureView {
            id: next_id(),
            target,
            gl_handle,
            reserved_0c: 0,
        },
    )
}

/// GL render-target / depth-stencil view (`0x1c` bytes) built by
/// `w39a02_gles_create_rt_view` (`0x00c58b60`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct W39a02GlesRtView {
    pub id: u32,
    pub tex_words: [u32; 4],
    pub mip_level: u32,
    pub owner: u32,
}

/// `0x00c58b60`: allocates a `0x1c`-byte GL target view with atomic id
/// (`FUN_00c12700`), copies the four dwords at `+4..+0x14` from the source
/// texture, and records `mip_level` from `desc[2]`.
pub fn w39a02_gles_create_rt_view(
    tex_words: [u32; 4],
    mip_level: u32,
    next_id: impl FnOnce() -> u32,
) -> (W39a02Status, W39a02GlesRtView) {
    (
        W39a02Status::OK,
        W39a02GlesRtView {
            id: next_id(),
            tex_words,
            mip_level,
            owner: 0,
        },
    )
}

/// One `0x10`-byte input stream entry cloned by `w39a02_gles_create_input_layout`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct W39a02GlesStreamDesc {
    pub header_flags: u32,
    pub elem_count: u32,
    pub raw_word2: u32,
    pub stride: u32,
    pub attrs: Vec<[u32; 3]>,
}

/// `0x14`-byte input-layout + sampler-set descriptor cloned by `0x00c58be0`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct W39a02GlesInputLayout {
    pub id: u32,
    pub streams: Vec<W39a02GlesStreamDesc>,
    pub samplers: Vec<[u32; 10]>,
}

/// `0x00c58be0`: allocates a `0x14`-byte GL input-layout/sampler bundle with an
/// atomic id (`FUN_00c12700`), deep-copies each `0x10`-byte stream entry (and
/// its `elem_count` `0xc`-byte attribute entries when `(header_flags & 0xff) == 0`),
/// and copies each `0x28`-byte sampler descriptor (10 dwords).
pub fn w39a02_gles_create_input_layout(
    src_streams: &[([u32; 4], &[[u32; 3]])],
    src_samplers: &[[u32; 10]],
    next_id: impl FnOnce() -> u32,
) -> (W39a02Status, W39a02GlesInputLayout) {
    let mut streams = Vec::with_capacity(src_streams.len());
    for &(hdr, attrs) in src_streams {
        let copied_attrs = if (hdr[0] & 0xff) == 0 {
            let count = hdr[1] as usize;
            attrs.iter().take(count).copied().collect()
        } else {
            Vec::new()
        };
        streams.push(W39a02GlesStreamDesc {
            header_flags: hdr[0],
            elem_count: hdr[1],
            raw_word2: hdr[2],
            stride: hdr[3],
            attrs: copied_attrs,
        });
    }

    let samplers = src_samplers.to_vec();
    (
        W39a02Status::OK,
        W39a02GlesInputLayout {
            id: next_id(),
            streams,
            samplers,
        },
    )
}

/// `0x00c58f50`: allocates a `0x10`-byte GL sampler object (`FUN_00c12700`) and
/// initializes its sampler handle via `FUN_00c58df0`; on error deletes any
/// created sampler handle (`glDeleteSamplers`) and returns the error status.
pub fn w39a02_gles_create_sampler(
    next_id: impl FnOnce() -> u32,
    init_sampler: impl FnOnce(&mut u32) -> W39a02Status,
    mut delete_sampler: impl FnMut(u32),
) -> Result<[u32; 4], W39a02Status> {
    let mut obj = [next_id(), 0, 0, 0];
    let status = init_sampler(&mut obj[1]);
    if status.code != 0 {
        if obj[1] != 0 {
            delete_sampler(obj[1]);
        }
        return Err(status);
    }
    Ok(obj)
}

/// Texture creation descriptor passed from `w39a02_gles_create_swapchain_texture`
/// to `w39a02_gles_create_texture`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct W39a02GlesTextureDesc {
    pub kind: u8,
    pub usage: u32,
    pub format: u8,
    pub byte_09: u8,
    pub width: u32,
    pub height: u32,
    pub depth: u32,
    pub array_size: u32,
    pub mip_levels: u32,
    pub samples: u8,
    pub flag_34: u8,
    pub flag_35: u8,
}

/// GL texture object (`0x14` bytes) returned by `w39a02_gles_create_texture`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct W39a02GlesTexture {
    pub id: u32,
    pub gl_handle: u32,
    pub extent_packed: u32,
    pub info_word_0c: u32,
    pub info_word_10: u32,
}

/// Callbacks for `w39a02_gles_create_texture` (`0x00c59590`).
pub trait W39a02GlesTextureOps {
    fn gen_texture(&mut self) -> u32;
    fn bind_texture(&mut self, target: u32, handle: u32);
    fn tex_parameter_i(&mut self, target: u32, pname: u32, param: i32);
    fn tex_storage_2d(
        &mut self,
        target: u32,
        levels: u32,
        internal_fmt: u32,
        width: u32,
        height: u32,
    );
    fn tex_storage_3d(
        &mut self,
        target: u32,
        levels: u32,
        internal_fmt: u32,
        width: u32,
        height: u32,
        depth: u32,
    );
    fn tex_storage_2d_multisample(
        &mut self,
        target: u32,
        samples: u32,
        internal_fmt: u32,
        width: u32,
        height: u32,
        fixed_sample_locations: u32,
    );
    #[allow(clippy::too_many_arguments)]
    fn tex_storage_3d_multisample(
        &mut self,
        target: u32,
        samples: u32,
        internal_fmt: u32,
        width: u32,
        height: u32,
        depth: u32,
        fixed_sample_locations: u32,
    );
}

/// `0x00c59590`: allocates a `0x14`-byte GL texture object (`FUN_00c12700`),
/// packs `(width - 1, height - 1)` and bitfields into words `2..=4`, generates
/// and binds the GL texture for `target_table[desc.kind]`, sets
/// `GL_TEXTURE_MAX_LEVEL` (`0x813d`) to `mip_levels - 1`, and allocates storage
/// via `glTexStorage2D` / `3D` / `2DMultisample` / `3DMultisample`.
pub fn w39a02_gles_create_texture(
    desc: &W39a02GlesTextureDesc,
    target_table: &[u32],
    internal_fmt_table: &[u32],
    next_id: impl FnOnce() -> u32,
    ops: &mut impl W39a02GlesTextureOps,
) -> (W39a02Status, W39a02GlesTexture) {
    let w_m1 = (desc.width as i16).wrapping_sub(1) as u16 as u32;
    let h_m1 = (desc.height as i16).wrapping_sub(1) as u16 as u32;
    let extent_packed = w_m1 | (h_m1 << 16);

    let depth_or_array = if desc.kind == 8 {
        desc.depth
    } else {
        desc.array_size
    };
    let mut info_word_0c = (desc.kind as u32) & 0xf;
    info_word_0c = (((desc.format as u32) << 4) ^ info_word_0c) & 0x7f0 ^ info_word_0c;
    info_word_0c = (((desc.byte_09 as u32) << 11) ^ info_word_0c) & 0x1_f800 ^ info_word_0c;
    info_word_0c = (depth_or_array.wrapping_sub(1).wrapping_mul(0x2_0000) ^ info_word_0c)
        & 0x0ffe_0000
        ^ info_word_0c;
    info_word_0c =
        desc.mip_levels.wrapping_sub(1).wrapping_mul(0x1000_0000) | (info_word_0c & 0x0fff_ffff);

    let mut info_word_10 = (desc.samples as u32) & 7;
    info_word_10 = (desc.usage.wrapping_shl(3) ^ info_word_10) & 0xf8 ^ info_word_10;
    info_word_10 = (((desc.flag_34 as u32) << 8) ^ info_word_10) & 0x100 ^ info_word_10;
    info_word_10 = (((desc.flag_35 as u32) << 9) ^ info_word_10) & 0x200 ^ info_word_10;

    let target = target_table.get(desc.kind as usize).copied().unwrap_or(0);
    let gl_handle = ops.gen_texture();
    ops.bind_texture(target, gl_handle);
    ops.tex_parameter_i(target, 0x813d, (desc.mip_levels as i32).wrapping_sub(1));

    let internal_fmt = internal_fmt_table
        .get(desc.format as usize)
        .copied()
        .unwrap_or(0);

    match target {
        0xde1 | 0x8513 => {
            ops.tex_storage_2d(
                target,
                desc.mip_levels,
                internal_fmt,
                desc.width,
                desc.height,
            );
        }
        0x806f => {
            ops.tex_storage_3d(
                0x806f,
                desc.mip_levels,
                internal_fmt,
                desc.width,
                desc.height,
                desc.depth,
            );
        }
        0x8c1a => {
            ops.tex_storage_3d(
                0x8c1a,
                desc.mip_levels,
                internal_fmt,
                desc.width,
                desc.height,
                desc.array_size,
            );
        }
        0x9009 => {
            ops.tex_storage_3d(
                0x9009,
                desc.mip_levels,
                internal_fmt,
                desc.width,
                desc.height,
                desc.array_size.wrapping_mul(6),
            );
        }
        0x9100 => {
            ops.tex_storage_2d_multisample(
                0x9100,
                1u32 << (desc.samples & 0x1f),
                internal_fmt,
                desc.width,
                desc.height,
                0,
            );
        }
        0x9102 => {
            ops.tex_storage_3d_multisample(
                0x9102,
                1u32 << (desc.samples & 0x1f),
                internal_fmt,
                desc.width,
                desc.height,
                desc.array_size,
                0,
            );
        }
        _ => {}
    }

    (
        W39a02Status::OK,
        W39a02GlesTexture {
            id: next_id(),
            gl_handle,
            extent_packed,
            info_word_0c,
            info_word_10,
        },
    )
}

/// Swap-chain texture and views created by `w39a02_gles_create_swapchain_texture`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct W39a02GlesSwapChainResources {
    pub texture: W39a02GlesTexture,
    pub rt_view: W39a02GlesRtView,
    pub view_bit0: Option<W39a02GlesRwTextureView>,
    pub view_bit1: Option<W39a02GlesRwTextureView>,
}

/// `0x00c59360`: `pm_gles::Device::CreateSwapChainTexture`.  Builds a 2D
/// texture descriptor (`kind = 2`, `mip_levels = 1`, `array_size = 1`), creates
/// the GL texture via `w39a02_gles_create_texture` (`FUN_00c59590`, reporting
/// `"CreateTexture Failed"` on error), attaches a render-target view
/// back-linked to `swapchain_id`, and creates optional `0x7a09`-typed views for
/// usage bits `0` (`+0x4c`) and `1` (`+0x50`).
#[allow(clippy::too_many_arguments)]
pub fn w39a02_gles_create_swapchain_texture(
    swapchain_id: u32,
    width: u32,
    height: u32,
    depth: u32,
    format: u8,
    usage: u32,
    target_table: &[u32],
    internal_fmt_table: &[u32],
    mut next_id: impl FnMut() -> u32,
    mut retain_texture: impl FnMut(u32),
    mut report_error: impl FnMut(&'static str, &'static str) -> W39a02Status,
    tex_ops: &mut impl W39a02GlesTextureOps,
) -> Result<W39a02GlesSwapChainResources, W39a02Status> {
    let desc = W39a02GlesTextureDesc {
        kind: 2,
        usage,
        format,
        byte_09: 0,
        width,
        height,
        depth,
        array_size: 1,
        mip_levels: 1,
        samples: 0,
        flag_34: 0,
        flag_35: 0,
    };
    let (status, texture) = w39a02_gles_create_texture(
        &desc,
        target_table,
        internal_fmt_table,
        &mut next_id,
        tex_ops,
    );
    if status.code != 0 {
        return Err(report_error(
            "pm_gles::Device::CreateSwapChainTexture",
            "CreateTexture Failed",
        ));
    }

    let tex_words = [
        texture.gl_handle,
        texture.extent_packed,
        texture.info_word_0c,
        texture.info_word_10,
    ];
    let (_, mut rt_view) = w39a02_gles_create_rt_view(tex_words, 0, &mut next_id);

    let view_bit0 = if (usage & 1) != 0 {
        Some(
            w39a02_gles_create_rw_texture_view(
                Some((texture.id, texture.gl_handle)),
                0x7a09,
                target_table,
                &mut retain_texture,
                &mut next_id,
            )
            .1,
        )
    } else {
        None
    };

    let view_bit1 = if (usage & 2) != 0 {
        Some(
            w39a02_gles_create_rw_texture_view(
                Some((texture.id, texture.gl_handle)),
                0x7a09,
                target_table,
                &mut retain_texture,
                &mut next_id,
            )
            .1,
        )
    } else {
        None
    };

    rt_view.owner = swapchain_id;

    Ok(W39a02GlesSwapChainResources {
        texture,
        rt_view,
        view_bit0,
        view_bit1,
    })
}

/// zlib `inflate_state` subset initialized by `w39a02_zlib_inflate_init2`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct W39a02ZlibInflateState<W> {
    pub strm_linked: bool,
    pub mode: u32,
    pub wrap: i32,
    pub wbits: u32,
    pub window: Option<W>,
}

/// zlib `z_stream` wrapper used by `w39a02_zlib_inflate_init2`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct W39a02ZlibStream<W> {
    pub msg: Option<&'static str>,
    pub state: Option<W39a02ZlibInflateState<W>>,
    pub has_custom_alloc: bool,
    pub has_custom_free: bool,
}

/// `0x00c764d0`: zlib `inflateInit2_`.  Verifies `version[0] == b'1'` and
/// `stream_size == 0x38` (`-6`), `strm.is_some()` (`-2`), installs default
/// `zalloc`/`zfree` (`FUN_00c784c0`/`FUN_00c784e0`) when unset, allocates
/// `0x1bd0` bytes (`-4`), normalizes `window_bits` (`< 0` -> raw `wrap = 0`;
/// else `wrap = (window_bits >> 4) + 5` and masked `& 0xf` when `< 0x30`),
/// validates `wbits == 0 || (8..=15).contains(&wbits)`, frees any mismatched
/// window, and invokes `inflateReset` (`FUN_00c76650`), freeing state on error.
#[allow(clippy::too_many_arguments)]
pub fn w39a02_zlib_inflate_init2<W>(
    strm: Option<&mut W39a02ZlibStream<W>>,
    mut window_bits: i32,
    version: Option<&[u8]>,
    stream_size: i32,
    alloc_state: impl FnOnce(u32, u32) -> bool,
    mut free_buf: impl FnMut(W),
    inflate_reset: impl FnOnce(&mut W39a02ZlibStream<W>) -> i32,
    mut free_state: impl FnMut(W39a02ZlibInflateState<W>),
) -> i32 {
    if version.and_then(|v| v.first().copied()) != Some(b'1') || stream_size != 0x38 {
        return -6;
    }
    let Some(s) = strm else {
        return -2;
    };
    s.msg = None;
    if !s.has_custom_alloc {
        s.has_custom_alloc = true;
    }
    if !s.has_custom_free {
        s.has_custom_free = true;
    }
    if !alloc_state(1, 0x1bd0) {
        return -4;
    }

    let mut st = W39a02ZlibInflateState {
        strm_linked: true,
        mode: 0x3f34,
        wrap: 0,
        wbits: 0,
        window: None,
    };

    let wrap = if window_bits < 0 {
        window_bits = window_bits.wrapping_neg();
        0
    } else {
        let w = (window_bits >> 4) + 5;
        if window_bits < 0x30 {
            window_bits &= 0xf;
        }
        w
    };
    let wbits = window_bits as u32;

    if wbits != 0 && !(8..16).contains(&wbits) {
        free_state(st);
        s.state = None;
        return -2;
    }

    if st.wbits != wbits
        && let Some(win) = st.window.take()
    {
        free_buf(win);
    }
    st.wrap = wrap;
    st.wbits = wbits;
    s.state = Some(st);

    let err = inflate_reset(s);
    if err == 0 {
        return 0;
    }
    if let Some(failed) = s.state.take() {
        free_state(failed);
    }
    err
}

/// bzip2 compression internal state (`EState`, `0xd9b0` bytes) initialized by
/// `w39a02_bz_compress_init`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct W39a02BzCompressState<T> {
    pub strm_linked: bool,
    pub state: i32,
    pub mode: i32,
    pub arr1: Option<T>,
    pub arr2: Option<T>,
    pub ftab: Option<T>,
    pub work_factor: u32,
    pub n_in_use: i32,
    pub state_in_len: i32,
    pub nblock_max: i32,
    pub orig_ptr: i32,
    pub verbosity: i32,
    pub block_no: i32,
    pub block_size_100k: i32,
}

/// bzip2 compression `bz_stream` wrapper used by `w39a02_bz_compress_init`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct W39a02BzCompressStream<T> {
    pub total_in_lo32: u32,
    pub total_in_hi32: u32,
    pub total_out_lo32: u32,
    pub total_out_hi32: u32,
    pub state: Option<W39a02BzCompressState<T>>,
    pub has_custom_alloc: bool,
    pub has_custom_free: bool,
}

/// `0x00c790f0`: bzip2 `BZ2_bzCompressInit`.  Validates `strm`,
/// `block_size_100k` (`1..=9`), and `work_factor < 251` (`-2` on failure),
/// defaults `work_factor == 0` to `30` (`0x1e`), installs default
/// `bzalloc`/`bzfree` (`FUN_00c784c0`/`FUN_00c79900`) when unset, allocates
/// `EState` (`0xd9b0`), `arr1` (`block_size_100k * 400_000`), `arr2`
/// (`block_size_100k * 400_000 + 0x88`), and `ftab` (`0x40004`) (freeing
/// partial allocations and returning `-3` on OOM), initializes `nblockMAX =
/// block_size_100k * 100_000 - 19`, resets stream byte counters, and invokes
/// `init_RL` (`FUN_00c79ad0`).
pub fn w39a02_bz_compress_init<T>(
    strm: Option<&mut W39a02BzCompressStream<T>>,
    block_size_100k: i32,
    verbosity: i32,
    work_factor: u32,
    mut alloc_buf: impl FnMut(u32, u32) -> Option<T>,
    mut free_buf: impl FnMut(T),
    init_rl: impl FnOnce(&mut W39a02BzCompressState<T>),
) -> i32 {
    let Some(s) = strm else {
        return -2;
    };
    if !(1..=9).contains(&block_size_100k) || work_factor >= 0xfb {
        return -2;
    }
    let wf = if work_factor == 0 { 0x1e } else { work_factor };
    if !s.has_custom_alloc {
        s.has_custom_alloc = true;
    }
    if !s.has_custom_free {
        s.has_custom_free = true;
    }
    let Some(estate_tok) = alloc_buf(0xd9b0, 1) else {
        return -3;
    };
    let arr1_size = (block_size_100k as u32).wrapping_mul(400_000);
    let arr1 = alloc_buf(arr1_size, 1);
    let arr2 = alloc_buf(arr1_size.wrapping_add(0x88), 1);
    let ftab = alloc_buf(0x0004_0004, 1);

    let (a1, a2, ft) = match (arr1, arr2, ftab) {
        (Some(a1), Some(a2), Some(ft)) => (a1, a2, ft),
        (a1, a2, ft) => {
            if let Some(a1) = a1 {
                free_buf(a1);
            }
            if let Some(a2) = a2 {
                free_buf(a2);
            }
            if let Some(ft) = ft {
                free_buf(ft);
            }
            free_buf(estate_tok);
            return -3;
        }
    };
    drop(estate_tok);

    let mut estate = W39a02BzCompressState {
        strm_linked: true,
        state: 2,
        mode: 2,
        arr1: Some(a1),
        arr2: Some(a2),
        ftab: Some(ft),
        work_factor: wf,
        n_in_use: 0x100,
        state_in_len: 0,
        nblock_max: block_size_100k.wrapping_mul(100_000).wrapping_sub(0x13),
        orig_ptr: 0,
        verbosity,
        block_no: 0,
        block_size_100k,
    };
    s.total_in_lo32 = 0;
    s.total_in_hi32 = 0;
    s.total_out_lo32 = 0;
    s.total_out_hi32 = 0;
    init_rl(&mut estate);
    s.state = Some(estate);
    0
}

#[cfg(test)]
mod tests_wave39_agent02 {
    use super::*;
    use std::sync::atomic::AtomicI32;

    #[test]
    fn dx12_create_buffer_view_copies_only_kinds_0_to_2() {
        let counter = AtomicI32::new(10);
        let src = W39a02Dx12BufferSource {
            field_18: 11,
            field_1c: 22,
            field_20: 33,
            field_24: 44,
        };
        let (st, v0) = w39a02_dx12_create_buffer_view(1, Some(src), || {
            crate::runtime::w38a02_next_atomic_id(&counter) as u32
        });
        assert_eq!(st, W39a02Status::OK);
        assert_eq!(v0.id, 11);
        assert_eq!(
            (
                v0.field_04,
                v0.field_08,
                v0.field_0c,
                v0.field_10,
                v0.field_14
            ),
            (11, 22, 0, 33, 44)
        );

        let (_, v3) = w39a02_dx12_create_buffer_view(3, Some(src), || 99);
        assert_eq!(
            v3,
            W39a02Dx12BufferView {
                id: 99,
                field_04: 0,
                field_08: 0,
                field_0c: 0,
                field_10: 0,
                field_14: 0,
            }
        );
    }

    #[test]
    fn dx12_create_gpu_fence_handles_ok_and_device_removed() {
        struct MockFenceOps {
            res: Result<u32, i32>,
            removed_reason: i32,
            locked: bool,
            cleaned: bool,
            last_hr: Option<i32>,
        }
        impl W39a02Dx12FenceOps for MockFenceOps {
            fn lock(&mut self) {
                self.locked = true;
            }
            fn unlock(&mut self) {
                self.locked = false;
            }
            fn create_fence(&mut self) -> Result<u32, i32> {
                self.res
            }
            fn get_device_removed_reason(&mut self) -> i32 {
                self.removed_reason
            }
            fn map_hresult(&mut self, hr: i32) -> (u32, u32) {
                self.last_hr = Some(hr);
                (hr as u32, 7)
            }
            fn report_error(
                &mut self,
                _fn_name: &'static str,
                err: (u32, u32),
                _msg: &'static str,
            ) -> W39a02Status {
                W39a02Status {
                    code: err.0,
                    extra: err.1,
                }
            }
            fn cleanup_guard(&mut self) {
                self.cleaned = true;
            }
        }

        let mut ok_ops = MockFenceOps {
            res: Ok(0x55),
            removed_reason: 0,
            locked: false,
            cleaned: false,
            last_hr: None,
        };
        let fence = w39a02_dx12_create_gpu_fence(|| 42, &mut ok_ops).unwrap();
        assert_eq!(fence.id, 42);
        assert_eq!(fence.handle, 0x55);
        assert!(!ok_ops.locked && ok_ops.cleaned);

        let mut err_ops = MockFenceOps {
            res: Err(-0x7785_fffb),
            removed_reason: -0x7785_fffa,
            locked: false,
            cleaned: false,
            last_hr: None,
        };
        let err = w39a02_dx12_create_gpu_fence(|| 43, &mut err_ops).unwrap_err();
        assert_eq!(err_ops.last_hr, Some(-0x7785_fffa));
        assert_eq!(err.extra, 7);
        assert!(!err_ops.locked && err_ops.cleaned);
    }

    #[test]
    fn dx12_create_rw_buffer_view_modes_and_descriptor_failure() {
        struct MockOps {
            descs: Vec<u32>,
            last_uav: Option<(u32, W39a02Dx12BufferUavDesc, u32)>,
            copied: Option<(u32, u32)>,
        }
        impl W39a02Dx12RwBufferViewOps for MockOps {
            fn lock(&mut self) {}
            fn unlock(&mut self) {}
            fn alloc_descriptor(&mut self) -> Option<u32> {
                self.descs.pop()
            }
            fn create_uav(
                &mut self,
                resource_handle: u32,
                desc: &W39a02Dx12BufferUavDesc,
                cpu_desc: u32,
            ) {
                self.last_uav = Some((resource_handle, *desc, cpu_desc));
            }
            fn copy_descriptor(&mut self, dst_desc: u32, src_desc: u32) {
                self.copied = Some((dst_desc, src_desc));
            }
            fn report_error(
                &mut self,
                _fn_name: &'static str,
                code: u32,
                _msg: &'static str,
            ) -> W39a02Status {
                W39a02Status { code, extra: 0 }
            }
            fn cleanup_guard(&mut self) {}
        }

        let table = [0, 28, 41];
        let mut ops = MockOps {
            descs: vec![200, 100],
            last_uav: None,
            copied: None,
        };
        let view = w39a02_dx12_create_rw_buffer_view(
            Some((9, 16 << 17, 0x77)),
            0,
            64,
            128,
            2,
            &table,
            || 1,
            &mut ops,
        )
        .unwrap();
        assert_eq!(view.cpu_descriptor, 100);
        assert_eq!(view.gpu_descriptor, 200);
        assert_eq!(view.ref_target, 0x77);
        assert_eq!(ops.copied, Some((200, 100)));
        let (_, uav, _) = ops.last_uav.unwrap();
        assert_eq!(
            (uav.format, uav.first_element, uav.num_elements, uav.flags),
            (0x27, 16, 32, 1)
        );

        let mut ops_typed = MockOps {
            descs: vec![201, 101],
            last_uav: None,
            copied: None,
        };
        let typed = w39a02_dx12_create_rw_buffer_view(
            Some((9, 32 << 17, 0x77)),
            2,
            4,
            8,
            2,
            &table,
            || 2,
            &mut ops_typed,
        )
        .unwrap();
        assert_eq!(typed.format_byte, 2);
        assert_eq!(ops_typed.last_uav.unwrap().1.format, 41);

        let mut ops_fail = MockOps {
            descs: vec![],
            last_uav: None,
            copied: None,
        };
        assert_eq!(
            w39a02_dx12_create_rw_buffer_view(None, 1, 0, 4, 0, &table, || 3, &mut ops_fail),
            Err(W39a02Status { code: 2, extra: 0 })
        );
    }

    #[test]
    fn dx12_create_rw_texture_view_dimensions_and_invalid_type() {
        struct MockOps {
            descs: Vec<u32>,
            retained: Vec<u32>,
            last_uav: Option<W39a02Dx12TextureUavDesc>,
        }
        impl W39a02Dx12RwTextureViewOps for MockOps {
            fn lock(&mut self) {}
            fn unlock(&mut self) {}
            fn retain_texture(&mut self, tex_id: u32) {
                self.retained.push(tex_id);
            }
            fn alloc_descriptor(&mut self) -> Option<u32> {
                self.descs.pop()
            }
            fn create_uav(
                &mut self,
                _resource_handle: u32,
                desc: &W39a02Dx12TextureUavDesc,
                _cpu_desc: u32,
            ) {
                self.last_uav = Some(*desc);
            }
            fn copy_descriptor(&mut self, _dst_desc: u32, _src_desc: u32) {}
            fn report_error(
                &mut self,
                _fn_name: &'static str,
                code: u32,
                arg: u32,
                _msg: &'static str,
            ) -> W39a02Status {
                W39a02Status { code, extra: arg }
            }
            fn cleanup_guard(&mut self) {}
        }

        let table = [0, 87];
        let mut ops = MockOps {
            descs: vec![20, 10],
            retained: Vec::new(),
            last_uav: None,
        };
        let v = w39a02_dx12_create_rw_texture_view(
            Some((5, 50, 500)),
            (1 << 8) | 8,
            2,
            3,
            10,
            &table,
            || 7,
            &mut ops,
        )
        .unwrap();
        assert_eq!(ops.retained, vec![5]);
        assert_eq!(v.format_byte, 1);
        let uav = ops.last_uav.unwrap();
        assert_eq!(
            (
                uav.format,
                uav.view_dimension,
                uav.mip_slice,
                uav.first_slice,
                uav.slice_count
            ),
            (87, 8, 2, 3, 0xffff_ffff)
        );

        let mut bad_ops = MockOps {
            descs: vec![20, 10],
            retained: Vec::new(),
            last_uav: None,
        };
        let err = w39a02_dx12_create_rw_texture_view(None, 9, 0, 0, 1, &table, || 8, &mut bad_ops)
            .unwrap_err();
        assert_eq!(err, W39a02Status { code: 1, extra: 9 });
    }

    #[test]
    fn dx12_create_texture_view_cube_array_divides_by_six() {
        struct MockOps {
            descs: Vec<u32>,
            last_srv: Option<W39a02Dx12SrvDesc>,
            last_packed: u32,
        }
        impl W39a02Dx12TextureViewOps for MockOps {
            fn lock(&mut self) {}
            fn unlock(&mut self) {}
            fn retain_texture(&mut self, _tex_id: u32) {}
            fn alloc_descriptor(&mut self) -> Option<u32> {
                self.descs.pop()
            }
            fn map_srv_format(&mut self, packed_fmt_and_mip: u32) -> u32 {
                self.last_packed = packed_fmt_and_mip;
                28
            }
            fn create_srv(
                &mut self,
                _resource_handle: u32,
                desc: &W39a02Dx12SrvDesc,
                _cpu_desc: u32,
            ) {
                self.last_srv = Some(*desc);
            }
            fn report_error(
                &mut self,
                _fn_name: &'static str,
                code: u32,
                arg: u32,
                _msg: &'static str,
            ) -> W39a02Status {
                W39a02Status { code, extra: arg }
            }
            fn cleanup_guard(&mut self) {}
        }

        let mut ops = MockOps {
            descs: vec![300],
            last_srv: None,
            last_packed: 0,
        };
        let tv = w39a02_dx12_create_texture_view(
            Some((1, 2, 3)),
            (4 << 8) | 7,
            1,
            3,
            6,
            12,
            || 77,
            &mut ops,
        )
        .unwrap();
        assert_eq!((tv.id, tv.descriptor, tv.ref_target), (77, 300, 3));
        assert_eq!(ops.last_packed, 0x0100_0004);
        let srv = ops.last_srv.unwrap();
        assert_eq!(srv.view_dimension, 10);
        assert_eq!(srv.shader_4_component_mapping, 0x1688);
        assert_eq!(srv.words, [1, 3, 6, 2, 0, 0]);
    }

    #[test]
    fn gles_create_buffer_cpu_gpu_and_unsupported() {
        struct MockGlesBuf {
            calls: Vec<(u32, u32, u32)>,
        }
        impl W39a02GlesBufferOps for MockGlesBuf {
            fn alloc_cpu_buffer(&mut self, byte_size: u32) -> u32 {
                0x1000 + byte_size
            }
            fn gen_buffer(&mut self) -> u32 {
                99
            }
            fn bind_buffer(&mut self, target: u32, handle: u32) {
                self.calls.push((1, target, handle));
            }
            fn buffer_data(&mut self, target: u32, byte_size: u32, usage: u32) {
                self.calls.push((2, target, byte_size ^ usage));
            }
            fn report_error(
                &mut self,
                _fn_name: &'static str,
                usage: u32,
                _msg: &'static str,
            ) -> W39a02Status {
                W39a02Status {
                    code: 1,
                    extra: usage,
                }
            }
        }

        let mut ops = MockGlesBuf { calls: Vec::new() };
        let staging = w39a02_gles_create_buffer(1, 2, 1, 64, 16, || 5, &mut ops).unwrap();
        assert_eq!(staging.cpu_backing, 0x1040);
        assert_eq!(staging.gl_handle, 0);

        let gpu = w39a02_gles_create_buffer(2, 4, 0, 256, 8, || 6, &mut ops).unwrap();
        assert_eq!(gpu.gl_handle, 99);
        assert_eq!(ops.calls, vec![(1, 0x8a11, 99), (2, 0x8a11, 256 ^ 0x88e6)]);

        let err = w39a02_gles_create_buffer(2, 0x100, 0, 32, 0, || 7, &mut ops).unwrap_err();
        assert_eq!(
            err,
            W39a02Status {
                code: 1,
                extra: 0x100
            }
        );
    }

    #[test]
    fn gles_small_helpers_and_views() {
        assert_eq!(w39a02_gles_alloc_obj_32(|| 10).1, [10, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(w39a02_gles_alloc_obj_8(|| 11).1, [11, 0]);

        let targets = [0, 0, 0xde1];
        let mut retained = 0;
        let (_, rw) = w39a02_gles_create_rw_texture_view(
            Some((3, 77)),
            2,
            &targets,
            |id| retained = id,
            || 12,
        );
        assert_eq!(retained, 3);
        assert_eq!((rw.id, rw.target, rw.gl_handle), (12, 0xde1, 77));

        let (_, rtv) = w39a02_gles_create_rt_view([10, 20, 30, 40], 3, || 13);
        assert_eq!(rtv.id, 13);
        assert_eq!(rtv.tex_words, [10, 20, 30, 40]);
        assert_eq!(rtv.mip_level, 3);
    }

    #[test]
    fn gles_input_layout_and_sampler() {
        let attrs = [[1, 2, 3], [4, 5, 6]];
        let (_, layout) = w39a02_gles_create_input_layout(
            &[([0, 2, 0, 16], &attrs), ([1, 2, 9, 32], &attrs)],
            &[[1; 10]],
            || 50,
        );
        assert_eq!(layout.id, 50);
        assert_eq!(layout.streams[0].attrs, attrs);
        assert!(layout.streams[1].attrs.is_empty());
        assert_eq!(layout.samplers.len(), 1);

        let mut deleted = Vec::new();
        let err = w39a02_gles_create_sampler(
            || 51,
            |h| {
                *h = 888;
                W39a02Status { code: 2, extra: 0 }
            },
            |h| deleted.push(h),
        )
        .unwrap_err();
        assert_eq!(err.code, 2);
        assert_eq!(deleted, vec![888]);
    }

    #[test]
    fn gles_texture_and_swapchain_creation() {
        struct MockTexOps {
            storage: Vec<(u32, u32, u32, u32)>,
        }
        impl W39a02GlesTextureOps for MockTexOps {
            fn gen_texture(&mut self) -> u32 {
                500
            }
            fn bind_texture(&mut self, _target: u32, _handle: u32) {}
            fn tex_parameter_i(&mut self, _target: u32, _pname: u32, _param: i32) {}
            fn tex_storage_2d(
                &mut self,
                target: u32,
                levels: u32,
                internal_fmt: u32,
                width: u32,
                height: u32,
            ) {
                self.storage
                    .push((target, levels, internal_fmt, width * height));
            }
            fn tex_storage_3d(
                &mut self,
                target: u32,
                levels: u32,
                internal_fmt: u32,
                width: u32,
                height: u32,
                depth: u32,
            ) {
                self.storage
                    .push((target, levels, internal_fmt, width * height * depth));
            }
            fn tex_storage_2d_multisample(
                &mut self,
                _target: u32,
                _samples: u32,
                _internal_fmt: u32,
                _width: u32,
                _height: u32,
                _fixed_sample_locations: u32,
            ) {
            }
            #[allow(clippy::too_many_arguments)]
            fn tex_storage_3d_multisample(
                &mut self,
                _target: u32,
                _samples: u32,
                _internal_fmt: u32,
                _width: u32,
                _height: u32,
                _depth: u32,
                _fixed_sample_locations: u32,
            ) {
            }
        }

        let mut targets = vec![0; 10];
        targets[2] = 0xde1;
        targets[9] = 0x8d41;
        let fmts = [0x8058; 8];
        let mut next = 0u32;
        let mut tex_ops = MockTexOps {
            storage: Vec::new(),
        };
        let sc = w39a02_gles_create_swapchain_texture(
            0xabc,
            640,
            480,
            1,
            2,
            3,
            &targets,
            &fmts,
            || {
                next += 1;
                next
            },
            |_| {},
            |_, _| W39a02Status { code: 1, extra: 0 },
            &mut tex_ops,
        )
        .unwrap();
        assert_eq!(sc.texture.extent_packed, (639) | (479 << 16));
        assert_eq!(sc.rt_view.owner, 0xabc);
        assert_eq!(sc.view_bit0.unwrap().target, 0x8d41);
        assert_eq!(sc.view_bit1.unwrap().target, 0x8d41);
        assert_eq!(tex_ops.storage, vec![(0xde1, 1, 0x8058, 640 * 480)]);
    }

    #[test]
    fn zlib_inflate_init2_validates_and_normalizes_window_bits() {
        let mut strm = W39a02ZlibStream::<u32> {
            msg: Some("old"),
            state: None,
            has_custom_alloc: false,
            has_custom_free: false,
        };
        assert_eq!(
            w39a02_zlib_inflate_init2(
                Some(&mut strm),
                15,
                Some(b"2.0"),
                0x38,
                |_, _| true,
                |_| {},
                |_| 0,
                |_| {}
            ),
            -6
        );
        assert_eq!(
            w39a02_zlib_inflate_init2(
                Some(&mut strm),
                31,
                Some(b"1.2.11"),
                0x38,
                |_, _| true,
                |_| {},
                |_| 0,
                |_| {}
            ),
            0
        );
        let st = strm.state.as_ref().unwrap();
        assert_eq!((st.mode, st.wrap, st.wbits), (0x3f34, 6, 15));
        assert!(strm.has_custom_alloc && strm.has_custom_free);

        let mut raw_strm = W39a02ZlibStream::<u32> {
            msg: None,
            state: None,
            has_custom_alloc: false,
            has_custom_free: false,
        };
        assert_eq!(
            w39a02_zlib_inflate_init2(
                Some(&mut raw_strm),
                -15,
                Some(b"1"),
                0x38,
                |_, _| true,
                |_| {},
                |_| 0,
                |_| {}
            ),
            0
        );
        assert_eq!(raw_strm.state.unwrap().wrap, 0);
    }

    #[test]
    fn bz_compress_init_validates_allocates_and_handles_oom() {
        let mut strm = W39a02BzCompressStream {
            total_in_lo32: 1,
            total_in_hi32: 2,
            total_out_lo32: 3,
            total_out_hi32: 4,
            state: None,
            has_custom_alloc: false,
            has_custom_free: false,
        };
        let mut allocs = Vec::new();
        let mut init_called = false;
        let rc = w39a02_bz_compress_init(
            Some(&mut strm),
            5,
            1,
            0,
            |items, size| {
                allocs.push((items, size));
                Some(allocs.len() as u32)
            },
            |_| {},
            |_| init_called = true,
        );
        assert_eq!(rc, 0);
        assert!(init_called);
        assert_eq!(
            allocs,
            vec![
                (0xd9b0, 1),
                (2_000_000, 1),
                (2_000_000 + 0x88, 1),
                (0x0004_0004, 1),
            ]
        );
        let st = strm.state.as_ref().unwrap();
        assert_eq!(
            (st.work_factor, st.nblock_max, st.n_in_use),
            (30, 500_000 - 19, 0x100)
        );

        let mut freed = Vec::new();
        let mut count = 0u32;
        let oom = w39a02_bz_compress_init(
            Some(&mut strm),
            5,
            0,
            10,
            |_, _| {
                count += 1;
                if count == 3 { None } else { Some(count) }
            },
            |tok| freed.push(tok),
            |_| {},
        );
        assert_eq!(oom, -3);
        assert_eq!(freed, vec![2, 4, 1]);
    }
}
