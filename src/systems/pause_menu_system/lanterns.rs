use super::*;
use crate::systems::progression::expedition::lanterns::{COURSES, Course, Lanterns};
pub(super) fn draw(p: &mut ChildSpawnerCommands, skin: &Skin, book: &Book, trials: &Lanterns) {
    let total = book.clears.iter().map(|n| u64::from(*n)).sum();
    section(
        p,
        skin,
        "Lantern runs",
        &format!("L   /   {} finished", short(total)),
    );
    p.spawn(label(
        "Follow the light with A / D. The lantern stays at your height as you fall.",
        &skin.body,
        16.,
        PAPER,
    ));
    for course in COURSES {
        let active = trials.active.as_ref().is_some_and(|r| r.course == course);
        p.spawn((
            Node {
                width: percent(100),
                padding: UiRect::all(px(11)),
                border: UiRect::all(px(2)),
                ..row(12.)
            },
            BackgroundColor(INK),
            rim(if active { MINT } else { RIM }),
        ))
        .with_children(|row| {
            row.spawn(picture(&skin.beacons[course.index() * 4], 72., 72.));
            row.spawn(Node {
                width: px(293),
                ..col(5.)
            })
            .with_children(|p| {
                p.spawn(label(
                    format!(
                        "{}    {} lights  /  {:.0}s",
                        course.name(),
                        course.quota(),
                        course.seconds()
                    ),
                    &skin.bold,
                    19.,
                    HONEY,
                ));
                p.spawn(label(
                    if course == Course::Meadow {
                        "Cross each golden light."
                    } else {
                        "Dive at blue lights with SHIFT."
                    },
                    &skin.body,
                    16.,
                    PAPER,
                ));
                let note = if let Some(r) = &trials.active
                    && active
                {
                    format!(
                        "Paused     {} / {}      {:.1}s left",
                        r.score,
                        course.quota(),
                        r.remaining()
                    )
                } else {
                    format!(
                        "{}     Clears  {}",
                        course.best(book),
                        short(u64::from(book.clears[course.index()]))
                    )
                };
                p.spawn(label(
                    note,
                    &skin.body,
                    15.,
                    if active { MINT } else { HAZE },
                ));
            });
            if active {
                button(
                    row,
                    skin,
                    "End run",
                    BookAction::EndRun,
                    Color::srgb(0.38, 0.16, 0.22),
                );
            } else if trials.active.is_some() {
                row.spawn(label("Run in progress", &skin.body, 16., HAZE));
            } else {
                button(row, skin, "Start run", BookAction::Run(course), TEAL);
            }
        });
    }
    p.spawn((
        Node {
            width: percent(100),
            padding: UiRect::all(px(12)),
            ..row(12.)
        },
        BackgroundColor(OAK),
    ))
    .with_children(|p| {
        p.spawn(icon(&skin.seal, 30.));
        p.spawn(col(4.)).with_children(|p| {
            p.spawn(label(
                "Clear Meadow for 90 XP and 1 seal. Tempest pays double.",
                &skin.bold,
                16.,
                PAPER,
            ));
            p.spawn(label(
                "Your normal task continues. Pausing stops the clock.",
                &skin.body,
                16.,
                HAZE,
            ));
        });
    });
    let text = if trials.active.is_some() {
        "Resume to continue. Ending early keeps your gear and records.".to_string()
    } else if let Some(result) = trials.last {
        format!("Last run   /   {}", result.label())
    } else {
        "No entry fee. Try again as often as you like.".into()
    };
    p.spawn((StatusLine, label(text, &skin.body, 16., MINT)));
}
