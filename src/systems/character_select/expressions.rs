//! Brief, hand-drawn accents for the Field Notes crew. The normal face is
//! retained so a pack switch or a return to the ASCII renderer can restore it.
use super::{CHARACTERS, ChosenCharacter, Hero};
use crate::{
    resources::graphics_settings::GraphicsSettings,
    systems::{
        asset_packs::{AssetPacks, FIELD_NOTES},
        progression::expedition::{Book, Dive},
    },
};
use bevy::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Mood {
    Calm,
    Blink,
    Focus,
    Grin,
}

#[derive(Default)]
struct Expression {
    prev: Option<u32>,
    celebration: f32,
    elapsed: f32,
}
impl Expression {
    fn advance(&mut self, dt: f32, wins: u32, diving: bool) -> Mood {
        self.elapsed = (self.elapsed + dt) % 8.25;
        self.celebration = (self.celebration - dt).max(0.);
        if self.prev.replace(wins).is_some_and(|last| last < wins) {
            self.celebration = 0.88;
        }
        if diving {
            Mood::Focus
        } else if self.celebration > 0. {
            Mood::Grin
        } else if (3.64..3.76).contains(&self.elapsed) || (7.82..7.94).contains(&self.elapsed) {
            Mood::Blink
        } else {
            Mood::Calm
        }
    }
}

struct Frames {
    id: usize,
    images: [Handle<Image>; 4],
}
#[derive(Default)]
pub(super) struct Rig {
    current: Option<Frames>,
    expression: Expression,
}

#[allow(clippy::too_many_arguments)]
pub(super) fn pose(
    mut rig: Local<Rig>,
    chosen: Res<ChosenCharacter>,
    packs: Option<Res<AssetPacks>>,
    graphics: Option<Res<GraphicsSettings>>,
    book: Option<Res<Book>>,
    dive: Option<Res<Dive>>,
    time: Res<Time<Virtual>>,
    hero: Query<&MeshMaterial3d<StandardMaterial>, With<Hero>>,
    server: Res<AssetServer>,
    images: Res<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let Some(book) = book else { return };
    let active = packs.is_some_and(|p| p.active == FIELD_NOTES)
        && !graphics.is_some_and(|g| g.ascii_mode || g.ray_tracing)
        && !book.gentle;
    if !active && rig.current.is_none() {
        return;
    }
    let Ok(handle) = hero.single() else { return };
    let Some(mat) = materials.get(handle.id()) else {
        return;
    };
    if !active {
        if let Some(frames) = rig.current.take()
            && let Some(base) = mat.base_color_texture.as_ref()
            && frames.images[1..].contains(base)
            && let Some(mut out) = materials.get_mut(handle.id())
        {
            out.base_color_texture = Some(server.load(CHARACTERS[chosen.character].face));
        }
        rig.expression = Expression::default();
        return;
    }
    let id = chosen.character;
    if rig.current.as_ref().is_none_or(|f| f.id != id) {
        let c = &CHARACTERS[id];
        let expression = |key: &str| server.load(format!("poses/{}-{key}.png", c.id));
        rig.current = Some(Frames {
            id,
            images: [
                server.load(c.face),
                expression("blink"),
                expression("focus"),
                expression("happy"),
            ],
        });
    }
    let mood = rig.expression.advance(
        time.delta_secs(),
        book.completed
            .saturating_add(book.clears[0])
            .saturating_add(book.clears[1]),
        dive.is_some_and(|d| d.active > 0.),
    );
    let frames = &rig.current.as_ref().unwrap().images;
    let desired = &frames[mood as usize];
    let texture = if images.contains(desired.id()) {
        desired
    } else {
        &frames[0]
    };
    // Do not touch the material on steady frames. This avoids generating
    // asset-changed events and re-uploading a texture every frame.
    if mat.base_color_texture.as_ref() != Some(texture)
        && let Some(mut out) = materials.get_mut(handle.id())
    {
        out.base_color_texture = Some(texture.clone());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn loaded_progress_does_not_trigger_a_celebration() {
        let mut state = Expression::default();
        assert_eq!(state.advance(0., 15, false), Mood::Calm);
        assert_eq!(state.advance(3.65, 15, false), Mood::Blink);
        assert_eq!(state.advance(0., 15, false), Mood::Blink);
        assert_eq!(state.advance(0.13, 15, false), Mood::Calm);
    }
    #[test]
    fn dive_overrides_reward_then_returns_to_normal() {
        let mut state = Expression::default();
        state.advance(0.1, 0, false);
        assert_eq!(state.advance(0.1, 1, true), Mood::Focus);
        assert_eq!(state.advance(0.1, 1, false), Mood::Grin);
        assert_eq!(state.advance(1., 1, false), Mood::Calm);
    }
}
