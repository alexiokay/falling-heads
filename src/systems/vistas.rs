//! Three distant cutout layers in the existing perspective camera. Only the
//! depth determines horizontal parallax. No scrolling screen-space texture.
//! The classic wall remains available for character packs, ASCII and RR.
use super::{
    asset_packs::AssetPacks,
    head_geometry,
    progression::expedition::{Book, Dive, REGIONS, region_id},
};
use crate::{
    components::{
        hero::{Hero, Parked},
        weather::ActiveWeather,
    },
    resources::{day_night_cycle::DayNightCycle, graphics_settings::GraphicsSettings},
    states::GameState,
    utils::biome_utils::determine_biome_at_position,
};
use bevy::{
    camera::visibility::NoFrustumCulling,
    image::{ImageLoaderSettings, ImageSampler},
    light::NotShadowCaster,
    prelude::*,
};

#[derive(Resource)]
pub(crate) struct Scene {
    pub illustrated: bool,
    measuring_wall: bool,
    planes: [Handle<StandardMaterial>; 3],
    regions: [[Handle<Image>; 3]; 8],
    cursor: [Handle<StandardMaterial>; 2],
    daylight: f32,
    focus: Option<usize>,
    fade: f32,
}
#[derive(Component)]
struct Sheet(usize, i32);
#[derive(Component)]
struct Pointer;
const DEPTH: [f32; 3] = [-6280., -3010., -1270.];
const TILES: i32 = 3;

pub(crate) fn install(app: &mut App) {
    app.add_systems(Startup, prepare).add_systems(
        PostUpdate,
        (
            draw.after(super::biome_teleport::finish_biome_teleport)
                .before(super::background_system::update_background),
            track,
        )
            .before(TransformSystems::Propagate),
    );
}

fn prepare(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let get = |name: &str| {
        assets
            .load_builder()
            .with_settings(|s: &mut ImageLoaderSettings| s.sampler = ImageSampler::nearest())
            .load::<Image>(format!("almanac/{name}.png"))
    };
    let regions = REGIONS.map(|(_, id, _)| {
        ["sky", "ridge", "bank"].map(|layer| get(&format!("{}-{layer}", id.to_lowercase())))
    });
    let rectangle = meshes.add(Rectangle::new(1., 1.));
    let planes = std::array::from_fn(|layer| {
        let handle = materials.add(StandardMaterial {
            base_color_texture: Some(regions[0][layer].clone()),
            alpha_mode: if layer == 0 {
                AlphaMode::Opaque
            } else {
                AlphaMode::Mask(0.5)
            },
            unlit: true,
            ..default()
        });
        // Three independent columns per layer. When travelling, wrap only
        // the off-screen column. Keep velocity history for all visible sheets.
        for slot in 0..TILES {
            commands.spawn((
                Sheet(layer, slot),
                NotShadowCaster,
                NoFrustumCulling,
                Mesh3d(rectangle.clone()),
                MeshMaterial3d(handle.clone()),
                Visibility::Hidden,
            ));
        }
        handle
    });
    let cursor = ["cursor-trail", "cursor-drop"].map(|name| {
        materials.add(StandardMaterial {
            base_color_texture: Some(get(name)),
            unlit: true,
            alpha_mode: AlphaMode::Mask(0.5),
            ..default()
        })
    });
    commands.spawn((
        Pointer,
        NotShadowCaster,
        Mesh3d(rectangle),
        MeshMaterial3d(cursor[0].clone()),
        Visibility::Hidden,
    ));
    commands.insert_resource(Scene {
        illustrated: false,
        measuring_wall: std::env::args().any(|a| {
            matches!(
                a.as_str(),
                "--background-motion-test" | "--depth-benchmark" | "--classic-background"
            )
        }),
        planes,
        regions,
        cursor,
        daylight: 1.,
        focus: None,
        fade: 1.,
    });
}

fn column(x: f32, width: f32, slot: i32) -> i32 {
    let first = (x / width).round() as i32 - 1;
    first + (slot - first).rem_euclid(TILES)
}

