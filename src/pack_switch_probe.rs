//! `--visual-smoke-test --pack-switch-test`: switches theme packs while the
//! game runs and checks that block textures and generated atlases change, then
//! switches back and checks they are restored. Needs at least two installed
//! packs. Saves `target/visual-pack-<step>.png`.
use crate::resources::asset_handles::{BlockAtlases, BlockTextures};
use crate::systems::asset_packs::{AssetPacks, SwitchPack};
use bevy::prelude::*;

/// Seconds to let the remaining reloads finish before a screenshot.
const SETTLE: f32 = 1.5;

#[derive(Resource)]
struct Probe {
    step: usize,
    since: f32,
    first: String,
    other: String,
    /// Pixels of the sampled images under the first pack.
    original: Vec<Vec<u8>>,
    face_files: [Handle<Image>; 2],
}

fn pixels(w: &World, handle: &Handle<Image>) -> Option<Vec<u8>> {
    w.resource::<Assets<Image>>()
        .get(handle)
        .and_then(|i| i.data.clone())
}

/// Sand and dirt textures, plus the oak log and pumpkin atlases built from textures.
fn samples(w: &mut World) -> Option<Vec<Vec<u8>>> {
    let t = w.get_resource::<BlockTextures>()?;
    let a = w.get_resource::<BlockAtlases>()?;
    let mut result: Vec<_> = [&t.sand, &t.dirt, &a.oak_log, &a.pumpkin]
        .into_iter()
        .map(|h| pixels(w, h))
        .collect::<Option<_>>()?;
    let material = w
        .query_filtered::<&MeshMaterial3d<StandardMaterial>, With<crate::components::hero::Hero>>()
        .single(w)
        .ok()?;
    let visible = w
        .resource::<Assets<StandardMaterial>>()
        .get(material)?
        .base_color_texture
        .as_ref()?;
    let source = crate::systems::ascii_mode::original_image(w, visible);
    let character = w
        .resource::<crate::systems::character_select::ChosenCharacter>()
        .character;
    let face = crate::systems::character_select::CHARACTERS[character].face;
    assert_eq!(
        source.path()?.path(),
        std::path::Path::new(face),
        "hero bypassed the selected theme"
    );
    result.push(pixels(w, source)?);
    result.push(pixels(w, visible)?);
    Some(result)
}

fn check_face(w: &mut World, pixels: &[Vec<u8>], index: usize) {
    crate::systems::asset_packs::verify_pack_scenery(w);
    let file = &w.resource::<Probe>().face_files[index];
    let expected = w
        .resource::<Assets<Image>>()
        .get(file)
        .expect("pack portrait file loaded");
    assert!(
        Some(pixels[4].as_slice()) == expected.data.as_deref(),
        "wrong pack supplied the hero"
    );
    let printed = crate::systems::ascii_mode::expected_portrait(w, expected);
    assert!(
        Some(pixels[5].as_slice()) == printed.data.as_deref(),
        "hero still displays the other theme's pixels"
    );
}

fn capture(w: &mut World, name: &str) {
    w.spawn(bevy::render::view::screenshot::Screenshot::primary_window())
        .observe(bevy::render::view::screenshot::save_to_disk(format!(
            "target/visual-pack-{name}.png"
        )));
}

fn advance(w: &mut World, now: f32) {
    let mut p = w.resource_mut::<Probe>();
    p.step += 1;
    p.since = now;
}

