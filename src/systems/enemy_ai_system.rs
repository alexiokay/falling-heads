use crate::components::bundles::{SpriteBundle3d, avian_physics};
use crate::components::damage_visual::DeathAnimation;
use crate::components::enemy::{Enemy, EnemyType, Flying};
use crate::components::projectile::{Arrow, Fireball, Snowball};
use crate::resources::asset_handles::ProjectileTextures;
// Bell-stunned enemies neither move nor attack.
use crate::systems::biome_encounters::Stunned;
/// Enemies that may act: alive and not stunned by a bell.
type ActiveFoe = (Without<DeathAnimation>, Without<Stunned>);
type ActiveFlyer = (With<Flying>, Without<Stunned>);
use crate::utils::constants::*;
use avian3d::prelude::*;
use bevy::prelude::*;
use bevy::world_serialization::WorldAssetRoot;

// Each effect uses one immutable visual for its whole lifetime. A pack change
// selects a new texture on the next spawn without repainting existing actors.
#[derive(Default)]
struct SharedDisc(Option<(Handle<Image>, Handle<Mesh>, Handle<StandardMaterial>)>);
#[derive(bevy::ecs::system::SystemParam)]
struct DiscArt<'w, 's> {
    cache: Local<'s, SharedDisc>,
    meshes: ResMut<'w, Assets<Mesh>>,
    materials: ResMut<'w, Assets<StandardMaterial>>,
}
impl DiscArt<'_, '_> {
    fn draw(&mut self, texture: Handle<Image>, radius: f32, at: Vec3) -> SpriteBundle3d {
        if self
            .cache
            .0
            .as_ref()
            .is_some_and(|(image, _, _)| *image != texture)
        {
            self.cache.0 = None;
        }
        let (_, mesh, paint) = self.cache.0.get_or_insert_with(|| {
            let material = self.materials.add(StandardMaterial {
                base_color_texture: Some(texture.clone()),
                unlit: true,
                alpha_mode: AlphaMode::Blend,
                cull_mode: None,
                ..default()
            });
            (texture, self.meshes.add(Circle::new(radius)), material)
        });
        SpriteBundle3d::new(mesh.clone(), paint.clone(), at)
    }
}

pub struct EnemyAIPlugin;

impl Plugin for EnemyAIPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                skeleton_shoot_arrows,
                yeti_throw_snowballs,
                ghast_shoot_fireballs,
                ghast_floating_movement,
                update_ghast_shooting_animation,
            )
                .after(crate::systems::target_index::TargetsReady)
                .run_if(in_state(crate::states::InGame)),
        );

        info!(
            "EnemyAIPlugin loaded - ARROW_SPEED constant = {}",
            ARROW_SPEED
        );
    }
}

/// Skeletons shoot arrows at the nearest entity (hero or villager)
fn skeleton_shoot_arrows(
    mut commands: Commands,
    mut enemy_query: Query<(&Transform, &mut Enemy), ActiveFoe>,
    targets: Res<crate::systems::target_index::ActorTargets>,
    time: Res<Time>,
    projectile_models: Option<Res<crate::resources::asset_handles::ProjectileModels>>,
) {
    // Wait for GLB models to load
    let Some(projectile_models) = projectile_models else {
        return;
    };

    for (enemy_transform, mut enemy) in enemy_query.iter_mut() {
        // Only skeletons shoot arrows
        if enemy.enemy_type != EnemyType::Skeleton {
            continue;
        }

        let Some(ref mut shoot_timer) = enemy.shoot_timer else {
            continue;
        };

        shoot_timer.tick(time.delta());

        if shoot_timer.just_finished() {
            let enemy_pos = enemy_transform.translation;

            // Find nearest target to shoot at
            let nearest_pos = targets
                .nearest(enemy_pos, SKELETON_SHOOT_RANGE)
                .map(|t| t.position);

            let Some(target_pos) = nearest_pos else {
                // info!("Skeleton ready to shoot but no target in range (range={})", SKELETON_SHOOT_RANGE);
                continue;
            };

            // Simple velocity - point at target
            let dx = target_pos.x - enemy_pos.x;
            let dy = target_pos.y - enemy_pos.y;
            let delta = Vec3::new(dx, dy, 0.);
            let Some(direction) = delta.try_normalize() else {
                continue;
            };
            let distance = delta.length();

            // Apply ARROW_SPEED directly to the direction
            let velocity = direction * ARROW_SPEED;

            // Spawn arrow OFFSET from skeleton to avoid instant block collision
            let spawn_offset = 80.0; // Spawn arrow 80 units away from skeleton
            let spawn_pos = Vec3::new(
                enemy_pos.x + direction.x * spawn_offset,
                enemy_pos.y + direction.y * spawn_offset,
                0.0, // Z=0 same as gameplay plane for proper collision detection
            );

            trace!(
                "Arrow shot: speed={}, distance={:.1}, vx={:.1}, vy={:.1}, actual_speed={:.1}",
                ARROW_SPEED,
                distance,
                velocity.x,
                velocity.y,
                velocity.length()
            );

            trace!("🎯 DEBUG: Arrow GLB handle: {:?}", projectile_models.arrow);

            // Spawn arrow using GLB model (scale: bigger and longer)
            let arrow_entity = commands
                .spawn((
                    Arrow::new(1),
                    avian_physics::arrow(velocity), // Avian physics for arrows
                    WorldAssetRoot(projectile_models.arrow.clone()),
                    Transform::from_translation(spawn_pos).with_scale(Vec3::new(15.0, 15.0, 15.0)),
                    Visibility::Visible,
                ))
                .id();

            info!(
                "ARROW SPAWNED (GLB): entity={:?}, pos=({:.0},{:.0},{:.0}), vel=({:.1},{:.1}), speed={}, scale=15x",
                arrow_entity,
                spawn_pos.x,
                spawn_pos.y,
                spawn_pos.z,
                velocity.x,
                velocity.y,
                ARROW_SPEED
            );
        }
    }
}

