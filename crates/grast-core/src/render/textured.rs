use super::{
    clip_tri_bbox, norm3, v3_f32, Frame, Framebuffer, PbrMat, StudioRig, TriBasis, TriShade,
    WideCoverage,
};
use std::{collections::HashMap, sync::Arc};

type Image = Arc<(u32, u32, Vec<u8>)>;

#[derive(Default)]
pub(super) struct Images {
    by_material: HashMap<usize, Option<Image>>,
    bytes: usize,
}

impl Images {
    pub(super) fn get(&mut self, tex: &crate::Texture) -> Option<Image> {
        self.by_material
            .entry(tex.data.as_ptr() as usize)
            .or_insert_with(|| {
                // Unsupported textures retain the material-only preview.
                if self.bytes >= 64 * 1024 * 1024 {
                    return None;
                }
                let decoded = crate::texture::decode(tex).ok()?;
                self.bytes += decoded.2.len();
                Some(Arc::new(decoded))
            })
            .clone()
    }
}

#[derive(Clone)]
pub(super) struct Triangle {
    pub image: Image,
    pub uv: [[f32; 2]; 3],
}

impl Triangle {
    pub(super) fn draw(
        &self,
        fb: &mut Framebuffer,
        points: [[f32; 3]; 3],
        vp: (i32, i32, i32, i32),
        frame: Option<&Frame>,
        shade: &TriShade,
        lighting: (&StudioRig, [f32; 3], f64),
    ) {
        let [a, b, c] = points;
        let area = (b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1]);
        if area.abs() < 1e-4 {
            return;
        }
        let Some((x0, x1, y0, y1)) = clip_tri_bbox(a, b, c, vp) else {
            return;
        };
        let Some(mut coverage) = WideCoverage::new(a, b, c, y0) else {
            return;
        };
        let k = TriBasis::new(a, b, c, area, area.abs(), x0, x1, y0, y1);
        let reciprocal = points.map(|p| frame.map_or(1., |f| f.reciprocal_distance(p[2]) as f32));
        let (rig, view, flip) = lighting;
        let light: [[_; 3]; 3] = std::array::from_fn(|i| {
            PbrMat::new(
                shade.base[i],
                shade.emissive,
                shade.metallic,
                shade.roughness,
            )
            .shade_f32(norm3(v3_f32(shade.corner_n[i] * flip)), view, rig)
        });
        let (width, height, pixels) = self.image.as_ref();
        for y in y0..=y1 {
            let Some((start, end)) = coverage.next_span(x0, x1) else {
                continue;
            };
            let dy = (y - y0) as f32;
            for x in start..=end {
                let i = y as usize * fb.w + x;
                let dx = (x - x0 as usize) as f32;
                let z = k.z_row + dx * k.dz_dx + dy * k.dz_dy;
                if z >= fb.zbuf[i] {
                    continue;
                }
                let u = (k.w1_row + dx * k.e1_dx + dy * k.e1_dy) * k.inv_area_s;
                let v = (k.w2_row + dx * k.e2_dx + dy * k.e2_dy) * k.inv_area_s;
                let weights = [
                    (1. - u - v) * reciprocal[0],
                    u * reciprocal[1],
                    v * reciprocal[2],
                ];
                let sum = weights.iter().sum::<f32>();
                let mix = |p: f32, q: f32, r: f32| {
                    (p * weights[0] + q * weights[1] + r * weights[2]) / sum
                };
                let uv = |j: usize| mix(self.uv[0][j], self.uv[1][j], self.uv[2][j]);
                let wrap = |s: f32, n: u32| (s.rem_euclid(1.) * n as f32) as u32 % n;
                let at = ((wrap(1. - uv(1), *height) * width + wrap(uv(0), *width)) * 4) as usize;
                if pixels[at + 3] < 128 {
                    continue;
                }
                fb.zbuf[i] = z;
                for j in 0..3 {
                    let lit = mix(light[0][j], light[1][j], light[2][j]);
                    fb.rgb[i * 3 + j] = (lit * f32::from(pixels[at + 2 - j]) / 255.) as u8;
                }
            }
        }
        fb.bump_write_epoch();
    }
}
