use super::*;
use crate::systems::asset_packs::{AssetPacks, DerivedImages};

#[derive(Resource, Default)]
pub(super) struct GlyphSheets {
    pub(super) density: u8,
    pub(super) density_changed: bool,
    native: HashSet<AssetId<Image>>,
    pub(super) pack_active: bool,
    editions: HashMap<AssetId<Image>, Handle<Image>>,
    pub(super) changed: HashSet<AssetId<Image>>,
}

pub(super) fn track(
    packs: Res<AssetPacks>,
    settings: Res<GraphicsSettings>,
    derived: Res<DerivedImages>,
    server: Res<AssetServer>,
    images: Res<Assets<Image>>,
    mut events: MessageReader<AssetEvent<Image>>,
    mut sheets: ResMut<GlyphSheets>,
) {
    sheets.changed.clear();
    sheets.density_changed = sheets.density != settings.ascii_density;
    sheets.density = settings.ascii_density.min(2);
    let mut loaded = false;
    let mut edited = HashSet::new();
    for event in events.read() {
        match *event {
            AssetEvent::Added { id } | AssetEvent::Removed { id } => {
                loaded = true;
                edited.insert(id);
            }
            AssetEvent::Modified { id } => {
                edited.insert(id);
            }
            _ => {}
        }
    }
    let affected: Vec<_> = sheets
        .editions
        .iter()
        .filter_map(|(source, sheet)| edited.contains(&sheet.id()).then_some(*source))
        .collect();
    sheets.changed.extend(affected);
    if !packs.is_changed() && !derived.is_changed() && !loaded {
        return;
    }
    let Some(pack) = packs.installed.iter().find(|p| p.id == packs.active) else {
        return;
    };
    sheets.pack_active = !pack.glyph_textures.is_empty();
    let mut native = HashSet::new();
    let mut editions = HashMap::new();
    if !pack.glyph_textures.is_empty() {
        for id in images.ids() {
            let Some(path) = server.get_path(id) else {
                continue;
            };
            let path = path.path().to_string_lossy().replace('\\', "/");
            if pack.glyph_textures.contains(&path) {
                native.insert(id);
                if pack.glyph_editions.contains(&path) {
                    let handle = server.load(format!("packs/{}/editions/{path}", pack.id));
                    editions.insert(id, handle);
                }
            }
        }
        derived.include_glyph_atlases(&mut native);
    }
    let reclassified: Vec<_> = sheets
        .native
        .symmetric_difference(&native)
        .copied()
        .chain(
            editions
                .keys()
                .chain(sheets.editions.keys())
                .copied()
                .filter(|id| editions.get(id) != sheets.editions.get(id)),
        )
        .collect();
    sheets.changed.extend(reclassified);
    sheets.editions = editions;
    sheets.native = native;
}

impl GlyphSheets {
    pub(super) fn owns(&self, image: AssetId<Image>) -> bool {
        self.native.contains(&image)
    }

    pub(super) fn gpu_image(
        &self,
        id: AssetId<Image>,
        images: &Assets<Image>,
        style: Style,
        edition: u32,
        moving: bool,
    ) -> Option<Image> {
        self.render(id, images, style, edition, moving)
            .map(super::sampling::minified)
    }

