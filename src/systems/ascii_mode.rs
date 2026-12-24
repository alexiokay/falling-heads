//! Bake the game's own artwork into object-local glyphs. The original handles
//! stay available for the HUD, theme reloads, and switching the mode off.
use crate::{
    components::{background::BackgroundCache, block::BlockType},
    resources::{graphics_settings::GraphicsSettings, material_cache::MaterialCache},
};
use bevy::{
    asset::RenderAssetUsages,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use std::collections::{HashMap, HashSet};

pub(super) struct AsciiModePlugin;
impl Plugin for AsciiModePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Artwork>()
            .init_resource::<terrain::TerrainArt>()
            .init_resource::<native::GlyphSheets>()
            .init_resource::<scenes::SceneInks>()
            .add_systems(
                PostUpdate,
                (
                    scenes::apply,
                    native::track,
                    update_art,
                    terrain::vary_blocks,
                )
                    .chain(),
            )
            .add_systems(Update, (effect_shader, foliage::canopies));
    }
}

mod detail;
mod foliage;
mod sampling;
#[cfg(feature = "probes")]
pub(crate) fn original_image<'a>(world: &'a World, handle: &'a Handle<Image>) -> &'a Handle<Image> {
    world
        .resource::<Artwork>()
        .originals
        .get(&handle.id())
        .unwrap_or(handle)
}

#[cfg(feature = "probes")]
pub(crate) fn expected_portrait(world: &World, source: &Image) -> Image {
    let settings = world.resource::<GraphicsSettings>();
    if world
        .resource::<crate::systems::asset_packs::AssetPacks>()
        .uses_cemetery()
    {
        sampling::minified(detail::authored(source.clone(), settings.ascii_density))
    } else if settings.ascii_mode {
        sampling::minified(
            bake_at_density(source, Style::Face, 0, false, settings.ascii_density).unwrap(),
        )
    } else {
        source.clone()
    }
}

mod native;
mod printed;
pub(crate) mod scenes;
mod terrain;
#[cfg(feature = "probes")]
pub(crate) use terrain::original_material;

