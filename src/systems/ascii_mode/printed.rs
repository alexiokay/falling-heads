use super::*;

// Each string is a four-column drawing of one terrain face. Empty cells
// leave room between strokes, even when the camera shows an entire hillside.
type Drawing = [u8; 16];
const SOIL: [Drawing; 4] = [
    *b" Y , {r ,}&   j;",
    *b"r;   f) . \\y  },",
    *b" ,Y  r\\ (; j &  ",
    *b"     ~r ,o_    ;",
];
const STONE: [Drawing; 4] = [
    *b" /7 _/ .  <\\z_  ",
    *b"z_    /7 <  . \\_",
    *b"_/  <  . \\_   z7",
    *b" z_  /7   \\_  < ",
];
const SAND: [Drawing; 4] = [
    *b"~  . ,~ ~  ~  .,",
    *b"  ~~.,   ~ .~ , ",
    *b" . ~  ,~ ~  ,  ~",
    *b" ~. ~   . ~~  , ",
];
const BRICK: [Drawing; 4] = [
    *b"[=-]_]  -[=   ]_",
    *b" =]_[=   _]- [= ",
    *b"=] _  [=-]  _[= ",
    *b"_ [= ]-_  [= =] ",
];
const FROST: [Drawing; 4] = [
    *b"  + *  / x' /  *",
    *b"x  + '*  / +*   ",
    *b" * /' +   x *  /",
    *b"+ x  /   '*   + ",
];
const ORE: [Drawing; 4] = [
    *b"  /3.__201 \\_  .",
    *b" 0   12.  3    /",
    *b"  / 0  . 12    3",
    *b" _0 / 1. 2_   3\\",
];

// One byte per scanline of each printable ASCII character, using the
// game's bundled Press Start 2P font. The cemetery art script builds it.
const TYPE: &[u8; 95 * 8] = include_bytes!("terrain-type.bin");

const END_STONE: [Drawing; 4] = [
    *b" o .(  o  c:o  ,",
    *b"c  o .. (o    c'",
    *b". c o  (  o  c .",
    *b" c  . o (  ,o  c",
];

const OBSIDIAN: [Drawing; 4] = [
    *b" /|   / :  | | /",
    *b"  / |  . /|   : ",
    *b"|  /  :  / |   /",
    *b": /  |   /| |  /",
];

pub(super) fn drawings(style: Style) -> Option<&'static [Drawing; 4]> {
    let set = match style {
        Style::EndStone => &END_STONE,
        Style::Obsidian => &OBSIDIAN,
        Style::Earth => &SOIL,
        Style::Stone => &STONE,
        Style::Sand => &SAND,
        Style::Brick => &BRICK,
        Style::Frost => &FROST,
        Style::Ore(_) => &ORE,
        _ => return None,
    };
    Some(set)
}

pub(super) fn bake(
    source: &Image,
    style: Style,
    drawings: &[Drawing; 4],
    edition: usize,
    moving: bool,
    density: u8,
) -> Option<Image> {
    let (w, h) = (source.width(), source.height());
    let face = w.min(h);
    let cols = (w / face).clamp(1, 64);
    let rows = (h / face).clamp(1, 64);
    let cells = [4, 6, 9][density.min(2) as usize];
    let side = cells * 10;
    let (width, height) = (cols * side, rows * side);
    let mut pixels = Vec::with_capacity((width * height * 4) as usize);
    for y in 0..height {
        for x in 0..width {
            let face_index = (x / side + y / side) as usize;
            let row = (y % side) / 10;
            let stagger = if density == 0 {
                0
            } else {
                (row * 3 + edition as u32 * 2) % 8
            };
            let px = (x % side + stagger) % side;
            let col = px / 10;
            let grid = &drawings[(edition + face_index + (row / 4 + col / 4) as usize) % 4];
            let cell = (row % 4 * 4 + col % 4) as usize;
            let mark = grid[cell];
            let ore = mark.is_ascii_digit() && matches!(style, Style::Ore(_));
            let (glyph, glint) = match style {
                Style::Ore(alphabet) if ore => (
                    alphabet[(mark - b'0') as usize % alphabet.len()],
                    moving && (cell + edition).is_multiple_of(3),
                ),
                _ => (mark, false),
            };
            let (gx, gy) = (px % 10, y % 10);
            let ink = (1..=8).contains(&gx)
                && (1..=8).contains(&gy)
                && TYPE[(glyph - b' ') as usize * 8 + (gy - 1) as usize] & (0x80 >> (gx - 1)) != 0;
            let c = source
                .get_color_at(x * w / width, y * h / height)
                .ok()?
                .to_srgba()
                .to_u8_array();
            let strength = if glint {
                1.
            } else if ore {
                0.88
            } else {
                0.66
            };
            for channel in &c[..3] {
                let v = f32::from(*channel);
                pixels.push(if ink {
                    (v * strength + if glint { 97. } else { 66. }).min(255.) as u8
                } else {
                    (if style == Style::EndStone {
                        v * 0.37 + 25.
                    } else {
                        v * 0.085 + 10.
                    }) as u8
                });
            }
            pixels.push(c[3]);
        }
    }
    let mut image = Image::new(
        Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.sampler = bevy::image::ImageSampler::nearest();
    Some(image)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ore_signs_remain_distinguishable_with_an_identical_source_color() {
        let source = Image::new_fill(
            Extent3d {
                width: 8,
                height: 8,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            &[58, 58, 58, 255],
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::default(),
        );
        let variants: HashSet<_> = [b"@%#", b"$*&", b"<>^", b"!x+"]
            .into_iter()
            .map(|symbols| {
                bake_edition(&source, Style::Ore(symbols), 2, false)
                    .unwrap()
                    .data
                    .unwrap()
            })
            .collect();
        assert_eq!(variants.len(), 4);
        let faces: HashSet<_> = (1..=4)
            .map(|edition| {
                bake_edition(&source, Style::Earth, edition, false)
                    .unwrap()
                    .data
                    .unwrap()
            })
            .collect();
        assert_eq!(faces.len(), 4);
    }
}