pub fn run(w: &mut World) {
    let now = w.resource::<Time<Real>>().elapsed_secs();
    assert!(now < 120.0, "Pack switch test timed out");
    if !w.contains_resource::<Probe>() {
        let blocks = w
            .query_filtered::<(), With<crate::components::block::Block>>()
            .iter(w)
            .count();
        let Some(original) = samples(w) else {
            return;
        };
        if now < 8.0 || blocks < 100 {
            return;
        }
        let packs = w.resource::<AssetPacks>();
        let first = packs.active.clone();
        let preferred = if first == "moonlit-cemetery" {
            "minecraft"
        } else {
            "moonlit-cemetery"
        };
        let other = packs
            .installed
            .iter()
            .find(|p| p.id == preferred)
            .or_else(|| packs.installed.iter().find(|p| p.id != first))
            .expect("pack switch test needs two installed packs")
            .id
            .clone();
        let character = w
            .resource::<crate::systems::character_select::ChosenCharacter>()
            .character;
        let face = crate::systems::character_select::CHARACTERS[character].face;
        let face_files = [&first, &other].map(|id| {
            w.resource::<AssetServer>()
                .load(format!("packs/{id}/{face}"))
        });
        eprintln!("[PACKS] start on {first}, switching to {other}");
        w.insert_resource(Probe {
            step: 0,
            since: now,
            first,
            other,
            original,
            face_files,
        });
        capture(w, "before");
        return;
    }
    let Some(now_pixels) = samples(w) else {
        return;
    };
    let p = w.resource::<Probe>();
    let (step, since) = (p.step, p.since);
    let all_changed = now_pixels.iter().zip(&p.original).all(|(a, b)| a != b);
    let all_restored = now_pixels == p.original;
    match step {
        0 if now - since > 1.0 => {
            let other = p.other.clone();
            check_face(w, &now_pixels, 0);
            w.write_message(SwitchPack(other));
            advance(w, now);
        }
        1 if all_changed => {
            assert_eq!(w.resource::<AssetPacks>().active, p.other);
            eprintln!(
                "[PACKS] switched to {} in {:.1}s: textures and atlases changed",
                p.other,
                now - since
            );
            advance(w, now);
        }
        1 => assert!(
            now - since < 20.0,
            "Textures did not all change after switching"
        ),
        2 if now - since > SETTLE => {
            check_face(w, &now_pixels, 1);
            capture(w, "switched");
            advance(w, now);
        }
        3 if now - since > 1.0 => {
            let first = p.first.clone();
            w.write_message(SwitchPack(first));
            advance(w, now);
        }
        4 if all_restored => {
            eprintln!(
                "[PACKS] back on {} in {:.1}s: textures and atlases restored",
                p.first,
                now - since
            );
            advance(w, now);
        }
        4 => assert!(
            now - since < 20.0,
            "Textures did not return after switching back"
        ),
        5 if now - since > SETTLE => {
            check_face(w, &now_pixels, 0);
            capture(w, "restored");
            advance(w, now);
        }
        6 if now - since > 1.0 => {
            eprintln!("[PACKS] live pack switching passed");
            w.write_message(AppExit::Success);
        }
        _ => {}
    }
}

#[derive(Resource)]
struct UiProbe {
    step: usize,
    since: f32,
    other: String,
    /// A real click hovers the button for a frame before pressing it.
    hovered: bool,
}

