//! Durable progress belongs to the expedition, not the current generated world.
use crate::{components::block::BiomeType, resources::inventory::Inventory};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};

pub(crate) const REGIONS: [(BiomeType, &str, &str); 8] = [
    (
        BiomeType::Plains,
        "Plains",
        "Grass shelves and melon patches",
    ),
    (BiomeType::Forest, "Forest", "Oak fruit and birch fibre"),
    (BiomeType::Desert, "Desert", "Cacti can hurt the crew"),
    (
        BiomeType::Mountains,
        "Mountains",
        "Broken ridges and deep shafts",
    ),
    (
        BiomeType::Underground,
        "Underground",
        "Mushrooms and mineral seams",
    ),
    (
        BiomeType::Nether,
        "Nether",
        "Lava pockets and ancient debris",
    ),
    (BiomeType::End, "End", "Obsidian and emerald veins"),
    (BiomeType::Iceland, "Iceland", "Ice glides and snow drifts"),
];

pub(crate) fn region_id(region: BiomeType) -> usize {
    REGIONS
        .iter()
        .position(|v| v.0 == region)
        .expect("all biomes have a stamp")
}

#[derive(Default, Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Goal {
    #[default]
    Break,
    Dive,
    Collect,
    Chain,
    Defeat,
}
impl Goal {
    pub fn label(self) -> &'static str {
        match self {
            Self::Break => "Break blocks",
            Self::Dive => "Land dives",
            Self::Collect => "Pick up ore",
            Self::Chain => "Chain breaks",
            Self::Defeat => "Defeat foes",
        }
    }
    fn next(self) -> Self {
        match self {
            Self::Break => Self::Dive,
            Self::Dive => Self::Collect,
            Self::Collect => Self::Chain,
            Self::Chain => Self::Defeat,
            Self::Defeat => Self::Break,
        }
    }
}