    pub(super) fn render(
        &self,
        id: AssetId<Image>,
        images: &Assets<Image>,
        style: Style,
        edition: u32,
        moving: bool,
    ) -> Option<Image> {
        let src = images.get(id)?;
        if style == Style::Authored {
            return Some(super::detail::authored(src.clone(), self.density));
        }
        if !self.native.contains(&id) {
            if let Some(drawings) = printed::drawings(style) {
                return printed::bake(src, style, drawings, edition as usize, moving, self.density);
            }
            return bake_at_density(src, style, edition, moving, self.density);
        }
        let mut out = src.clone();
        out.sampler = bevy::image::ImageSampler::nearest();
        if edition == 0 && !self.editions.contains_key(&id) {
            return Some(super::detail::authored(out, self.density));
        }
        // Each row holds an entire atlas, preserving the orientation of its faces.
        // Packs without alternate drawings use a shift within each face.
        let width = src.width() as usize;
        let height = src.height() as usize;
        let face = width.min(height);
        let source = src.data.as_ref()?;
        let dest = out.data.as_mut()?;
        if face < 8 || source.len() != width * height * 4 {
            return Some(super::detail::authored(out, self.density));
        }
        let density_sheet = self
            .editions
            .get(&id)
            .and_then(|h| images.get(h))
            .is_some_and(|im| im.height() == src.height() * 12);
        let painted = self
            .editions
            .get(&id)
            .and_then(|h| images.get(h))
            .filter(|im| {
                im.width() == src.width()
                    && [src.height() * 4, src.height() * 12].contains(&im.height())
                    && im.texture_descriptor.format == src.texture_descriptor.format
            })
            .and_then(|im| im.data.as_ref())
            .and_then(|data| {
                let group = if data.len() == source.len() * 12 {
                    self.density as usize
                } else {
                    0
                };
                data.chunks_exact(source.len())
                    .nth(group * 4 + edition.saturating_sub(1) as usize)
            });
        let offset = if painted.is_some() {
            0
        } else {
            edition.saturating_sub(1) as usize * (face / 4)
        };
        let source = painted.unwrap_or(source);
        if !moving && offset == 0 {
            dest.copy_from_slice(source);
            return Some(if density_sheet {
                out
            } else {
                super::detail::authored(out, self.density)
            });
        }
        for y in 0..height {
            for x in 0..width {
                let origin = x / face * face;
                let flutter = usize::from(
                    moving
                        && style == Style::Leaves
                        && (x / 8 + y / 8 + edition as usize).is_multiple_of(5),
                );
                let sx = (origin + (x % face + offset + flutter) % face).min(width - 1);
                let from = (y * width + sx) * 4;
                let to = (y * width + x) * 4;
                dest[to..to + 4].copy_from_slice(&source[from..from + 4]);
                if moving
                    && matches!(style, Style::Ore(_))
                    && (x / 8 + 3 * (y / 8) + edition as usize).is_multiple_of(7)
                    && source[from..from + 3].iter().copied().max().unwrap_or(0) > 120
                {
                    for channel in &mut dest[to..to + 3] {
                        *channel = channel.saturating_add(38);
                    }
                }
            }
        }
        Some(if density_sheet {
            out
        } else {
            super::detail::authored(out, self.density)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn authored_editions_select_entire_atlas_rows_and_fall_back_while_loading() {
        let mut images = Assets::<Image>::default();
        let image = |height| {
            Image::new_fill(
                Extent3d {
                    width: 16,
                    height,
                    depth_or_array_layers: 1,
                },
                TextureDimension::D2,
                &[0, 0, 0, 255],
                TextureFormat::Rgba8UnormSrgb,
                RenderAssetUsages::default(),
            )
        };
        let base = images.add(image(8));
        let mut strip = image(32);
        for (i, face) in strip
            .data
            .as_mut()
            .unwrap()
            .as_chunks_mut::<{ 16 * 8 * 4 }>()
            .0
            .iter_mut()
            .enumerate()
        {
            for (p, pixel) in face.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                pixel[0] = (i + 1) as u8;
                pixel[1] = (p % 16) as u8;
            }
        }
        let strip = images.add(strip);
        let mut art = GlyphSheets {
            density: 1,
            ..Default::default()
        };
        art.native.insert(base.id());
        art.editions.insert(base.id(), strip.clone());
        for edition in 1..=4 {
            let frame = art
                .render(base.id(), &images, Style::Stone, edition, false)
                .unwrap();
            let bytes = frame.data.unwrap();
            assert_eq!(frame.texture_descriptor.size.height, 8);
            for (p, pixel) in bytes.as_chunks::<4>().0.iter().enumerate() {
                assert_eq!(pixel, &[edition as u8, (p % 16) as u8, 0, 255]);
            }
        }
        images.remove(strip.id());
        let fallback = art
            .render(base.id(), &images, Style::Stone, 3, false)
            .unwrap();
        assert_eq!(fallback.data, images.get(&base).unwrap().data);
    }
}
