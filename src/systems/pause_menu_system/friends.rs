use super::*;
use crate::systems::progression::expedition::friends::FRIENDS;

pub(super) fn draw(p: &mut ChildSpawnerCommands, skin: &Skin, book: &Book, pack: &Inventory) {
    let count = book.friends.invited.iter().filter(|v| **v).count();
    section(
        p,
        skin,
        "Travel friends",
        &format!("K    /    {count} of 4 invited"),
    );
    for friend in FRIENDS {
        let i = friend.index();
        let invited = book.friends.invited[i];
        let active = book.friends.active == Some(friend);
        let (ore, price) = friend.price();
        let stock = friend.supply(pack);
        let enough = stock >= price;
        p.spawn((
            Node {
                width: percent(100),
                padding: UiRect::axes(px(10), px(9)),
                border: UiRect::top(px(2)),
                ..row(10.)
            },
            BackgroundColor(INK),
            rim(if active { MINT } else { OAK }),
        ))
        .with_children(|row| {
            row.spawn(icon(&skin.friends[i][0], 56.));
            row.spawn(Node {
                width: px(292),
                ..col(3.)
            })
            .with_children(|p| {
                p.spawn(label(
                    friend.name(),
                    &skin.bold,
                    19.,
                    if active { MINT } else { HONEY },
                ));
                p.spawn(label(
                    book.friends.description(friend),
                    &skin.body,
                    16.,
                    PAPER,
                ));
                let note = if active {
                    "Travelling with you".into()
                } else if invited {
                    "At camp   /   free to switch".into()
                } else {
                    format!("Your {ore}    {} / {price}", short(stock.into()))
                };
                p.spawn(label(
                    note,
                    &skin.body,
                    14.,
                    if active || enough { MINT } else { HAZE },
                ));
            });
            if active {
                button(row, skin, "Send to camp", BookAction::Choose(friend), OAK);
            } else if invited || enough {
                let title = if invited {
                    "Bring along".into()
                } else {
                    format!("Spend {price} {ore}")
                };
                button(row, skin, &title, BookAction::Choose(friend), TEAL);
            } else {
                row.spawn((
                    Node {
                        flex_grow: 1.,
                        height: px(43),
                        justify_content: JustifyContent::Center,
                        ..super::row(0.)
                    },
                    BackgroundColor(OAK),
                ))
                .with_child(label(
                    format!("Need {price} {ore}"),
                    &skin.bold,
                    16.,
                    HAZE,
                ));
            }
        });
    }
    p.spawn(label(
        "One friend travels with you. Pay once to invite, then switch for free.",
        &skin.body,
        16.,
        PAPER,
    ));
    p.spawn(label(
        "ASCII and ray tracing keep bonuses but hide the flying companion.",
        &skin.body,
        15.,
        HAZE,
    ));
}
