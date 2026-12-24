//! Native NGX DLSS 5 Neural Rendering on Vulkan.
use crate::{DlssError, DlssSdk, nvsdk_ngx::*};
use std::{
    ptr,
    sync::{Arc, Mutex},
};
use wgpu::{
    Adapter, CommandBuffer, CommandEncoder, Device, Queue, TextureTransition, TextureUses,
    TextureView, hal::api::Vulkan,
};

impl DlssSdk {
    pub fn neural_rendering_available(&self) -> bool {
        let mut available = 0;
        unsafe {
            check_ngx_result(NVSDK_NGX_Parameter_GetI(
                self.parameters,
                NVSDK_NGX_Parameter_DLSSNR_Available.as_ptr().cast(),
                &mut available,
            ))
            .is_ok()
                && available != 0
        }
    }
}

pub struct NeuralRenderer {
    sdk: Arc<Mutex<DlssSdk>>,
    feature: *mut NVSDK_NGX_Handle,
    parameters: *mut NVSDK_NGX_Parameter,
}
// Vulkan commands and NGX calls are serialized by the renderer and SDK mutex.
unsafe impl Send for NeuralRenderer {}
unsafe impl Sync for NeuralRenderer {}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Appearance {
    pub intensity: f32,
    pub tone: f32,
    pub structure: f32,
    pub style: u32,
}

impl NeuralRenderer {
    pub fn new(
        sdk: &Arc<Mutex<DlssSdk>>,
        device: &Device,
        queue: &Queue,
        width: u32,
        height: u32,
    ) -> Result<Self, DlssError> {
        let guard = sdk.lock().unwrap();
        let mut parameters = ptr::null_mut();
        let mut feature = ptr::null_mut();
        let mut encoder = device.create_command_encoder(&Default::default());
        unsafe {
            check_ngx_result(NVSDK_NGX_VULKAN_AllocateParameters(&mut parameters))?;
            NVSDK_NGX_Parameter_SetI(
                parameters,
                NVSDK_NGX_Parameter_DLSSNR_Hint_Render_Preset
                    .as_ptr()
                    .cast(),
                2,
            );
            let vk_device = device.as_hal::<Vulkan>().unwrap().raw_device().handle();
            let result = encoder.as_hal_mut::<Vulkan, _, _>(|hal| {
                NGX_VULKAN_CREATE_DLSSNR_EXT1(
                    vk_device,
                    hal.unwrap().raw_handle(),
                    1,
                    1,
                    &mut feature,
                    parameters,
                    &mut NVSDK_NGX_DLSSNR_Create_Params {
                        Width: width,
                        Height: height,
                    },
                )
            });
            if let Err(error) = check_ngx_result(result) {
                NVSDK_NGX_VULKAN_DestroyParameters(parameters);
                return Err(error);
            }
        }
        queue.submit([encoder.finish()]);
        drop(guard);
        Ok(Self {
            sdk: sdk.clone(),
            parameters,
            feature,
        })
    }

    pub fn render(
        &mut self,
        adapter: &Adapter,
        encoder: &mut CommandEncoder,
        color: &TextureView,
        output: &TextureView,
        depth: &TextureView,
        motion: &TextureView,
        guide_extent: [u32; 2],
        appearance: Appearance,
        reset: bool,
    ) -> Result<CommandBuffer, DlssError> {
        let guard = self.sdk.lock().unwrap();
        let extent = |w, h| NVSDK_NGX_Dimensions {
            Width: w,
            Height: h,
        };
        let full = extent(color.texture().width(), color.texture().height());
        let guide = extent(guide_extent[0], guide_extent[1]);
        let mut color_resource = texture_to_ngx(color, adapter);
        let mut output_resource = texture_to_ngx(output, adapter);
        let mut depth_resource = texture_to_ngx(depth, adapter);
        let mut motion_resource = texture_to_ngx(motion, adapter);
        // All optional resources are NULL and all subrect origins are zero.
        let mut params: NVSDK_NGX_VK_DLSSNR_Eval_Params = unsafe { std::mem::zeroed() };
        params.pInColor = &mut color_resource;
        params.pInOutput = &mut output_resource;
        params.pInDepth = &mut depth_resource;
        params.pInMVec = &mut motion_resource;
        params.InColorSubrectSize = full;
        params.InOutputSubrectSize = full;
        params.InDepthSubrectSize = guide;
        params.InMVecSubrectSize = guide;
        // Bevy stores current-minus-previous UV displacement. NR expects previous-minus-current
        // displacement in display pixels, even when its motion field is lower resolution.
        params.InMVecScaleX = -(full.Width as f32);
        params.InMVecScaleY = -(full.Height as f32);
        params.InDepthInverted = 1;
        params.InEnabled = 1;
        params.InReset = i32::from(reset);
        params.InIntensity = appearance.intensity;
        params.InLocalToneStrength = appearance.tone;
        params.InLocalStructureStrength = appearance.structure;
        params.InStyle = appearance.style;
        encoder.transition_resources(
            std::iter::empty(),
            [
                (color, TextureUses::RESOURCE),
                (depth, TextureUses::RESOURCE),
                (motion, TextureUses::RESOURCE),
                (output, TextureUses::STORAGE_READ_WRITE),
            ]
            .into_iter()
            .map(|(view, state)| TextureTransition {
                texture: view.texture(),
                selector: None,
                state,
            }),
        );
        let mut native = guard.device.create_command_encoder(&Default::default());
        unsafe {
            native.as_hal_mut::<Vulkan, _, _>(|hal| {
                check_ngx_result(NGX_VULKAN_EVALUATE_DLSSNR_EXT(
                    hal.unwrap().raw_handle(),
                    self.feature,
                    self.parameters,
                    &mut params,
                ))
            })?;
        }
        Ok(native.finish())
    }
}

impl Drop for NeuralRenderer {
    fn drop(&mut self) {
        let guard = self.sdk.lock().unwrap();
        unsafe {
            let hal = guard.device.as_hal::<Vulkan>().unwrap();
            let _ = hal.raw_device().device_wait_idle();
            NVSDK_NGX_VULKAN_ReleaseFeature(self.feature);
            NVSDK_NGX_VULKAN_DestroyParameters(self.parameters);
        }
    }
}
