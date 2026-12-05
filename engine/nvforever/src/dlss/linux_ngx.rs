//! Native Linux NVIDIA NGX Vulkan backend for DLSS Super Resolution.
//!
//! Loads `libnvidia-ngx.so.1` at runtime via `dlopen` (no build-time NVIDIA SDK dependency)
//! and looks for `libnvidia-ngx-dlss.so.*` in `<exe_dir>/dlss/` (or `NVF_DLSS_DIR`).

#![cfg(target_os = "linux")]

use std::ffi::{c_char, c_int, c_uint, c_void, CStr, CString};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use ash::vk;
use bevy::log::Level;
use bevy::prelude::*;
use bevy::render::renderer::raw_vulkan_init::RawVulkanInitSettings;
use bevy::render::renderer::{RenderAdapter, RenderContext, RenderDevice, RenderInstance, RenderQueue};
use bevy::render::RenderApp;
use nvf_dlss_files::ENV_DIR;

use super::{
    note, set_loader_state, sizing, DlssState, Frame, Outcome, Unavailable, ACTIVE,
    STREAMLINE_DEVICE,
};
use crate::upscaler::{DlssModel, UpscaleQuality as Quality};

// ---------------------------------------------------------------------------
// NGX C ABI constants & structs (from NVIDIA DLSS SDK 310.9.16 headers)
// ---------------------------------------------------------------------------

const NVSDK_NGX_VERSION_API: c_uint = 0x0000_0015;
const NVSDK_NGX_RESULT_SUCCESS: c_uint = 0x1;
const NVSDK_NGX_FEATURE_SUPER_SAMPLING: c_uint = 1;

const NVSDK_NGX_PERF_QUALITY_MAX_PERF: c_int = 0;
const NVSDK_NGX_PERF_QUALITY_BALANCED: c_int = 1;
const NVSDK_NGX_PERF_QUALITY_MAX_QUALITY: c_int = 2;
const NVSDK_NGX_PERF_QUALITY_ULTRA_PERFORMANCE: c_int = 3;
const NVSDK_NGX_PERF_QUALITY_DLAA: c_int = 5;

const NVSDK_NGX_DLSS_FLAG_IS_HDR: c_int = 1 << 0;
const NVSDK_NGX_DLSS_FLAG_MV_LOW_RES: c_int = 1 << 1;
const NVSDK_NGX_DLSS_FLAG_DEPTH_INVERTED: c_int = 1 << 3;
const NVSDK_NGX_DLSS_FLAG_AUTO_EXPOSURE: c_int = 1 << 6;

const NVSDK_NGX_RESOURCE_VK_TYPE_IMAGEVIEW: c_uint = 0;

#[repr(C)]
struct NvsdkNgxHandle {
    id: c_uint,
}

#[repr(C)]
struct NvsdkNgxParameterVTable {
    set_ull: unsafe extern "C" fn(*mut NvsdkNgxParameter, *const c_char, u64),
    set_f: unsafe extern "C" fn(*mut NvsdkNgxParameter, *const c_char, f32),
    set_d: unsafe extern "C" fn(*mut NvsdkNgxParameter, *const c_char, f64),
    set_ui: unsafe extern "C" fn(*mut NvsdkNgxParameter, *const c_char, c_uint),
    set_i: unsafe extern "C" fn(*mut NvsdkNgxParameter, *const c_char, c_int),
    _set_d3d11: unsafe extern "C" fn(*mut NvsdkNgxParameter, *const c_char, *mut c_void),
    _set_d3d12: unsafe extern "C" fn(*mut NvsdkNgxParameter, *const c_char, *mut c_void),
    set_void_ptr: unsafe extern "C" fn(*mut NvsdkNgxParameter, *const c_char, *mut c_void),
    get_ull: unsafe extern "C" fn(*const NvsdkNgxParameter, *const c_char, *mut u64) -> c_uint,
    get_f: unsafe extern "C" fn(*const NvsdkNgxParameter, *const c_char, *mut f32) -> c_uint,
    get_d: unsafe extern "C" fn(*const NvsdkNgxParameter, *const c_char, *mut f64) -> c_uint,
    get_ui: unsafe extern "C" fn(*const NvsdkNgxParameter, *const c_char, *mut c_uint) -> c_uint,
    get_i: unsafe extern "C" fn(*const NvsdkNgxParameter, *const c_char, *mut c_int) -> c_uint,
    _get_d3d11: unsafe extern "C" fn(*const NvsdkNgxParameter, *const c_char, *mut *mut c_void) -> c_uint,
    _get_d3d12: unsafe extern "C" fn(*const NvsdkNgxParameter, *const c_char, *mut *mut c_void) -> c_uint,
    get_void_ptr: unsafe extern "C" fn(*const NvsdkNgxParameter, *const c_char, *mut *mut c_void) -> c_uint,
    reset: unsafe extern "C" fn(*mut NvsdkNgxParameter),
}

