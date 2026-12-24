use crate::systems::{biome_teleport::BiomeTeleport, world_portals::TravelLock};
use crate::{
    components::{experience::Experience, hero::Hero, pause_menu::*},
    resources::inventory::Inventory,
    states::GameState,
    systems::{
        progression::expedition::{Book, Crew, RECIPES, REGIONS, Recipe, Slot, nearby, region_id},
        settings_menu_system::PressTracker,
        ui::almanac::*,
    },
    utils::biome_utils::determine_biome_at_position,
};
use bevy::{picking::hover::PickingInteraction, prelude::*, ui_widgets::Button};
mod atlas;
mod friends;
use crate::systems::progression::expedition::friends::Friend;
mod lanterns;
use crate::systems::progression::expedition::lanterns::{Course, Lanterns, Notes};

#[derive(Resource, Default, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Page {
    #[default]
    Camp,
    Workshop,
    Atlas,
    Lanterns,
    Friends,
    Guide,
}
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BookAction {
    Open(Page),
    Craft(Recipe),
    Choose(Friend),
    Return(usize),
    Run(Course),
    EndRun,
    Skip,
    Gentle,
    Compact,
    Pantry,
    Scenery,
    Pointer,
}
#[derive(Component)]
pub(crate) struct Base(Color);
#[derive(Component)]
pub(crate) struct SaveLabel;
#[derive(Component)]
pub(crate) struct StatusLine;

pub(crate) fn toggle_pause(
    keys: Res<ButtonInput<KeyCode>>,
    current: Res<State<GameState>>,
    mut next: ResMut<NextState<GameState>>,
    mut page: ResMut<Page>,
) {
    if keys.just_pressed(KeyCode::Escape) {
        match current.get() {
            GameState::Playing | GameState::Settings => {
                *page = Page::Camp;
                next.set(GameState::Paused);
            }
            GameState::Paused => next.set(GameState::Playing),
            _ => (),
        }
    } else if *current.get() == GameState::Paused {
        if keys.just_pressed(KeyCode::KeyB) {
            if *page == Page::Workshop {
                next.set(GameState::Playing);
            } else {
                *page = Page::Workshop;
            }
        } else if keys.just_pressed(KeyCode::KeyK) {
            if *page == Page::Friends {
                next.set(GameState::Playing);
            } else {
                *page = Page::Friends;
            }
        } else if keys.just_pressed(KeyCode::KeyL) {
            if *page == Page::Lanterns {
                next.set(GameState::Playing);
            } else {
                *page = Page::Lanterns;
            }
        } else if keys.just_pressed(KeyCode::KeyJ) {
            if *page == Page::Atlas {
                next.set(GameState::Playing);
            } else {
                *page = Page::Atlas;
            }
        }
    }
}

