//! Two original scenery plates behind the simulation. Their travel is bounded
//! so flight, falling and instant teleports never reveal a plate edge.
use super::*;
use crate::components::block::BiomeType;
use std::collections::HashMap;

pub(super) const PACK: &str = "moonlit-cemetery";
#[derive(Component)]
pub(super) struct Plate {
    near: bool,
}

#[derive(Resource, Default)]
pub(super) struct Scenery {
    regional: HashMap<(BiomeType, bool), [Handle<StandardMaterial>; 2]>,
    mesh: Handle<Mesh>,
    props: Vec<Handle<StandardMaterial>>,
    materials: Vec<Handle<StandardMaterial>>,
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn draw(
    mut commands: Commands,
    packs: Res<AssetPacks>,
    time: Res<Time>,
    state: Res<State<GameState>>,
    camera: Query<(&Camera, &Projection, &Transform), (With<Camera3d>, Without<Plate>)>,
    mut plates: Query<(
        Entity,
        &Plate,
        &mut Transform,
        &mut MeshMaterial3d<StandardMaterial>,
    )>,
    server: Res<AssetServer>,
    images: Res<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut scene: ResMut<Scenery>,
) {
    if !packs.uses_cemetery()
        || !matches!(
            state.get(),
            GameState::Playing | GameState::Paused | GameState::Settings
        )
    {
        for (entity, ..) in &plates {
            commands.entity(entity).despawn();
        }
        return;
    }
    let Ok((camera, Projection::Perspective(lens), eye)) = camera.single() else {
        return;
    };
    let Some(size) = camera.logical_viewport_size() else {
        return;
    };
    if size.min_element() <= 0.0 {
        return;
    }
    if scene.materials.is_empty() {
        scene.mesh = meshes.add(Rectangle::new(1.0, 1.0));
        for layout in ["wide", "tall"] {
            for layer in ["sky", "ruins"] {
                let path = format!("packs/{PACK}/scenery/{layout}-{layer}.png");
                let texture = server
                    .load_builder()
                    .with_settings(|s: &mut bevy::image::ImageLoaderSettings| {
                        s.sampler = bevy::image::ImageSampler::nearest();
                    })
                    .load(path);
                scene.materials.push(materials.add(StandardMaterial {
                    base_color_texture: Some(texture),
                    unlit: true,
                    fog_enabled: false,
                    alpha_mode: if layer == "ruins" {
                        AlphaMode::Mask(0.5)
                    } else {
                        AlphaMode::Opaque
                    },
                    ..default()
                }));
            }
        }
    }
    if scene.props.is_empty() {
        for name in [
            "grave",
            "lantern",
            "iron-cross",
            "ledge-0",
            "ledge-1",
            "ledge-2",
            "ossuary",
        ] {
            let path = format!("packs/{PACK}/scenery/{name}.png");
            scene.props.push(
                materials.add(StandardMaterial {
                    base_color_texture: Some(
                        server
                            .load_builder()
                            .with_settings(|s: &mut bevy::image::ImageLoaderSettings| {
                                s.sampler = bevy::image::ImageSampler::nearest();
                            })
                            .load(path),
                    ),
                    unlit: true,
                    alpha_mode: AlphaMode::Mask(0.5),
                    ..default()
                }),
            );
        }
    }
    let tall = size.x / size.y < 1.;
    let aspect = if tall { 0.625 } else { 16. / 9. };
    let sight = eye.forward().as_vec3();
    if sight.z >= -0.01 {
        return;
    }
    let biome = crate::utils::biome_utils::determine_biome_at_position(
        eye.translation.x,
        eye.translation.y,
    );
    let name = match biome {
        BiomeType::Plains => None,
        BiomeType::Forest => Some("forest"),
        BiomeType::Desert => Some("desert"),
        BiomeType::Mountains => Some("mountains"),
        BiomeType::Underground => Some("underground"),
        BiomeType::Nether => Some("nether"),
        BiomeType::End => Some("end"),
        BiomeType::Iceland => Some("iceland"),
    };
    if let Some(name) = name {
        scene.regional.entry((biome, tall)).or_insert_with(|| {
            let layout = if tall { "tall" } else { "wide" };
            ["sky", "ruins"].map(|layer| {
                materials.add(StandardMaterial {
                    base_color_texture: Some(
                        server.load(format!("packs/{PACK}/scenery/{name}-{layout}-{layer}.png")),
                    ),
                    unlit: true,
                    fog_enabled: false,
                    alpha_mode: if layer == "sky" {
                        AlphaMode::Opaque
                    } else {
                        AlphaMode::Mask(0.5)
                    },
                    ..default()
                })
            })
        });
    }
    let pose = |near: bool| {
        let z = if near { -90. } else { -96. };
        let distance = (z - eye.translation.z) / sight.z;
        let center = eye.translation + sight * distance;
        let height = 2. * distance * (lens.fov * 0.5).tan();
        let h = height.max(height * size.x / size.y / aspect) * 1.16;
        let travel = if near { 0.031 } else { 0.011 };
        let offset = Vec3::new(
            (center.x / 970. + time.elapsed_secs() * if near { 0.016 } else { 0.031 }).sin()
                * h
                * aspect
                * travel,
            (center.y / 1130. + time.elapsed_secs() * if near { 0.008 } else { 0.018 }).sin()
                * h
                * travel,
            0.,
        );
        Transform::from_translation(center - offset).with_scale(Vec3::new(h * aspect, h, 1.))
    };
    let material = |near| {
        if let Some(pair) = scene.regional.get(&(biome, tall))
            && pair.iter().all(|m| {
                materials
                    .get(m)
                    .and_then(|m| m.base_color_texture.as_ref())
                    .is_some_and(|im| images.contains(im.id()))
            })
        {
            pair[usize::from(near)].clone()
        } else {
            scene.materials[2 * usize::from(tall) + usize::from(near)].clone()
        }
    };
    if plates.is_empty() {
        for near in [false, true] {
            commands.spawn((
                Plate { near },
                bevy::light::NotShadowCaster,
                Mesh3d(scene.mesh.clone()),
                MeshMaterial3d(material(near)),
                pose(near),
            ));
        }
    } else {
        for (_, plate, mut transform, mut binding) in &mut plates {
            transform.set_if_neq(pose(plate.near));
            binding.set_if_neq(MeshMaterial3d(material(plate.near)));
        }
    }
}

#[derive(Component, Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum GraveProp {
    Marker,
    Ledge,
    Niche,
}

