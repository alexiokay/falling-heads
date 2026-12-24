use crate::resources::graphics_settings::GraphicsSettings;

#[allow(clippy::too_many_arguments)] // Bevy injects each independent test resource.
pub fn smoke(
    mut commands: Commands,
    time: Res<Time<Real>>,
    mut settings: ResMut<GraphicsSettings>,
    mut virtual_time: ResMut<Time<Virtual>>,
    status: Res<NeuralStatus>,
    mut windows: Query<&mut Window>,
    mut stage: Local<(u8, f64)>,
    mut exit: MessageWriter<AppExit>,
) {
    use bevy::render::view::screenshot::{Screenshot, save_to_disk};
    let now = time.elapsed_secs_f64();
    assert!(now < 150., "DLSS NR smoke timeout at stage {}", stage.0);
    if now < 8. || now - stage.1 < 3. {
        return;
    }
    if stage.0 == 0 && stage.1 == 0. {
        commands.queue(crate::smoke_test::liquid_gallery);
        virtual_time.pause();
        stage.1 = now;
        return;
    }
    match stage.0 {
        0 => {
            assert!(
                status.available(),
                "NGX did not report Neural Rendering available"
            );
            commands
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk("target/nr-before.png"));
        }
        1 => {
            settings.neural_rendering = true;
        }
        2 => {
            assert_eq!(status.description(), "Active");
            commands
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk("target/nr-after.png"));
        }
        3 => {
            settings.neural_style = 2;
            settings.neural_structure = 75;
            settings.neural_tone = 50;
            settings.neural_intensity = 75;
            settings.dlss = false;
        }
        4 => {
            assert_eq!(status.description(), "Active");
            windows.single_mut().unwrap().resolution.set(880., 640.);
        }
        5 => {
            assert_eq!(status.description(), "Active");
            settings.neural_rendering = false;
        }
        6 => {
            assert_eq!(status.description(), "Ready");
            windows.single_mut().unwrap().resolution.set(720., 1280.);
            commands.set_state(crate::states::GameState::Settings);
        }
        7 => {
            commands.queue(|world: &mut World| {
                use crate::components::settings_menu::{SettingsNavigation, SettingsPage};
                world.resource_mut::<SettingsNavigation>().0 = SettingsPage::Graphics;
            });
        }
        8 => {
            commands
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk("target/nr-settings.png"));
        }
        9 => {
            exit.write(AppExit::Success);
        }
        _ => return,
    }
    eprintln!("[DLSS NR TEST] stage {} passed", stage.0);
    *stage = (stage.0 + 1, now);
}
use bevy::{
    anti_alias::dlss::DlssSdk,
    camera::{CameraMainTextureUsages, MainPassResolutionOverride},
    core_pipeline::{
        prepass::{DepthPrepass, MotionVectorPrepass, ViewPrepassTextures},
        schedule::{Core3d, Core3dSystems},
        upscaling::upscaling,
    },
    prelude::*,
    render::{
        RenderApp, RenderStartup,
        extract_component::{ExtractComponent, ExtractComponentPlugin},
        render_resource::TextureUsages,
        renderer::{RenderAdapter, RenderContext, RenderDevice, RenderQueue, ViewQuery},
        view::{ExtractedView, ViewTarget},
    },
};
use dlss_wgpu::neural_rendering::{Appearance, NeuralRenderer};
use std::sync::{
    Arc,
    atomic::{AtomicU8, Ordering},
};

const UNAVAILABLE: u8 = 0;
const READY: u8 = 1;
const ACTIVE: u8 = 2;
const FAILED: u8 = 3;

#[derive(Resource, Clone, Default)]
pub struct NeuralStatus(Arc<AtomicU8>);

impl NeuralStatus {
    pub fn available(&self) -> bool {
        self.0.load(Ordering::Relaxed) != UNAVAILABLE
    }
    pub fn description(&self) -> &'static str {
        match self.0.load(Ordering::Relaxed) {
            READY => "Ready",
            ACTIVE => "Active",
            FAILED => "Failed to render (see log). Toggle off to retry.",
            _ => "Unavailable on this GPU, driver or runtime",
        }
    }
}

#[derive(Component, Clone, PartialEq, ExtractComponent)]
#[extract_app(RenderApp)]
struct NeuralView(Appearance);

pub fn install(app: &mut App) {
    let status = NeuralStatus::default();
    app.insert_resource(status.clone())
        .add_plugins(ExtractComponentPlugin::<NeuralView>::default())
        .add_systems(PostUpdate, configure);
    if let Some(render) = app.get_sub_app_mut(RenderApp) {
        render
            .insert_resource(status)
            .add_systems(RenderStartup, probe)
            .add_systems(
                Core3d,
                render_scene
                    .after(Core3dSystems::PostProcess)
                    .before(upscaling),
            );
    }
}

