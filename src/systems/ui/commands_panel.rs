//! An opt-in stream panel. Buttons and HTTP requests go through the same bounded queue.
use super::almanac::*;
use crate::{
    plugins::external_api_plugin::{MAX_QUEUED_POWERS, get_command_queue},
    resources::{
        command_queue::{PowerCommand, PowerCommandType as P},
        settings::GameSettings,
    },
    states::GameState,
    systems::{
        game_modes::GameModes,
        play_styles::ViewerStyles,
        power_cooldowns::{POWERS, PowerCooldowns, PowerReadyAt, names},
        progression::expedition::Book,
        settings_menu_system::PressTracker,
        world_portals::PowerNotice,
    },
};
use bevy::{picking::hover::PickingInteraction, prelude::*, ui_widgets::Button};

#[derive(Component)]
struct CommandsPanel;
#[derive(Component, Clone, Copy)]
pub(crate) enum Action {
    Send(P),
    Page(usize),
    Hide,
}
#[derive(Component)]
struct PageLabel(usize);
#[derive(Component)]
struct PowerText(P);
#[derive(Component)]
struct Caption;
#[derive(Resource, Default)]
struct Selected(usize);

const TABS: [&str; 3] = ["Chaos", "Crew", "Travel"];
const PAGE_SIZE: usize = 12;
fn hint(p: P) -> &'static str {
    match p {
        P::WaterBucket => "Release a wall of water",
        P::LavaBucket => "Pour a stream of lava",
        P::Teleport => "Jump to the next region",
        P::Launcher => "Fly with a passenger",
        P::Tnt => "Blast blocks near the hero",
        P::Fast => "Double the hero's speed",
        P::Slow => "Slow the hero down",
        P::Fuss => "Reverse steering",
        P::Bolt => "Strike a tough enemy nearby",
        P::Arrow => "Send out a ring of arrows",
        P::Laser => "Cut a vertical shaft",
        P::Ghast => "Summon a flying enemy",
        P::Box => "Drop four minerals nearby",
        P::Magnet => "Pull ore towards the hero",
        P::Villagers => "Invite five friendly heads",
        P::Mirror => "Reflect incoming projectiles",
        P::Dragon => "Call the dragon encounter",
        P::Thunder => "Strike nearby blocks",
        P::Lootbox => "Spin the reward wheel",
        P::RandomBox => "Throw a mystery box",
        P::GrowBuff => "Grow the hero",
        P::LaserBurst => "Cut in every direction",
        P::Style => "Cycle the local crew's style",
        P::Feather => "Lower gravity for everyone",
        P::Anvil => "Drop three anvils",
        P::Golem => "Summon a friendly guardian",
        P::Pearl => "Hop to a clear spot nearby",
        P::Quake => "Shake ores loose",
        P::Shrink => "Tiny heads stop mining",
        P::Wind => "Bring in a gust",
        P::BlackHole => "Open a temporary vortex",
        P::IceAge => "Make the floor slippery",
        P::Bees => "A swarm chases one head",
        P::Prison => "Enter the escape challenge",
    }
}
pub struct CommandsPanelPlugin;
impl Plugin for CommandsPanelPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Selected>()
            .add_systems(OnEnter(GameState::Playing), setup)
            .add_systems(OnExit(GameState::Playing), cleanup)
            .add_systems(
                Update,
                (interact, refresh)
                    .chain()
                    .run_if(in_state(GameState::Playing)),
            );
    }
}
fn setup(mut commands: Commands, skin: Res<Skin>) {
    commands
        .spawn((
            CommandsPanel,
            GlobalZIndex(85),
            Node {
                position_type: PositionType::Absolute,
                top: px(98),
                right: px(14),
                width: px(308),
                padding: UiRect::all(px(10)),
                border: UiRect::all(px(2)),
                display: Display::None,
                ..col(7.)
            },
            BackgroundColor(SHEET),
            rim(MINT),
        ))
        .with_children(|p| {
            fabric(p, &skin);
            p.spawn(Node {
                justify_content: JustifyContent::SpaceBetween,
                ..row(8.)
            })
            .with_children(|p| {
                p.spawn(icon(&skin.chat, 23.));
                p.spawn(label("STREAM POWERS", &skin.title, 12., MINT));
                p.spawn((
                    Button,
                    PickingInteraction::default(),
                    Action::Hide,
                    BackgroundColor(OAK),
                    Node {
                        padding: UiRect::axes(px(10), px(6)),
                        ..default()
                    },
                ))
                .with_child(label("X", &skin.bold, 15., PAPER));
            });
            p.spawn(Node {
                width: percent(100),
                ..row(5.)
            })
            .with_children(|p| {
                for (i, t) in TABS.into_iter().enumerate() {
                    p.spawn((
                        Button,
                        PickingInteraction::default(),
                        Action::Page(i),
                        BackgroundColor(OAK),
                        Node {
                            flex_grow: 1.,
                            flex_basis: px(0),
                            justify_content: JustifyContent::Center,
                            height: px(30),
                            ..row(0.)
                        },
                    ))
                    .with_child(label(t, &skin.bold, 15., PAPER));
                }
            });
            for (page, chunk) in POWERS.chunks(PAGE_SIZE).enumerate() {
                p.spawn((
                    PageLabel(page),
                    Node {
                        width: percent(100),
                        flex_wrap: FlexWrap::Wrap,
                        row_gap: px(4),
                        column_gap: px(4),
                        ..default()
                    },
                ))
                .with_children(|p| {
                    for &power in chunk {
                        let tag = format!("!{}", names(power).0.to_uppercase());
                        p.spawn((
                            Button,
                            PickingInteraction::default(),
                            Action::Send(power),
                            BackgroundColor(OAK),
                            Node {
                                width: percent(49),
                                height: px(33),
                                justify_content: JustifyContent::Center,
                                ..row(0.)
                            },
                        ))
                        .with_child((PowerText(power), label(tag, &skin.bold, 15., PAPER)));
                    }
                });
            }
            p.spawn((
                Caption,
                label("Click a power to try it", &skin.body, 16., HONEY),
            ));
        });
}
fn cleanup(mut commands: Commands, roots: Query<Entity, With<CommandsPanel>>) {
    for entity in &roots {
        commands.entity(entity).despawn();
    }
}
#[allow(clippy::too_many_arguments)]
fn interact(
    mut page: ResMut<Selected>,
    mut book: ResMut<Book>,
    settings: Res<GameSettings>,
    modes: Res<GameModes>,
    mut presses: Local<PressTracker>,
    buttons: Query<(Entity, &Action, &PickingInteraction), Changed<PickingInteraction>>,
    mut notice: ResMut<PowerNotice>,
    styles: Res<ViewerStyles>,
) {
    if settings.dev_mode || !book.show_chat {
        return;
    }
    for (entity, action, i) in &buttons {
        if !presses.pressed(entity, *i) {
            continue;
        }
        match *action {
            Action::Page(n) => page.0 = n,
            Action::Hide => book.show_chat = false,
            Action::Send(p) => {
                if !modes.chat_powers {
                    return;
                }
                let mut cmd = PowerCommand::new(p, "Camp".into());
                if p == P::Style {
                    cmd.style = Some(styles.0.get("camp").copied().unwrap_or_default().next());
                }
                if let Some(q) = get_command_queue()
                    && let Ok(mut q) = q.lock()
                    && q.len() < MAX_QUEUED_POWERS
                {
                    q.push_back(cmd);
                } else {
                    notice.text = "Power queue busy".into();
                    notice.remaining = 1.5;
                }
            }
        }
        break;
    }
}
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn refresh(
    settings: Res<GameSettings>,
    book: Res<Book>,
    modes: Res<GameModes>,
    page: Res<Selected>,
    mut roots: Query<&mut Node, With<CommandsPanel>>,
    mut pages: Query<(&PageLabel, &mut Node), Without<CommandsPanel>>,
    mut buttons: Query<(&Action, &PickingInteraction, &mut BackgroundColor)>,
    mut captions: Query<&mut Text, With<Caption>>,
    mut texts: Query<(&PowerText, &mut Text, &mut TextColor), Without<Caption>>,
    time: Res<Time>,
    ready: Res<PowerReadyAt>,
    config: Res<PowerCooldowns>,
    mut next: Local<f32>,
) {
    let Ok(mut root) = roots.single_mut() else {
        return;
    };
    let display = if settings.dev_mode || !book.show_chat {
        Display::None
    } else {
        Display::Flex
    };
    let opened = root.display != display;
    if opened {
        root.display = display;
    }
    if display == Display::None {
        return;
    }
    for (section, mut node) in &mut pages {
        let desired = if section.0 == page.0 {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != desired {
            node.display = desired;
        }
    }
    let mut prompt = "Click a power to try it";
    for (a, i, mut color) in &mut buttons {
        let selected = matches!(*a,Action::Page(n) if n==page.0);
        let shade = if *i == PickingInteraction::Hovered {
            if let Action::Send(p) = a {
                prompt = hint(*p);
            }
            HOVER
        } else if *i == PickingInteraction::Pressed || selected {
            TEAL
        } else {
            OAK
        };
        if color.0 != shade {
            color.0 = shade;
        }
    }
    if !modes.chat_powers {
        prompt = "Chat powers are off in Game modes";
    }
    for mut caption in &mut captions {
        if caption.0 != prompt {
            caption.0 = prompt.into();
        }
    }
    let now = time.elapsed_secs();
    if !opened && !page.is_changed() && !config.is_changed() && !modes.is_changed() && now < *next {
        return;
    }
    *next = now + 0.18;
    for (power, mut text, mut tint) in &mut texts {
        let wait = ready.remaining(&config, power.0, now).ceil() as u32;
        let name = names(power.0);
        let (tag, shade) = if wait > 0 {
            (format!("{}  {wait}s", name.1), HONEY)
        } else {
            (
                format!("!{}", name.0.to_uppercase()),
                if modes.chat_powers { PAPER } else { HAZE },
            )
        };
        if text.0 != tag {
            text.0 = tag;
        }
        if tint.0 != shade {
            tint.0 = shade;
        }
    }
}
#[test]
fn pages_have_room_for_all_powers() {
    assert_eq!(TABS.len(), POWERS.len().div_ceil(PAGE_SIZE));
    for power in POWERS {
        assert!(!hint(power).is_empty());
    }
}