#[allow(clippy::too_many_arguments)]
pub(super) fn dress_ledges(
    mut commands: Commands,
    packs: Res<AssetPacks>,
    scene: Res<Scenery>,
    grid: Res<crate::resources::spatial_hash::SpatialHash>,
    blocks: Query<(&Transform, &crate::components::block::BlockType)>,
    camera: Query<&Transform, With<Camera3d>>,
    props: Query<(Entity, &ChildOf, &GraveProp)>,
    time: Res<Time>,
    mut elapsed: Local<f32>,
) {
    if !packs.uses_cemetery() {
        for (e, ..) in &props {
            commands.entity(e).try_despawn();
        }
        return;
    }
    *elapsed += time.delta_secs();
    if *elapsed < 0.4 || scene.props.is_empty() {
        return;
    }
    *elapsed = 0.;
    let Ok(cam) = camera.single() else { return };
    let center = cam.translation.truncate();
    let mut cells = HashMap::new();
    for entity in grid.rect_iter(center - Vec2::splat(1450.), center + Vec2::splat(1450.)) {
        if let Ok((t, kind)) = blocks.get(entity) {
            let cell = (t.translation.truncate() / 64.).round().as_ivec2();
            cells.insert(cell, (entity, t, *kind));
        }
    }
    let current: HashMap<_, _> = props
        .iter()
        .map(|(e, owner, prop)| ((owner.parent(), *prop), e))
        .collect();
    let mut wanted = HashSet::new();
    for (&cell, &(owner, t, kind)) in &cells {
        use crate::components::block::BlockType::{Dirt, Grass, Sandstone, Stone};
        if !kind.supports_fixture()
            || t.translation.truncate().distance_squared(center) > 1250. * 1250.
        {
            continue;
        }
        let h = (cell.x as u32).wrapping_mul(73856093) ^ (cell.y as u32).wrapping_mul(19349663);
        let h = (h ^ (h >> 16)).wrapping_mul(0x85eb_ca6b);
        let h = h ^ (h >> 13);
        let mut place = |prop, index: usize, anchor, size| {
            let key = (owner, prop);
            wanted.insert(key);
            if current.contains_key(&key) {
                return;
            }
            commands.entity(owner).with_child((
                prop,
                bevy::light::NotShadowCaster,
                Mesh3d(scene.mesh.clone()),
                MeshMaterial3d(scene.props[index].clone()),
                Transform::from_translation(anchor / t.scale)
                    .with_scale(Vec3::splat(size) / t.scale),
            ));
        };
        let masonry = matches!(kind, Dirt | Grass | Stone | Sandstone);
        if !cells.contains_key(&(cell + IVec2::Y)) {
            if masonry {
                place(
                    GraveProp::Ledge,
                    3 + (h % 3) as usize,
                    Vec3::new(0., 0., 32.12),
                    64.,
                );
            }
            if h.is_multiple_of(5) {
                let v = (h / 5) as usize % 3;
                let size = [42., 56., 46.][v];
                place(
                    GraveProp::Marker,
                    v,
                    Vec3::new(0., 32. + size / 2. - 2., -10.),
                    size,
                );
            }
        } else if masonry && h.is_multiple_of(89) {
            place(GraveProp::Niche, 6, Vec3::new(0., 0., 32.12), 59.);
        }
    }
    for (key, e) in current {
        if !wanted.contains(&key) {
            commands.entity(e).try_despawn();
        }
    }
}