/// `--visual-smoke-test --theme-ui-test`: opens Settings > Theme, saves
/// `target/visual-pack-theme-page.png`, presses the other pack's button like a
/// player would and checks the pack switched.
pub fn run_ui(w: &mut World) {
    use crate::components::settings_menu::{SettingsNavigation, SettingsPage};
    use crate::systems::asset_packs::PackButton;
    use bevy::picking::hover::PickingInteraction;
    let now = w.resource::<Time<Real>>().elapsed_secs();
    assert!(now < 90.0, "Theme UI test timed out");
    if !w.contains_resource::<UiProbe>() {
        if now < 8.0 {
            return;
        }
        let packs = w.resource::<AssetPacks>();
        let other = packs
            .installed
            .iter()
            .map(|p| p.id.clone())
            .find(|id| *id != packs.active)
            .expect("theme UI test needs two installed packs");
        w.resource_mut::<NextState<crate::states::GameState>>()
            .set(crate::states::GameState::Settings);
        w.insert_resource(UiProbe {
            step: 0,
            since: now,
            other,
            hovered: false,
        });
        return;
    }
    let (step, since, other) = {
        let p = w.resource::<UiProbe>();
        (p.step, p.since, p.other.clone())
    };
    let next = |w: &mut World| {
        let mut p = w.resource_mut::<UiProbe>();
        p.step += 1;
        p.since = now;
    };
    match step {
        0 if now - since > 1.0 => {
            if let Some(mut nav) = w.get_resource_mut::<SettingsNavigation>() {
                nav.0 = SettingsPage::Theme;
            }
            next(w);
        }
        1 if now - since > 1.5 => {
            let buttons: Vec<String> = w
                .query::<&PackButton>()
                .iter(w)
                .map(|b| b.0.clone())
                .collect();
            eprintln!("[THEME UI] pack buttons on the Theme page: {buttons:?}");
            assert!(
                buttons.len() >= 2,
                "Theme page shows {} pack buttons",
                buttons.len()
            );
            capture(w, "theme-page");
            next(w);
        }
        2 if now - since > 1.0 => {
            let target = w
                .query::<(Entity, &PackButton)>()
                .iter(w)
                .find(|(_, b)| b.0 == other)
                .map(|(e, _)| e)
                .expect("button for the other pack");
            if w.resource::<UiProbe>().hovered {
                w.entity_mut(target).insert(PickingInteraction::Pressed);
                next(w);
            } else {
                w.entity_mut(target).insert(PickingInteraction::Hovered);
                w.resource_mut::<UiProbe>().hovered = true;
            }
        }
        3 if w.resource::<AssetPacks>().active == other => {
            eprintln!("[THEME UI] button press switched to {other}");
            next(w);
        }
        3 => assert!(
            now - since < 10.0,
            "Pressing the pack button did not switch"
        ),
        4 if now - since > 2.0 => {
            capture(w, "theme-switched");
            next(w);
        }
        5 if now - since > 1.0 => {
            eprintln!("[THEME UI] passed");
            w.write_message(AppExit::Success);
        }
        _ => {}
    }
}

#[derive(Resource, Clone, Copy)]
struct DragProbe {
    step: usize,
    since: f32,
}

/// `--visual-smoke-test --settings-drag-test`: opens Settings > Graphics and
/// checks that a held click landing on graphics controls (as when switching
/// tab) changes nothing, while real clicks and slider drags still work.
pub fn run_drag(w: &mut World) {
    use crate::components::settings_menu::{SettingsNavigation, SettingsPage};
    let now = w.resource::<Time<Real>>().elapsed_secs();
    assert!(now < 60.0, "Settings drag test timed out");
    if !w.contains_resource::<DragProbe>() {
        if now < 8.0 {
            return;
        }
        w.resource_mut::<NextState<crate::states::GameState>>()
            .set(crate::states::GameState::Settings);
        w.insert_resource(DragProbe {
            step: 0,
            since: now,
        });
        return;
    }
    let DragProbe { step, since } = *w.resource::<DragProbe>();
    match step {
        0 if now - since > 1.0 => {
            w.resource_mut::<SettingsNavigation>().0 = SettingsPage::Graphics;
            w.resource_mut::<DragProbe>().step = 1;
            w.resource_mut::<DragProbe>().since = now;
        }
        1 if now - since > 1.5 => {
            crate::systems::graphics::verify_held_press_is_ignored(w);
            eprintln!(
                "[SETTINGS DRAG] held press on graphics controls changed nothing; real click works"
            );
            crate::systems::graphics::verify_quality_slider(w);
            eprintln!(
                "[SETTINGS DRAG] quality slider: held drag ignored, real drags apply on release"
            );
            capture(w, "settings-drag");
            w.resource_mut::<DragProbe>().step = 2;
            w.resource_mut::<DragProbe>().since = now;
        }
        2 if now - since > 1.0 => {
            eprintln!("[SETTINGS DRAG] passed");
            w.write_message(AppExit::Success);
        }
        _ => {}
    }
}