// Only effect pipelines import this library. Bevy invalidates its dependants
// when the shader definition changes, including materials already on screen.
fn effect_shader(
    settings: Res<GraphicsSettings>,
    server: Res<AssetServer>,
    mut shaders: ResMut<Assets<Shader>>,
    mut handle: Local<Option<Handle<Shader>>>,
) {
    let handle = handle.get_or_insert_with(|| server.load("shaders/ascii_effect.wesl"));
    let Some(shader) = shaders.get(&*handle) else {
        return;
    };
    let flags = [
        ("ASCII_POWERS", settings.ascii_mode),
        (
            "ASCII_COARSE",
            settings.ascii_mode && settings.ascii_density == 0,
        ),
        (
            "ASCII_FINE",
            settings.ascii_mode && settings.ascii_density == 2,
        ),
    ]
    .map(|(name, on)| (bevy::shader::ShaderDefVal::from(name), on));
    if flags
        .iter()
        .any(|(flag, on)| shader.shader_defs.contains(flag) != *on)
    {
        let mut shader = shaders.get_mut(&*handle).unwrap();
        for (flag, on) in flags {
            shader.shader_defs.retain(|value| *value != flag);
            if on {
                shader.shader_defs.push(flag);
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Style {
    Authored,
    Backdrop,
    Face,
    Earth,
    Leaves,
    Ore(&'static [u8; 3]),
    Sand,
    Brick,
    Wood,
    Frost,
    EndStone,
    Obsidian,
    Stone,
    Power,
    Skin,
}

#[derive(Resource, Default)]
struct Artwork {
    enabled: bool,
    convert: bool,
    variants: HashMap<(AssetId<Image>, Style), Handle<Image>>,
    originals: HashMap<AssetId<Image>, Handle<Image>>,
    solid: Option<Handle<Image>>,
    // Materials whose emission channel was originally empty.
    added_emission: HashSet<AssetId<StandardMaterial>>,
    pending: HashSet<AssetId<StandardMaterial>>,
}

#[allow(clippy::too_many_arguments)]
fn update_art(
    settings: Res<GraphicsSettings>,
    palettes: (Option<Res<MaterialCache>>, Option<Res<BackgroundCache>>),
    mut assets: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut materials_changed: MessageReader<AssetEvent<StandardMaterial>>,
    mut images_changed: MessageReader<AssetEvent<Image>>,
    native: Res<native::GlyphSheets>,
    fx: Query<&MeshMaterial3d<StandardMaterial>, With<super::extra_powers::Fx>>,
    mut art: ResMut<Artwork>,
) {
    let enabled = settings.ascii_mode || native.pack_active;
    if !enabled && !art.enabled {
        materials_changed.clear();
        images_changed.clear();
        return;
    }
    let mut dirty = std::mem::take(&mut art.pending);
    if art.enabled != enabled || art.convert != settings.ascii_mode || !native.changed.is_empty() {
        dirty.extend(assets.ids());
        art.enabled = enabled;
        art.convert = settings.ascii_mode;
    }
    for event in materials_changed.read() {
        if let AssetEvent::Removed { id } = event {
            art.added_emission.remove(id);
        }
        if let AssetEvent::Added { id } | AssetEvent::Modified { id } = event {
            dirty.insert(*id);
        }
    }
    // A theme switch replaces source pixels in place, including the block atlases.
    let changed: HashSet<_> = images_changed
        .read()
        .filter_map(|e| match e {
            AssetEvent::Modified { id } | AssetEvent::LoadedWithDependencies { id } => Some(*id),
            _ => None,
        })
        .chain(native.changed.iter().copied())
        .collect();
    for ((source, style), target) in &art.variants {
        if (changed.contains(source) || native.density_changed)
            && let Some(next) = native.gpu_image(*source, &images, *style, 0, false)
        {
            let _ = images.insert(target.id(), next);
        }
    }
    if native.density_changed
        && let Some(solid) = &art.solid
    {
        let _ = images.insert(solid.id(), particle_stamp(native.density));
    }
    let particles: HashSet<_> = fx.iter().map(|m| m.id()).collect();
    for id in dirty {
        let Some(mat) = assets.get(id) else { continue };
        let Some(current) = mat.base_color_texture.clone() else {
            if art.convert
                && (particles.contains(&id)
                    || (mat.unlit && matches!(mat.alpha_mode, AlphaMode::Blend | AlphaMode::Add)))
            {
                let pattern = art
                    .solid
                    .get_or_insert_with(|| images.add(particle_stamp(native.density)))
                    .clone();
                let mut mat = assets.get_mut(id).unwrap();
                mat.base_color_texture = Some(pattern.clone());
                if mat.emissive_texture.is_none() {
                    mat.emissive_texture = Some(pattern);
                    art.added_emission.insert(id);
                }
            }
            continue;
        };
        if art.solid.as_ref() == Some(&current) {
            if !art.convert {
                let mut mat = assets.get_mut(id).unwrap();
                mat.base_color_texture = None;
                if art.added_emission.remove(&id) && mat.emissive_texture.as_ref() == Some(&current)
                {
                    mat.emissive_texture = None;
                }
            }
            continue;
        }
        let source = art.originals.get(&current.id()).unwrap_or(&current);
        let use_glyphs = art.convert
            || (native.pack_active && (native.owns(source.id()) || authored_path(source)));
        let next = if use_glyphs {
            if art.originals.contains_key(&current.id()) {
                continue;
            }
            let Some(style) = classify(id, &current, palettes.0.as_deref(), palettes.1.as_deref())
            else {
                continue;
            };
            if let Some(target) = art.variants.get(&(current.id(), style)) {
                target.clone()
            } else {
                if !images.contains(current.id()) {
                    art.pending.insert(id);
                    continue;
                }
                let Some(result) = native.gpu_image(current.id(), &images, style, 0, false) else {
                    continue;
                };
                let target = images.add(result);
                art.originals.insert(target.id(), current.clone());
                art.variants.insert((current.id(), style), target.clone());
                target
            }
        } else {
            let Some(original) = art.originals.get(&current.id()) else {
                continue;
            };
            original.clone()
        };
        let mut mat = assets.get_mut(id).unwrap();
        if !use_glyphs
            && art.added_emission.remove(&id)
            && mat.emissive_texture.as_ref() == Some(&current)
        {
            mat.emissive_texture = None;
        } else if mat.emissive_texture.as_ref() == Some(&current) {
            mat.emissive_texture = Some(next.clone());
        }
        if use_glyphs
            && mat.emissive_texture.is_none()
            && (mat.emissive.red > 0.0 || mat.emissive.green > 0.0 || mat.emissive.blue > 0.0)
        {
            mat.emissive_texture = Some(next.clone());
            art.added_emission.insert(id);
        }
        mat.base_color_texture = Some(next);
    }
    if !art.enabled {
        *art = Artwork::default();
    }
}

fn authored_path(texture: &Handle<Image>) -> bool {
    texture.path().is_some_and(|p| {
        p.path().starts_with("ascii-scenes")
            || p.path().starts_with("packs/moonlit-cemetery/scenery")
    })
}

fn classify(
    id: AssetId<StandardMaterial>,
    texture: &Handle<Image>,
    blocks: Option<&MaterialCache>,
    backgrounds: Option<&BackgroundCache>,
) -> Option<Style> {
    // HUD and panorama plates already have authored pixel detail. The classic
    // wall replaces the latter in ASCII mode. Never allocate glyph sheets for them.
    if texture
        .path()
        .is_some_and(|p| p.path().starts_with("almanac"))
    {
        return None;
    }
    if authored_path(texture) {
        return Some(Style::Authored);
    }
    if backgrounds.is_some_and(|bg| bg.materials.values().any(|m| m.id() == id)) {
        return Some(Style::Backdrop);
    }
    if let Some(cache) = blocks {
        if cache.forest_floor.as_ref().is_some_and(|m| m.id() == id) {
            return Some(Style::Leaves);
        }
        if let Some(((_, leaf), _)) = cache.tree_materials.iter().find(|(_, m)| m.id() == id) {
            return Some(if *leaf { Style::Leaves } else { Style::Wood });
        }
    }
    if let Some((kind, _)) =
        blocks.and_then(|cache| cache.materials.iter().find(|(_, m)| m.id() == id))
    {
        use BlockType::*;
        return Some(match kind {
            Dirt | SoulSand => Style::Earth,
            Sand => Style::Sand,
            Grass | Leaves | Cactus | Vines | DeadBush | Mushroom | ChorusFruit => Style::Leaves,
            Iron => Style::Ore(b"+tx"),
            Gold => Style::Ore(b"$*&"),
            Coal => Style::Ore(b"@%#"),
            Redstone => Style::Ore(b"!x+"),
            Diamond => Style::Ore(b"<>^"),
            Emerald => Style::Ore(b"oO)"),
            AncientDebris | Netherite => Style::Ore(b"%#@"),
            Glowstone => Style::Ore(b"*:+"),
            EndStone => Style::EndStone,
            Obsidian => Style::Obsidian,
            Wood => Style::Wood,
            Snow | Ice => Style::Frost,
            _ => Style::Stone,
        });
    }
    let path = texture
        .path()?
        .path()
        .to_string_lossy()
        .to_ascii_lowercase()
        .replace('\\', "/");
    if path.ends_with("/iron_golem.png") || path.ends_with("/bee.png") {
        Some(Style::Skin)
    } else if path.contains("/powers/")
        || path.contains("/effects/")
        || path.contains("/projectiles/")
        || path.contains("/prison/")
    {
        Some(Style::Power)
    } else if path.contains("/biome_content/")
        && let Some(tile) = crate::systems::biome_content::catalog::TILES
            .iter()
            .find(|t| {
                path.rsplit('/').next().is_some_and(|file| {
                    file.strip_suffix(".png")
                        .unwrap_or(file)
                        .trim_end_matches("_atlas")
                        == t.texture()
                })
            })
    {
        use crate::systems::biome_content::Tile::*;
        Some(match tile {
            Wheat | Grass | Fern | Moss | Berries | Azalea | CrimsonFungus | WarpedFungus => {
                Style::Leaves
            }
            RedSand => Style::Sand,
            MossyBrick | EndBrick => Style::Brick,
            RootedDirt | Farmland | CrimsonSoil | WarpedSoil => Style::Earth,
            Amethyst | Crystal => Style::Ore(b"^V*"),
            PackedIce | BlueIce | PowderSnow => Style::Frost,
            Hay | PurpurPillar => Style::Wood,
            _ => Style::Stone,
        })
    } else if path.contains("/mechanisms/") {
        Some(Style::Stone)
    } else if path.contains("/entities/") {
        Some(Style::Face)
    } else if path.contains("/resources/") || path.contains("_ore") {
        Some(Style::Ore(b"+*o"))
    } else if path.contains("leaves") || path.contains("foliage") || path.contains("grass") {
        Some(Style::Leaves)
    } else if path.contains("bark") || path.contains("_log") {
        Some(Style::Wood)
    } else if path.contains("/blocks/")
        || path.contains("/structures/")
        || path.contains("/biome_content/")
    {
        Some(Style::Stone)
    } else {
        None
    }
}

// Each hexadecimal digit is one four-pixel row, from top to bottom.
const TONES: [u32; 9] = [
    0, 0x0000020, 0x0020020, 0x000f000, 0x00f0f00, 0x002f200, 0x04ae4a0, 0x05f5f50, 0x06bdb86,
];
const EARTH: [u32; 5] = [0x0000020, 0x0000024, 0x0000060, 0x0000380, 0x0014200];
const LEAVES: [u32; 5] = [0x0002448, 0x0064440, 0x0084422, 0x0026540, 0x005a400];

impl Style {
    fn brush(self, rgb: [f32; 3], tone: usize, seed: usize) -> (u32, f32, f32) {
        let v = seed + tone;
        match self {
            Self::Authored => unreachable!("authored art has its own ink detail levels"),
            Self::Backdrop => (
                if seed.is_multiple_of(4) {
                    EARTH[v % 5]
                } else {
                    0
                },
                0.39,
                0.75,
            ),
            Self::Power => (
                [0x002f200, 0x024a420, 0x000e000, 0x0040040][v % 4],
                0.23,
                1.55,
            ),
            Self::Face | Self::Skin => (TONES[tone], 0.64, 1.33),
            Self::Leaves if rgb[0] > rgb[1] * 1.12 => (EARTH[v % 5], 0.49, 1.36),
            Self::Leaves => (LEAVES[v % 5], 0.44, 1.46),
            Self::Wood => (
                [0x0444440, 0x0224440, 0x0444220, 0x0044440][v % 4],
                0.48,
                1.40,
            ),
            Self::EndStone
            | Self::Obsidian
            | Self::Earth
            | Self::Stone
            | Self::Frost
            | Self::Ore(_)
            | Self::Sand
            | Self::Brick => {
                unreachable!("foreground terrain uses the printed typeface")
            }
        }
    }
}

#[cfg(test)]
fn bake(source: &Image, style: Style) -> Option<Image> {
    bake_edition(source, style, 0, false)
}

fn particle_stamp(density: u8) -> Image {
    // One readable spark even on a tiny moving quad. Keep a little coverage
    // around its strokes so narrow trails survive minification.
    let glyph = 0x024f420u32;
    let mut pixels = Vec::new();
    let reps = u32::from(density.min(2)) + 1;
    for py in 0..7 * reps {
        for px in 0..5 * reps {
            let (x, y) = (px % 5, py % 7);
            let on = x < 4 && (glyph >> ((6 - y) * 4 + 3 - x)) & 1 == 1;
            let value = if on { 255 } else { 80 };
            pixels.extend([value, value, value, if on { 255 } else { 80 }]);
        }
    }
    let mut image = Image::new(
        Extent3d {
            width: 5 * reps,
            height: 7 * reps,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.sampler = bevy::image::ImageSampler::nearest();
    image
}

#[cfg(test)]
fn bake_edition(source: &Image, style: Style, edition: u32, moving: bool) -> Option<Image> {
    bake_at_density(source, style, edition, moving, 1)
}

fn bake_at_density(
    source: &Image,
    style: Style,
    edition: u32,
    moving: bool,
    density: u8,
) -> Option<Image> {
    if source.texture_descriptor.dimension != TextureDimension::D2 || source.data.is_none() {
        return None;
    }
    let (w, h) = (source.width(), source.height());
    if w == 0 || h == 0 {
        return None;
    }
    if let Some(drawings) = printed::drawings(style) {
        return printed::bake(source, style, drawings, edition as usize, moving, density);
    }
    let columns = match style {
        Style::Backdrop => 5,
        Style::Face => 14,
        Style::Skin => 80,
        _ => 8,
    };
    let columns = (columns * [72, 100, 145][density.min(2) as usize] / 100).max(2);
    // Square faces of a four-wide atlas get the same resolution as a single face.
    let cols = (columns * w / w.min(h)).clamp(1, 256);
    let rows = ((columns * 4 / 5) * h / w.min(h)).clamp(1, 256);
    let width = cols * 5;
    let height = rows * 8;
    let mut data = vec![0; (width * height * 4) as usize];
    let pixel = |x: u32, y: u32| {
        source
            .get_color_at((x * w / width).min(w - 1), (y * h / height).min(h - 1))
            .ok()
            .map(|c| c.to_srgba().to_u8_array())
    };
    for j in 0..rows {
        for i in 0..cols {
            let center = pixel(i * 5 + 2, j * 8 + 4)?;
            let rgb = [center[0] as f32, center[1] as f32, center[2] as f32];
            let luma = rgb[0] * 0.213 + rgb[1] * 0.715 + rgb[2] * 0.072;
            let tone = ((luma / 255.0 * 9.0) as usize).min(8);
            let hash =
                (i.wrapping_mul(1597334677) ^ j.wrapping_mul(3812015801)).wrapping_mul(2246822519);
            let hash = (hash ^ edition.wrapping_mul(0x9e3779b9)).wrapping_mul(0x85ebca6b);
            let seed = (hash >> 16) as usize;
            let (mut glyph, paper, ink) = style.brush(rgb, tone, seed);
            if moving && seed.is_multiple_of(5) && style == Style::Leaves && rgb[1] >= rgb[0] {
                glyph = [0x0022440, 0x0044220][seed % 2];
            }
            for y in 0..8 {
                for x in 0..5 {
                    let at = (((j * 8 + y) * width + i * 5 + x) * 4) as usize;
                    let src = pixel(i * 5 + x, j * 8 + y)?;
                    let mark = x < 4 && y < 7 && (glyph >> ((6 - y) * 4 + 3 - x)) & 1 != 0;
                    for ch in 0..3 {
                        let detail = if matches!(style, Style::Face | Style::Skin) {
                            0.57
                        } else {
                            0.20
                        };
                        let pigment = rgb[ch] + (src[ch] as f32 - rgb[ch]) * detail;
                        let color = if mark {
                            pigment * ink + 14.0
                        } else {
                            pigment * paper
                        };
                        data[at + ch] = color.clamp(0.0, 255.0) as u8;
                    }
                    data[at + 3] = if style == Style::Power && !mark {
                        src[3] / 3
                    } else {
                        src[3]
                    };
                }
            }
        }
    }
    let mut result = Image::new(
        Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    result.sampler = source.sampler.clone();
    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_source_has_distinct_brushwork_and_keeps_cutouts() {
        let mut src = Image::new_fill(
            Extent3d {
                width: 4,
                height: 4,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            &[123, 98, 76, 255],
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::default(),
        );
        src.data.as_mut().unwrap()[3] = 0;
        let rock = bake(&src, Style::Stone).unwrap();
        let wood = bake(&src, Style::Wood).unwrap();
        let face = bake(&src, Style::Face).unwrap();
        assert_ne!(rock.data, wood.data);
        assert_ne!(
            rock.data,
            bake_edition(&src, Style::Stone, 1, false).unwrap().data
        );
        assert_eq!(
            rock.data,
            bake_edition(&src, Style::Stone, 0, true).unwrap().data
        );
        let mut canopy = src.clone();
        canopy
            .data
            .as_mut()
            .unwrap()
            .as_chunks_mut::<4>()
            .0
            .iter_mut()
            .for_each(|p| p.copy_from_slice(&[80, 140, 50, 255]));
        let still = bake_edition(&canopy, Style::Leaves, 2, false).unwrap();
        let breeze = bake_edition(&canopy, Style::Leaves, 2, true).unwrap();
        assert_ne!(still.data, breeze.data);
        let stable = still
            .data
            .unwrap()
            .as_chunks::<4>()
            .0
            .iter()
            .zip(breeze.data.as_ref().unwrap().as_chunks::<4>().0.iter())
            .filter(|(a, b)| a == b)
            .count();
        assert!(stable > (breeze.width() * breeze.height()) as usize * 9 / 10);
        assert!(face.width() > rock.width());
        assert_eq!(face.data.as_ref().unwrap()[3], 0);
        assert_eq!(face.data.as_ref().unwrap().last(), Some(&255));
    }
}
