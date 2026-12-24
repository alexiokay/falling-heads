use super::Book;
use crate::{
    components::{block::BlockType, enemy::Health, hero::Hero, villager::Villager},
    events::block_events::{BlockDestroyed, HeadHitBlock},
    systems::forest_trees::{TreeBlock, TreeSpecies},
    utils::constants::BLOCK_SIZE,
};
use bevy::prelude::*;
use std::collections::HashMap;

#[derive(Default)]
struct Tree {
    cells: u64,
    leaves: u8,
}
#[derive(Resource, Default)]
pub(super) struct Grove {
    // At most 5 x 8 cells in each natural tree. Remember the coordinates, not
    // transient entities, so re-streaming the same tree never grants it twice.
    trees: HashMap<IVec2, Tree>,
    touched: HashMap<Entity, (IVec2, TreeSpecies)>,
}
pub(super) fn note_hits(
    mut hits: MessageReader<HeadHitBlock>,
    trees: Query<(&TreeBlock, &TreeSpecies)>,
    mut grove: ResMut<Grove>,
) {
    grove.touched.clear();
    for hit in hits.read() {
        if let Ok((tree, species)) = trees.get(hit.block) {
            grove.touched.insert(hit.block, (tree.root, *species));
        }
    }
}
impl Grove {
    pub fn gather(&mut self, hit: &BlockDestroyed, book: &mut Book) -> Option<&'static str> {
        let (root, species) = self.touched.remove(&hit.entity)?;
        let local = (hit.position.xy() / BLOCK_SIZE).round().as_ivec2() - root;
        if !(-2..=2).contains(&local.x) || !(0..8).contains(&local.y) {
            return None;
        }
        let bit = 1u64 << (local.y * 5 + local.x + 2);
        let tree = self.trees.entry(root).or_default();
        if tree.cells & bit != 0 {
            return None;
        }
        tree.cells |= bit;
        match hit.block_type {
            BlockType::Wood => {
                book.timber = book.timber.saturating_add(1);
                Some("Timber +1")
            }
            BlockType::Leaves => {
                tree.leaves += 1;
                match species {
                    TreeSpecies::Oak if matches!(tree.leaves, 1 | 6) => {
                        book.apples = book.apples.saturating_add(1);
                        Some("Orchard fruit +1")
                    }
                    TreeSpecies::Birch | TreeSpecies::Spruce if tree.leaves % 3 == 1 => {
                        book.fibre = book.fibre.saturating_add(1);
                        Some("Fibre +1")
                    }
                    _ => None,
                }
            }
            _ => None,
        }
    }
}

pub(crate) type Crew<'w, 's> =
    Query<'w, 's, (&'static Transform, &'static mut Health), With<Villager>>;
pub(crate) fn nearby(origin: Vec3, at: Vec3, h: &Health) -> bool {
    h.current > 0
        && h.current < h.max
        && origin.xy().distance_squared(at.xy()) <= (8. * BLOCK_SIZE).powi(2)
}
pub(super) fn feed(
    time: Res<Time>,
    mut timer: Local<f32>,
    hero: Query<&Transform, With<Hero>>,
    mut crew: Crew,
    mut book: ResMut<Book>,
    mut toast: ResMut<super::Toast>,
) {
    *timer -= time.delta_secs();
    if *timer > 0. || book.keep_fruit || book.apples == 0 {
        return;
    }
    *timer = 1.;
    let Ok(origin) = hero.single() else { return };
    if let Some((_, mut h)) = crew
        .iter_mut()
        .filter(|(at, h)| nearby(origin.translation, at.translation, h))
        .min_by_key(|(_, h)| h.current)
    {
        h.current += 1;
        book.healed = book.healed.saturating_add(1);
        book.apples -= 1;
        toast.small("Crew fed   +1 heart");
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn harvest_is_tied_to_real_trees_and_cells_not_chunk_entities() {
        let mut g = Grove::default();
        let mut b = Book::default();
        let root = IVec2::new(31, -4);
        for pass in 0..3 {
            for i in 0..10 {
                let entity = Entity::from_raw_u32((pass * 10 + i) as u32).unwrap();
                let hit = BlockDestroyed {
                    tile: None,
                    entity,
                    block_type: BlockType::Leaves,
                    position: ((root + IVec2::new(i % 5 - 2, 2 + i / 5)).as_vec2() * BLOCK_SIZE)
                        .extend(-10.),
                };
                assert!(g.gather(&hit, &mut b).is_none());
                g.touched.insert(entity, (root, TreeSpecies::Oak));
                g.gather(&hit, &mut b);
            }
        }
        assert_eq!(b.apples, 2);
    }
    #[test]
    fn pantry_ignores_dead_well_and_distant_villagers() {
        let mut h = Health::new(3);
        assert!(!nearby(Vec3::ZERO, Vec3::ZERO, &h));
        h.current = 1;
        assert!(nearby(Vec3::ZERO, Vec3::Z * 999., &h));
        assert!(!nearby(Vec3::ZERO, Vec3::X * 513., &h));
        h.current = 0;
        assert!(!nearby(Vec3::ZERO, Vec3::ZERO, &h));
    }
}
