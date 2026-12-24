use super::*;

/// Change the spacing of the secondary ink in a drawing. Keep the underlying
/// contour, alpha cutouts, and colour accents, including on multi-face atlases.
pub(super) fn authored(mut image: Image, density: u8) -> Image {
    if density == 1 {
        return image;
    }
    let (w, h) = (image.width() as usize, image.height() as usize);
    let Some(data) = image.data.as_mut() else {
        return image;
    };
    if data.len() != w * h * 4 || w < 8 || h < 8 {
        return image;
    }
    let (pitch, height, glyph_w, glyph_h) = if density == 0 {
        (13, 15, 8, 11)
    } else {
        (6, 8, 4, 6)
    };
    let font = include_bytes!("terrain-type.bin");
    let luma = |c: &[u8]| (u32::from(c[0]) * 3 + u32::from(c[1]) * 6 + u32::from(c[2])) / 10;
    for (row, top) in (0..h).step_by(height).enumerate() {
        let offset = (row * 3) % pitch;
        let face_width = if w == 4 * h { h } else { w };
        for (face, col) in (0..w / face_width)
            .flat_map(|face| (0..(face_width + offset).div_ceil(pitch)).map(move |col| (face, col)))
        {
            let left = face * face_width + (col * pitch).saturating_sub(offset);
            let right = face * face_width + ((col + 1) * pitch - offset).min(face_width);
            let bottom = (top + height).min(h);
            let mut dark = [255; 3];
            let mut ink = [0; 3];
            let mut lo = 256;
            let mut hi = 0;
            let mut centroid = [0usize; 3];
            for y in top..bottom {
                for x in left..right {
                    let p = &data[(y * w + x) * 4..][..4];
                    if p[3] < 32 {
                        continue;
                    }
                    let light = luma(p);
                    if light < lo {
                        lo = light;
                        dark.copy_from_slice(&p[..3]);
                    }
                    if light > hi {
                        hi = light;
                        ink.copy_from_slice(&p[..3]);
                    }
                    let mass = (light as usize).saturating_sub(32);
                    centroid[0] += (x - left) * mass;
                    centroid[1] += (y - top) * mass;
                    centroid[2] += mass;
                }
            }
            if hi < lo + 23 || centroid[2] == 0 {
                continue;
            }
            let dx = centroid[0] / centroid[2];
            let dy = centroid[1] / centroid[2];
            let sx = dx
                .saturating_sub(glyph_w / 2)
                .min((right - left).saturating_sub(glyph_w));
            let sy = dy
                .saturating_sub(glyph_h / 2)
                .min((bottom - top).saturating_sub(glyph_h));
            let alphabet = if dx * 3 < pitch {
                b"(/j"
            } else if dx * 3 > pitch * 2 {
                b")r\\"
            } else {
                b"=~:"
            };
            let glyph = alphabet[(col + 2 * row) % 3];
            for y in top..bottom {
                for x in left..right {
                    let p = &mut data[(y * w + x) * 4..][..4];
                    if p[3] == 0 {
                        continue;
                    }
                    let gx = (x - left).wrapping_sub(sx);
                    let gy = (y - top).wrapping_sub(sy);
                    let marked = gx < glyph_w
                        && gy < glyph_h
                        && (font[(glyph - 32) as usize * 8 + gy * 8 / glyph_h]
                            & (128 >> (gx * 8 / glyph_w)))
                            != 0;
                    for ch in 0..3 {
                        let source = u16::from(p[ch]);
                        let pigment = u16::from(if marked { ink[ch] } else { dark[ch] });
                        let mix = if marked || density == 0 { 5 } else { 2 };
                        // Limit the shift in unprinted paper so adjacent cells cannot
                        // stamp rectangular shadows across a face or a flat prop.
                        let blended = (source * (10 - mix) + pigment * mix) / 10;
                        p[ch] = if marked {
                            blended
                        } else {
                            blended.clamp(source.saturating_sub(18), source + 18)
                        } as u8;
                    }
                }
            }
        }
    }
    image
}