pub(crate) fn setup_pause_menu(mut commands: Commands) {
    commands.spawn((
        PauseMenuRoot,
        GlobalZIndex(200),
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(Color::srgba(0.013, 0.038, 0.08, 0.47)),
    ));
}
pub(crate) fn cleanup_pause_menu(
    mut commands: Commands,
    query: Query<Entity, With<PauseMenuRoot>>,
) {
    for e in &query {
        commands.entity(e).despawn();
    }
}
fn button(
    p: &mut ChildSpawnerCommands,
    skin: &Skin,
    title: &str,
    marker: impl Bundle,
    base: Color,
) {
    p.spawn((
        Button,
        PickingInteraction::default(),
        marker,
        Base(base),
        BackgroundColor(base),
        rim(RIM),
        Node {
            flex_grow: 1.,
            flex_basis: px(0),
            height: px(43),
            justify_content: JustifyContent::Center,
            border: UiRect::all(px(2)),
            ..row(7.)
        },
    ))
    .with_child(label(title, &skin.bold, 17., PAPER));
}
fn section(p: &mut ChildSpawnerCommands, skin: &Skin, title: &str, detail: &str) {
    p.spawn(Node {
        width: percent(100),
        justify_content: JustifyContent::SpaceBetween,
        ..row(8.)
    })
    .with_children(|p| {
        p.spawn(label(title, &skin.bold, 21., PAPER));
        p.spawn(label(detail, &skin.body, 16., HAZE));
    });
}
fn task(p: &mut ChildSpawnerCommands, skin: &Skin, book: &Book) {
    p.spawn((
        Node {
            width: percent(100),
            padding: UiRect::all(px(12)),
            ..row(10.)
        },
        BackgroundColor(INK),
    ))
    .with_children(|p| {
        p.spawn(icon(&skin.seal, 42.));
        p.spawn(Node {
            width: px(287),
            ..col(3.)
        })
        .with_children(|p| {
            p.spawn(label(
                format!(
                    "{}    {} / {}",
                    book.goal.label(),
                    book.progress,
                    book.target()
                ),
                &skin.bold,
                19.,
                HONEY,
            ));
            p.spawn(label(
                format!("+{} XP     +1 seal     +1 fruit", book.reward()),
                &skin.body,
                16.,
                PAPER,
            ));
        });
        button(p, skin, "Switch & reset task", BookAction::Skip, OAK);
    });
}
fn camp(p: &mut ChildSpawnerCommands, skin: &Skin, book: &Book, xp: &Experience) {
    section(
        p,
        skin,
        "Current task",
        &format!("{} finished", book.completed),
    );
    task(p, skin, book);
    p.spawn(Node {
        width: percent(100),
        ..row(8.)
    })
    .with_children(|p| {
        for (n, title) in [
            (u64::from(xp.level), "Level"),
            (book.blocks, "Blocks"),
            (u64::from(book.best_combo), "Best chain"),
            (book.dives, "Dives"),
        ] {
            p.spawn((
                Node {
                    flex_grow: 1.,
                    flex_basis: px(0),
                    align_items: AlignItems::Center,
                    padding: UiRect::vertical(px(10)),
                    ..col(5.)
                },
                BackgroundColor(OAK),
            ))
            .with_children(|p| {
                p.spawn(label(short(n), &skin.title, 15., MINT));
                p.spawn(label(title, &skin.body, 16., PAPER));
            });
        }
    });
    p.spawn((
        Node {
            padding: UiRect::all(px(12)),
            ..row(12.)
        },
        BackgroundColor(INK),
    ))
    .with_children(|p| {
        p.spawn(icon(&skin.journal, 36.));
        p.spawn(col(4.)).with_children(|p| {
            p.spawn(label("Every world is a new fall", &skin.bold, 18., PAPER));
            p.spawn(label(
                "Your gear, supplies, level and stamps travel with you.",
                &skin.body,
                16.,
                HAZE,
            ));
        });
    });
    p.spawn(Node {
        width: percent(100),
        ..row(8.)
    })
    .with_children(|p| {
        button(p, skin, "Settings", SettingsButton, OAK);
        button(p, skin, "Low Water Ferry", FerryButton, OAK);
        button(
            p,
            skin,
            "Save & quit",
            QuitButton,
            Color::srgb(0.37, 0.15, 0.20),
        );
    });
}
fn workshop(p: &mut ChildSpawnerCommands, skin: &Skin, book: &Book, pack: &Inventory) {
    section(p, skin, "Supplies", "Equipment auto-equips after crafting");
    p.spawn((
        Node {
            padding: UiRect::axes(px(8), px(7)),
            width: percent(100),
            justify_content: JustifyContent::SpaceBetween,
            ..row(4.)
        },
        BackgroundColor(INK),
    ))
    .with_children(|p| {
        for (amount, name) in [
            (book.seals, "Seals"),
            (pack.iron, "Iron"),
            (pack.gold, "Gold"),
            (book.timber, "Wood"),
            (book.fibre, "Fibre"),
            (book.apples, "Fruit"),
        ] {
            p.spawn(label(
                format!("{name} {}", short(amount.into())),
                &skin.bold,
                16.,
                HONEY,
            ));
        }
    });
    for (i, item) in RECIPES.into_iter().enumerate() {
        let cost = book.price(item);
        let available = cost.is_some_and(|c| book.afford(pack, c));
        let current = item.slot().map(|slot| book.gear[slot]);
        let name = if let Some(rank) = current {
            format!("{}    {rank}/3", item.name())
        } else {
            item.name().to_owned()
        };
        let next = if current == Some(3) {
            "Equipped".to_owned()
        } else if let Some(rank) = current {
            format!("Next   {}", item.effect(rank + 1))
        } else {
            item.effect(0)
        };
        p.spawn((
            Node {
                width: percent(100),
                height: px(69),
                padding: UiRect::horizontal(px(10)),
                ..row(12.)
            },
            BackgroundColor(INK),
        ))
        .with_children(|p| {
            p.spawn(icon(&skin.tools[i], 42.));
            p.spawn(Node {
                width: px(262),
                ..col(3.)
            })
            .with_children(|p| {
                p.spawn(label(name, &skin.bold, 18., PAPER));
                p.spawn(label(next, &skin.body, 15., HAZE));
            });
            let caption = cost.map_or_else(|| "Max rank".into(), |c| c.label());
            if available {
                button(p, skin, &caption, BookAction::Craft(item), TEAL);
            } else {
                p.spawn((
                    Node {
                        flex_grow: 1.,
                        height: px(43),
                        justify_content: JustifyContent::Center,
                        ..row(0.)
                    },
                    BackgroundColor(OAK),
                ))
                .with_child(label(
                    caption,
                    &skin.bold,
                    16.,
                    if cost.is_some() { HAZE } else { MINT },
                ));
            }
        });
    }
    p.spawn((
        StatusLine,
        label(
            "Green buttons craft immediately. Find wood and fibre in forests.",
            &skin.body,
            16.,
            MINT,
        ),
    ));
}
fn guide(p: &mut ChildSpawnerCommands, skin: &Skin, book: &Book) {
    section(p, skin, "Controls", "Keyboard and mouse");
    for (key, value) in [
        ("A / D", "Steer in flight. Arrow keys work too."),
        ("SHIFT", "Dive into the next solid floor for extra damage."),
        ("C", "Cycle bounce styles. Heavy digs, Floaty hangs."),
        ("W / S", "Swim up or down. Space also swims up."),
        (
            "E / J / L",
            "Use a portal, open the atlas or pick a lantern run.",
        ),
        (
            "B / H / K",
            "Open the workshop, power panel or travel friends.",
        ),
        ("F2 / F5", "Switch compact HUD or save progress now."),
    ] {
        p.spawn(Node {
            width: percent(100),
            ..row(12.)
        })
        .with_children(|p| {
            p.spawn((
                Node {
                    width: px(95),
                    padding: UiRect::all(px(6)),
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                BackgroundColor(OAK),
            ))
            .with_child(label(key, &skin.bold, 16., HONEY));
            p.spawn(label(value, &skin.body, 17., PAPER));
        });
    }
    section(p, skin, "Trail options", "Saved with your expedition");
    p.spawn(Node {
        width: percent(100),
        ..row(8.)
    })
    .with_children(|p| {
        button(
            p,
            skin,
            if book.compact {
                "HUD compact"
            } else {
                "HUD full"
            },
            BookAction::Compact,
            OAK,
        );
        button(
            p,
            skin,
            if book.gentle {
                "Dive FX low"
            } else {
                "Dive FX full"
            },
            BookAction::Gentle,
            OAK,
        );
        button(
            p,
            skin,
            if book.keep_fruit {
                "Keep fruit"
            } else {
                "Feed crew"
            },
            BookAction::Pantry,
            TEAL,
        );
    });
    p.spawn(Node {
        width: percent(100),
        ..row(8.)
    })
    .with_children(|p| {
        button(
            p,
            skin,
            if book.classic_backdrop {
                "Scenery   Classic"
            } else {
                "Scenery   Illustrated"
            },
            BookAction::Scenery,
            OAK,
        );
        button(
            p,
            skin,
            if book.hide_pointer {
                "Hero marker   Off"
            } else {
                "Hero marker   On"
            },
            BookAction::Pointer,
            OAK,
        );
    });
    p.spawn(label("Feed crew spends fruit on wounded villagers within eight tiles. Choose Keep fruit to save supplies for the workshop.",&skin.body,16.,HAZE));
    p.spawn(label(
        format!(
            "Healing   {} HP        Ore collected   {}        Foes defeated   {}",
            short(book.healed),
            short(book.ores),
            short(book.foes)
        ),
        &skin.bold,
        16.,
        MINT,
    ));
}
#[allow(clippy::too_many_arguments)]
pub(crate) fn refresh_menu(
    mut commands: Commands,
    roots: Query<(Entity, Ref<PauseMenuRoot>)>,
    page: Res<Page>,
    skin: Res<Skin>,
    slot: Res<Slot>,
    trials: Res<Lanterns>,
    lock: Res<TravelLock>,
    book: Res<Book>,
    pack: Res<Inventory>,
    hero: Query<(&Transform, &Experience), With<Hero>>,
    mut save_text: Query<&mut Text, With<SaveLabel>>,
) {
    let Ok((entity, root)) = roots.single() else {
        return;
    };
    for mut text in &mut save_text {
        if text.0 != slot.message {
            text.0 = slot.message.into();
        }
    }
    if !root.is_added()
        && !page.is_changed()
        && !book.is_changed()
        && !pack.is_changed()
        && !trials.is_changed()
    {
        return;
    }
    let Ok((at, xp)) = hero.single() else { return };
    let region = region_id(determine_biome_at_position(
        at.translation.x,
        at.translation.y,
    ));
    commands
        .entity(entity)
        .despawn_children()
        .with_children(|root| {
            root.spawn((
                Node {
                    width: px(608),
                    border: UiRect::all(px(3)),
                    padding: UiRect::all(px(16)),
                    ..col(10.)
                },
                BackgroundColor(Color::srgba(0.052, 0.092, 0.145, 0.975)),
                rim(MINT),
            ))
            .with_children(|p| {
                fabric(p, &skin);
                p.spawn(Node {
                    width: percent(100),
                    justify_content: JustifyContent::SpaceBetween,
                    ..row(8.)
                })
                .with_children(|p| {
                    p.spawn(label("FALLING HEADS", &skin.title, 20., HONEY));
                    p.spawn(label("PAUSED", &skin.bold, 16., MINT));
                });
                let banner = if *page == Page::Lanterns {
                    &skin.valley
                } else {
                    &skin.prints[region]
                };
                p.spawn(picture(banner, 570., 142.));
                p.spawn(Node {
                    width: percent(100),
                    ..row(6.)
                })
                .with_children(|p| {
                    for (title, to) in [
                        ("Camp", Page::Camp),
                        ("Workshop", Page::Workshop),
                        ("Atlas", Page::Atlas),
                        ("Lanterns", Page::Lanterns),
                        ("Friends", Page::Friends),
                        ("Guide", Page::Guide),
                    ] {
                        button(
                            p,
                            &skin,
                            title,
                            BookAction::Open(to),
                            if *page == to { TEAL } else { OAK },
                        );
                    }
                });
                match *page {
                    Page::Camp => camp(p, &skin, &book, xp),
                    Page::Workshop => workshop(p, &skin, &book, &pack),
                    Page::Atlas => atlas::draw(p, &skin, &book, &pack, region, &lock),
                    Page::Lanterns => lanterns::draw(p, &skin, &book, &trials),
                    Page::Friends => friends::draw(p, &skin, &book, &pack),
                    Page::Guide => guide(p, &skin, &book),
                }
                p.spawn(Node {
                    width: percent(100),
                    margin: UiRect::top(px(4)),
                    ..row(10.)
                })
                .with_children(|p| {
                    p.spawn((
                        Node {
                            width: px(320),
                            ..default()
                        },
                        SaveLabel,
                        label(slot.message, &skin.body, 16., HAZE),
                    ));
                    button(p, &skin, "Resume    ESC", ResumeButton, TEAL);
                });
            });
        });
}

fn hover_color(i: PickingInteraction, base: Color) -> Color {
    match i {
        PickingInteraction::Hovered => HOVER,
        PickingInteraction::Pressed => Color::srgb(0.16, 0.49, 0.40),
        _ => base,
    }
}
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn book_actions(
    mut commands: Commands,
    mut trials: ResMut<Lanterns>,
    notes: Res<Notes>,
    mut buttons: Query<
        (
            Entity,
            &BookAction,
            &Base,
            &PickingInteraction,
            &mut BackgroundColor,
        ),
        Changed<PickingInteraction>,
    >,
    mut presses: Local<PressTracker>,
    mut page: ResMut<Page>,
    mut book: ResMut<Book>,
    mut pack: ResMut<Inventory>,
    hero: Query<
        &Transform,
        (
            With<Hero>,
            Without<crate::systems::launcher::LauncherPassenger>,
            Without<crate::components::hero::Parked>,
        ),
    >,
    mut travel: ResMut<BiomeTeleport>,
    mut lock: ResMut<TravelLock>,
    mut next: ResMut<NextState<GameState>>,
    mut crew: Crew,
    mut message: Query<&mut Text, With<StatusLine>>,
) {
    for (entity, action, base, i, mut color) in &mut buttons {
        color.0 = hover_color(*i, base.0);
        if !presses.pressed(entity, *i) {
            continue;
        }
        match *action {
            BookAction::Open(to) => {
                if *page != to {
                    notes.page(&mut commands);
                    *page = to;
                }
            }
            BookAction::Run(course) => {
                if hero.single().is_err() || travel.target.is_some() {
                    for mut msg in &mut message {
                        msg.0 = "Land before starting a run.".into();
                    }
                } else if trials.start(course) {
                    notes.page(&mut commands);
                    next.set(GameState::Playing);
                }
            }
            BookAction::EndRun => {
                trials.stop();
                notes.page(&mut commands);
            }
            BookAction::Return(index) => {
                let result = hero
                    .single()
                    .map_err(|_| "Land before travelling.")
                    .and_then(|at| {
                        atlas::depart(index, at.translation, &book, &pack, &mut travel, &mut lock)
                    });
                match result {
                    Ok(()) => next.set(GameState::Playing),
                    Err(reason) => {
                        for mut msg in &mut message {
                            msg.0 = reason.into()
                        }
                    }
                }
            }
            BookAction::Choose(friend) => {
                if book.friends.choose(friend, &mut pack) {
                    notes.craft(&mut commands);
                }
            }
            BookAction::Skip => book.change_goal(),
            BookAction::Pointer => book.hide_pointer = !book.hide_pointer,
            BookAction::Scenery => book.classic_backdrop = !book.classic_backdrop,
            BookAction::Gentle => book.gentle = !book.gentle,
            BookAction::Pantry => book.keep_fruit = !book.keep_fruit,
            BookAction::Compact => book.compact = !book.compact,
            BookAction::Craft(item) => {
                let Ok(at) = hero.single() else {
                    return;
                };
                let wounded = crew
                    .iter()
                    .any(|(t, h)| nearby(at.translation, t.translation, h));
                if item == Recipe::Feast && !wounded {
                    for mut msg in &mut message {
                        msg.0 = "No wounded crew within eight tiles. Supplies kept.".into();
                    }
                    return;
                }
                if book.make(&mut pack, item, wounded).is_err() {
                    return;
                }
                notes.craft(&mut commands);
                if item == Recipe::Feast {
                    for (t, mut h) in &mut crew {
                        if nearby(at.translation, t.translation, &h) {
                            book.healed = book.healed.saturating_add(u64::from(h.max - h.current));
                            h.current = h.max;
                        }
                    }
                }
            }
        }
        // A single press can never buy both the old rank and the next rank.
        return;
    }
}
#[allow(clippy::type_complexity)]
pub(crate) fn handle_menu_buttons(
    mut buttons: Query<
        (
            Entity,
            &PickingInteraction,
            &mut BackgroundColor,
            Has<ResumeButton>,
            Has<SettingsButton>,
            Has<QuitButton>,
            Has<FerryButton>,
            Option<&Base>,
        ),
        (
            Changed<PickingInteraction>,
            With<Button>,
            Without<BookAction>,
        ),
    >,
    mut state: ResMut<NextState<GameState>>,
    mut exit: MessageWriter<AppExit>,
    mut presses: Local<PressTracker>,
) {
    for (e, i, mut color, resume, settings, quit, ferry, base) in &mut buttons {
        color.0 = hover_color(*i, base.map_or(OAK, |b| b.0));
        if !presses.pressed(e, *i) {
            continue;
        }
        if resume {
            state.set(GameState::Playing);
        }
        if settings {
            state.set(GameState::Settings);
        }
        if ferry {
            state.set(GameState::LowWaterFerry);
        }
        if quit {
            exit.write(AppExit::Success);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hovering_menu_backdrop_must_not_paint_it_opaque() {
        let mut app = App::new();
        app.insert_resource(NextState::<GameState>::default())
            .add_message::<AppExit>()
            .add_systems(Update, handle_menu_buttons);
        let color = Color::srgba(0.015, 0.02, 0.03, 0.45);
        let root = app
            .world_mut()
            .spawn((
                PauseMenuRoot,
                PickingInteraction::Hovered,
                BackgroundColor(color),
            ))
            .id();
        let button = app
            .world_mut()
            .spawn((
                Button,
                ResumeButton,
                PickingInteraction::Hovered,
                BackgroundColor(Color::BLACK),
            ))
            .id();
        app.update();
        assert_eq!(app.world().get::<BackgroundColor>(root).unwrap().0, color);
        assert_eq!(app.world().get::<BackgroundColor>(button).unwrap().0, HOVER);
    }
}
