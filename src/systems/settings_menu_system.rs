use crate::{components::settings_menu::*, resources::settings::GameSettings, states::GameState};
use bevy::ecs::system::ParamSet;
use bevy::{
    picking::{Pickable, hover::PickingInteraction},
    prelude::*,
    ui::RelativeCursorPosition,
    ui_widgets::Button,
    window::{PresentMode, PrimaryWindow},
};

/// Remembers each control's last interaction so a press counts only when the
/// pointer was already over it when the button went down (Hovered -> Pressed).
/// Dragging onto a control with the button held, or a control appearing under
/// a held click (switching tab or menu), goes None -> Pressed and is ignored.
#[derive(Default)]
pub struct PressTracker(std::collections::HashMap<Entity, PickingInteraction>);

impl PressTracker {
    /// Records `now` for `entity`; true for a genuine click on it.
    pub fn pressed(&mut self, entity: Entity, now: PickingInteraction) -> bool {
        if self.0.len() > 512 {
            self.0.clear();
        }
        let before = self.0.insert(entity, now);
        now == PickingInteraction::Pressed && before == Some(PickingInteraction::Hovered)
    }
}

pub fn menu_button(parent: &mut ChildSpawnerCommands, label: &str, marker: impl Bundle) {
    parent
        .spawn((
            marker,
            SettingsControl,
            Button,
            PickingInteraction::default(),
            Node {
                width: Val::Percent(100.),
                min_height: Val::Px(34.),
                padding: UiRect::all(Val::Px(7.)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgb(0.10, 0.16, 0.19)),
        ))
        .with_child((
            Pickable::IGNORE,
            ToggleButtonText,
            Text::new(label),
            TextFont {
                font_size: FontSize::Px(16.),
                ..default()
            },
        ));
}
fn volume(parent: &mut ChildSpawnerCommands, label: &str, value: f32, marker: impl Bundle) {
    parent
        .spawn((
            marker,
            Node {
                width: Val::Percent(100.),
                height: Val::Px(66.),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(10.),
                ..default()
            },
        ))
        .with_children(|p| {
            p.spawn((
                Pickable::IGNORE,
                VolumeSliderLabel,
                Text::new(format!("{label}: {:.0}%", value * 100.)),
                TextFont {
                    font_size: FontSize::Px(16.),
                    ..default()
                },
            ));
            p.spawn((
                VolumeSliderBar,
                PickingInteraction::default(),
                RelativeCursorPosition::default(),
                Node {
                    width: Val::Percent(100.),
                    height: Val::Px(16.),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.09, 0.11, 0.14)),
            ))
            .with_children(|p| {
                p.spawn((
                    Pickable::IGNORE,
                    Node {
                        width: Val::Percent(value * 100.),
                        height: Val::Percent(100.),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.22, 0.55, 0.61)),
                ));
                p.spawn((
                    Pickable::IGNORE,
                    VolumeSliderHandle,
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Percent(value * 100.),
                        width: Val::Px(5.),
                        height: Val::Percent(100.),
                        ..default()
                    },
                    BackgroundColor(Color::WHITE),
                ));
            });
        });
}
/// Apply one type family to the built-in settings pages and extension tabs.
/// Scope to this menu and leave explicit theme fonts and diagnostic labels alone.
pub(crate) fn style_settings_labels(
    skin: Res<super::ui::almanac::Skin>,
    parents: Query<&ChildOf>,
    roots: Query<(), With<SettingsMenuRoot>>,
    mut added: Query<(Entity, &mut TextFont), Added<Text>>,
) {
    for (entity, mut font) in &mut added {
        if font.font == TextFont::default().font
            && parents.iter_ancestors(entity).any(|p| roots.contains(p))
        {
            font.font = skin.bold.clone().into();
            if let FontSize::Px(size) = font.font_size
                && size < 15.
            {
                font.font_size = FontSize::Px(size + 1.);
            }
        }
    }
}

