use super::*;
use crate::systems::forest_trees::{TreeBlock, TreeSpecies};
use bevy::mesh::VertexAttributeValues;

#[derive(Component)]
pub(super) struct Sprig {
    phase: f32,
    base_angle: f32,
    length: f32,
}
#[derive(Component)]
pub(super) struct CrownInk {
    tip: Entity,
    original: Handle<Mesh>,
}

#[derive(Default)]
pub(super) struct CanopyMeshes {
    crowns: HashMap<(TreeSpecies, i8, u8), Handle<Mesh>>,
    sprig: Option<(Handle<Mesh>, Handle<StandardMaterial>)>,
}

// Rounded sprays overlap their neighbours. A spruce bough sags towards its tip,
// while birch shoots reach upwards. UVs occupy one face of the four-face leaf atlas.
fn crown_mesh(species: TreeSpecies, side: i8, variant: u8) -> Mesh {
    let mut mesh = Sphere::new(1.).mesh().uv(14, 8);
    let Some(VertexAttributeValues::Float32x3(vertices)) =
        mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION)
    else {
        unreachable!("UV sphere has 3D positions")
    };
    let phase = f32::from(variant) * 1.9;
    let (width, height, reach) = match species {
        TreeSpecies::Oak => (45., 40., 4.),
        TreeSpecies::Birch => (39., 48., 16.),
        TreeSpecies::Spruce => (53., 32., -21.),
    };
    let side = f32::from(side);
    let mut uv = Vec::with_capacity(vertices.len());
    for p in vertices {
        let [x, y, z] = *p;
        let edge = 1. + 0.11 * (5. * x + phase).sin() * (4. * y - phase).cos();
        let outward = x * side;
        *p = [
            x * width * edge + side * (4. + 5. * y),
            y * height * edge * (1. - 0.24 * outward) + reach * outward + 5. * phase.cos(),
            z * 28. + 2. * phase.sin(),
        ];
        uv.push([(0.51 + 0.47 * x) * 0.25, 0.5 - 0.48 * y]);
    }
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
    mesh
}

/// Sway the outer leaves about a fixed stem. Terrain, mining and fluid cells
/// continue to use the stationary tree block. Nearby tips share a wind phase.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn canopies(
    mut commands: Commands,
    settings: Res<GraphicsSettings>,
    native: Res<native::GlyphSheets>,
    time: Res<Time>,
    server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut ink: Local<CanopyMeshes>,
    leaves: Query<
        (
            Entity,
            &BlockType,
            &TreeBlock,
            &TreeSpecies,
            &Transform,
            &Mesh3d,
        ),
        (Without<CrownInk>, Without<Sprig>),
    >,
    drawn: Query<(Entity, &CrownInk)>,
    mut tips: Query<(&Sprig, &mut Transform)>,
) {
    if !settings.ascii_mode && !native.pack_active {
        for (entity, child) in &drawn {
            commands.entity(child.tip).try_despawn();
            commands
                .entity(entity)
                .insert(Mesh3d(child.original.clone()))
                .remove::<CrownInk>();
        }
        return;
    }
    for (entity, kind, tree, species, transform, original) in &leaves {
        if *kind != BlockType::Leaves {
            continue;
        }
        let cell = (transform.translation.xy() / 64.).round().as_ivec2();
        let side = (cell.x - tree.root.x).signum() as i8;
        let variant = (cell.x ^ cell.y).rem_euclid(3) as u8;
        let crown = ink
            .crowns
            .entry((*species, side, variant))
            .or_insert_with(|| meshes.add(crown_mesh(*species, side, variant)))
            .clone();
        let (mesh, material) = ink.sprig.get_or_insert_with(|| {
            (
                meshes.add(Rectangle::new(1., 1.)),
                materials.add(StandardMaterial {
                    base_color_texture: Some(server.load("ascii-scenes/canopy-sprig.png")),
                    unlit: true,
                    alpha_mode: AlphaMode::Mask(0.20),
                    cull_mode: None,
                    ..default()
                }),
            )
        });
        let x = transform.translation.x / 64.;
        let y = transform.translation.y / 64.;
        let phase = tree.root.x as f32 * 0.79 + x * 0.42 + y * 0.68;
        let length = 39. + 8. * phase.sin();
        let base_angle = 0.16 * (x - tree.root.x as f32).clamp(-2., 2.);
        let child = commands
            .spawn((
                ChildOf(entity),
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                Sprig {
                    phase,
                    base_angle,
                    length,
                },
                Transform::from_xyz(0., 20., 33.).with_scale(Vec3::new(41., length, 1.)),
            ))
            .id();
        commands.entity(entity).insert((
            Mesh3d(crown),
            CrownInk {
                tip: child,
                original: original.0.clone(),
            },
        ));
    }
    let time = time.elapsed_secs();
    for (tip, mut transform) in &mut tips {
        let angle = tip.base_angle
            + 0.15 * (time * 1.72 + tip.phase).sin()
            + 0.055 * (time * 3.1 + tip.phase * 1.7).sin();
        transform.rotation = Quat::from_rotation_z(angle)
            * Quat::from_rotation_y(0.29 * (time * 1.2 + tip.phase).sin());
        transform.translation.x = tip.phase.cos() * 12. - angle.sin() * tip.length * 0.5;
        transform.translation.y = 9. + angle.cos() * tip.length * 0.5;
    }
}
