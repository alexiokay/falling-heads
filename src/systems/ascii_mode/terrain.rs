use super::*;

// The four editions share materials across the entire world. The alternate
// frame is baked once and only its image handle changes on a slow beat.
struct Edition {
    material: Handle<StandardMaterial>,
    still: Handle<Image>,
    motion: Option<Handle<Image>>,
}

struct TileSet {
    source: AssetId<Image>,
    editions: Vec<Edition>,
}

#[derive(Resource, Default)]
pub(super) struct TerrainArt {
    tiles: HashMap<AssetId<StandardMaterial>, TileSet>,
    originals: HashMap<AssetId<StandardMaterial>, Handle<StandardMaterial>>,
    enabled: bool,
    beat: u32,
}

#[cfg(feature = "probes")]
pub(crate) fn original_material(
    world: &World,
    handle: &Handle<StandardMaterial>,
) -> AssetId<StandardMaterial> {
    world
        .resource::<TerrainArt>()
        .originals
        .get(&handle.id())
        .map_or(handle.id(), Handle::id)
}

fn edition_at(pos: Vec3) -> usize {
    let x = (pos.x / 64.0).round() as i32 as u32;
    let y = (pos.y / 64.0).round() as i32 as u32;
    let h = x.wrapping_mul(0x9e3779b9) ^ y.wrapping_mul(0x85ebca6b);
    ((h ^ (h >> 16)).wrapping_mul(0xc2b2ae35) >> 30) as usize
}

