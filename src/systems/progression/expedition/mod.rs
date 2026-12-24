//! Expedition ledger, local save and contact-driven dive for normal play.
mod book;
mod dive;
pub(crate) mod friends;
mod harvest;
pub(crate) mod lanterns;
mod save;
use crate::{
    components::{enemy::Enemy, hero::Hero},
    events::{
        block_events::BlockDestroyed,
        damage_events::EntityDied,
        resource_events::ResourceCollected,
        xp_events::{XpGained, XpSource},
    },
    plugins::gameplay_plugin::handle_block_damage,
    states::GameState,
    systems::{combos::Combo, launcher::LauncherPassenger},
    utils::biome_utils::determine_biome_at_position,
};
use bevy::prelude::*;
use book::Goal;
pub(crate) use book::{Book, RECIPES, REGIONS, Recipe, region_id};
pub(crate) use dive::Dive;
pub(crate) use harvest::{Crew, nearby};
pub(crate) use save::{Slot, StartingXp};

pub(crate) struct ExpeditionPlugin;
impl Plugin for ExpeditionPlugin {
    fn build(&self, app: &mut App) {
        save::install(app);
        friends::install(app);
        app.init_resource::<harvest::Grove>()
            .init_resource::<Toast>()
            .init_resource::<Dive>()
            .init_resource::<lanterns::Lanterns>()
            .add_systems(Startup, (dive::setup, lanterns::prepare))
            .add_systems(
                PostUpdate,
                lanterns::display
                    .after(lanterns::drive)
                    .before(TransformSystems::Propagate),
            )
            .add_systems(
                Update,
                (
                    harvest::note_hits.before(handle_block_damage),
                    dive::input,
                    dive::animate,
                )
                    .run_if(in_state(GameState::Playing)),
            )
            .add_systems(
                PostUpdate,
                (record, harvest::feed, lanterns::drive, dive::effects)
                    .chain()
                    .before(super::experience::apply_xp_gains)
                    .run_if(in_state(GameState::Playing)),
            );
    }
}

#[derive(Resource, Default)]
pub(crate) struct Toast {
    pub message: String,
    pub remaining: f32,
    important: bool,
    pub chime: bool,
}
impl Toast {
    fn small(&mut self, s: &str) {
        if self.important && self.remaining > 0. {
            return;
        }
        self.message = s.into();
        self.remaining = 1.6;
        self.important = false;
    }
    fn reward(&mut self, message: String) {
        self.message = message;
        self.remaining = 3.;
        self.important = true;
        self.chime = true;
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn record(
    mut book: ResMut<Book>,
    mut pack: ResMut<crate::resources::inventory::Inventory>,
    mut grove: ResMut<harvest::Grove>,
    mut toast: ResMut<Toast>,
    time: Res<Time>,
    mut blocks: MessageReader<BlockDestroyed>,
    mut ores: MessageReader<ResourceCollected>,
    mut deaths: MessageReader<EntityDied>,
    enemies: Query<(), With<Enemy>>,
    hero: Query<(&Transform, Option<&Combo>), (With<Hero>, Without<LauncherPassenger>)>,
    dive: Res<Dive>,
    mut xp: MessageWriter<XpGained>,
) {
    if toast.remaining > 0. {
        toast.remaining = (toast.remaining - time.delta_secs()).max(0.);
    }
    let mut breaks = 0;
    for hit in blocks.read() {
        breaks += 1;
        if let Some(msg) = grove.gather(hit, &mut book) {
            toast.small(msg);
        }
    }
    let collected = ores
        .read()
        .map(|e| e.amount)
        .fold(0u32, u32::saturating_add);
    let kills = deaths.read().filter(|e| enemies.contains(e.entity)).count() as u32;
    let landed = u32::from(dive.impact.is_some());
    if breaks > 0 {
        book.blocks = book.blocks.saturating_add(u64::from(breaks));
    }
    if collected > 0 {
        book.ores = book.ores.saturating_add(u64::from(collected));
    }
    if kills > 0 {
        book.foes = book.foes.saturating_add(u64::from(kills));
    }
    if landed > 0 {
        book.dives = book.dives.saturating_add(u64::from(landed));
    }
    if landed > 0 || collected > 0 || kills > 0 {
        let friend = if landed > 0 { dive.companion } else { None };
        let bonus =
            friends::Friends::reward(&mut book, &mut pack, &mut toast, collected, kills, friend);
        if bonus > 0 {
            xp.write(XpGained {
                amount: bonus,
                source: XpSource::Expedition,
            });
        }
    }
    let mut chain = 0;
    if let Ok((at, combo)) = hero.single() {
        let region = determine_biome_at_position(at.translation.x, at.translation.y);
        let index = region_id(region);
        if book.visited & (1 << index) == 0 && book.discover(region) {
            let name = REGIONS[index].1;
            if book.visited.count_ones() == 1 {
                toast.reward(format!("{name}    +1 seal     B   Open workshop"));
            } else {
                toast.reward(format!("{name} stamped     +1 seal"));
            }
        }
        if let Some(combo) = combo {
            if combo.best > book.best_combo {
                book.best_combo = combo.best;
            }
            chain = combo.count;
        }
    }
    let goal = book.goal;
    let amount = match goal {
        Goal::Break => breaks,
        Goal::Collect => collected,
        Goal::Defeat => kills,
        Goal::Dive => landed,
        Goal::Chain => chain,
    };
    if amount > 0
        && let Some(reward) = book.advance(goal, amount)
    {
        toast.reward(format!("Task done   +{reward} XP   +1 seal   +1 fruit"));
        xp.write(XpGained {
            amount: reward,
            source: XpSource::Expedition,
        });
    }
}
