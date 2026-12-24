//! Stamp a region on arrival. Revisit it through the same safe gate as E.
use super::*;
use crate::systems::{biome_teleport::RETURN_FARE, world_portals::request_travel};

pub(super) fn depart(
    index: usize,
    at: Vec3,
    book: &Book,
    pack: &Inventory,
    travel: &mut BiomeTeleport,
    lock: &mut TravelLock,
) -> Result<(), &'static str> {
    let Some(&(destination, _, _)) = REGIONS.get(index) else {
        return Err("Unknown region.");
    };
    if book.visited & (1 << index) == 0 {
        return Err("Visit this region to earn its stamp.");
    }
    if determine_biome_at_position(at.x, at.y) == destination {
        return Err("Already in this region.");
    }
    if pack.coal < RETURN_FARE {
        return Err("Mine coal to power the gate.");
    }
    if !request_travel(at, destination, travel, lock) {
        return Err("The portal is recharging. Resume to continue.");
    }
    travel.atlas_ticket = travel.target;
    Ok(())
}

pub(super) fn draw(
    p: &mut ChildSpawnerCommands,
    skin: &Skin,
    book: &Book,
    pack: &Inventory,
    region: usize,
    lock: &TravelLock,
) {
    let recharge = lock.remaining.ceil() as u32;
    section(
        p,
        skin,
        &format!("{} / 8 stamps", book.visited.count_ones()),
        &format!("{} coal    /    {RETURN_FARE} per return", pack.coal),
    );
    for i in (0..8).step_by(2) {
        p.spawn(Node {
            width: percent(100),
            ..row(9.)
        })
        .with_children(|cards| {
            for j in [i, i + 1] {
                let (_, name, detail) = REGIONS[j];
                let found = book.visited & (1 << j) != 0;
                let here = j == region;
                let active = found && !here && recharge == 0 && pack.coal >= RETURN_FARE;
                let base = if active { TEAL } else { INK };
                let mut card = cards.spawn((
                    Node {
                        flex_grow: 1.,
                        flex_basis: px(0),
                        padding: UiRect::all(px(5)),
                        border: UiRect::all(px(1)),
                        ..col(3.)
                    },
                    BackgroundColor(base),
                    rim(if here {
                        HONEY
                    } else if active {
                        MINT
                    } else {
                        RIM
                    }),
                ));
                if active {
                    card.insert((
                        Button,
                        PickingInteraction::default(),
                        BookAction::Return(j),
                        Base(base),
                    ));
                }
                card.with_children(|p| {
                    let mut image = ImageNode::new(skin.prints[j].clone());
                    image.rect = Some(Rect::new(0., 13., 288., 61.));
                    if !found {
                        image.color = Color::srgb(0.52, 0.57, 0.68)
                    }
                    p.spawn((
                        image,
                        Node {
                            width: percent(100),
                            height: px(40),
                            ..default()
                        },
                    ));
                    p.spawn(Node {
                        width: percent(100),
                        justify_content: JustifyContent::SpaceBetween,
                        ..row(4.)
                    })
                    .with_children(|p| {
                        p.spawn(label(
                            name,
                            &skin.bold,
                            17.,
                            if found { HONEY } else { PAPER },
                        ));
                        let caption = if here {
                            "Here"
                        } else if active {
                            "Return"
                        } else if found {
                            "Stamped"
                        } else {
                            "Unvisited"
                        };
                        p.spawn(Node { ..row(4.) }).with_children(|p| {
                            p.spawn(label(
                                caption,
                                &skin.bold,
                                14.,
                                if found { MINT } else { HAZE },
                            ));
                            if found {
                                p.spawn(icon(&skin.seal, 18.));
                            }
                        });
                    });
                    p.spawn(label(
                        detail,
                        &skin.body,
                        15.,
                        if active { PAPER } else { HAZE },
                    ));
                });
            }
        });
    }
    let note = if recharge > 0 {
        format!("Portal recharges in {recharge}s of play. Resume with J.")
    } else if book.visited.count_ones() < 2 {
        "Use E near a gate to add a stamp. Each new stamp earns one seal.".into()
    } else if pack.coal < RETURN_FARE {
        "Mine coal to return to a stamped region.".into()
    } else {
        "Choose a green card to travel. You pay only after a safe landing.".into()
    };
    p.spawn((StatusLine, label(note, &skin.body, 16., MINT)));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{components::block::BiomeType, utils::biome_utils::nearest_biome_y};
    #[test]
    fn only_a_different_stamped_region_can_be_booked() {
        let mut book = Book::default();
        let mut bag = Inventory::default();
        let at = Vec3::new(0., nearest_biome_y(130000., BiomeType::Forest), 10.);
        let mut travel = BiomeTeleport::default();
        let mut lock = TravelLock::default();
        book.discover(BiomeType::Forest);
        let i = region_id(BiomeType::Desert);
        assert!(depart(i, at, &book, &bag, &mut travel, &mut lock).is_err());
        assert!(travel.atlas_ticket.is_none());
        book.discover(BiomeType::Desert);
        assert!(depart(i, at, &book, &bag, &mut travel, &mut lock).is_err());
        bag.coal = RETURN_FARE;
        assert!(
            depart(
                region_id(BiomeType::Forest),
                at,
                &book,
                &bag,
                &mut travel,
                &mut lock
            )
            .is_err()
        );
        assert!(depart(usize::MAX, at, &book, &bag, &mut travel, &mut lock).is_err());
        assert!(depart(i, at, &book, &bag, &mut travel, &mut lock).is_ok());
        let target = travel.target.unwrap();
        assert_eq!(travel.atlas_ticket, Some(target));
        assert_eq!(
            determine_biome_at_position(target.x, target.y),
            BiomeType::Desert
        );
        assert_eq!(bag.coal, RETURN_FARE);
        assert!(depart(i, at, &book, &bag, &mut travel, &mut lock).is_err());
    }
}
