//! Adventure HUD. The centre of a portrait capture stays clear for the action.
use crate::{
    components::{hero::Hero, play_style::PlayStyle},
    resources::{
        day_night_cycle::DayNightCycle, inventory::Inventory, settings::GameSettings,
        world_config::WorldConfig,
    },
    states::GameState,
    systems::{
        biome_music_system::update_music_volume_in_settings,
        pause_menu_system::*,
        progression::expedition::{Book, Dive, REGIONS, Toast, lanterns::Lanterns, region_id},
        settings_menu_system::*,
        ui::{almanac::*, xp_bar},
    },
    utils::{biome_utils::determine_biome_at_position, constants::BLOCK_SIZE},
};
use bevy::{
    diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin},
    picking::hover::PickingInteraction,
    prelude::*,
    ui_widgets::Button,
};

pub struct UiPlugin;
#[derive(Component)]
struct GameplayHudRoot;
#[derive(Component)]
struct NoticeRail;
#[derive(Component)]
pub(crate) struct RewardLabel;
#[derive(Component)]
struct RegionArt;
#[derive(Component)]
struct RewardIcon;
#[derive(Component)]
struct GoalMeter;
#[derive(Component)]
struct FullOnly;
#[derive(Component)]
struct FpsText;
#[derive(Component, Clone, Copy)]
enum Readout {
    Name,
    Position,
    Day,
    Count(usize),
    Seals,
    Goal,
    Fraction,
    Charge,
    Toast,
    ChatHint,
}
#[derive(Component, Clone, Copy)]
enum Quick {
    Book,
    Style,
    Dive,
    Chat,
}

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<DayNightCycle>()
            .init_resource::<Skin>()
            .init_resource::<Page>()
            .add_systems(PreUpdate, fit)
            .add_systems(OnEnter(GameState::Playing), setup_ui)
            .add_systems(OnExit(GameState::Playing), cleanup_ui)
            .add_systems(
                Update,
                (update_day_night_cycle, update_fps, quick_keys, toggle_pause)
                    .run_if(in_state(GameState::Playing)),
            )
            .add_systems(PostUpdate, readouts.run_if(in_state(GameState::Playing)))
            .add_systems(
                Update,
                (
                    toggle_pause,
                    handle_menu_buttons,
                    book_actions,
                    refresh_menu,
                )
                    .chain()
                    .run_if(in_state(GameState::Paused)),
            )
            .add_systems(OnEnter(GameState::Paused), setup_pause_menu)
            .add_systems(OnExit(GameState::Paused), cleanup_pause_menu)
            .add_systems(
                Update,
                (
                    toggle_pause,
                    handle_settings_buttons,
                    settings_layout_and_style.after(handle_settings_buttons),
                    handle_volume_sliders,
                    update_music_volume_in_settings,
                )
                    .run_if(in_state(GameState::Settings)),
            )
            .add_systems(
                PostUpdate,
                style_settings_labels.run_if(in_state(GameState::Settings)),
            )
            .add_systems(OnEnter(GameState::Settings), setup_settings_menu)
            .add_systems(OnExit(GameState::Settings), cleanup_settings_menu);
    }
}
fn setup_ui(
    mut commands: Commands,
    skin: Res<Skin>,
    server: Res<AssetServer>,
    mut combo: Query<&mut Visibility, With<crate::systems::combos::ComboHud>>,
) {
    for mut visibility in &mut combo {
        *visibility = Visibility::Inherited;
    }
    let frame = || Node {
        height: px(76),
        border: UiRect::all(px(2)),
        ..row(0.)
    };
    commands
        .spawn((
            GameplayHudRoot,
            Pickable::IGNORE,
            GlobalZIndex(22),
            Node {
                position_type: PositionType::Absolute,
                top: px(14),
                left: px(14),
                right: px(14),
                justify_content: JustifyContent::SpaceBetween,
                ..row(10.)
            },
        ))
        .with_children(|bar| {
            bar.spawn((
                Node {
                    width: px(330),
                    ..frame()
                },
                BackgroundColor(SHEET),
                rim(MINT),
            ))
            .with_children(|p| {
                fabric(p, &skin);
                let mut art = ImageNode::new(skin.prints[1].clone());
                art.rect = Some(Rect::new(72., 0., 212., 72.));
                p.spawn((
                    art,
                    RegionArt,
                    Node {
                        width: px(137),
                        height: px(72),
                        flex_shrink: 0.,
                        ..default()
                    },
                ));
                p.spawn(Node {
                    padding: UiRect::horizontal(px(11)),
                    ..col(5.)
                })
                .with_children(|p| {
                    p.spawn((Readout::Name, label("", &skin.title, 12., PAPER)));
                    p.spawn(Node { ..row(9.) }).with_children(|p| {
                        p.spawn((Readout::Position, label("", &skin.bold, 16., MINT)));
                        p.spawn((Readout::Day, label("", &skin.body, 16., HONEY)));
                    });
                });
            });
            bar.spawn((
                Node {
                    width: px(286),
                    padding: UiRect::axes(px(12), px(7)),
                    height: px(76),
                    border: UiRect::all(px(2)),
                    justify_content: JustifyContent::Center,
                    ..col(4.)
                },
                BackgroundColor(SHEET),
                rim(HONEY),
            ))
            .with_children(|p| {
                fabric(p, &skin);
                p.spawn(Node {
                    justify_content: JustifyContent::SpaceBetween,
                    ..row(6.)
                })
                .with_children(|p| {
                    p.spawn((Readout::Goal, label("", &skin.bold, 19., PAPER)));
                    p.spawn((Readout::Fraction, label("", &skin.bold, 18., HONEY)));
                });
                p.spawn((
                    Node {
                        width: percent(100),
                        height: px(6),
                        ..default()
                    },
                    BackgroundColor(OAK),
                ))
                .with_child((
                    GoalMeter,
                    Node {
                        height: percent(100),
                        width: percent(0),
                        ..default()
                    },
                    BackgroundColor(HONEY),
                ));
                p.spawn(Node {
                    justify_content: JustifyContent::SpaceBetween,
                    ..row(0.)
                })
                .with_children(|p| {
                    p.spawn(row(6.)).with_children(|p| {
                        p.spawn((RewardIcon, icon(&skin.seal, 18.)));
                        p.spawn((Readout::Seals, label("", &skin.body, 15., PAPER)));
                    });
                    p.spawn((FpsText, label("", &skin.body, 14., HAZE)));
                });
            });
        });
    commands
        .spawn((
            GameplayHudRoot,
            Pickable::IGNORE,
            GlobalZIndex(21),
            NoticeRail,
            Node {
                position_type: PositionType::Absolute,
                top: px(99),
                left: px(14),
                right: px(14),
                align_items: AlignItems::Center,
                ..col(4.)
            },
        ))
        .with_children(|p| {
            p.spawn((
                Readout::Toast,
                RewardLabel,
                label("", &skin.bold, 18., PAPER),
                TextLayout::justify(Justify::Center),
                Node {
                    padding: UiRect::axes(px(14), px(5)),
                    max_width: percent(100),
                    display: Display::None,
                    ..default()
                },
                BackgroundColor(SHEET),
            ));
            p.spawn((
                crate::systems::buffs::status_effects::HeroEffectsText,
                label("", &skin.bold, 17., MINT),
                Node {
                    max_width: percent(100),
                    ..default()
                },
                bevy::ui::widget::TextShadow {
                    offset: Vec2::splat(1.5),
                    color: INK,
                },
            ));
        });
    commands
        .spawn((
            GameplayHudRoot,
            GlobalZIndex(23),
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                bottom: px(14),
                width: percent(100),
                justify_content: JustifyContent::Center,
                ..row(0.)
            },
        ))
        .with_children(|bar| {
            bar.spawn((
                Node {
                    width: percent(96),
                    max_width: px(688),
                    border: UiRect::all(px(2)),
                    padding: UiRect::axes(px(11), px(7)),
                    ..col(6.)
                },
                BackgroundColor(SHEET),
                rim(RIM),
            ))
            .with_children(|p| {
                fabric(p, &skin);
                p.spawn((
                    FullOnly,
                    Node {
                        width: percent(100),
                        justify_content: JustifyContent::SpaceBetween,
                        ..row(2.)
                    },
                ))
                .with_children(|p| {
                    for (i, ore) in [
                        "coal",
                        "iron_ingot",
                        "gold_ingot",
                        "diamond",
                        "emerald",
                        "redstone",
                        "netherite_ingot",
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        p.spawn(Node {
                            height: px(28),
                            ..row(1.)
                        })
                        .with_children(|p| {
                            p.spawn(picture(
                                &server.load(format!("textures/resources/{ore}.png")),
                                34.,
                                34.,
                            ));
                            p.spawn((Readout::Count(i), label("0", &skin.bold, 16., PAPER)));
                        });
                    }
                    p.spawn(row(5.)).with_children(|p| {
                        p.spawn(icon(&skin.apple, 21.));
                        p.spawn((Readout::Count(7), label("0", &skin.bold, 16., CORAL)));
                    });
                });
                xp_bar::draw(p, &skin);
                p.spawn((
                    FullOnly,
                    Node {
                        width: percent(100),
                        ..row(6.)
                    },
                ))
                .with_children(|p| {
                    for (what, key, image, weight) in [
                        (Quick::Dive, "SHIFT", &skin.dive, 1.22),
                        (Quick::Style, "C", &skin.star, 1.),
                        (Quick::Book, "B", &skin.journal, 1.08),
                        (Quick::Chat, "H", &skin.chat, 0.87),
                    ] {
                        p.spawn((
                            what,
                            Button,
                            PickingInteraction::default(),
                            BackgroundColor(OAK),
                            Node {
                                height: px(38),
                                flex_basis: px(0),
                                flex_grow: weight,
                                justify_content: JustifyContent::Center,
                                ..row(7.)
                            },
                        ))
                        .with_children(|p| {
                            p.spawn(icon(image, 21.));
                            p.spawn(label(key, &skin.bold, 14., HONEY));
                            match what {
                                Quick::Dive => {
                                    p.spawn((Readout::Charge, label("", &skin.bold, 16., MINT)));
                                }
                                Quick::Style => {
                                    p.spawn((
                                        crate::systems::play_styles::HeroStyleText,
                                        label("", &skin.bold, 16., MINT),
                                    ));
                                }
                                Quick::Book => {
                                    p.spawn(label("Field book", &skin.bold, 16., PAPER));
                                }
                                Quick::Chat => {
                                    p.spawn((
                                        Readout::ChatHint,
                                        label("Powers", &skin.bold, 16., PAPER),
                                    ));
                                }
                            }
                        });
                    }
                });
            });
        });
}
#[derive(Default, PartialEq, Eq)]
struct Fields {
    region: usize,
    y: i32,
    difficulty: i32,
    day: bool,
    inventory: Inventory,
    apples: u32,
    seals: u32,
    mission: String,
    steer: Option<&'static str>,
    blue: bool,
    tally: u32,
    target: u32,
    charge: u32,
    active: bool,
    compact: bool,
    chat: bool,
    notice: String,
}
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn readouts(
    time: Res<Time>,
    mut next: Local<f32>,
    book: Res<Book>,
    dive: Res<Dive>,
    inventory: Res<Inventory>,
    toast: Res<Toast>,
    trials: Res<Lanterns>,
    mut icons: Query<&mut ImageNode, (With<RewardIcon>, Without<RegionArt>)>,
    day: Res<DayNightCycle>,
    world: Res<WorldConfig>,
    skin: Res<Skin>,
    hero: Query<&Transform, With<Hero>>,
    mut images: Query<(Ref<RegionArt>, &mut ImageNode)>,
    mut texts: Query<(&Readout, &mut Text, &mut Node, &mut TextColor)>,
    mut boxes: Query<
        (&mut Node, Has<GoalMeter>, Has<NoticeRail>),
        (
            Without<Readout>,
            Or<(With<GoalMeter>, With<FullOnly>, With<NoticeRail>)>,
        ),
    >,
    mut prev: Local<Option<Fields>>,
) {
    let Ok(t) = hero.single() else { return };
    let Ok((art, mut image)) = images.single_mut() else {
        return;
    };
    let now = time.elapsed_secs();
    if now < *next && !art.is_added() && !book.is_changed() && !inventory.is_changed() {
        return;
    }
    *next = now + 0.07;
    let at = t.translation;
    let run = trials.active.as_ref();
    let fields = Fields {
        region: region_id(determine_biome_at_position(at.x, at.y)),
        y: (at.y / BLOCK_SIZE).round() as i32,
        difficulty: (world.difficulty_scale * 10.).round() as i32,
        day: day.is_day(),
        inventory: *inventory,
        apples: book.apples,
        seals: book.seals,
        mission: run.map_or_else(|| book.goal.label().to_string(), |r| r.caption()),
        tally: run.map_or(book.progress, |r| r.score),
        target: run.map_or_else(|| book.target(), |r| r.course.quota()),
        steer: run.map(|r| r.hint()),
        blue: run.is_some_and(|r| r.blue()),
        charge: (dive.remaining * 10.).ceil() as u32,
        active: dive.active > 0.,
        compact: book.compact,
        chat: book.show_chat,
        notice: if toast.remaining > 0. {
            toast.message.clone()
        } else {
            String::new()
        },
    };
    if !art.is_added() && prev.as_ref() == Some(&fields) {
        return;
    }
    if image.image != skin.prints[fields.region] {
        image.image = skin.prints[fields.region].clone();
    }
    let icon = if run.is_some() {
        &skin.beacons[usize::from(fields.blue) * 4]
    } else {
        &skin.seal
    };
    if let Ok(mut badge) = icons.single_mut()
        && &badge.image != icon
    {
        badge.image = icon.clone();
    }
    let counts = [
        inventory.coal,
        inventory.iron,
        inventory.gold,
        inventory.diamond,
        inventory.emerald,
        inventory.redstone,
        inventory.netherite,
        book.apples,
    ];
    for (field, mut text, mut node, mut tint) in &mut texts {
        let next = match *field {
            Readout::Name => REGIONS[fields.region].1.to_ascii_uppercase(),
            Readout::Position => format!("Y {}", fields.y),
            Readout::Day => format!(
                "{}  x{:.1}",
                if fields.day { "Day" } else { "Night" },
                fields.difficulty as f32 / 10.
            ),
            Readout::Count(i) => short(counts[i].into()),
            Readout::Seals => {
                if let Some(hint) = fields.steer {
                    hint.to_owned()
                } else if book.seals == 1 {
                    "1 seal".to_owned()
                } else {
                    format!("{} seals", short(book.seals.into()))
                }
            }
            Readout::Goal => fields.mission.clone(),
            Readout::Fraction => format!("{} / {}", fields.tally, fields.target),
            Readout::Charge => {
                let color = if fields.charge == 0 { MINT } else { HONEY };
                if tint.0 != color {
                    tint.0 = color;
                }
                if fields.active {
                    "Diving".into()
                } else if fields.charge > 0 {
                    format!("{:.1}s", fields.charge as f32 / 10.)
                } else {
                    "Dive".into()
                }
            }
            Readout::Toast => {
                let display = if fields.notice.is_empty() || fields.compact {
                    Display::None
                } else {
                    Display::Flex
                };
                if node.display != display {
                    node.display = display;
                }
                fields.notice.clone()
            }
            Readout::ChatHint => {
                if book.show_chat {
                    "Close".into()
                } else {
                    "Powers".into()
                }
            }
        };
        if text.0 != next {
            text.0 = next;
        }
    }
    for (mut node, meter, rail) in &mut boxes {
        if rail {
            // Reserve the power panel once on the parent. Subtracting a margin
            // from the toast's own percentage width collapsed text into a column.
            let right = if fields.chat { px(336) } else { px(14) };
            if node.right != right {
                node.right = right;
            }
        } else if meter {
            let width = percent(fields.tally as f32 * 100. / fields.target as f32);
            if node.width != width {
                node.width = width;
            }
        } else {
            let display = if book.compact {
                Display::None
            } else {
                Display::Flex
            };
            if node.display != display {
                node.display = display;
            }
        }
    }
    *prev = Some(fields);
}
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn quick_keys(
    keys: Res<ButtonInput<KeyCode>>,
    mut presses: Local<PressTracker>,
    mut query: Query<
        (Entity, &Quick, &PickingInteraction, &mut BackgroundColor),
        Changed<PickingInteraction>,
    >,
    mut book: ResMut<Book>,
    mut state: ResMut<NextState<GameState>>,
    mut page: ResMut<Page>,
    mut style: Query<&mut PlayStyle, With<Hero>>,
    mut dive: ResMut<Dive>,
) {
    if keys.just_pressed(KeyCode::F2) {
        book.compact = !book.compact;
    }
    let mut powers = keys.just_pressed(KeyCode::KeyH);
    let mut journal = keys.just_pressed(KeyCode::KeyB);
    for (e, quick, i, mut color) in &mut query {
        color.0 = match *i {
            PickingInteraction::Hovered => HOVER,
            PickingInteraction::Pressed => TEAL,
            _ => OAK,
        };
        if !presses.pressed(e, *i) {
            continue;
        }
        match quick {
            Quick::Chat => powers = true,
            Quick::Book => journal = true,
            Quick::Dive => dive.requested = true,
            Quick::Style => {
                if let Ok(mut style) = style.single_mut() {
                    *style = style.next();
                }
            }
        }
    }
    if powers {
        book.show_chat = !book.show_chat;
    }
    let atlas = keys.just_pressed(KeyCode::KeyJ);
    let course = keys.just_pressed(KeyCode::KeyL);
    let friends = keys.just_pressed(KeyCode::KeyK);
    if journal || atlas || course || friends {
        *page = if friends {
            Page::Friends
        } else if course {
            Page::Lanterns
        } else if atlas {
            Page::Atlas
        } else {
            Page::Workshop
        };
        state.set(GameState::Paused);
    }
}
fn update_fps(
    time: Res<Time>,
    mut next: Local<f32>,
    settings: Res<GameSettings>,
    diagnostics: Res<DiagnosticsStore>,
    mut query: Query<(Ref<FpsText>, &mut Text)>,
    #[cfg(target_os = "windows")] fg: Option<
        Res<crate::systems::frame_generation::FrameGenerationStatus>,
    >,
) {
    let Ok((marker, mut label)) = query.single_mut() else {
        return;
    };
    if !settings.show_fps {
        if !label.0.is_empty() {
            label.0.clear();
        }
        return;
    }
    if time.elapsed_secs() < *next && !marker.is_added() && !settings.is_changed() {
        return;
    }
    *next = time.elapsed_secs() + 0.5;
    #[cfg(target_os = "windows")]
    if let Some(fg) = fg.as_ref().filter(|v| v.active) {
        label.0 = format!("{:.0} / {:.0} FPS FG", fg.rendered_fps, fg.presented_fps);
        return;
    }
    if let Some(value) = diagnostics
        .get(&FrameTimeDiagnosticsPlugin::FPS)
        .and_then(|d| d.smoothed())
    {
        let next = format!("{value:.0} FPS");
        if label.0 != next {
            label.0 = next;
        }
    }
}
fn update_day_night_cycle(time: Res<Time>, mut cycle: ResMut<DayNightCycle>) {
    cycle.update(time.delta_secs());
}
fn cleanup_ui(
    mut commands: Commands,
    roots: Query<Entity, With<GameplayHudRoot>>,
    mut combo: Query<&mut Visibility, With<crate::systems::combos::ComboHud>>,
) {
    for mut visibility in &mut combo {
        *visibility = Visibility::Hidden;
    }
    for e in &roots {
        commands.entity(e).despawn();
    }
}