/// Yeti throws snowballs at the nearest entity (hero or villager)
/// Snowballs apply freeze stacks and push back slightly
fn yeti_throw_snowballs(
    mut commands: Commands,
    mut enemy_query: Query<(&Transform, &mut Enemy), ActiveFoe>,
    targets: Res<crate::systems::target_index::ActorTargets>,
    time: Res<Time>,
    projectile_textures: Option<Res<ProjectileTextures>>,
    mut discs: DiscArt,
) {
    // Wait for textures to load
    let Some(projectile_textures) = projectile_textures else {
        return;
    };

    const SNOWBALL_SPEED: f32 = 500.0; // Faster snowball velocity
    const SNOWBALL_RANGE: f32 = 800.0; // Medium range
    const SNOWBALL_SIZE: f32 = 24.0; // Smaller than arrows

    for (enemy_transform, mut enemy) in enemy_query.iter_mut() {
        // Only Yetis throw snowballs
        if enemy.enemy_type != EnemyType::Yeti {
            continue;
        }

        let Some(ref mut shoot_timer) = enemy.shoot_timer else {
            continue;
        };

        shoot_timer.tick(time.delta());

        if shoot_timer.just_finished() {
            let enemy_pos = enemy_transform.translation;

            // Find nearest target
            let nearest_pos = targets
                .nearest(enemy_pos, SNOWBALL_RANGE)
                .map(|t| t.position);

            let Some(target_pos) = nearest_pos else {
                continue;
            };

            // Calculate velocity toward target
            let dx = target_pos.x - enemy_pos.x;
            let dy = target_pos.y - enemy_pos.y;
            let Some(direction) = Vec3::new(dx, dy, 0.).try_normalize() else {
                continue;
            };
            let velocity = direction * SNOWBALL_SPEED;

            // Spawn snowball offset from Yeti
            let spawn_offset = 80.0;
            let spawn_pos = Vec3::new(
                enemy_pos.x + direction.x * spawn_offset,
                enemy_pos.y + direction.y * spawn_offset,
                0.0,
            );

            let snowball = commands
                .spawn((
                    Snowball::new(),
                    LinearVelocity(velocity),
                    RigidBody::Dynamic,
                    avian_physics::round_sensor(0.1, SNOWBALL_SIZE / 2.),
                    GravityScale(0.6),
                    Restitution::new(0.0),
                    Friction::new(0.1),
                    LockedAxes::new()
                        .lock_rotation_x()
                        .lock_rotation_y()
                        .lock_rotation_z()
                        .lock_translation_z(),
                    discs.draw(
                        projectile_textures.snowball.clone(),
                        SNOWBALL_SIZE / 2.,
                        spawn_pos,
                    ),
                ))
                .id();

            info!(
                "SNOWBALL THROWN by Yeti at ({:.0},{:.0}), entity={:?}",
                spawn_pos.x, spawn_pos.y, snowball
            );
        }
    }
}