#[repr(C)]
struct NvsdkNgxParameter {
    vtable: *const NvsdkNgxParameterVTable,
}

impl NvsdkNgxParameter {
    unsafe fn set_ui(&mut self, name: &CStr, val: u32) {
        ((*self.vtable).set_ui)(self, name.as_ptr(), val);
    }
    unsafe fn set_i(&mut self, name: &CStr, val: i32) {
        ((*self.vtable).set_i)(self, name.as_ptr(), val);
    }
    unsafe fn set_f(&mut self, name: &CStr, val: f32) {
        ((*self.vtable).set_f)(self, name.as_ptr(), val);
    }
    unsafe fn set_ptr(&mut self, name: &CStr, val: *mut c_void) {
        ((*self.vtable).set_void_ptr)(self, name.as_ptr(), val);
    }
    unsafe fn get_i(&self, name: &CStr) -> Option<i32> {
        let mut out = 0i32;
        if ((*self.vtable).get_i)(self, name.as_ptr(), &mut out) == NVSDK_NGX_RESULT_SUCCESS {
            Some(out)
        } else {
            None
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
struct NvsdkNgxImageViewInfoVk {
    image_view: vk::ImageView,
    image: vk::Image,
    subresource_range: vk::ImageSubresourceRange,
    format: vk::Format,
    width: c_uint,
    height: c_uint,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct NvsdkNgxResourceVk {
    image_view_info: NvsdkNgxImageViewInfoVk,
    res_type: c_uint,
    read_write: bool,
}

type PfnInitExt2 = unsafe extern "C" fn(
    u64,
    *const u32,
    vk::Instance,
    vk::PhysicalDevice,
    vk::Device,
    *const c_void,
    *const c_void,
    c_uint,
    *const NvsdkNgxParameter,
) -> c_uint;
type PfnGetCapabilityParameters = unsafe extern "C" fn(*mut *mut NvsdkNgxParameter) -> c_uint;
type PfnAllocateParameters = unsafe extern "C" fn(*mut *mut NvsdkNgxParameter) -> c_uint;
type PfnDestroyParameters = unsafe extern "C" fn(*mut NvsdkNgxParameter) -> c_uint;
type PfnCreateFeature1 = unsafe extern "C" fn(
    vk::Device,
    vk::CommandBuffer,
    c_uint,
    *const NvsdkNgxParameter,
    *mut *mut NvsdkNgxHandle,
) -> c_uint;
type PfnReleaseFeature = unsafe extern "C" fn(*mut NvsdkNgxHandle) -> c_uint;
type PfnEvaluateFeature = unsafe extern "C" fn(
    vk::CommandBuffer,
    *const NvsdkNgxHandle,
    *const NvsdkNgxParameter,
    *const c_void,
) -> c_uint;
type PfnShutdown1 = unsafe extern "C" fn(vk::Device) -> c_uint;

struct NgxApi {
    _lib: *mut c_void,
    init_ext2: PfnInitExt2,
    get_cap_params: PfnGetCapabilityParameters,
    alloc_params: PfnAllocateParameters,
    destroy_params: PfnDestroyParameters,
    create_feature1: PfnCreateFeature1,
    release_feature: PfnReleaseFeature,
    evaluate_feature: PfnEvaluateFeature,
    shutdown1: PfnShutdown1,
}

unsafe impl Send for NgxApi {}
unsafe impl Sync for NgxApi {}

impl NgxApi {
    fn load() -> Result<Self, String> {
        unsafe {
            let lib_name = CString::new("libnvidia-ngx.so.1").unwrap();
            let lib = libc::dlopen(lib_name.as_ptr(), libc::RTLD_LAZY | libc::RTLD_LOCAL);
            if lib.is_null() {
                return Err("libnvidia-ngx.so.1 could not be loaded".to_string());
            }
            macro_rules! sym {
                ($name:expr, $ty:ty) => {{
                    let cname = CString::new($name).unwrap();
                    let ptr = libc::dlsym(lib, cname.as_ptr());
                    if ptr.is_null() {
                        return Err(format!("missing symbol {}", $name));
                    }
                    std::mem::transmute::<*mut c_void, $ty>(ptr)
                }};
            }
            Ok(Self {
                _lib: lib,
                init_ext2: sym!("NVSDK_NGX_VULKAN_Init_Ext2", PfnInitExt2),
                get_cap_params: sym!("NVSDK_NGX_VULKAN_GetCapabilityParameters", PfnGetCapabilityParameters),
                alloc_params: sym!("NVSDK_NGX_VULKAN_AllocateParameters", PfnAllocateParameters),
                destroy_params: sym!("NVSDK_NGX_VULKAN_DestroyParameters", PfnDestroyParameters),
                create_feature1: sym!("NVSDK_NGX_VULKAN_CreateFeature1", PfnCreateFeature1),
                release_feature: sym!("NVSDK_NGX_VULKAN_ReleaseFeature", PfnReleaseFeature),
                evaluate_feature: sym!("NVSDK_NGX_VULKAN_EvaluateFeature", PfnEvaluateFeature),
                shutdown1: sym!("NVSDK_NGX_VULKAN_Shutdown1", PfnShutdown1),
            })
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct FeatureConfig {
    render_w: u32,
    render_h: u32,
    output_w: u32,
    output_h: u32,
    quality: Quality,
    hdr: bool,
    model: DlssModel,
}

struct LinuxNgxState {
    api: NgxApi,
    device: RenderDevice,
    _queue: RenderQueue,
    _adapter: RenderAdapter,
    _instance: RenderInstance,
    raw_device: vk::Device,
    eval_params: *mut NvsdkNgxParameter,
    feature: *mut NvsdkNgxHandle,
    active_config: Option<FeatureConfig>,
    desired_model: DlssModel,
}

unsafe impl Send for LinuxNgxState {}

static STATE: Mutex<Option<LinuxNgxState>> = Mutex::new(None);

fn resolve_dlss_dir() -> Option<PathBuf> {
    if let Some(env) = std::env::var_os(ENV_DIR) {
        let p = PathBuf::from(env);
        if p.is_dir() {
            return Some(p);
        }
    }
    let exe_dir = std::env::current_exe().ok()?.parent()?.to_path_buf();
    let dlss_dir = exe_dir.join("dlss");
    if dlss_dir.is_dir() {
        Some(dlss_dir)
    } else {
        None
    }
}

fn has_linux_dlss_so(dir: &Path) -> bool {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return false;
    };
    entries.flatten().any(|e| {
        e.file_name()
            .to_str()
            .is_some_and(|n| n.starts_with("libnvidia-ngx-dlss.so"))
    })
}

pub(super) fn bundle_present() -> bool {
    let Some(dir) = resolve_dlss_dir() else {
        return false;
    };
    if !has_linux_dlss_so(&dir) {
        return false;
    }
    // Quick check that libnvidia-ngx.so.1 is present on the system.
    unsafe {
        let cname = CString::new("libnvidia-ngx.so.1").unwrap();
        let lib = libc::dlopen(cname.as_ptr(), libc::RTLD_LAZY | libc::RTLD_NOLOAD);
        if !lib.is_null() {
            libc::dlclose(lib);
            return true;
        }
        let lib = libc::dlopen(cname.as_ptr(), libc::RTLD_LAZY | libc::RTLD_LOCAL);
        if !lib.is_null() {
            libc::dlclose(lib);
            return true;
        }
    }
    false
}

pub(super) fn start(app: &mut App) {
    let Some(dir) = resolve_dlss_dir() else {
        set_loader_state(DlssState::Unavailable(Unavailable::FilesMissing));
        note(Level::INFO, "linux NGX: dlss folder not found");
        return;
    };
    if !has_linux_dlss_so(&dir) {
        set_loader_state(DlssState::Unavailable(Unavailable::FilesMissing));
        note(Level::INFO, "linux NGX: libnvidia-ngx-dlss.so.* not found in dlss folder");
        return;
    }

    // Request NGX Vulkan device extensions before Bevy creates the Vulkan device.
    let mut settings = app.world_mut().get_resource_or_init::<RawVulkanInitSettings>();
    unsafe {
        settings.add_create_device_callback(|args, adapter, _features| {
            let offered = adapter.physical_device_capabilities();
            let wants: &[&CStr] = &[
                c"VK_NVX_binary_import",
                c"VK_NVX_image_view_handle",
                c"VK_KHR_push_descriptor",
            ];
            for &ext in wants {
                if offered.supports_extension(ext) && !args.extensions.contains(&ext) {
                    args.extensions.push(ext);
                }
            }
        });
    }
    note(Level::INFO, format!("linux NGX: queued Vulkan extensions (dlss dir: {})", dir.display()));
}

fn to_utf32_nul(s: &str) -> Vec<u32> {
    let mut out: Vec<u32> = s.chars().map(|c| c as u32).collect();
    out.push(0);
    out
}

pub(super) fn after_device(app: &mut App) {
    let Some(dir) = resolve_dlss_dir() else { return };
    if !has_linux_dlss_so(&dir) {
        return;
    }
    let Some(render_app) = app.get_sub_app(RenderApp) else { return };
    let world = render_app.world();
    let (Some(device), Some(queue), Some(adapter), Some(instance)) = (
        world.get_resource::<RenderDevice>().cloned(),
        world.get_resource::<RenderQueue>().cloned(),
        world.get_resource::<RenderAdapter>().cloned(),
        world.get_resource::<RenderInstance>().cloned(),
    ) else {
        return;
    };

    let api = match NgxApi::load() {
        Ok(a) => a,
        Err(e) => {
            set_loader_state(DlssState::Unavailable(Unavailable::GpuNotSupported));
            note(Level::WARN, format!("linux NGX: {e}"));
            return;
        }
    };

    let (raw_instance, raw_pd, raw_device, gipa, gdpa) = unsafe {
        let Some(hal_adapter) = adapter.as_hal::<wgpu::hal::api::Vulkan>() else {
            set_loader_state(DlssState::Unavailable(Unavailable::GpuNotSupported));
            return;
        };
        let Some(hal_device) = device.wgpu_device().as_hal::<wgpu::hal::api::Vulkan>() else {
            set_loader_state(DlssState::Unavailable(Unavailable::GpuNotSupported));
            return;
        };
        let shared = hal_adapter.shared_instance();
        (
            shared.raw_instance().handle(),
            hal_adapter.raw_physical_device(),
            hal_device.raw_device().handle(),
            shared.entry().static_fn().get_instance_proc_addr as *const c_void,
            shared.raw_instance().fp_v1_0().get_device_proc_addr as *const c_void,
        )
    };

    let data_path = to_utf32_nul(&dir.to_string_lossy());
    unsafe {
        let res = (api.init_ext2)(
            0x2313_1313,
            data_path.as_ptr(),
            raw_instance,
            raw_pd,
            raw_device,
            gipa,
            gdpa,
            NVSDK_NGX_VERSION_API,
            std::ptr::null(),
        );
        if res != NVSDK_NGX_RESULT_SUCCESS {
            set_loader_state(DlssState::Unavailable(Unavailable::GpuNotSupported));
            note(Level::WARN, format!("linux NGX: NVSDK_NGX_VULKAN_Init_Ext2 failed (0x{res:08X})"));
            return;
        }

        let mut cap_params: *mut NvsdkNgxParameter = std::ptr::null_mut();
        let cap_res = (api.get_cap_params)(&mut cap_params);
        let available = if cap_res == NVSDK_NGX_RESULT_SUCCESS && !cap_params.is_null() {
            (*cap_params).get_i(c"SuperSampling.Available").unwrap_or(0) != 0
        } else {
            false
        };
        if !available {
            (api.shutdown1)(raw_device);
            set_loader_state(DlssState::Unavailable(Unavailable::GpuNotSupported));
            note(Level::WARN, "linux NGX: SuperSampling not available on this GPU/driver");
            return;
        }

        let mut eval_params: *mut NvsdkNgxParameter = std::ptr::null_mut();
        if (api.alloc_params)(&mut eval_params) != NVSDK_NGX_RESULT_SUCCESS || eval_params.is_null() {
            (api.shutdown1)(raw_device);
            set_loader_state(DlssState::Unavailable(Unavailable::GpuNotSupported));
            note(Level::WARN, "linux NGX: AllocateParameters failed");
            return;
        }

        *STATE.lock().unwrap_or_else(PoisonError::into_inner) = Some(LinuxNgxState {
            api,
            device,
            _queue: queue,
            _adapter: adapter,
            _instance: instance,
            raw_device,
            eval_params,
            feature: std::ptr::null_mut(),
            active_config: None,
            desired_model: DlssModel::Default,
        });
    }

    ACTIVE.store(true, std::sync::atomic::Ordering::Relaxed);
    STREAMLINE_DEVICE.store(true, std::sync::atomic::Ordering::Relaxed);
    set_loader_state(DlssState::Ready);
    note(Level::INFO, "linux NGX: DLSS Super Resolution ready (native Vulkan)");
}

pub(super) fn optimal_settings(key: sizing::Key) -> Option<sizing::Optimal> {
    let ratio = match key.quality {
        Quality::NativeAa => 1.0_f32,
        Quality::Quality => 1.0 / 1.5,
        Quality::Balanced => 1.0 / 1.7,
        Quality::Performance => 1.0 / 2.0,
        Quality::UltraPerformance => 1.0 / 3.0,
    };
    let even = |v: f32, max_v: u32| -> u32 {
        (((v.round() as u32) & !1).max(32)).min(max_v)
    };
    let render = UVec2::new(
        even(key.output.x as f32 * ratio, key.output.x),
        even(key.output.y as f32 * ratio, key.output.y),
    );
    Some(sizing::Optimal {
        render,
        min: UVec2::new(even(key.output.x as f32 * 0.33, key.output.x), even(key.output.y as f32 * 0.33, key.output.y)),
        max: key.output,
    })
}

pub(super) fn configure(_key: sizing::Key, model: DlssModel, _optimal: sizing::Optimal) {
    let mut guard = STATE.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(st) = guard.as_mut() {
        st.desired_model = model;
    }
}

pub(super) fn release() {
    let mut guard = STATE.lock().unwrap_or_else(PoisonError::into_inner);
    let Some(st) = guard.as_mut() else { return };
    if !st.feature.is_null() {
        let _ = st.device.wgpu_device().poll(wgpu::PollType::wait_indefinitely());
        unsafe {
            if let Some(hal) = st.device.wgpu_device().as_hal::<wgpu::hal::api::Vulkan>() {
                let _ = hal.raw_device().device_wait_idle();
            }
            (st.api.release_feature)(st.feature);
        }
        st.feature = std::ptr::null_mut();
        st.active_config = None;
    }
}

fn perf_quality(q: Quality) -> c_int {
    match q {
        Quality::NativeAa => NVSDK_NGX_PERF_QUALITY_DLAA,
        Quality::Quality => NVSDK_NGX_PERF_QUALITY_MAX_QUALITY,
        Quality::Balanced => NVSDK_NGX_PERF_QUALITY_BALANCED,
        Quality::Performance => NVSDK_NGX_PERF_QUALITY_MAX_PERF,
        Quality::UltraPerformance => NVSDK_NGX_PERF_QUALITY_ULTRA_PERFORMANCE,
    }
}

fn vk_format_of(fmt: wgpu::TextureFormat) -> vk::Format {
    match fmt {
        wgpu::TextureFormat::Rgba16Float => vk::Format::R16G16B16A16_SFLOAT,
        wgpu::TextureFormat::Rgba8Unorm => vk::Format::R8G8B8A8_UNORM,
        wgpu::TextureFormat::Rgba8UnormSrgb => vk::Format::R8G8B8A8_SRGB,
        wgpu::TextureFormat::Bgra8Unorm => vk::Format::B8G8R8A8_UNORM,
        wgpu::TextureFormat::Bgra8UnormSrgb => vk::Format::B8G8R8A8_SRGB,
        wgpu::TextureFormat::Rg16Float => vk::Format::R16G16_SFLOAT,
        wgpu::TextureFormat::R32Float => vk::Format::R32_SFLOAT,
        wgpu::TextureFormat::Depth32Float => vk::Format::D32_SFLOAT,
        _ => vk::Format::R16G16B16A16_SFLOAT,
    }
}

fn make_resource(
    tex: &wgpu::Texture,
    view: &wgpu::TextureView,
    width: u32,
    height: u32,
    read_write: bool,
) -> Option<NvsdkNgxResourceVk> {
    let image = unsafe { tex.as_hal::<wgpu::hal::api::Vulkan>() }.map(|t| unsafe { t.raw_handle() })?;
    let image_view = unsafe { view.as_hal::<wgpu::hal::api::Vulkan>() }.map(|v| unsafe { v.raw_handle() })?;
    let fmt = tex.format();
    let aspect = if fmt.has_depth_aspect() {
        vk::ImageAspectFlags::DEPTH
    } else {
        vk::ImageAspectFlags::COLOR
    };
    Some(NvsdkNgxResourceVk {
        image_view_info: NvsdkNgxImageViewInfoVk {
            image_view,
            image,
            subresource_range: vk::ImageSubresourceRange {
                aspect_mask: aspect,
                base_mip_level: 0,
                level_count: 1,
                base_array_layer: 0,
                layer_count: 1,
            },
            format: vk_format_of(fmt),
            width,
            height,
        },
        res_type: NVSDK_NGX_RESOURCE_VK_TYPE_IMAGEVIEW,
        read_write,
    })
}

pub(super) fn evaluate(ctx: &mut RenderContext, frame: &Frame<'_>) -> Outcome {
    let mut guard = STATE.lock().unwrap_or_else(PoisonError::into_inner);
    let Some(st) = guard.as_mut() else {
        return Outcome::Fallback;
    };

    let hdr = sizing::hdr_format(frame.target.main_texture_format());
    let want = FeatureConfig {
        render_w: frame.render_size.x,
        render_h: frame.render_size.y,
        output_w: frame.output_size.x,
        output_h: frame.output_size.y,
        quality: frame.quality,
        hdr,
        model: st.desired_model,
    };

    let post = frame.target.post_process_write();
    let Some(mut color_res) = make_resource(
        frame.target.main_texture(),
        post.source,
        frame.render_size.x,
        frame.render_size.y,
        false,
    ) else {
        return Outcome::Fallback;
    };
    let Some(mut output_res) = make_resource(
        frame.target.main_texture_other(),
        post.destination,
        frame.output_size.x,
        frame.output_size.y,
        true,
    ) else {
        return Outcome::Fallback;
    };
    let depth_view = frame.depth.create_view(&wgpu::TextureViewDescriptor::default());
    let Some(mut depth_res) = make_resource(
        frame.depth,
        &depth_view,
        frame.render_size.x,
        frame.render_size.y,
        false,
    ) else {
        return Outcome::Fallback;
    };
    let Some(mut mv_res) = make_resource(
        frame.motion,
        frame.motion_view,
        frame.render_size.x,
        frame.render_size.y,
        false,
    ) else {
        return Outcome::Fallback;
    };

    // Release previous feature if resolution/quality/HDR/model changed.
    if st.active_config != Some(want) && !st.feature.is_null() {
        let _ = st.device.wgpu_device().poll(wgpu::PollType::wait_indefinitely());
        unsafe {
            if let Some(hal) = st.device.wgpu_device().as_hal::<wgpu::hal::api::Vulkan>() {
                let _ = hal.raw_device().device_wait_idle();
            }
            (st.api.release_feature)(st.feature);
        }
        st.feature = std::ptr::null_mut();
        st.active_config = None;
    }

    let mut encoder = ctx
        .render_device()
        .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("nvf_dlss_linux_ngx") });

    let mut ok = false;
    unsafe {
        encoder.as_hal_mut::<wgpu::hal::api::Vulkan, _, _>(|hal| {
            let Some(hal) = hal else { return };
            let cmd = hal.raw_handle();
            let params = &mut *st.eval_params;

            if st.feature.is_null() {
                params.set_ui(c"CreationNodeMask", 1);
                params.set_ui(c"VisibilityNodeMask", 1);
                params.set_ui(c"Width", want.render_w);
                params.set_ui(c"Height", want.render_h);
                params.set_ui(c"OutWidth", want.output_w);
                params.set_ui(c"OutHeight", want.output_h);
                params.set_i(c"PerfQualityValue", perf_quality(want.quality));
                let mut flags = NVSDK_NGX_DLSS_FLAG_MV_LOW_RES
                    | NVSDK_NGX_DLSS_FLAG_DEPTH_INVERTED
                    | NVSDK_NGX_DLSS_FLAG_AUTO_EXPOSURE;
                if want.hdr {
                    flags |= NVSDK_NGX_DLSS_FLAG_IS_HDR;
                }
                params.set_i(c"DLSS.Feature.Create.Flags", flags);
                params.set_i(c"DLSS.Enable.Output.Subrects", 0);

                let mut handle: *mut NvsdkNgxHandle = std::ptr::null_mut();
                let res = (st.api.create_feature1)(
                    st.raw_device,
                    cmd,
                    NVSDK_NGX_FEATURE_SUPER_SAMPLING,
                    params,
                    &mut handle,
                );
                if res != NVSDK_NGX_RESULT_SUCCESS || handle.is_null() {
                    note(Level::WARN, format!("linux NGX: CreateFeature1 failed (0x{res:08X})"));
                    return;
                }
                st.feature = handle;
                st.active_config = Some(want);
            }

            params.set_ptr(c"Color", std::ptr::from_mut(&mut color_res).cast());
            params.set_ptr(c"Output", std::ptr::from_mut(&mut output_res).cast());
            params.set_ptr(c"Depth", std::ptr::from_mut(&mut depth_res).cast());
            params.set_ptr(c"MotionVectors", std::ptr::from_mut(&mut mv_res).cast());
            params.set_f(c"Jitter.Offset.X", frame.jitter.x);
            params.set_f(c"Jitter.Offset.Y", frame.jitter.y);
            params.set_f(c"MV.Scale.X", -(frame.render_size.x as f32));
            params.set_f(c"MV.Scale.Y", -(frame.render_size.y as f32));
            params.set_i(c"Reset", i32::from(frame.reset));
            params.set_ui(c"DLSS.Render.Subrect.Dimensions.Width", frame.render_size.x);
            params.set_ui(c"DLSS.Render.Subrect.Dimensions.Height", frame.render_size.y);

            let res = (st.api.evaluate_feature)(cmd, st.feature, params, std::ptr::null());
            if res == NVSDK_NGX_RESULT_SUCCESS {
                ok = true;
            } else {
                note(Level::WARN, format!("linux NGX: EvaluateFeature failed (0x{res:08X})"));
            }
        });
    }

    ctx.add_command_buffer(encoder.finish());
    if ok {
        Outcome::Evaluated
    } else {
        Outcome::Fallback
    }
}

pub(super) fn shutdown() {
    ACTIVE.store(false, std::sync::atomic::Ordering::Relaxed);
    STREAMLINE_DEVICE.store(false, std::sync::atomic::Ordering::Relaxed);
    let mut guard = STATE.lock().unwrap_or_else(PoisonError::into_inner);
    let Some(st) = guard.take() else { return };
    let _ = st.device.wgpu_device().poll(wgpu::PollType::wait_indefinitely());
    unsafe {
        if let Some(hal) = st.device.wgpu_device().as_hal::<wgpu::hal::api::Vulkan>() {
            let _ = hal.raw_device().device_wait_idle();
        }
        if !st.feature.is_null() {
            (st.api.release_feature)(st.feature);
        }
        if !st.eval_params.is_null() {
            (st.api.destroy_params)(st.eval_params);
        }
        (st.api.shutdown1)(st.raw_device);
    }
    note(Level::INFO, "linux NGX: shut down");
}