// Check the textures on the two visible meshes, including after relettering.
// Loading a regional material into the cache alone does not display it.
#[cfg(feature = "probes")]
pub(crate) fn probe_regions(world: &mut World, mut step: Local<usize>, mut since: Local<f32>) {
    use crate::utils::biome_utils::{determine_biome_at_position, nearest_biome_y};
    use BiomeType::*;
    use bevy::render::view::screenshot::{Screenshot, save_to_disk};
    let now = world.resource::<Time<Real>>().elapsed_secs();
    if now < 7. {
        return;
    }
    let biomes = [
        Plains,
        Forest,
        Desert,
        Mountains,
        Underground,
        Nether,
        End,
        Iceland,
    ];
    let index = *step / 2;
    if index == biomes.len() {
        // Screenshot readback is asynchronous and still needs render frames.
        if now - *since > 1.5 {
            world.write_message(AppExit::Success);
        }
        return;
    }
    let biome = biomes[index];
    let eye = world
        .query_filtered::<&Transform, With<Camera3d>>()
        .single(world)
        .unwrap()
        .translation;
    if (*step).is_multiple_of(2) {
        world
            .query::<&mut Window>()
            .single_mut(world)
            .unwrap()
            .resolution
            .set(1200., 750.);
        let y = nearest_biome_y(eye.y, biome);
        world
            .resource_mut::<crate::systems::biome_teleport::BiomeTeleport>()
            .target = Some(Vec3::new(0., y, 90.));
        world
            .resource_mut::<crate::resources::graphics_settings::GraphicsSettings>()
            .ascii_density = (index % 3) as u8;
        *since = now;
        *step += 1;
        return;
    }
    assert!(
        now - *since < 22.,
        "regional art never reached the screen in {biome:?}"
    );
    if now - *since < 2. || determine_biome_at_position(eye.x, eye.y) != biome {
        return;
    }
    let prefix = if biome == Plains {
        String::new()
    } else {
        format!("{biome:?}-").to_lowercase()
    };
    let plates: Vec<_> = world
        .query::<(&Plate, &MeshMaterial3d<StandardMaterial>)>()
        .iter(world)
        .map(|(p, m)| (p.near, m.0.clone()))
        .collect();
    if plates.len() != 2
        || !plates.iter().all(|(near, handle)| {
            let materials = world.resource::<Assets<StandardMaterial>>();
            let Some(image) = materials
                .get(handle)
                .and_then(|m| m.base_color_texture.as_ref())
            else {
                return false;
            };
            let layer = if *near { "ruins" } else { "sky" };
            let expected = format!("{prefix}wide-{layer}.png");
            crate::systems::ascii_mode::original_image(world, image)
                .path()
                .is_some_and(|p| p.path().ends_with(expected))
        })
    {
        return;
    }
    eprintln!("[REGIONAL BACKDROP] displayed {biome:?}");
    world
        .spawn(Screenshot::primary_window())
        .observe(save_to_disk(format!("target/visible-region-{biome:?}.png")));
    *since = now;
    *step += 1;
}

#[cfg(feature = "probes")]
#[allow(clippy::too_many_arguments)]
pub(super) fn verify(
    mut commands: Commands,
    time: Res<Time<Real>>,
    mut step: Local<usize>,
    mut window: Single<&mut Window>,
    mut mode: ResMut<crate::resources::graphics_settings::GraphicsSettings>,
    packs: Res<AssetPacks>,
    plates: Query<&MeshMaterial3d<StandardMaterial>, With<Plate>>,
    props: Query<&GraveProp>,
    scene: Res<Scenery>,
    mut switch: MessageWriter<SwitchPack>,
    mut exit: MessageWriter<AppExit>,
) {
    use bevy::render::view::screenshot::{Screenshot, save_to_disk};
    let now = time.elapsed_secs();
    assert!(now < 85., "Cemetery test timed out at {}", *step);
    let mut capture = |name| {
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(format!("target/cemetery-{name}.png")));
    };
    match *step {
        0 if now > 8. && props.iter().any(|p| *p == GraveProp::Marker) => {
            assert_eq!(packs.active, PACK);
            assert!(mode.ascii_mode);
            assert_eq!(plates.iter().count(), 2);
            assert!(plates.iter().all(|m| scene.materials[2..].contains(&m.0)));
            capture("portrait");
        }
        1 if now > 9.5 => window.resolution.set(1600., 900.),
        2 if now > 13. => {
            assert!(plates.iter().all(|m| scene.materials[..2].contains(&m.0)));
            capture("landscape");
        }
        3 if now > 15. => mode.ascii_mode = false,
        4 if now > 18. => capture("textures"),
        5 if now > 20. => {
            mode.ascii_mode = true;
            switch.write(SwitchPack("free".into()));
        }
        6 if now > 24. => {
            assert!(plates.is_empty() && props.is_empty());
            mode.ascii_mode = true;
            switch.write(SwitchPack(PACK.into()));
        }
        7 if now > 29. && !props.is_empty() => {
            assert_eq!(plates.iter().count(), 2);
            capture("restored");
        }
        8 if now > 31. => {
            eprintln!(
                "[CEMETERY] portrait, landscape, ordinary textures, live switch and ledge props passed"
            );
            exit.write(AppExit::Success);
        }
        _ => return,
    }
    *step += 1;
}