/// Ghasts shoot fireballs at the nearest entity (hero or villager)
fn ghast_shoot_fireballs(
    mut commands: Commands,
    mut enemy_query: Query<(Entity, &Transform, &mut Enemy), ActiveFoe>,
    targets: Res<crate::systems::target_index::ActorTargets>,
    time: Res<Time>,
    asset_server: Res<AssetServer>,
    mut discs: DiscArt,
) {
    const FIREBALL_SPEED: f32 = 500.0; // Much faster - was too slow
    const FIREBALL_SIZE: f32 = 32.0;
    const GHAST_SHOOT_RANGE: f32 = 350.0; // Reduced range - ghast must get closer

    for (ghast_entity, enemy_transform, mut enemy) in enemy_query.iter_mut() {
        // Only Ghasts shoot fireballs
        if enemy.enemy_type != EnemyType::Ghast {
            continue;
        }

        let Some(ref mut shoot_timer) = enemy.shoot_timer else {
            continue;
        };

        shoot_timer.tick(time.delta());

        if shoot_timer.just_finished() {
            let enemy_pos = enemy_transform.translation;

            // Find nearest target to shoot at
            let nearest_pos = targets
                .nearest(enemy_pos, GHAST_SHOOT_RANGE)
                .map(|t| t.position);

            let Some(target_pos) = nearest_pos else {
                continue;
            };

            // Calculate velocity toward target
            let dx = target_pos.x - enemy_pos.x;
            let dy = target_pos.y - enemy_pos.y;
            let Some(direction) = Vec3::new(dx, dy, 0.).try_normalize() else {
                continue;
            };
            let velocity = direction * FIREBALL_SPEED;

            // Spawn fireball offset from Ghast (must be outside ghast's 160x160 collider = 80 radius)
            let spawn_offset = 100.0; // Outside ghast's collision box to prevent immediate explosion
            let spawn_pos = Vec3::new(
                enemy_pos.x + direction.x * spawn_offset,
                enemy_pos.y + direction.y * spawn_offset,
                0.0,
            );

            let fireball_texture = asset_server.load("textures/projectiles/fireball.png");
            commands.spawn((
                Fireball::new(2), // 2 damage fireballs
                LinearVelocity(velocity),
                RigidBody::Dynamic,
                avian_physics::round_sensor(1., FIREBALL_SIZE / 2.),
                GravityScale(0.0), // No gravity - flies straight
                Restitution::new(0.0),
                Friction::new(0.0),
                LockedAxes::ROTATION_LOCKED,
                CollisionEventsEnabled,
                CollisionLayers::new(
                    crate::components::collision_layers::GameLayer::Snowball, // Use Snowball layer (same projectile category)
                    crate::components::collision_layers::GameLayer::Snowball.filters(), // Collide with blocks, characters, enemies
                ),
                discs.draw(fireball_texture, FIREBALL_SIZE / 2., spawn_pos),
            ));

            // Add shooting animation component to ghast
            commands.entity(ghast_entity).insert(
                crate::components::enemy::GhastShootingAnimation {
                    timer: Timer::from_seconds(0.5, TimerMode::Once), // Show shooting texture for 0.5s
                },
            );

            // Play ghast shooting sound
            commands.spawn((
                AudioPlayer::new(asset_server.load("audio/sfx/mobs/ghast/charge.ogg")),
                PlaybackSettings::DESPAWN.with_volume(bevy::audio::Volume::Linear(0.6)),
            ));

            info!(
                "🔥 FIREBALL shot by Ghast at ({:.0},{:.0})",
                spawn_pos.x, spawn_pos.y
            );
        }
    }
}

/// Ghasts chase characters while bobbing up and down
fn ghast_floating_movement(
    mut query: Query<(Entity, &Enemy, &Transform, &mut LinearVelocity), ActiveFlyer>,
    targets: Res<crate::systems::target_index::ActorTargets>,
    time: Res<Time>,
) {
    const CHASE_SPEED: f32 = 100.0; // Speed toward target
    const BOB_AMPLITUDE: f32 = 40.0; // Vertical bobbing amount
    const BOB_FREQUENCY: f32 = 2.0; // Bobbing speed
    const OPTIMAL_DISTANCE: f32 = 250.0; // Preferred distance from target

    for (entity, enemy, ghast_transform, mut velocity) in query.iter_mut() {
        if enemy.enemy_type == EnemyType::Ghast {
            let ghast_pos = ghast_transform.translation;

            // Find nearest target
            let nearest_target = targets
                .nearest(ghast_pos, f32::INFINITY)
                .map(|t| t.position);

            if let Some(target_pos) = nearest_target {
                // Chase or retreat to maintain optimal distance
                let to_target = target_pos - ghast_pos;
                let distance = to_target.length();

                if distance > 0.0 {
                    let direction = to_target.normalize();

                    // Move toward target if too far, away if too close
                    let chase_strength = if distance > OPTIMAL_DISTANCE {
                        1.0 // Chase
                    } else if distance < OPTIMAL_DISTANCE * 0.7 {
                        -0.5 // Retreat
                    } else {
                        0.0 // Stay
                    };

                    // Apply gentle acceleration (works with LinearDamping for smooth movement)
                    let acceleration_x = direction.x * CHASE_SPEED * chase_strength * 5.0; // 5.0 = force multiplier
                    let acceleration_y = direction.y * CHASE_SPEED * chase_strength * 5.0;

                    // Apply acceleration per frame (integrates with Avian's collision response)
                    velocity.x += acceleration_x * time.delta_secs();
                    velocity.y += acceleration_y * time.delta_secs();

                    // Add subtle bobbing when hovering (not actively chasing)
                    if chase_strength.abs() < 0.1 {
                        let phase = entity.index_u32() as f32 * 0.5;
                        let t = time.elapsed_secs();
                        velocity.y +=
                            BOB_AMPLITUDE * ((t * BOB_FREQUENCY) + phase).sin() * time.delta_secs();
                    }
                }
            }
        }
    }
}

