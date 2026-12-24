use super::*;

/// A spawned prop with its own gameplay material (TNT changes tint as its fuse burns).
#[derive(Component)]
pub(crate) struct Symbol(pub &'static str);

#[derive(Resource, Default)]
pub(crate) struct SceneInks {
    entries: HashMap<AssetId<StandardMaterial>, Entry>,
    pending: Vec<AssetId<StandardMaterial>>,
    enabled: bool,
    cemetery: bool,
}
struct Entry {
    name: &'static str,
    original: Option<StandardMaterial>,
}

impl SceneInks {
    pub(crate) fn register(&mut self, material: &Handle<StandardMaterial>, name: &'static str) {
        if self
            .entries
            .get(&material.id())
            .is_some_and(|entry| entry.name == name)
        {
            return;
        }
        self.entries.insert(
            material.id(),
            Entry {
                name,
                original: None,
            },
        );
        self.pending.push(material.id());
    }
}

pub(super) fn apply(
    mut inks: ResMut<SceneInks>,
    (settings, packs): (
        Res<GraphicsSettings>,
        Res<crate::systems::asset_packs::AssetPacks>,
    ),
    server: Res<AssetServer>,
    art: Res<Artwork>,
    props: Query<(&MeshMaterial3d<StandardMaterial>, &Symbol), Added<Symbol>>,
    mut events: MessageReader<AssetEvent<StandardMaterial>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for (mat, symbol) in &props {
        inks.register(&mat.0, symbol.0);
    }
    for event in events.read() {
        if let AssetEvent::Removed { id } = event {
            inks.entries.remove(id);
        }
    }
    let mut dirty = std::mem::take(&mut inks.pending);
    let cemetery = packs.uses_cemetery();
    if inks.enabled != settings.ascii_mode || inks.cemetery != cemetery {
        inks.cemetery = cemetery;
        inks.enabled = settings.ascii_mode;
        dirty = inks.entries.keys().copied().collect();
    }
    for id in dirty {
        let Some(entry) = inks.entries.get_mut(&id) else {
            continue;
        };
        let Some(mat) = materials.get(id) else {
            continue;
        };
        // Use the active pack's own textured props. Pure geometry can use a
        // shared glyph drawing when the player enables ASCII rendering.
        let original = entry.original.as_ref().unwrap_or(mat);
        let draw = cemetery || (settings.ascii_mode && original.base_color_texture.is_none());
        if draw && entry.original.is_none() {
            let mut original = mat.clone();
            for handle in [
                &mut original.base_color_texture,
                &mut original.emissive_texture,
            ]
            .into_iter()
            .flatten()
            {
                if let Some(source) = art.originals.get(&handle.id()) {
                    *handle = source.clone();
                }
            }
            entry.original = Some(original);
            let im = server.load(format!("ascii-scenes/{}.png", entry.name));
            let mut mat = materials.get_mut(id).unwrap();
            mat.base_color_texture = Some(im);
            mat.base_color = Color::WHITE;
            mat.unlit = true;
            mat.emissive = LinearRgba::BLACK;
            mat.emissive_texture = None;
            mat.metallic = 0.;
        } else if !draw && let Some(original) = entry.original.take() {
            *materials.get_mut(id).unwrap() = original;
        }
    }
}
