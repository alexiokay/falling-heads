//! A self-contained, hand-lettered location accessible from the pause menu.
use crate::states::GameState;
use bevy::{prelude::*, window::PrimaryWindow};

pub struct FerryPlugin;
impl Plugin for FerryPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::LowWaterFerry), enter)
            .add_systems(
                Update,
                (travel, draw)
                    .chain()
                    .run_if(in_state(GameState::LowWaterFerry)),
            )
            .add_systems(OnExit(GameState::LowWaterFerry), |mut c: Commands| {
                c.remove_resource::<Crossing>()
            });
    }
}

const COLS: f32 = 112.;
const ROWS: f32 = 112.;
const NEAR: f32 = 49.;
const FAR: f32 = 85.;
const LANDING: f32 = 78.;

#[derive(Component)]
struct Canvas;
#[derive(Component)]
enum Layer {
    Ripples,
    Boat,
    Walker,
    Bell,
}
#[derive(Component)]
struct Prompt;

#[derive(Clone, Copy, PartialEq)]
enum Passage {
    Waiting,
    Calling,
    Moored,
    Outbound,
    Across,
    Homeward,
}
#[derive(Resource)]
struct Crossing {
    passage: Passage,
    elapsed: f32,
    voyage: f32,
    boat: f32,
    walker: f32,
    stride: f32,
    bell_time: f32,
    facing_left: bool,
    bell_sound: Handle<AudioSource>,
    boat_frames: Vec<Handle<Image>>,
    walker_frames: Vec<Handle<Image>>,
    water_frames: Vec<Handle<Image>>,
    bell_frames: Vec<Handle<Image>>,
}

fn rect(x: f32, y: f32, w: f32, h: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: Val::Percent(x / COLS * 100.),
        top: Val::Percent(y / ROWS * 100.),
        width: Val::Percent(w / COLS * 100.),
        height: Val::Percent(h / ROWS * 100.),
        ..default()
    }
}
fn enter(mut c: Commands, server: Res<AssetServer>) {
    let frames = |name: &str, count: usize| {
        (0..count)
            .map(|i| server.load(format!("low_water_ferry/{name}-{i}.png")))
            .collect::<Vec<Handle<Image>>>()
    };
    let scene = Crossing {
        passage: Passage::Waiting,
        elapsed: 0.,
        voyage: 0.,
        boat: FAR,
        walker: 35.,
        stride: 0.,
        bell_time: -10.,
        facing_left: false,
        bell_sound: server.load("low_water_ferry/bell.ogg"),
        boat_frames: frames("ferry", 3),
        walker_frames: frames("walker", 3),
        water_frames: frames("water", 6),
        bell_frames: frames("bell", 3),
    };
    c.spawn((
        Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.),
            height: Val::Percent(100.),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        GlobalZIndex(1100),
        BackgroundColor(Color::srgb_u8(9, 14, 20)),
        DespawnOnExit(GameState::LowWaterFerry),
    ))
    .with_children(|p| {
        p.spawn((
            Canvas,
            Node {
                overflow: Overflow::clip(),
                flex_shrink: 0.,
                ..default()
            },
        ))
        .with_children(|p| {
            p.spawn((
                rect(0., 0., COLS, ROWS),
                ImageNode::new(server.load("low_water_ferry/bank.png")),
            ));
            p.spawn((
                Layer::Ripples,
                rect(0., 69., 112., 36.),
                ImageNode::new(scene.water_frames[0].clone()),
            ));
            p.spawn((
                Layer::Bell,
                rect(34., 62., 8., 8.),
                ImageNode::new(scene.bell_frames[0].clone()),
            ));
            p.spawn((
                Layer::Boat,
                rect(FAR - 14., LANDING - 9., 28., 14.),
                ImageNode::new(scene.boat_frames[0].clone()),
            ));
            p.spawn((
                Layer::Walker,
                rect(31., LANDING - 9., 8., 9.),
                ImageNode::new(scene.walker_frames[0].clone()),
            ));
            p.spawn((
                rect(0., 0., COLS, ROWS),
                ImageNode::new(server.load("low_water_ferry/foreground.png")),
            ));
            p.spawn((
                Prompt,
                Text::new(""),
                TextColor(Color::srgb_u8(186, 187, 172)),
                TextFont {
                    font_size: FontSize::Px(14.),
                    ..default()
                },
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Percent(6.),
                    bottom: Val::Percent(3.),
                    ..default()
                },
            ));
        });
    });
    c.insert_resource(scene);
}

