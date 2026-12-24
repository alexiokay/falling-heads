use super::almanac::*;
use crate::components::experience::{LevelText, XpBar, XpBarProgress};
use bevy::prelude::*;

pub(crate) fn draw(p: &mut ChildSpawnerCommands, skin: &Skin) {
    p.spawn((
        XpBar,
        Node {
            width: percent(100),
            ..row(12.)
        },
    ))
    .with_children(|p| {
        p.spawn((LevelText, label("", &skin.bold, 16., MINT)));
        p.spawn((
            Node {
                height: px(9),
                flex_grow: 1.,
                ..default()
            },
            BackgroundColor(OAK),
        ))
        .with_child((
            XpBarProgress,
            Node {
                width: percent(0),
                height: percent(100),
                ..default()
            },
            BackgroundColor(MINT),
        ));
    });
}