fn probe(sdk: Option<Res<DlssSdk>>, status: Res<NeuralStatus>) {
    let available = sdk.is_some_and(|s| s.0.lock().unwrap().neural_rendering_available());
    status.0.store(
        if available { READY } else { UNAVAILABLE },
        Ordering::Relaxed,
    );
    eprintln!("[DLSS NR] available={available}");
}

#[allow(clippy::type_complexity)] // Bevy camera query with optional per-view state.
fn configure(
    mut commands: Commands,
    settings: Res<GraphicsSettings>,
    status: Res<NeuralStatus>,
    mut cameras: Query<
        (
            Entity,
            &mut CameraMainTextureUsages,
            Has<MotionVectorPrepass>,
            Option<&NeuralView>,
        ),
        With<Camera3d>,
    >,
) {
    for (entity, mut usage, motion, current) in &mut cameras {
        if !settings.neural_rendering || !status.available() {
            if current.is_some() {
                commands.entity(entity).remove::<NeuralView>();
            }
            continue;
        }
        let view = NeuralView(Appearance {
            intensity: f32::from(settings.neural_intensity) / 100.,
            tone: f32::from(settings.neural_tone) / 100.,
            structure: f32::from(settings.neural_structure) / 100.,
            style: u32::from(settings.neural_style),
        });
        if current != Some(&view) {
            commands.entity(entity).insert(view);
        }
        if !motion {
            commands
                .entity(entity)
                .insert((DepthPrepass, MotionVectorPrepass));
        }
        if !usage.0.contains(TextureUsages::STORAGE_BINDING) {
            usage.0 |= TextureUsages::STORAGE_BINDING;
        }
    }
}

#[derive(Default)]
struct History {
    key: Option<(Entity, UVec2, UVec2)>,
    renderer: Option<NeuralRenderer>,
    previous: Option<(Vec3, Appearance)>,
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn render_scene(
    view: ViewQuery<(
        Entity,
        Option<&NeuralView>,
        &ViewTarget,
        &ExtractedView,
        Option<&ViewPrepassTextures>,
        Option<&MainPassResolutionOverride>,
    )>,
    sdk: Option<Res<DlssSdk>>,
    device: Res<RenderDevice>,
    queue: Res<RenderQueue>,
    adapter: Res<RenderAdapter>,
    status: Res<NeuralStatus>,
    mut history: Local<History>,
    mut ctx: RenderContext,
) {
    let (entity, settings, target, extracted, prepass, resolution) = view.into_inner();
    let (Some(settings), Some(sdk)) = (settings, sdk) else {
        if history.key.is_some() {
            *history = History::default();
            status.0.store(READY, Ordering::Relaxed);
        }
        return;
    };
    let Some(prepass) = prepass else { return };
    let (Some(depth), Some(motion)) = (prepass.depth_only_view(), prepass.motion_vectors_view())
    else {
        return;
    };
    let output = target.main_texture_other_view();
    if !output
        .texture()
        .usage()
        .contains(TextureUsages::STORAGE_BINDING)
    {
        return;
    }
    let size = UVec2::new(output.texture().width(), output.texture().height());
    let guides = resolution
        .map_or(size, |r| r.0)
        .min(UVec2::new(prepass.size.width, prepass.size.height));
    let key = (entity, size, guides);
    if history.key != Some(key) {
        *history = History::default();
        history.key = Some(key);
        match NeuralRenderer::new(&sdk.0, device.wgpu_device(), &queue, size.x, size.y) {
            Ok(renderer) => history.renderer = Some(renderer),
            Err(error) => {
                eprintln!("[DLSS NR] creation failed: {error}");
                status.0.store(FAILED, Ordering::Relaxed);
                return;
            }
        }
    }
    let position = extracted.world_from_view.translation();
    let reset = history.previous.is_none_or(|(last, look)| {
        last.distance_squared(position) > 256. * 256. || look != settings.0
    });
    let Some(renderer) = history.renderer.as_mut() else {
        return;
    };
    match renderer.render(
        &adapter,
        ctx.command_encoder(),
        target.main_texture_view(),
        output,
        depth,
        motion,
        guides.to_array(),
        settings.0,
        reset,
    ) {
        Ok(buffer) => {
            ctx.add_command_buffer(buffer);
            // Commit the ping-pong swap only after NGX accepted this frame.
            let _ = target.post_process_write();
            history.previous = Some((position, settings.0));
            if status.0.swap(ACTIVE, Ordering::Relaxed) != ACTIVE || reset {
                eprintln!(
                    "[DLSS NR] evaluated {}x{}, guides {}x{}, {:?}",
                    size.x, size.y, guides.x, guides.y, settings.0
                );
            }
        }
        Err(error) => {
            eprintln!("[DLSS NR] evaluation failed: {error}");
            history.renderer = None;
            status.0.store(FAILED, Ordering::Relaxed);
        }
    }
}