/// Both frames stay resident. Only transitions modify the material; calling
/// get_mut every animation frame invalidates its GPU asset even without a change.
fn update_ghast_shooting_animation(
    mut commands: Commands,
    mut query: Query<(
        Entity,
        &mut crate::components::enemy::GhastShootingAnimation,
        &MeshMaterial3d<StandardMaterial>,
    )>,
    time: Res<Time>,
    textures: Res<crate::resources::asset_handles::EnemyTextures>,
    images: Res<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for (entity, mut anim, material_handle) in &mut query {
        let finished = anim.timer.tick(time.delta()).is_finished();
        let desired = if finished {
            &textures.ghast
        } else {
            &textures.ghast_shooting
        };
        // Never replace a valid visible frame with an image still being loaded.
        if !images.contains(desired.id()) {
            continue;
        }
        if materials
            .get(&material_handle.0)
            .is_some_and(|m| m.base_color_texture.as_ref() != Some(desired))
        {
            if let Some(mut material) = materials.get_mut(&material_handle.0) {
                material.base_color_texture = Some(desired.clone());
            }
        }
        if finished {
            commands
                .entity(entity)
                .remove::<crate::components::enemy::GhastShootingAnimation>();
        }
    }
}

#[cfg(test)]
mod ghast_frame_tests {
    use super::*;
    use crate::{
        components::enemy::GhastShootingAnimation, resources::asset_handles::EnemyTextures,
    };
    #[derive(Resource, Default)]
    struct Invalidations(u32);
    fn count_changes(materials: Res<Assets<StandardMaterial>>, mut count: ResMut<Invalidations>) {
        if materials.is_changed() {
            count.0 += 1;
        }
    }
    #[test]
    fn frames_stay_loaded_and_only_transitions_modify_the_material() {
        let mut app = App::new();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_secs_f32(0.1));
        app.insert_resource(time)
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<StandardMaterial>>()
            .init_resource::<Invalidations>()
            .add_systems(
                Update,
                (update_ghast_shooting_animation, count_changes).chain(),
            );
        let normal = app
            .world_mut()
            .resource_mut::<Assets<Image>>()
            .add(Image::default());
        let shooting = app
            .world_mut()
            .resource_mut::<Assets<Image>>()
            .add(Image::default());
        app.insert_resource(EnemyTextures {
            ghast: normal.clone(),
            ghast_shooting: shooting.clone(),
            ..default()
        });
        let color = Color::srgb(1., 0.5, 0.5);
        let mat = app
            .world_mut()
            .resource_mut::<Assets<StandardMaterial>>()
            .add(StandardMaterial {
                base_color: color,
                base_color_texture: Some(normal.clone()),
                ..default()
            });
        let head = app
            .world_mut()
            .spawn((
                GhastShootingAnimation {
                    timer: Timer::from_seconds(0.5, TimerMode::Once),
                },
                MeshMaterial3d(mat.clone()),
            ))
            .id();
        let image = app
            .world_mut()
            .resource_mut::<Assets<Image>>()
            .remove(shooting.id())
            .unwrap();
        app.update();
        assert_eq!(
            app.world()
                .resource::<Assets<StandardMaterial>>()
                .get(&mat)
                .unwrap()
                .base_color_texture,
            Some(normal.clone())
        );
        app.world_mut()
            .resource_mut::<Assets<Image>>()
            .insert(shooting.id(), image)
            .unwrap();
        app.update();
        let changes = app.world().resource::<Invalidations>().0;
        assert_eq!(
            app.world()
                .resource::<Assets<StandardMaterial>>()
                .get(&mat)
                .unwrap()
                .base_color_texture,
            Some(shooting.clone())
        );
        app.update();
        assert_eq!(app.world().resource::<Invalidations>().0, changes);
        app.update();
        app.update();
        let material = app
            .world()
            .resource::<Assets<StandardMaterial>>()
            .get(&mat)
            .unwrap();
        assert_eq!(material.base_color_texture, Some(normal));
        assert_eq!(material.base_color, color);
        assert!(app.world().get::<GhastShootingAnimation>(head).is_none());
        assert!(
            app.world()
                .resource::<Assets<Image>>()
                .contains(shooting.id())
        );
    }
}