pub fn setup_settings_menu(
    mut commands: Commands,
    settings: Res<GameSettings>,
    skin: Res<super::ui::almanac::Skin>,
) {
    use super::ui::almanac::{HONEY, MINT, fabric, icon, label, rim};
    commands.insert_resource(SettingsNavigation::default());
    commands
        .spawn((
            SettingsMenuRoot,
            GlobalZIndex(200),
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.015, 0.02, 0.03, 0.65)),
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    width: Val::Percent(92.),
                    max_width: Val::Px(620.),
                    border: UiRect::all(px(3)),
                    max_height: Val::Percent(96.),
                    padding: UiRect::all(Val::Px(18.)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(10.),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.052, 0.092, 0.145, 0.975)),
                rim(MINT),
            ))
            .with_children(|p| {
                fabric(p, &skin);
                p.spawn(super::ui::almanac::row(11.)).with_children(|p| {
                    p.spawn(icon(&skin.journal, 31.));
                    p.spawn(label("SETTINGS", &skin.title, 17., HONEY));
                });
                p.spawn(Node {
                    width: Val::Percent(100.),
                    column_gap: Val::Px(5.),
                    ..default()
                })
                .with_children(|tabs| {
                    for (page, label) in [
                        (SettingsPage::General, "General"),
                        (SettingsPage::Graphics, "Graphics"),
                        (SettingsPage::GameModes, "Modes"),
                        (SettingsPage::Character, "Character"),
                        (SettingsPage::Theme, "Theme"),
                        (SettingsPage::Cooldowns, "Cooldowns"),
                    ] {
                        tabs.spawn(Node {
                            flex_grow: 1.,
                            flex_basis: Val::Px(0.),
                            ..default()
                        })
                        .with_children(|p| menu_button(p, label, SettingsTab(page)));
                    }
                });
                p.spawn((
                    SettingsPageRoot(SettingsPage::General),
                    Node {
                        width: Val::Percent(100.),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(8.),
                        ..default()
                    },
                ))
                .with_children(|p| {
                    menu_button(
                        p,
                        if settings.vsync_enabled {
                            "VSync: ON"
                        } else {
                            "VSync: OFF"
                        },
                        VsyncToggleButton,
                    );
                    menu_button(
                        p,
                        if settings.show_fps {
                            "FPS Counter: ON"
                        } else {
                            "FPS Counter: OFF"
                        },
                        FpsToggleButton,
                    );
                    menu_button(p, &fps_label(settings.fps_limit), FpsLimitButton);
                    volume(
                        p,
                        "Effects Volume",
                        settings.effects_volume,
                        EffectsVolumeSlider,
                    );
                    volume(p, "Music Volume", settings.music_volume, MusicVolumeSlider);
                    menu_button(
                        p,
                        if settings.dev_mode {
                            "Dev Mode: ON"
                        } else {
                            "Dev Mode: OFF"
                        },
                        DevModeToggleButton,
                    );
                });
                p.spawn((
                    SettingsPageRoot(SettingsPage::Graphics),
                    Node {
                        overflow: Overflow::scroll_y(),
                        min_height: Val::Px(0.),
                        align_content: AlignContent::FlexStart,
                        display: Display::None,
                        width: Val::Percent(100.),
                        flex_direction: FlexDirection::Row,
                        flex_wrap: FlexWrap::Wrap,
                        column_gap: Val::Px(6.),
                        row_gap: Val::Px(4.),
                        ..default()
                    },
                ));
                // Filled by `game_modes::fill_game_modes_page`.
                p.spawn((
                    SettingsPageRoot(SettingsPage::GameModes),
                    Node {
                        display: Display::None,
                        width: Val::Percent(100.),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(6.),
                        ..default()
                    },
                ));
                // Filled by `character_select::fill_character_page`.
                p.spawn((
                    SettingsPageRoot(SettingsPage::Character),
                    Node {
                        display: Display::None,
                        width: Val::Percent(100.),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(6.),
                        ..default()
                    },
                ));
                // Filled by `asset_packs::fill_theme_page`.
                p.spawn((
                    SettingsPageRoot(SettingsPage::Theme),
                    Node {
                        display: Display::None,
                        width: Val::Percent(100.),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(6.),
                        ..default()
                    },
                ));
                // Filled by `power_cooldowns::fill_cooldown_page`.
                p.spawn((
                    SettingsPageRoot(SettingsPage::Cooldowns),
                    Node {
                        display: Display::None,
                        width: Val::Percent(100.),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(6.),
                        ..default()
                    },
                ));
                menu_button(p, "Back to pause menu", BackToMenuButton);
            });
        });
}
fn fps_label(fps: u32) -> String {
    if fps == 0 {
        "FPS Limit: Unlimited".into()
    } else {
        format!("FPS Limit: {fps}")
    }
}
pub fn cleanup_settings_menu(mut commands: Commands, roots: Query<Entity, With<SettingsMenuRoot>>) {
    for e in &roots {
        commands.entity(e).despawn();
    }
}
pub fn handle_settings_buttons(
    buttons: Query<
        (
            Entity,
            &PickingInteraction,
            Option<&VsyncToggleButton>,
            Option<&FpsToggleButton>,
            Option<&FpsLimitButton>,
            Option<&DevModeToggleButton>,
            Option<&BackToMenuButton>,
            Option<&SettingsTab>,
        ),
        (Changed<PickingInteraction>, With<SettingsControl>),
    >,
    mut settings: ResMut<GameSettings>,
    mut nav: ResMut<SettingsNavigation>,
    mut state: ResMut<NextState<GameState>>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
    mut presses: Local<PressTracker>,
) {
    for (entity, i, vsync, fps, limit, dev, back, tab) in &buttons {
        if !presses.pressed(entity, *i) {
            continue;
        }
        if let Some(tab) = tab {
            nav.0 = tab.0;
        } else if back.is_some() {
            state.set(GameState::Paused);
        } else if vsync.is_some() {
            settings.vsync_enabled = !settings.vsync_enabled;
            for mut w in &mut windows {
                w.present_mode = if settings.vsync_enabled {
                    PresentMode::AutoVsync
                } else {
                    PresentMode::AutoNoVsync
                };
            }
        } else if fps.is_some() {
            settings.show_fps = !settings.show_fps;
        } else if limit.is_some() && !settings.vsync_enabled {
            settings.fps_limit = match settings.fps_limit {
                30 => 60,
                60 => 120,
                120 => 144,
                144 => 240,
                240 => 0,
                _ => 30,
            };
        } else if dev.is_some() {
            settings.dev_mode = !settings.dev_mode;
        }
    }
}
pub fn settings_layout_and_style(
    nav: Res<SettingsNavigation>,
    settings: Res<GameSettings>,
    mut pages: Query<(&SettingsPageRoot, &mut Node)>,
    mut buttons: Query<
        (
            &PickingInteraction,
            &mut BackgroundColor,
            &Children,
            Option<&SettingsTab>,
            Has<FpsLimitButton>,
            Has<VsyncToggleButton>,
            Has<FpsToggleButton>,
            Has<DevModeToggleButton>,
        ),
        With<SettingsControl>,
    >,
    mut texts: Query<&mut Text, With<ToggleButtonText>>,
) {
    for (page, mut node) in &mut pages {
        let display = if page.0 == nav.0 {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != display {
            node.display = display;
        }
    }
    for (interaction, mut color, children, tab, limit, vsync, fps, dev) in &mut buttons {
        let disabled = limit && settings.vsync_enabled;
        let next = if disabled {
            Color::srgb(0.08, 0.09, 0.10)
        } else if *interaction == PickingInteraction::Pressed {
            Color::srgb(0.20, 0.42, 0.46)
        } else if *interaction == PickingInteraction::Hovered {
            Color::srgb(0.16, 0.28, 0.31)
        } else if tab.is_some_and(|t| t.0 == nav.0) {
            super::ui::almanac::TEAL
        } else {
            Color::srgb(0.10, 0.16, 0.19)
        };
        if color.0 != next {
            color.0 = next;
        }
        let label = if vsync {
            Some(format!(
                "VSync: {}",
                if settings.vsync_enabled { "ON" } else { "OFF" }
            ))
        } else if fps {
            Some(format!(
                "FPS Counter: {}",
                if settings.show_fps { "ON" } else { "OFF" }
            ))
        } else if limit {
            Some(fps_label(settings.fps_limit))
        } else if dev {
            Some(format!(
                "Dev Mode: {}",
                if settings.dev_mode { "ON" } else { "OFF" }
            ))
        } else {
            None
        };
        if let Some(label) = label {
            for child in children {
                if let Ok(mut text) = texts.get_mut(*child) {
                    if **text != label {
                        **text = label.clone();
                    }
                }
            }
        }
    }
}

/// Handle volume slider interactions using RelativeCursorPosition
#[allow(clippy::too_many_arguments)] // Bevy system parameters
pub fn handle_volume_sliders(
    mut settings: ResMut<GameSettings>,
    container_query: Query<
        (
            &Children,
            Option<&EffectsVolumeSlider>,
            Option<&MusicVolumeSlider>,
        ),
        Or<(With<EffectsVolumeSlider>, With<MusicVolumeSlider>)>,
    >,
    slider_bar_query: Query<
        (
            Entity,
            &PickingInteraction,
            &RelativeCursorPosition,
            &Children,
        ),
        With<VolumeSliderBar>,
    >,
    mut label_query: Query<&mut Text, With<VolumeSliderLabel>>,
    mut param_set: ParamSet<(
        Query<
            &mut Node,
            (
                Without<VolumeSliderHandle>,
                Without<VolumeSliderBar>,
                Without<VolumeSliderLabel>,
            ),
        >,
        Query<
            &mut Node,
            (
                With<VolumeSliderHandle>,
                Without<VolumeSliderBar>,
                Without<VolumeSliderLabel>,
            ),
        >,
    )>,
    mouse_button: Res<ButtonInput<MouseButton>>,
    mut presses: Local<PressTracker>,
    mut active: Local<Option<Entity>>,
) {
    // A slider moves only while a drag that started on it is held, never when
    // a held button passes over it.
    for (bar, interaction, _, _) in &slider_bar_query {
        if presses.pressed(bar, *interaction) {
            *active = Some(bar);
        }
    }
    if !mouse_button.pressed(MouseButton::Left) {
        *active = None;
        return;
    }

    // Check each slider container
    for (container_children, effects_marker, music_marker) in container_query.iter() {
        // Find the slider bar child
        for child in container_children.iter() {
            if let Ok((bar, _, relative_cursor, bar_children)) = slider_bar_query.get(child) {
                // Only the slider this drag started on.
                if *active == Some(bar) {
                    // Get the normalized cursor position (relative to the bar)
                    if let Some(normalized_pos) = relative_cursor.normalized {
                        // RelativeCursorPosition uses range (-0.5, -0.5) to (0.5, 0.5)
                        // Convert to 0.0 to 1.0 range for volume
                        let volume = (normalized_pos.x + 0.5).clamp(0.0, 1.0);

                        // Update settings
                        if effects_marker.is_some() {
                            settings.set_effects_volume(volume);
                            info!("Effects volume: {}%", (volume * 100.0) as i32);
                        } else if music_marker.is_some() {
                            settings.set_music_volume(volume);
                            info!("Music volume: {}%", (volume * 100.0) as i32);
                        }

                        // Update label
                        for label_child in container_children.iter() {
                            if let Ok(mut text) = label_query.get_mut(label_child) {
                                let label = if effects_marker.is_some() {
                                    "Effects Volume"
                                } else {
                                    "Music Volume"
                                };
                                **text = format!("{}: {}%", label, (volume * 100.0) as i32);
                            }
                        }

                        // Update filled bar and handle
                        for bar_child in bar_children.iter() {
                            // Update filled portion width
                            if let Ok(mut filled_node) = param_set.p0().get_mut(bar_child) {
                                filled_node.width = Val::Percent(volume * 100.0);
                            }
                            // Update handle position
                            if let Ok(mut handle_node) = param_set.p1().get_mut(bar_child) {
                                handle_node.left = Val::Percent(volume * 100.0);
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn graphics_navigation_and_hover_reset_are_owned_by_settings() {
        let mut app = App::new();
        app.insert_resource(SettingsNavigation::default())
            .insert_resource(GameSettings::new())
            .add_systems(Update, settings_layout_and_style);
        let general = app
            .world_mut()
            .spawn((SettingsPageRoot(SettingsPage::General), Node::default()))
            .id();
        let graphics = app
            .world_mut()
            .spawn((SettingsPageRoot(SettingsPage::Graphics), Node::default()))
            .id();
        let button = app
            .world_mut()
            .spawn((
                SettingsControl,
                PickingInteraction::Hovered,
                BackgroundColor(Color::BLACK),
            ))
            .with_child((Text::new("Graphics control"), ToggleButtonText))
            .id();
        let other = app
            .world_mut()
            .spawn((
                Button,
                PickingInteraction::Hovered,
                BackgroundColor(Color::WHITE),
            ))
            .id();
        app.update();
        assert_eq!(
            app.world().get::<Node>(graphics).unwrap().display,
            Display::None
        );
        assert_eq!(
            app.world().get::<BackgroundColor>(other).unwrap().0,
            Color::WHITE
        );
        *app.world_mut()
            .get_mut::<PickingInteraction>(button)
            .unwrap() = PickingInteraction::None;
        app.world_mut().resource_mut::<SettingsNavigation>().0 = SettingsPage::Graphics;
        app.update();
        assert_eq!(
            app.world().get::<Node>(general).unwrap().display,
            Display::None
        );
        assert_eq!(
            app.world().get::<Node>(graphics).unwrap().display,
            Display::Flex
        );
        assert_eq!(
            app.world().get::<BackgroundColor>(button).unwrap().0,
            Color::srgb(0.10, 0.16, 0.19)
        );
    }
}
