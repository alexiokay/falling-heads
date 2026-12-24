//! Momentum comes from Avian. Only the first downward solid contact consumes
//! the dive. No secondary proximity hitbox, teleport or through-wall mining.
use super::{Book, Toast, friends::Friend};
use crate::{
    components::{
        enemy::Flying,
        hero::{Hero, Parked},
        play_style::WallCling,
        snow_slide::SnowSlide,
    },
    systems::{
        biome_teleport::BiomeTeleport,
        extra_powers::{CameraShake, Shrunk},
        launcher::LauncherPassenger,
        slime_physics::SlimeContact,
        ui::loading_screen::LoadingActive,
    },
};
use avian3d::prelude::LinearVelocity;
use bevy::prelude::*;

#[derive(Resource, Default)]
pub(crate) struct Dive {
    pub requested: bool,
    owner: Option<Entity>,
    pub remaining: f32,
    pub cooldown: f32,
    pub active: f32,
    pub(super) impact: Option<Vec3>,
    pub(super) companion: Option<Friend>,
    boost: u32,
    tick: f32,
}
impl Dive {
    fn start(&mut self, hero: Entity, book: &Book) -> bool {
        if self.remaining > 0. || self.impact.is_some() {
            return false;
        }
        self.companion = book.friends.active;
        self.owner = Some(hero);
        self.cooldown = book.dive_cooldown();
        self.remaining = self.cooldown;
        self.active = 1.5;
        self.boost = 2 + u32::from(book.gear[0]);
        self.tick = 0.;
        true
    }
    fn advance(&mut self, dt: f32) {
        self.remaining = (self.remaining - dt).max(0.);
        self.active = (self.active - dt).max(0.);
        if self.active == 0. {
            self.owner = None;
        }
    }
    pub fn applies(&self, entity: Entity, normal: Vec2, vy: f32) -> bool {
        self.owner == Some(entity) && self.active > 0. && normal.y > 0.5 && vy < -15.
    }
    pub fn contact(&mut self, entity: Entity, normal: Vec2, vy: f32, at: Vec2) -> u32 {
        if !self.applies(entity, normal, vy) {
            return 0;
        }
        self.owner = None;
        self.active = 0.;
        self.impact = Some(at.extend(38.));
        if self.companion == Some(Friend::Glint) {
            self.remaining = (self.remaining - 1.).max(0.);
        }
        self.boost
    }
}

