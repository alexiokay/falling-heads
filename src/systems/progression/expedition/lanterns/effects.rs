use super::super::{
    Book, Dive, Toast,
    dive::{Art, play},
};
use super::{Beat, Lanterns};
use crate::{
    components::hero::{Hero, Parked},
    events::xp_events::{XpGained, XpSource},
    states::GameState,
    systems::{
        biome_teleport::BiomeTeleport,
        launcher::LauncherPassenger,
        ui::{almanac::Skin, loading_screen::LoadingActive},
    },
};
use bevy::{light::NotShadowCaster, prelude::*};

#[derive(Resource)]
pub(crate) struct Notes {
    count: Handle<AudioSource>,
    touch: Handle<AudioSource>,
    finish: Handle<AudioSource>,
    rest: Handle<AudioSource>,
    page: Handle<AudioSource>,
    craft: Handle<AudioSource>,
    frames: [Handle<StandardMaterial>; 8],
}
impl Notes {
    pub(crate) fn page(&self, commands: &mut Commands) {
        play(commands, &self.page, 0.42, 1.);
    }
    pub(crate) fn craft(&self, commands: &mut Commands) {
        play(commands, &self.craft, 0.62, 1.);
    }
}
#[derive(Component)]
pub(crate) struct Beacon;

pub(crate) fn prepare(
    mut commands: Commands,
    skin: Res<Skin>,
    server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let frames = skin.beacons.clone().map(|texture| {
        materials.add(StandardMaterial {
            base_color_texture: Some(texture),
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            ..default()
        })
    });
    commands.spawn((
        Beacon,
        Mesh3d(meshes.add(Rectangle::new(1., 1.))),
        MeshMaterial3d(frames[0].clone()),
        NotShadowCaster,
        Visibility::Hidden,
    ));
    let load = |name: &str| server.load::<AudioSource>(format!("almanac/sound/{name}.ogg"));
    commands.insert_resource(Notes {
        count: load("count"),
        touch: load("lantern"),
        finish: load("finish"),
        rest: load("rest"),
        page: load("paper"),
        craft: load("make"),
        frames,
    });
}

type Flyer = (
    With<Hero>,
    Without<Parked>,
    Without<LauncherPassenger>,
    Without<Beacon>,
);

#[allow(clippy::too_many_arguments)]
pub(in super::super) fn drive(
    mut commands: Commands,
    time: Res<Time>,
    mut trials: ResMut<Lanterns>,
    mut book: ResMut<Book>,
    dive: Res<Dive>,
    mut toast: ResMut<Toast>,
    loading: Option<Res<LoadingActive>>,
    travel: Res<BiomeTeleport>,
    hero: Query<&Transform, Flyer>,
    notes: Res<Notes>,
    art: Res<Art>,
    mut xp: MessageWriter<XpGained>,
) {
    if trials.active.is_none() {
        return;
    }
    let at = hero
        .single()
        .ok()
        .filter(|_| loading.is_none() && travel.target.is_none())
        .map(|t| t.translation);
    let response = trials.advance(
        book.bypass_change_detection(),
        time.delta_secs(),
        at.map(|t| t.x),
        dive.active > 0. || dive.impact.is_some(),
    );
    let mut spark_at = None;
    match response {
        Beat::Quiet => return,
        Beat::Tick(tick) => play(
            &mut commands,
            &notes.count,
            0.55,
            if tick == 1 { 1.25 } else { 1. },
        ),
        Beat::Go => play(&mut commands, &notes.touch, 0.54, 0.75),
        Beat::Light { x, index } => {
            let pitch = [0.78, 0.88, 1., 1.17, 1.32, 1.49, 1.32, 1.49, 1.75][index as usize - 1];
            play(&mut commands, &notes.touch, 0.65, pitch);
            spark_at = Some(x);
        }
        Beat::Finish(card) => {
            toast.reward(card.label());
            toast.chime = false;
            toast.remaining = 4.2;
            if card.won() {
                book.set_changed();
                xp.write(XpGained {
                    amount: card.course.xp(),
                    source: XpSource::Expedition,
                });
                play(&mut commands, &notes.finish, 0.72, 1.);
                spark_at = at.map(|p| p.x);
            } else {
                play(&mut commands, &notes.rest, 0.55, 1.);
            }
        }
    }
    if !book.gentle
        && let (Some(at), Some(x)) = (at, spark_at)
    {
        let center = Vec3::new(x, at.y + 72., at.z + 62.);
        art.chip(
            &mut commands,
            center,
            Vec3::ZERO,
            Vec3::new(122., 122., 1.),
            3,
            0.29,
        );
        for i in 0..8 {
            let velocity = Vec2::from_angle(i as f32 * std::f32::consts::FRAC_PI_4) * 134.;
            art.chip(
                &mut commands,
                center,
                velocity.extend(0.),
                Vec3::splat(7.),
                i % 3,
                0.41,
            );
        }
    }
}

#[allow(clippy::type_complexity)]
pub(crate) fn display(
    trials: Res<Lanterns>,
    notes: Res<Notes>,
    state: Res<State<GameState>>,
    book: Res<Book>,
    hero: Query<&Transform, Flyer>,
    mut sprite: Query<
        (
            &mut Transform,
            &mut Visibility,
            &mut MeshMaterial3d<StandardMaterial>,
        ),
        With<Beacon>,
    >,
) {
    let Ok((mut t, mut visible, mut paint)) = sprite.single_mut() else {
        return;
    };
    let frame = trials
        .active
        .as_ref()
        .filter(|r| r.last_x.is_some() && *state.get() == GameState::Playing);
    let (Some(run), Ok(at)) = (frame, hero.single()) else {
        if *visible != Visibility::Hidden {
            *visible = Visibility::Hidden;
        }
        return;
    };
    let (frame, dy) = if book.gentle {
        (0, 0.)
    } else {
        (
            ((run.time + super::WARMUP) * 9.) as usize % 4,
            (run.time * 3.35).sin() * 6.,
        )
    };
    let handle = &notes.frames[usize::from(run.blue()) * 4 + frame];
    if &paint.0 != handle {
        paint.0 = handle.clone();
    }
    let p = at.translation;
    *t = Transform::from_xyz(run.x, p.y + 84. + dy, p.z + 62.).with_scale(Vec3::new(96., 96., 1.));
    if *visible != Visibility::Visible {
        *visible = Visibility::Visible;
    }
}
