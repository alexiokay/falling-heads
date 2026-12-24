//! Run with --ui-smoke-test --field-review. Hidden window, no listener, no user writes.
use super::{Probe, hover, key, move_pointer, state};
use crate::systems::progression::expedition::lanterns::{Course, Lanterns};
use crate::{
    components::{
        pause_menu::SettingsButton,
        settings_menu::{BackToMenuButton, SettingsPage, SettingsTab},
    },
    resources::command_queue::PowerCommandType as Power,
    states::GameState,
    systems::{
        pause_menu_system::{BookAction, Page},
        power_cooldowns::{PowerCooldowns, PowerReadyAt},
        progression::expedition::{Book, Dive, Recipe},
        ui::commands_panel::Action,
    },
};
use crate::{
    resources::inventory::Inventory,
    systems::progression::expedition::friends::{Companion, Friend},
};
use bevy::{
    picking::pointer::{PointerAction, PointerButton, PointerId, PointerInput},
    prelude::*,
    render::view::screenshot::{Screenshot, save_to_disk},
};

fn capture(w: &mut World, name: &str) {
    w.spawn(Screenshot::primary_window())
        .observe(save_to_disk(format!("target/expedition/shots/{name}.png")));
}
fn point<T: Component>(w: &mut World, test: impl Fn(&T) -> bool) {
    let (marker, at, node) = w
        .query::<(&T, &UiGlobalTransform, &ComputedNode)>()
        .iter(w)
        .find(|(t, _, _)| test(*t))
        .expect("missing control");
    let _ = marker;
    assert!(node.size().min_element() > 1., "hidden control");
    let position = at.translation * node.inverse_scale_factor();
    let window = w.query::<&Window>().single(w).unwrap();
    assert!(
        position.min_element() >= 0. && position.x < window.width() && position.y < window.height(),
        "offscreen {position:?}"
    );
    move_pointer(w, position);
}
fn click(w: &mut World, down: bool) {
    let location = w.resource::<Probe>().location.clone().unwrap();
    let action = if down {
        PointerAction::Press(PointerButton::Primary)
    } else {
        PointerAction::Release(PointerButton::Primary)
    };
    w.write_message(PointerInput::new(PointerId::Mouse, location, action));
}
fn size(w: &mut World, x: f32, y: f32) {
    w.query::<&mut Window>()
        .single_mut(w)
        .unwrap()
        .resolution
        .set(x, y);
}
pub(super) fn review(w: &mut World) {
    let elapsed = w.resource::<Time<Real>>().elapsed_secs_f64();
    let step = w.resource::<Probe>().step;
    assert!(elapsed < 125., "Field review stalled at {step}");
    let wait = match step {
        0 => 0.60,
        1 => 2.1,
        2 => 0.55,
        3 => 0.07,
        4 => 0.035,
        5 => 1.55,
        9 | 10 | 12 | 13 | 18 | 19 | 22 | 23 | 26 | 27 | 29 | 30 | 32 | 33 | 35 | 36 => 0.12,
        41 => 1.1,
        42 => 1.5,
        43 => 1.,
        44 => 1.,
        45 => 1.,
        47 | 48 => 0.8,
        51 | 52 => 0.12,
        53 => 0.35,
        54 => 1.1,
        58 | 59 | 65 | 66 | 70 | 71 => 0.12,
        60 => 0.8,
        61 => 2.45,
        73 => 1.1,
        _ => 0.36,
    };
    if elapsed - w.resource::<Probe>().since < wait {
        return;
    }
    if step == 0 {
        let cover = w
            .get_resource::<crate::systems::ui::loading_screen::LoadingActive>()
            .expect("Loading cover disappeared before it could be reviewed");
        if !cover.ready_at.is_some_and(|at| elapsed - at as f64 >= 0.18) {
            return;
        }
    }
    if step == 1 && w.contains_resource::<crate::systems::ui::loading_screen::LoadingActive>() {
        return;
    }
    eprintln!("FIELD REVIEW {step}   {elapsed:.2}s");
    match step {
        0 => capture(w, "00-cover"),
        1 => {
            state(w, GameState::Playing);
            capture(w, "01-trail");
            assert!(w.resource::<Book>().seals > 0);
        }
        2 => key(w, KeyCode::ShiftLeft),
        3 => capture(w, "02-dive"),
        4 => capture(w, "03-impact"),
        5 => {
            assert!(w.resource::<Book>().dives > 0, "Dive reached no floor");
            assert!(w.resource::<Dive>().remaining > 0.);
            capture(w, "04-recovery");
        }
        6 => {
            key(w, KeyCode::KeyH);
            let mut note = w.resource_mut::<crate::systems::progression::expedition::Toast>();
            note.message = "Task complete   +60 XP    +1 seal    +1 fruit".into();
            note.remaining = 3.;
            w.resource_mut::<PowerCooldowns>().set(Power::Box, 10);
        }
        7 => {
            let item = w
                .query_filtered::<&ComputedNode, With<crate::plugins::ui_plugin::RewardLabel>>()
                .single(w)
                .unwrap();
            let size = item.size() * item.inverse_scale_factor();
            assert!(
                size.x >= 180. && size.y >= 12. && size.y <= 78.,
                "Power panel collapsed the task notice: {size:?}"
            );
            capture(w, "05-powers");
        }
        8 => point(w, |a: &Action| matches!(a, Action::Page(1))),
        9 | 12 | 18 | 22 | 26 | 29 | 32 | 35 => click(w, true),
        10 | 13 | 19 | 23 | 27 | 30 | 33 | 36 => click(w, false),
        11 => point(w, |a: &Action| matches!(a, Action::Send(Power::Box))),
        14 => {
            let remaining = w.resource::<PowerReadyAt>().remaining(
                w.resource::<PowerCooldowns>(),
                Power::Box,
                w.resource::<Time>().elapsed_secs(),
            );
            assert!(remaining > 0., "Supply drop did not reach gameplay");
            move_pointer(w, Vec2::new(25., 422.));
            capture(w, "06-supplies");
        }
        15 => {
            key(w, KeyCode::KeyH);
            key(w, KeyCode::KeyB);
        }
        16 => {
            state(w, GameState::Paused);
            assert_eq!(*w.resource::<Page>(), Page::Workshop);
            capture(w, "07-workshop");
        }
        17 => point(w, |a: &BookAction| *a == BookAction::Craft(Recipe::Bit)),
        20 => {
            assert_eq!(w.resource::<Book>().gear, [1, 0, 0]);
            capture(w, "08-equipped");
        }
        21 => point(w, |a: &BookAction| *a == BookAction::Open(Page::Atlas)),
        24 => {
            assert_eq!(*w.resource::<Page>(), Page::Atlas);
            capture(w, "09-atlas");
        }
        25 => point(w, |a: &BookAction| *a == BookAction::Open(Page::Guide)),
        28 => {
            assert_eq!(*w.resource::<Page>(), Page::Guide);
            capture(w, "10-guide");
            point(w, |a: &BookAction| *a == BookAction::Open(Page::Camp));
        }
        31 => {
            capture(w, "11-camp");
            hover::<SettingsButton>(w);
        }
        34 => {
            state(w, GameState::Settings);
            capture(w, "12-settings");
            point(w, |tab: &SettingsTab| tab.0 == SettingsPage::Character);
        }
        37 => {
            capture(w, "13-character");
            hover::<BackToMenuButton>(w);
        }
        38 => {
            key(w, KeyCode::Escape);
            size(w, 1280., 720.);
        }
        39 => {
            state(w, GameState::Paused);
            capture(w, "14-wide-camp");
            key(w, KeyCode::Escape);
        }
        40 => {
            state(w, GameState::Playing);
            key(w, KeyCode::F2);
        }
        41 => {
            assert!(w.resource::<Book>().compact);
            capture(w, "15-wide-flight");
        }
        42 => {
            key(w, KeyCode::F2);
            size(w, 480., 854.);
            w.resource_mut::<crate::resources::graphics_settings::GraphicsSettings>()
                .ascii_mode = true;
        }
        43 => capture(w, "16-small-ascii"),
        44 => {
            key(w, KeyCode::KeyB);
        }
        45 => capture(w, "17-small-workshop"),
        46 => {
            key(w, KeyCode::KeyB);
        }
        47 => {
            state(w, GameState::Playing);
            size(w, 720., 1280.);
            w.resource_mut::<crate::resources::graphics_settings::GraphicsSettings>()
                .ascii_mode = false;
            w.resource_mut::<crate::systems::world_portals::TravelLock>()
                .remaining = 0.;
            // Fixture: previously visited regions on a disposable profile.
            w.resource_mut::<Book>().visited = 0b1000_1111;
            w.resource_mut::<crate::resources::inventory::Inventory>()
                .coal = 10;
        }
        48 => key(w, KeyCode::KeyJ),
        49 => {
            state(w, GameState::Paused);
            assert_eq!(*w.resource::<Page>(), Page::Atlas);
            capture(w, "18-route");
        }
        50 => point(w, |a: &BookAction| *a == BookAction::Return(1)),
        51 => click(w, true),
        52 => click(w, false),
        53 => {
            state(w, GameState::Playing);
            capture(w, "19-gate");
        }
        54 => {
            let trip = w.resource::<crate::systems::biome_teleport::BiomeTeleport>();
            if trip.target.is_some() && elapsed - w.resource::<Probe>().since < 8. {
                return;
            }
            assert!(trip.target.is_none() && trip.atlas_ticket.is_none());
            let pos = w
                .query_filtered::<&Transform, With<crate::components::hero::Hero>>()
                .single(w)
                .unwrap()
                .translation;
            assert_eq!(
                crate::utils::biome_utils::determine_biome_at_position(pos.x, pos.y),
                crate::components::block::BiomeType::Forest
            );
            capture(w, "20-forest");
        }
        55 => key(w, KeyCode::KeyL),
        56 => {
            state(w, GameState::Paused);
            assert_eq!(*w.resource::<Page>(), Page::Lanterns);
            capture(w, "21-lanterns");
        }
        57 => point(w, |a: &BookAction| *a == BookAction::Run(Course::Tempest)),
        58 | 65 => click(w, true),
        59 | 66 => click(w, false),
        60 => {
            state(w, GameState::Playing);
            let run = w
                .resource::<Lanterns>()
                .active
                .as_ref()
                .expect("Run did not start");
            assert_eq!(run.course, Course::Tempest);
            capture(w, "22-countdown");
        }
        61 => {
            let run = w.resource::<Lanterns>().active.as_ref().unwrap();
            if run.time < 0. {
                return;
            }
            capture(w, "23-flight");
            key(w, KeyCode::KeyD);
        }
        62 => {
            w.resource_mut::<ButtonInput<KeyCode>>()
                .reset(KeyCode::KeyD);
            key(w, KeyCode::KeyL);
        }
        63 => {
            state(w, GameState::Paused);
            capture(w, "24-rest");
            let t = w.resource::<Lanterns>().active.as_ref().unwrap().time;
            w.resource_mut::<Probe>().paused_at = t;
        }
        64 => {
            let run = w.resource::<Lanterns>().active.as_ref().unwrap();
            assert_eq!(
                run.time,
                w.resource::<Probe>().paused_at,
                "Timer advanced while paused"
            );
            point(w, |a: &BookAction| *a == BookAction::EndRun);
        }
        67 => {
            assert!(
                w.resource::<Lanterns>().active.is_none(),
                "End run button ignored"
            );
            let mut pack = w.resource_mut::<Inventory>();
            pack.emerald = 2;
            pack.diamond = 1;
            pack.redstone = 2;
            pack.netherite = 0;
            key(w, KeyCode::KeyK);
        }
        68 => {
            state(w, GameState::Paused);
            assert_eq!(*w.resource::<Page>(), Page::Friends);
            capture(w, "25-friends");
        }
        69 => point(w, |a: &BookAction| *a == BookAction::Choose(Friend::Clover)),
        70 => click(w, true),
        71 => click(w, false),
        72 => {
            assert_eq!(w.resource::<Book>().friends.active, Some(Friend::Clover));
            assert_eq!(w.resource::<Inventory>().emerald, 1);
            capture(w, "26-joined");
            key(w, KeyCode::KeyK);
        }
        73 => {
            state(w, GameState::Playing);
            let visible = w
                .query_filtered::<&Visibility, With<Companion>>()
                .single(w)
                .unwrap();
            assert_eq!(*visible, Visibility::Visible);
            capture(w, "27-clover");
        }
        74 => {
            eprintln!(
                "FIELD REVIEW PASSED: dive, power queue, cooldown, crafting, atlas travel, compact HUD, lanterns, companion, 3 aspect sizes."
            );
            w.write_message(AppExit::Success);
        }
        _ => return,
    }
    let mut p = w.resource_mut::<Probe>();
    p.step += 1;
    p.since = elapsed;
}