#[derive(Resource)]
pub(super) struct Art {
    chip: Handle<Mesh>,
    ring: Handle<Mesh>,
    glow: [Handle<StandardMaterial>; 3],
    down: Handle<AudioSource>,
    hit: Handle<AudioSource>,
    chime: Handle<AudioSource>,
}
pub(super) fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    assets: Res<AssetServer>,
) {
    let glow = [
        Color::srgb(0.33, 1., 0.84),
        Color::srgb(1., 0.63, 0.19),
        Color::srgb(1., 0.93, 0.68),
    ]
    .map(|color| {
        mats.add(StandardMaterial {
            base_color: color,
            unlit: true,
            emissive: color.to_linear() * 1.25,
            ..default()
        })
    });
    commands.insert_resource(Art {
        chip: meshes.add(Cuboid::new(1., 1., 1.)),
        ring: meshes.add(Annulus::new(0.445, 0.5)),
        glow,
        down: assets.load("almanac/sound/dive.ogg"),
        hit: assets.load("almanac/sound/stone.ogg"),
        chime: assets.load("almanac/sound/stamp.ogg"),
    });
}
// The effects bus applies the player's gain once for all non-music clips.
pub(super) fn play(commands: &mut Commands, sound: &Handle<AudioSource>, volume: f32, pitch: f32) {
    if volume > 0. {
        commands.spawn((
            AudioPlayer::new(sound.clone()),
            PlaybackSettings::DESPAWN
                .with_volume(bevy::audio::Volume::Linear(volume))
                .with_speed(pitch),
        ));
    }
}
#[derive(Component)]
pub(super) struct Chip {
    velocity: Vec3,
    age: f32,
    lifetime: f32,
    size: Vec3,
    ring: bool,
}
impl Art {
    pub(super) fn chip(
        &self,
        commands: &mut Commands,
        center: Vec3,
        velocity: Vec3,
        size: Vec3,
        ink: usize,
        life: f32,
    ) {
        let ring = ink == 3;
        commands.spawn((
            Chip {
                velocity,
                size,
                age: 0.,
                lifetime: life,
                ring,
            },
            Mesh3d(if ring {
                self.ring.clone()
            } else {
                self.chip.clone()
            }),
            MeshMaterial3d(self.glow[ink % 3].clone()),
            Transform::from_translation(center).with_scale(if ring { size * 0.15 } else { size }),
            bevy::light::NotShadowCaster,
        ));
    }
}
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn input(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut dive: ResMut<Dive>,
    book: Res<Book>,
    assets: Res<Art>,
    travel: Res<BiomeTeleport>,
    loading: Option<Res<LoadingActive>>,
    mut hero: Query<
        (Entity, &Transform, &mut LinearVelocity),
        (
            With<Hero>,
            Without<Parked>,
            Without<Flying>,
            Without<LauncherPassenger>,
            Without<Shrunk>,
        ),
    >,
) {
    dive.advance(time.delta_secs());
    let clicked = std::mem::take(&mut dive.requested);
    let Ok((entity, at, mut v)) = hero.single_mut() else {
        dive.owner = None;
        dive.active = 0.;
        return;
    };
    if loading.is_some() || travel.target.is_some() {
        dive.owner = None;
        dive.active = 0.;
        return;
    }
    if (clicked || keys.any_just_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]))
        && dive.start(entity, &book)
    {
        commands
            .entity(entity)
            .remove::<(WallCling, SnowSlide, SlimeContact)>();
        v.y = -1320.;
        play(&mut commands, &assets.down, 0.59, 1.);
    }
    if dive.active == 0. || book.gentle {
        return;
    }
    dive.tick -= time.delta_secs();
    if dive.tick > 0. {
        return;
    }
    dive.tick = 1. / 32.;
    let back = (-v.0.xy()).normalize_or(Vec2::Y);
    for side in [-1., 1.] {
        let at = at.translation + (back * 37. + back.perp() * side * 20.).extend(-3.);
        assets.chip(
            &mut commands,
            at,
            Vec3::Y * 110.,
            Vec3::new(6., 28., 4.),
            usize::from(side > 0.),
            0.19,
        );
    }
}
#[allow(clippy::too_many_arguments)]
pub(super) fn effects(
    mut commands: Commands,
    mut dive: ResMut<Dive>,
    book: Res<Book>,
    assets: Res<Art>,
    mut toast: ResMut<Toast>,
    mut shake: ResMut<CameraShake>,
    time: Res<Time>,
) {
    if toast.chime {
        toast.chime = false;
        if book.visited.count_ones() > 1 || book.completed > 0 {
            play(&mut commands, &assets.chime, 0.65, 1.);
        }
    }
    let Some(point) = dive.impact.take() else {
        return;
    };
    play(&mut commands, &assets.hit, 0.62, 1.);
    if book.gentle {
        return;
    }
    shake.start(time.elapsed_secs(), 0.18, 4.);
    assets.chip(
        &mut commands,
        point,
        Vec3::ZERO,
        Vec3::new(200., 57., 1.),
        3,
        0.22,
    );
    for i in 0..14 {
        let side = if i % 2 == 0 { 1. } else { -1. };
        let speed = 100. + (i * 101 % 265) as f32;
        let v = Vec3::new(side * speed, 135. + (i * 83 % 240) as f32, 0.);
        assets.chip(
            &mut commands,
            point + Vec3::X * side * 15.,
            v,
            Vec3::splat(6. + (i % 4) as f32 * 2.),
            i % 3,
            0.37,
        );
    }
}
pub(super) fn animate(
    mut commands: Commands,
    time: Res<Time>,
    mut chips: Query<(Entity, &mut Chip, &mut Transform)>,
) {
    let dt = time.delta_secs();
    for (entity, mut chip, mut t) in &mut chips {
        chip.age += dt;
        if chip.age >= chip.lifetime {
            commands.entity(entity).despawn();
            continue;
        }
        let u = chip.age / chip.lifetime;
        if chip.ring {
            t.scale = chip.size * (1. - 0.85 * (1. - u).powi(3));
        } else {
            chip.velocity.y -= 920. * dt;
            t.translation += chip.velocity * dt;
            t.scale = chip.size * (1. - u * u);
            t.rotate_z(dt * chip.velocity.x * 0.045);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_a_dive_started_with_the_moth_can_refund_on_first_landing() {
        let mut d = Dive::default();
        let mut b = Book::default();
        let h = Entity::from_raw_u32(2).unwrap();
        let mut pack = crate::resources::inventory::Inventory {
            diamond: 1,
            ..default()
        };
        assert!(b.friends.choose(Friend::Glint, &mut pack));
        d.start(h, &b);
        d.advance(0.5);
        assert!(b.friends.choose(Friend::Glint, &mut pack));
        d.contact(h, Vec2::X, -500., Vec2::ZERO);
        assert_eq!(d.remaining, 4.5);
        d.contact(h, Vec2::Y, -500., Vec2::ZERO);
        d.contact(h, Vec2::Y, -500., Vec2::ZERO);
        assert_eq!(d.remaining, 3.5);
        d.impact.take();
        d.advance(4.);
        d.start(h, &b);
        assert!(b.friends.choose(Friend::Glint, &mut pack));
        d.contact(h, Vec2::Y, -500., Vec2::ZERO);
        assert_eq!(d.remaining, 5.);
    }
    #[test]
    fn only_first_floor_of_active_diver_gets_the_bonus() {
        let mut d = Dive::default();
        let b = Book {
            gear: [2, 0, 1],
            ..default()
        };
        let h = Entity::from_raw_u32(1).unwrap();
        let other = Entity::from_raw_u32(2).unwrap();
        assert!(d.start(h, &b));
        assert_eq!(d.contact(h, Vec2::X, -900., Vec2::ZERO), 0);
        assert_eq!(d.contact(other, Vec2::Y, -900., Vec2::ZERO), 0);
        assert_eq!(d.contact(h, Vec2::Y, 200., Vec2::ZERO), 0);
        assert_eq!(d.contact(h, Vec2::Y, -900., Vec2::ONE), 4);
        assert_eq!(d.contact(h, Vec2::Y, -900., Vec2::ONE), 0);
        assert_eq!(d.impact.take().unwrap().xy(), Vec2::ONE);
        d.advance(4.3);
        assert!(!d.start(h, &b));
        d.advance(0.2);
        assert!(d.start(h, &b));
        d.advance(1.6);
        assert_eq!(d.contact(h, Vec2::Y, -900., Vec2::ZERO), 0);
    }
}
