//! Shared palette and pixel art for the field book and in-game instruments.
use crate::states::GameState;
use bevy::{
    image::{ImageLoaderSettings, ImageSampler},
    prelude::*,
    window::PrimaryWindow,
};
pub(crate) const PAPER: Color = Color::srgb(1., 0.963, 0.835);
pub(crate) const MINT: Color = Color::srgb(0.50, 0.955, 0.795);
pub(crate) const HONEY: Color = Color::srgb(1., 0.798, 0.37);
pub(crate) const CORAL: Color = Color::srgb(1., 0.60, 0.51);
pub(crate) const HAZE: Color = Color::srgb(0.71, 0.817, 0.854);
pub(crate) const INK: Color = Color::srgb(0.049, 0.092, 0.144);
pub(crate) const SHEET: Color = Color::srgba(0.047, 0.084, 0.133, 0.92);
pub(crate) const TEAL: Color = Color::srgb(0.088, 0.34, 0.335);
pub(crate) const OAK: Color = Color::srgb(0.12, 0.205, 0.265);
pub(crate) const RIM: Color = Color::srgb(0.23, 0.37, 0.413);
pub(crate) const HOVER: Color = Color::srgb(0.195, 0.426, 0.465);

#[derive(Resource)]
pub(crate) struct Skin {
    pub title: Handle<Font>,
    pub bold: Handle<Font>,
    pub body: Handle<Font>,
    pub prints: [Handle<Image>; 8],
    pub valley: Handle<Image>,
    pub beacons: [Handle<Image>; 8],
    pub friends: [[Handle<Image>; 4]; 4],
    pub tools: [Handle<Image>; 5],
    pub seal: Handle<Image>,
    pub journal: Handle<Image>,
    pub chat: Handle<Image>,
    pub dive: Handle<Image>,
    pub apple: Handle<Image>,
    pub star: Handle<Image>,
    linen: Handle<Image>,
}
impl FromWorld for Skin {
    fn from_world(world: &mut World) -> Self {
        let server = world.resource::<AssetServer>();
        let image = |name: &str| {
            server
                .load_builder()
                .with_settings(|s: &mut ImageLoaderSettings| s.sampler = ImageSampler::nearest())
                .load(format!("almanac/{name}.png"))
        };
        Self {
            title: server.load("fonts/PressStart2P-Regular.ttf"),
            bold: server.load("almanac/fonts/FiraSans-Bold.ttf"),
            body: server.load("almanac/fonts/FiraSans-Regular.ttf"),
            prints: crate::systems::progression::expedition::REGIONS
                .map(|(_, name, _)| image(&name.to_lowercase())),
            tools: ["bit", "magnet", "spring", "basket", "feast"].map(image),
            valley: image("lantern-valley"),
            friends: std::array::from_fn(|i| {
                std::array::from_fn(|f| image(&format!("friend-{i}-{f}")))
            }),
            beacons: std::array::from_fn(|i| image(&format!("beacon-{i}"))),
            seal: image("seal"),
            journal: image("journal"),
            chat: image("chat"),
            dive: image("dive"),
            apple: image("apple"),
            star: image("star"),
            linen: image("linen"),
        }
    }
}
pub(crate) fn label(
    value: impl Into<String>,
    font: &Handle<Font>,
    size: f32,
    tint: Color,
) -> impl Bundle {
    (
        Text::new(value),
        TextColor(tint),
        TextFont {
            font: font.clone().into(),
            font_size: FontSize::Px(size),
            ..default()
        },
        Pickable::IGNORE,
    )
}
pub(crate) fn picture(image: &Handle<Image>, width: f32, height: f32) -> impl Bundle {
    (
        ImageNode::new(image.clone()),
        Node {
            width: px(width),
            height: px(height),
            flex_shrink: 0.,
            ..default()
        },
        Pickable::IGNORE,
    )
}
pub(crate) fn icon(image: &Handle<Image>, size: f32) -> impl Bundle {
    picture(image, size, size)
}
pub(crate) fn row(gap: f32) -> Node {
    Node {
        align_items: AlignItems::Center,
        column_gap: px(gap),
        ..default()
    }
}
pub(crate) fn col(gap: f32) -> Node {
    Node {
        flex_direction: FlexDirection::Column,
        row_gap: px(gap),
        ..default()
    }
}
pub(crate) fn rim(lip: Color) -> BorderColor {
    BorderColor {
        top: lip,
        left: RIM,
        right: INK,
        bottom: Color::srgb(0.02, 0.048, 0.085),
    }
}
pub(crate) fn fabric(p: &mut ChildSpawnerCommands, skin: &Skin) {
    p.spawn((
        ImageNode::new(skin.linen.clone()),
        Node {
            width: percent(100),
            height: percent(100),
            position_type: PositionType::Absolute,
            top: px(0),
            left: px(0),
            ..default()
        },
        Pickable::IGNORE,
    ));
}
pub(crate) fn short(amount: u64) -> String {
    match amount {
        0..10000 => amount.to_string(),
        10000..1000000 => format!("{}k", amount / 1000),
        1000000..1000000000 => format!("{}M", amount / 1000000),
        _ => format!("{}B", (amount / 1000000000).min(999)),
    }
}
// Keep the width of stream captures predictable and quantize text sizes.
// An unconstrained floating scale on resize would allocate a font atlas per step.
pub(crate) fn fit(
    windows: Query<&Window, With<PrimaryWindow>>,
    state: Res<State<GameState>>,
    mut scale: ResMut<UiScale>,
) {
    let Ok(window) = windows.single() else { return };
    let height = match state.get() {
        GameState::Settings => 1020.,
        GameState::Paused => 900.,
        _ => 660.,
    };
    let value = ((window.width() / 654.)
        .min(window.height() / height)
        .clamp(0.25, 1.)
        * 32.)
        .floor()
        / 32.;
    if (scale.0 - value).abs() > 0.0001 {
        scale.0 = value;
    }
}
#[cfg(test)]
mod tests {
    #[test]
    fn large_totals_fit() {
        assert_eq!(super::short(935), "935");
        assert_eq!(super::short(1_345_900), "1M");
        assert_eq!(super::short(4_000_000_000), "4B");
    }
}