#[derive(Resource, Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Book {
    pub blocks: u64,
    pub dives: u64,
    pub ores: u64,
    pub foes: u64,
    pub healed: u64,
    pub best_combo: u32,
    pub best_runs_ms: [u32; 2],
    pub clears: [u32; 2],
    pub visited: u8,
    pub completed: u32,
    pub goal: Goal,
    pub progress: u32,
    pub seals: u32,
    pub gear: [u8; 3],
    pub apples: u32,
    pub timber: u32,
    pub fibre: u32,
    pub show_chat: bool,
    pub compact: bool,
    pub gentle: bool,
    pub classic_backdrop: bool,
    pub hide_pointer: bool,
    pub keep_fruit: bool,
    pub friends: super::friends::Friends,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Recipe {
    Bit,
    Magnet,
    Spring,
    Basket,
    Feast,
}
pub(crate) const RECIPES: [Recipe; 5] = [
    Recipe::Bit,
    Recipe::Magnet,
    Recipe::Spring,
    Recipe::Basket,
    Recipe::Feast,
];
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub(crate) struct Cost {
    pub seals: u32,
    pub iron: u32,
    pub gold: u32,
    pub timber: u32,
    pub fibre: u32,
    pub apples: u32,
}
impl Cost {
    pub fn label(self) -> String {
        [
            (self.seals, "seal"),
            (self.iron, "iron"),
            (self.gold, "gold"),
            (self.timber, "wood"),
            (self.fibre, "fibre"),
            (self.apples, "fruit"),
        ]
        .into_iter()
        .filter(|(count, _)| *count > 0)
        .map(|(count, label)| {
            format!(
                "{count} {label}{}",
                if count > 1 && label == "seal" {
                    "s"
                } else {
                    ""
                }
            )
        })
        .collect::<Vec<_>>()
        .join(" + ")
    }
}
impl Recipe {
    pub fn name(self) -> &'static str {
        match self {
            Self::Bit => "Impact bit",
            Self::Magnet => "Lodestone",
            Self::Spring => "Coil boots",
            Self::Basket => "Trail basket",
            Self::Feast => "Sun fruit",
        }
    }
    pub fn slot(self) -> Option<usize> {
        match self {
            Self::Bit => Some(0),
            Self::Magnet => Some(1),
            Self::Spring => Some(2),
            _ => None,
        }
    }
    pub fn effect(self, rank: u8) -> String {
        match self {
            Self::Bit => format!("Dive damage +{}", rank),
            Self::Magnet if rank == 1 => "Ore reach +1 tile".into(),
            Self::Magnet => format!("Ore reach +{rank} tiles"),
            Self::Spring => format!("Dive cooldown -{:.1}s", 0.6 * f32::from(rank)),
            Self::Basket => "Pack 4 fruit for the crew".to_owned(),
            Self::Feast => "Restore crew nearby to full health".to_owned(),
        }
    }
}
impl Book {
    pub fn target(&self) -> u32 {
        let n = (self.completed / 5).min(6);
        match self.goal {
            Goal::Break => 16 + 6 * n,
            Goal::Dive => 3 + n / 2,
            Goal::Collect => 3 + n,
            Goal::Chain => 3 + n / 2,
            Goal::Defeat => 2 + n / 2,
        }
    }
    pub fn reward(&self) -> u32 {
        60 + (self.completed / 5).min(6) * 15
    }
    pub fn change_goal(&mut self) {
        self.goal = self.goal.next();
        self.progress = 0;
    }
    /// One payout per finished card. A high combo is a peak, not a sum of peaks.
    pub fn advance(&mut self, goal: Goal, amount: u32) -> Option<u32> {
        if goal != self.goal || amount == 0 {
            return None;
        }
        self.progress = if goal == Goal::Chain {
            self.progress.max(amount)
        } else {
            self.progress.saturating_add(amount)
        };
        if self.progress < self.target() {
            return None;
        }
        let xp = self.reward();
        self.completed = self.completed.saturating_add(1);
        self.seals = self.seals.saturating_add(1);
        self.apples = self.apples.saturating_add(1);
        self.change_goal();
        Some(xp)
    }
    pub fn discover(&mut self, region: BiomeType) -> bool {
        let bit = 1 << region_id(region);
        if self.visited & bit != 0 {
            return false;
        }
        self.visited |= bit;
        self.seals = self.seals.saturating_add(1);
        true
    }
    pub fn dive_cooldown(&self) -> f32 {
        5.0 - 0.6 * f32::from(self.gear[2])
    }
    pub fn reach_bonus(&self) -> f32 {
        f32::from(self.gear[1]) * crate::utils::constants::BLOCK_SIZE
    }
    pub fn price(&self, what: Recipe) -> Option<Cost> {
        let mut cost = Cost::default();
        if let Some(slot) = what.slot() {
            let rank = u32::from(self.gear[slot]);
            if rank >= 3 {
                return None;
            }
            cost.seals = rank + 1;
            cost.iron = 2 * rank;
            cost.gold = rank.saturating_sub(1) * 2;
        } else if what == Recipe::Basket {
            cost.timber = 1;
            cost.fibre = 2;
        } else {
            cost.apples = 1;
            cost.gold = 3;
        }
        Some(cost)
    }
    pub fn afford(&self, pack: &Inventory, c: Cost) -> bool {
        self.seals >= c.seals
            && pack.iron >= c.iron
            && pack.gold >= c.gold
            && self.timber >= c.timber
            && self.fibre >= c.fibre
            && self.apples >= c.apples
    }
    /// Called only on an explicit press. Verify the whole transaction before debiting.
    pub fn make(
        &mut self,
        pack: &mut Inventory,
        what: Recipe,
        wounded: bool,
    ) -> Result<(), &'static str> {
        let c = self.price(what).ok_or("Already at maximum rank")?;
        if what == Recipe::Feast && !wounded {
            return Err("No injured crew within 8 tiles");
        }
        if !self.afford(pack, c) {
            return Err("Missing supplies");
        }
        self.seals -= c.seals;
        self.fibre -= c.fibre;
        self.timber -= c.timber;
        self.apples -= c.apples;
        pack.iron -= c.iron;
        pack.gold -= c.gold;
        if let Some(slot) = what.slot() {
            self.gear[slot] += 1;
        }
        if what == Recipe::Basket {
            self.apples = self.apples.saturating_add(4);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn repeat_region_is_not_a_source_of_free_seals() {
        let mut b = Book::default();
        for (index, (region, _, _)) in REGIONS.into_iter().enumerate() {
            assert_eq!(region_id(region), index);
            assert!(b.discover(region));
            assert!(!b.discover(region));
        }
        assert_eq!((b.visited, b.seals), (255, 8));
    }
    #[test]
    fn contracts_use_a_peak_and_do_not_repeat_the_same_payout() {
        let mut b = Book {
            goal: Goal::Chain,
            ..default()
        };
        for _ in 0..99 {
            assert_eq!(b.advance(Goal::Chain, 2), None);
        }
        assert_eq!(b.advance(Goal::Chain, 4), Some(60));
        assert_eq!(b.advance(Goal::Chain, 4), None);
        assert_eq!(
            (b.completed, b.seals, b.apples, b.goal, b.progress),
            (1, 1, 1, Goal::Defeat, 0)
        );
    }
    #[test]
    fn all_upgrades_are_atomic_capped_and_spend_only_the_quoted_amount() {
        let mut b = Book {
            seals: 18,
            ..default()
        };
        let mut pack = Inventory {
            iron: 18,
            gold: 6,
            ..default()
        };
        for item in [Recipe::Bit, Recipe::Magnet, Recipe::Spring] {
            for _ in 0..3 {
                assert!(b.make(&mut pack, item, false).is_ok());
            }
            let saved = (b.clone(), pack);
            assert!(b.make(&mut pack, item, false).is_err());
            assert_eq!((b.clone(), pack), saved);
        }
        assert_eq!((b.gear, b.seals, pack.iron, pack.gold), ([3; 3], 0, 0, 0));
        assert_eq!(b.reach_bonus(), 192.);
        assert!((b.dive_cooldown() - 3.2).abs() < 0.01);
    }
    #[test]
    fn recipe_cannot_consume_an_unneeded_or_unaffordable_meal() {
        let mut b = Book {
            apples: 1,
            ..default()
        };
        let mut p = Inventory {
            gold: 3,
            ..default()
        };
        assert!(b.make(&mut p, Recipe::Feast, false).is_err());
        assert_eq!((b.apples, p.gold), (1, 3));
        p.gold = 2;
        assert!(b.make(&mut p, Recipe::Feast, true).is_err());
        assert_eq!((b.apples, p.gold), (1, 2));
        p.gold = 3;
        b.make(&mut p, Recipe::Feast, true).unwrap();
        assert_eq!((b.apples, p.gold), (0, 0));
        b.fibre = 2;
        b.timber = 1;
        b.make(&mut p, Recipe::Basket, false).unwrap();
        assert_eq!((b.timber, b.fibre, b.apples), (0, 0, 4));
    }
}