fn apply_image(mat: &mut StandardMaterial, image: Handle<Image>) {
    if mat.base_color_texture.is_some() && mat.emissive_texture == mat.base_color_texture {
        mat.emissive_texture = Some(image.clone());
    }
    mat.base_color_texture = Some(image);
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn vary_blocks(
    settings: Res<GraphicsSettings>,
    cache: Option<Res<MaterialCache>>,
    biome: Option<Res<crate::systems::biome_content::BiomeArtwork>>,
    art: Res<Artwork>,
    native: Res<native::GlyphSheets>,
    time: Res<Time>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut image_events: MessageReader<AssetEvent<Image>>,
    mut material_events: MessageReader<AssetEvent<StandardMaterial>>,
    mut state: ResMut<TerrainArt>,
    mut blocks: ParamSet<(
        Query<(&Transform, &mut MeshMaterial3d<StandardMaterial>), With<BlockType>>,
        Query<
            (&Transform, &mut MeshMaterial3d<StandardMaterial>),
            (With<BlockType>, Changed<MeshMaterial3d<StandardMaterial>>),
        >,
    )>,
) {
    let enabled = settings.ascii_mode || native.pack_active;
    let switched = state.enabled != enabled;
    state.enabled = enabled;
    if !enabled && state.tiles.is_empty() {
        image_events.clear();
        material_events.clear();
        return;
    }
    let changed_sources: HashSet<_> = image_events
        .read()
        .filter_map(|e| match e {
            AssetEvent::Modified { id } | AssetEvent::LoadedWithDependencies { id } => Some(*id),
            _ => None,
        })
        .collect();
    let changed_materials: HashSet<_> = material_events
        .read()
        .filter_map(|e| match e {
            AssetEvent::Modified { id } => Some(*id),
            _ => None,
        })
        .collect();
    let beat = (time.elapsed_secs() * 1.65) as u32;
    let mut bindings_changed = false;
    if enabled && let Some(cache) = cache {
        for original in cache
            .materials
            .values()
            .chain(cache.tree_materials.values())
            .chain(cache.forest_floor.iter())
            .chain(biome.iter().flat_map(|art| {
                art.tiles.iter().filter_map(|(tile, mat)| {
                    // Magma already has animated frames from its own material.
                    (*tile != crate::systems::biome_content::Tile::Magma).then_some(mat)
                })
            }))
        {
            let id = original.id();
            let Some(mat) = materials.get(id) else {
                continue;
            };
            let Some(image) = mat.base_color_texture.as_ref() else {
                continue;
            };
            let Some(source) = art.originals.get(&image.id()) else {
                bindings_changed |= state.tiles.remove(&id).is_some();
                continue;
            };
            let existing = state.tiles.get(&id);
            let rebuild = native.density_changed
                || switched
                || existing.is_none_or(|tiles| tiles.source != source.id())
                || changed_sources.contains(&source.id())
                || native.changed.contains(&source.id());
            if !rebuild && !switched && !changed_materials.contains(&id) && state.beat == beat {
                continue;
            }
            let mut template = mat.clone();
            if cache
                .materials
                .get(&BlockType::EndStone)
                .is_some_and(|handle| handle.id() == id)
            {
                // Chalk remains legible under the End's violet ambient light.
                template.emissive = LinearRgba::rgb(0.65, 0.65, 0.43);
                template.emissive_texture = template.base_color_texture.clone();
            }
            if cache
                .tree_materials
                .iter()
                .any(|((_, leaf), handle)| *leaf && handle.id() == id)
                || cache
                    .materials
                    .get(&BlockType::Leaves)
                    .is_some_and(|handle| handle.id() == id)
            {
                template.base_color = Color::srgb(0.90, 0.96, 0.84);
                template.emissive = LinearRgba::rgb(0.27, 0.31, 0.21);
                template.emissive_texture = template.base_color_texture.clone();
            }
            if rebuild {
                let Some(style) = classify(id, source, Some(&cache), None) else {
                    continue;
                };
                let mut frames = Vec::new();
                for n in 1..=4 {
                    let Some(still) = native.gpu_image(source.id(), &images, style, n, false) else {
                        break;
                    };
                    let motion = if matches!(style, Style::Leaves | Style::Ore(_)) {
                        native.gpu_image(source.id(), &images, style, n, true)
                    } else {
                        None
                    };
                    frames.push((still, motion));
                }
                if frames.len() != 4 {
                    continue;
                }
                let mut editions = Vec::new();
                for (n, (still, motion)) in frames.into_iter().enumerate() {
                    let material = state
                        .tiles
                        .get(&id)
                        .map(|tiles| tiles.editions[n].material.clone())
                        .unwrap_or_else(|| materials.add(template.clone()));
                    state.originals.insert(material.id(), original.clone());
                    editions.push(Edition {
                        material,
                        still: images.add(still),
                        motion: motion.map(|im| images.add(im)),
                    });
                }
                state.tiles.insert(
                    id,
                    TileSet {
                        source: source.id(),
                        editions,
                    },
                );
                bindings_changed = true;
            }
            for (n, edition) in state.tiles[&id].editions.iter().enumerate() {
                let phase = (beat + n as u32) % 4;
                let image = if phase == 1 {
                    edition.motion.as_ref().unwrap_or(&edition.still)
                } else {
                    &edition.still
                };
                let sync = rebuild || switched || changed_materials.contains(&id);
                if sync
                    || materials
                        .get(&edition.material)
                        .is_some_and(|m| m.base_color_texture.as_ref() != Some(image))
                {
                    let Some(mut mat) = materials.get_mut(&edition.material) else {
                        continue;
                    };
                    if sync {
                        *mat = template.clone();
                    }
                    apply_image(&mut mat, image.clone());
                }
            }
        }
    }
    state.beat = beat;
    let bind = |(transform, mut binding): (&Transform, Mut<MeshMaterial3d<StandardMaterial>>)| {
        let original = state.originals.get(&binding.id()).unwrap_or(&binding.0);
        let target = if enabled {
            state.tiles.get(&original.id()).map_or(original, |tiles| {
                &tiles.editions[edition_at(transform.translation)].material
            })
        } else {
            original
        };
        if binding.0 != *target {
            binding.0 = target.clone();
        }
    };
    if switched || bindings_changed {
        blocks.p0().iter_mut().for_each(bind);
    } else {
        blocks.p1().iter_mut().for_each(bind);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn neighbouring_blocks_use_all_editions_and_keep_them_after_reload() {
        let row: Vec<_> = (-8..8)
            .map(|x| Vec3::new(x as f32 * 64.0, -128.0, 0.0))
            .collect();
        let stamps: Vec<_> = row.iter().copied().map(edition_at).collect();
        assert_eq!(stamps.iter().copied().collect::<HashSet<_>>().len(), 4);
        for (&p, &stamp) in row.iter().zip(&stamps) {
            assert_eq!(edition_at(p + Vec3::new(0.01, -0.01, 30.0)), stamp);
        }
    }
}