fn travel(
    mut commands: Commands,
    mut s: ResMut<Crossing>,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut next: ResMut<NextState<GameState>>,
) {
    if keys.just_pressed(KeyCode::Escape) {
        next.set(GameState::Paused);
        return;
    }
    let dt = time.delta_secs().min(0.1);
    s.elapsed += dt;
    let direction = i32::from(keys.any_pressed([KeyCode::KeyD, KeyCode::ArrowRight]))
        - i32::from(keys.any_pressed([KeyCode::KeyA, KeyCode::ArrowLeft]));
    let interact = keys.just_pressed(KeyCode::KeyE);
    match s.passage {
        Passage::Waiting | Passage::Moored | Passage::Across => {
            let across = s.passage == Passage::Across;
            let (lo, hi) = if across {
                (FAR + 2., 106.)
            } else {
                (7., NEAR - 2.)
            };
            let old = s.walker;
            s.walker = (s.walker + direction as f32 * dt * 13.).clamp(lo, hi);
            s.stride += (s.walker - old).abs();
            if direction != 0 {
                s.facing_left = direction < 0;
            }
            if interact {
                match s.passage {
                    Passage::Waiting if (s.walker - 38.).abs() <= 7. => {
                        s.passage = Passage::Calling;
                        s.bell_time = s.elapsed;
                        commands.spawn((
                            AudioPlayer::new(s.bell_sound.clone()),
                            PlaybackSettings::DESPAWN
                                .with_volume(bevy::audio::Volume::Linear(0.72)),
                            DespawnOnExit(GameState::LowWaterFerry),
                        ));
                        s.voyage = 0.;
                    }
                    Passage::Moored if s.walker >= NEAR - 8. => {
                        s.passage = Passage::Outbound;
                        s.voyage = 0.;
                    }
                    Passage::Across if s.walker <= FAR + 8. => {
                        s.passage = Passage::Homeward;
                        s.voyage = 0.;
                    }
                    _ => {}
                }
            }
        }
        Passage::Calling | Passage::Outbound | Passage::Homeward => {
            let inbound = s.passage != Passage::Outbound;
            s.voyage = (s.voyage + dt / 6.).min(1.);
            let t = s.voyage * s.voyage * (3. - 2. * s.voyage);
            s.boat = if inbound {
                FAR + (NEAR - FAR) * t
            } else {
                NEAR + (FAR - NEAR) * t
            };
            if s.passage != Passage::Calling {
                s.walker = s.boat - 4.;
            }
            if s.voyage >= 1. {
                if s.passage == Passage::Homeward {
                    s.walker = NEAR - 3.;
                }
                s.passage = if inbound {
                    Passage::Moored
                } else {
                    s.walker = FAR + 3.;
                    Passage::Across
                };
            }
        }
    }
}

