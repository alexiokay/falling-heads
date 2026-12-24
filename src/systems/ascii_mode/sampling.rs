use super::*;
use bevy::image::{ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use std::sync::LazyLock;

// Average in linear light and weight RGB by coverage. A transparent texel's
// paper colour must not leave a dark fringe around a moving bright glyph.
static LINEAR: LazyLock<[f32; 256]> = LazyLock::new(|| {
    std::array::from_fn(|i| {
        let v = i as f32 / 255.;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    })
});
static SRGB: LazyLock<[u8; 4097]> = LazyLock::new(|| {
    std::array::from_fn(|i| {
        let v = i as f32 / 4096.;
        let gamma = if v <= 0.0031308 {
            12.92 * v
        } else {
            1.055 * v.powf(1. / 2.4) - 0.055
        };
        (gamma * 255.).round() as u8
    })
});

pub(super) fn minified(mut image: Image) -> Image {
    let desc = &image.texture_descriptor;
    if desc.format != TextureFormat::Rgba8UnormSrgb
        || desc.dimension != TextureDimension::D2
        || desc.size.depth_or_array_layers != 1
        || desc.mip_level_count != 1
    {
        return image;
    }
    let (mut width, mut height) = (image.width() as usize, image.height() as usize);
    let Some(data) = image.data.as_mut() else {
        return image;
    };
    if data.len() != width * height * 4 || data.is_empty() {
        return image;
    }
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        mag_filter: ImageFilterMode::Nearest,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        ..default()
    });
    let atlas = width == height * 4;
    let mut start = 0;
    while width > 1 || height > 1 {
        let w = (width / 2).max(1);
        let h = (height / 2).max(1);
        // Keep the four faces independent, including odd-sized face strips.
        if atlas && w != 4 * h {
            break;
        }
        let next = data.len();
        data.resize(next + w * h * 4, 0);
        let (old, new) = data.split_at_mut(next);
        let prev = &old[start..];
        for y in 0..h {
            for x in 0..w {
                let mut rgb = [0.; 3];
                let mut coverage = 0u32;
                let mut count = 0u32;
                for sy in y * height / h..(y + 1) * height / h {
                    for sx in x * width / w..(x + 1) * width / w {
                        let p = &prev[(sy * width + sx) * 4..][..4];
                        let a = u32::from(p[3]);
                        for c in 0..3 {
                            rgb[c] += LINEAR[usize::from(p[c])] * a as f32;
                        }
                        coverage += a;
                        count += 1;
                    }
                }
                let p = &mut new[(y * w + x) * 4..][..4];
                for c in 0..3 {
                    p[c] =
                        SRGB[(4096. * rgb[c] / coverage.max(1) as f32).round().min(4096.) as usize];
                }
                p[3] = ((coverage + count / 2) / count) as u8;
            }
        }
        start = next;
        (width, height) = (w, h);
        image.texture_descriptor.mip_level_count += 1;
    }
    image
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn thin_ink_keeps_colour_and_coverage_across_an_odd_footprint() {
        let mut pixels = vec![0; 3 * 3 * 4];
        pixels[32..36].copy_from_slice(&[200, 30, 55, 255]);
        let image = Image::new(
            Extent3d {
                width: 3,
                height: 3,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            pixels.clone(),
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::default(),
        );
        let image = minified(image);
        assert_eq!(image.texture_descriptor.mip_level_count, 2);
        let data = image.data.unwrap();
        assert_eq!(&data[..36], pixels.as_slice());
        assert_eq!(&data[36..], &[200, 30, 55, 28]);
    }
}