fn placement(eye: Vec3, vertical_span: f32, layer: usize, slot: i32) -> Transform {
    let distance = eye.z - DEPTH[layer];
    let h = distance * vertical_span * 1.21;
    let w = h * 2.;
    // An infinite shaft cannot have a fixed bottom. Limit the horizon's
    // vertical drift, preserving the sky and letting each bank move separately.
    let rise = (eye.y * 0.00081).sin() * [0.006, 0.016, 0.032][layer];
    let center = column(eye.x, w, slot);
    Transform::from_xyz(
        center as f32 * w,
        eye.y - distance * 0.053 + h * rise,
        DEPTH[layer],
    )
    .with_scale(Vec3::new(w, h, 1.))
}
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn draw(
    time: Res<Time>,
    mut scene: ResMut<Scene>,
    book: Res<Book>,
    state: Res<State<GameState>>,
    settings: Res<GraphicsSettings>,
    packs: Res<AssetPacks>,
    sky: Res<DayNightCycle>,
    weather: Res<ActiveWeather>,
    assets: Res<AssetServer>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    camera: Query<(&Transform, &Projection), (With<Camera3d>, Without<Sheet>)>,
    hero: Query<&Transform, (With<Hero>, Without<Sheet>)>,
    mut sheets: Query<(&Sheet, &mut Visibility, &mut Transform)>,
) {
    let (Ok((camera, Projection::Perspective(lens))), Ok(at)) = (camera.single(), hero.single())
    else {
        return;
    };
    let allowed = !scene.measuring_wall
        && !book.classic_backdrop
        && !packs.uses_cemetery()
        && !settings.ascii_mode
        && !settings.ray_tracing
        && lens.aspect_ratio < 4.2
        && matches!(
            state.get(),
            GameState::Playing | GameState::Paused | GameState::Settings
        );
    let at = at.translation;
    let region = region_id(determine_biome_at_position(at.x, at.y));
    let ready = allowed
        && scene.regions[region]
            .iter()
            .all(|h| assets.is_loaded_with_dependencies(h.id()));
    if !ready {
        if scene.illustrated {
            for (_, mut v, _) in &mut sheets {
                *v = Visibility::Hidden;
            }
            scene.illustrated = false;
            scene.focus = None;
            scene.fade = 1.;
        }
        return;
    }
    let dt = time.delta_secs().min(0.12);
    if scene.focus.is_none() {
        scene.focus = Some(region);
    }
    if scene.focus != Some(region) {
        scene.fade = (scene.fade - dt * 3.1).max(0.12);
        if scene.fade <= 0.12 {
            scene.focus = Some(region);
        }
    } else {
        scene.fade = (scene.fade + dt * 2.7).min(1.);
    }
    let focus = scene.focus.unwrap_or(region);
    let day = if !settings.weather_lighting || !settings.lighting || sky.is_day() {
        1.
    } else {
        0.
    };
    scene.daylight += (day - scene.daylight) * (1. - (-dt * 1.6).exp());
    let storm = if settings.weather_lighting && weather.duration_remaining > 0. {
        weather.intensity.clamp(0., 1.) * 0.18
    } else {
        0.
    };
    let tint = Vec3::new(0.32, 0.44, 0.68).lerp(Vec3::new(0.77, 0.84, 0.91), scene.daylight)
        * ((1. - storm) * scene.fade);
    let color = Color::srgb(tint.x, tint.y, tint.z);
    for layer in 0..3 {
        let handle = &scene.planes[layer];
        let texture = &scene.regions[focus][layer];
        if materials.get(handle).is_some_and(|m| {
            m.base_color != color || m.base_color_texture.as_ref() != Some(texture)
        }) && let Some(mut surface) = materials.get_mut(handle)
        {
            surface.base_color = color;
            surface.base_color_texture = Some(texture.clone());
        }
    }
    for (sheet, mut visible, mut t) in &mut sheets {
        let pose = placement(
            camera.translation,
            2. * (lens.fov * 0.5).tan(),
            sheet.0,
            sheet.1,
        );
        if *t != pose {
            *t = pose;
        }
        if *visible != Visibility::Visible {
            *visible = Visibility::Visible;
        }
    }
    scene.illustrated = true;
}

#[allow(clippy::type_complexity)]
fn track(
    scene: Res<Scene>,
    book: Res<Book>,
    dive: Res<Dive>,
    state: Res<State<GameState>>,
    meshes: Res<Assets<Mesh>>,
    hero: Query<
        (&Transform, Option<&Mesh3d>, &Visibility),
        (With<Hero>, Without<Parked>, Without<Pointer>),
    >,
    mut pointer: Query<
        (
            &mut Transform,
            &mut Visibility,
            &mut MeshMaterial3d<StandardMaterial>,
        ),
        With<Pointer>,
    >,
) {
    let Ok((mut t, mut visible, mut paint)) = pointer.single_mut() else {
        return;
    };
    let Ok((at, mesh, visibility)) = hero.single() else {
        *visible = Visibility::Hidden;
        return;
    };
    if book.hide_pointer || *visibility == Visibility::Hidden || *state.get() != GameState::Playing
    {
        if *visible != Visibility::Hidden {
            *visible = Visibility::Hidden;
        }
        return;
    }
    let face = head_geometry::bounds(&meshes, mesh);
    let scale = head_geometry::effect_scale(face, at).max(Vec2::splat(0.32));
    let center = at.transform_point(face.center + Vec3::Z * (face.size.z * 0.5));
    // The face is 32x32 pixels inside a 48x60 texture at (8,20).
    *t = Transform::from_translation(center + Vec3::new(0., 12. * scale.y, 3.))
        .with_scale(Vec3::new(96. * scale.x, 120. * scale.y, 1.));
    let cursor = &scene.cursor[usize::from(dive.active > 0.)];
    if &paint.0 != cursor {
        paint.0 = cursor.clone();
    }
    if *visible != Visibility::Visible {
        *visible = Visibility::Visible;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn negative_and_positive_world_wrap_keeps_visible_columns_stable() {
        for center in -10..=10 {
            let at = |i| column(center as f32 * 512. + 251., 512., i);
            let next = |i| column(center as f32 * 512. + 267., 512., i);
            assert_eq!((0..3).filter(|&i| at(i) == next(i)).count(), 2);
            let mut cells = [at(0), at(1), at(2)];
            cells.sort();
            assert_eq!(cells, [center - 1, center, center + 1]);
        }
    }
    #[test]
    fn all_planes_cover_the_vertical_view_and_have_real_parallax() {
        let mut last = 0.;
        for (layer, depth) in DEPTH.into_iter().enumerate() {
            for y in [-127001., 0., 130000., 142347.] {
                let t = placement(Vec3::new(0., y, 1500.), 0.83, layer, 0);
                let d = 1500. - t.translation.z;
                let top = y + (0.415 - 0.053) * d;
                let bottom = y - (0.415 + 0.053) * d;
                assert!(t.translation.y + t.scale.y / 2. > top);
                assert!(t.translation.y - t.scale.y / 2. < bottom);
            }
            let speed = 1500. / (1500. - depth);
            assert!(speed > last && speed < 1.);
            last = speed;
        }
    }
}