fn draw(
    s: Res<Crossing>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut canvas: Query<&mut Node, With<Canvas>>,
    mut layers: Query<(&Layer, &mut Node, &mut ImageNode), Without<Canvas>>,
    mut prompt: Query<(&mut Text, &mut TextFont), With<Prompt>>,
) {
    let Ok(window) = windows.single() else { return };
    let width = window.width().min(window.height() * 7. / 11.);
    if let Ok(mut n) = canvas.single_mut() {
        n.width = Val::Px(width);
        n.height = Val::Px(width * 11. / 7.);
    }
    let crossing = matches!(s.passage, Passage::Outbound | Passage::Homeward);
    let bob = (s.elapsed * 1.6).sin() * 0.16;
    for (layer, mut n, mut im) in &mut layers {
        let frame = match layer {
            Layer::Ripples => &s.water_frames[(s.elapsed * 3.) as usize % 6],
            Layer::Bell => {
                let age = s.elapsed - s.bell_time;
                let swing = if age < 1.6 {
                    [1, 0, 2, 0][(age * 7.) as usize % 4]
                } else {
                    0
                };
                &s.bell_frames[swing]
            }
            Layer::Boat => {
                n.left = Val::Percent((s.boat - 14.) / COLS * 100.);
                n.top = Val::Percent((LANDING - 9. + bob) / ROWS * 100.);
                &s.boat_frames[[0, 1, 2, 1][(s.elapsed * 1.8) as usize % 4]]
            }
            Layer::Walker => {
                im.flip_x = s.facing_left;
                n.left = Val::Percent((s.walker - 4.) / COLS * 100.);
                n.top = Val::Percent(
                    (LANDING - 9. + if crossing { bob - 0.8 } else { 0. }) / ROWS * 100.,
                );
                &s.walker_frames[if crossing {
                    0
                } else {
                    [0, 1, 0, 2][(s.stride * 0.8) as usize % 4]
                }]
            }
        };
        if im.image != *frame {
            im.image = frame.clone();
        }
    }
    let action = match s.passage {
        Passage::Waiting if (s.walker - 38.).abs() <= 7. => "E  Ring the bell",
        Passage::Waiting => "Walk to the bell",
        Passage::Calling => "The ferry is coming",
        Passage::Moored if s.walker >= NEAR - 8. => "E  Cross the water",
        Passage::Moored => "Walk to the end of the pier",
        Passage::Across if s.walker <= FAR + 8. => "E  Take the return ferry",
        Passage::Across => "Walk back to the ferry",
        Passage::Outbound | Passage::Homeward => "Crossing the water",
    };
    if let Ok((mut txt, mut font)) = prompt.single_mut() {
        let label = format!("{action}     /     A D  Walk     /     Esc  Leave");
        if txt.as_str() != label {
            **txt = label;
        }
        font.font_size = FontSize::Px((width * 0.022).clamp(9., 19.));
    }
}

#[cfg(feature = "probes")]
pub(crate) fn probe(world: &mut World) {
    use bevy::render::view::screenshot::{Screenshot, save_to_disk};
    #[derive(Resource, Default)]
    struct Check {
        step: u8,
        at: f32,
        frames: u32,
    }
    let (step, at) = {
        let p = world.get_resource_or_insert_with(Check::default);
        (p.step, p.at)
    };
    let t = world.resource::<Time<Real>>().elapsed_secs();
    if step == 6 && std::env::args().any(|a| a == "--ferry-capture") {
        let frame = world.resource::<Check>().frames;
        if frame < 48 && t - at >= frame as f32 / 8. {
            world
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk(format!("target/crossing-{frame:03}.png")));
            world.resource_mut::<Check>().frames += 1;
        }
    }
    if t < at + 0.8 {
        return;
    }
    assert!(t < 100., "Ferry scene probe timed out at {step}");
    match step {
        0 if t > 5. => {
            world
                .resource_mut::<NextState<GameState>>()
                .set(GameState::Paused);
        }
        1 => {
            assert_eq!(
                world
                    .query::<&crate::components::pause_menu::FerryButton>()
                    .iter(world)
                    .count(),
                1
            );
            world
                .resource_mut::<NextState<GameState>>()
                .set(GameState::LowWaterFerry);
        }
        2 if t > at + 2. => {
            world
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk("target/ferry-bank.png"));
        }
        3 | 5 | 7 => {
            let mut keys = world.resource_mut::<ButtonInput<KeyCode>>();
            keys.reset(KeyCode::KeyE);
            keys.press(KeyCode::KeyE);
        }
        4 if world.resource::<Crossing>().passage == Passage::Moored => {
            world.resource_mut::<Crossing>().walker = NEAR - 3.;
        }
        6 if world.resource::<Crossing>().passage == Passage::Across => {
            world
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk("target/ferry-across.png"));
        }
        8 if world.resource::<Crossing>().passage == Passage::Moored => {
            world
                .resource_mut::<ButtonInput<KeyCode>>()
                .press(KeyCode::Escape);
        }
        9 => {
            assert_eq!(
                *world.resource::<State<GameState>>().get(),
                GameState::Paused
            );
            assert!(!world.contains_resource::<Crossing>());
            eprintln!("FERRY SCENE PASSED");
            world.write_message(AppExit::Success);
        }
        _ => return,
    }
    let mut p = world.resource_mut::<Check>();
    p.step += 1;
    p.at = t;
}
