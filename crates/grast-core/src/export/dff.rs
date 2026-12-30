//! GTA San Andreas PC, RenderWare 3.6.0.3.
use super::{pack_glb_primitives, PolyMesh, Unit};
pub mod skin;
pub(crate) mod txd;

#[derive(Default)]
struct Stream(Vec<u8>);

impl Stream {
    fn words(&mut self, values: &[u32]) {
        for value in values {
            self.0.extend(value.to_le_bytes());
        }
    }

    fn floats(&mut self, values: &[f32]) {
        for value in values {
            self.0.extend(value.to_le_bytes());
        }
    }

    fn chunk(&mut self, id: u32, body: impl FnOnce(&mut Self)) {
        self.words(&[id, 0, 0x1803_ffff]);
        let start = self.0.len();
        body(self);
        let len = (self.0.len() - start) as u32;
        self.0[start - 8..start - 4].copy_from_slice(&len.to_le_bytes());
    }
}

pub(crate) fn encode<'a>(
    meshes: impl IntoIterator<Item = &'a PolyMesh>,
    unit: Unit,
) -> Result<Vec<u8>, String> {
    let mut groups = Vec::new();
    let mut textures = txd::Dictionary::default();
    let mut vertices = 0;
    let mut triangles = 0;
    let mut radius = 0.0_f32;
    for mesh in meshes {
        for prim in pack_glb_primitives(mesh, false, unit.meters_per_unit()) {
            if prim.indices.is_empty() {
                continue;
            }
            let base = vertices;
            vertices += prim.positions.len();
            triangles += prim.indices.len() / 3;
            if vertices > 65535 || triangles > 65535 {
                return Err(
                    "DFF: split object or decimate to <= 65535 vertices and triangles".into(),
                );
            }
            for &[x, y, z] in &prim.positions {
                let distance = x.hypot(y).hypot(z);
                if !distance.is_finite() {
                    return Err("DFF: non-finite position or radius".into());
                }
                radius = radius.max(distance);
            }
            let color = mesh.materials.get(prim.gid).map_or([255; 4], |m| {
                m.color.map(|x| (x.clamp(0.0, 1.0) * 255.0).round() as u8)
            });
            let texture = textures.register(mesh, prim.gid)?;
            if texture.is_some() && prim.uvs.len() != prim.positions.len() {
                return Err("DFF: textured material needs UVs; add unwrap()".into());
            }
            groups.push((base as u32, color, prim, texture));
        }
    }
    if groups.is_empty() {
        return Err("DFF: no triangles".into());
    }
    let uv = groups.iter().any(|(_, _, p, _)| !p.uvs.is_empty());
    let count = groups.len() as u32;
    let mut out = Stream::default();
    out.chunk(0x10, |s| {
        s.chunk(1, |s| s.words(&[1, 0, 0]));
        s.chunk(0x0e, |s| {
            s.chunk(1, |s| {
                s.words(&[1]);
                s.floats(&[1., 0., 0., 0., 1., 0., 0., 0., 1., 0., 0., 0.]);
                s.words(&[u32::MAX, 0]);
            });
            s.chunk(3, |s| s.chunk(0x0253_f2fe, |s| s.0.extend(b"grast")));
        });
        s.chunk(0x1a, |s| {
            s.chunk(1, |s| s.words(&[1]));
            s.chunk(0x0f, |s| {
                s.chunk(1, |s| {
                    // Positions, normals, lighting, material modulation, optional UV set.
                    let flags = 0x72 | if uv { 0x10004 } else { 0 };
                    s.words(&[flags, triangles as u32, vertices as u32, 1]);
                    if uv {
                        for (_, _, p, _) in &groups {
                            for i in 0..p.positions.len() {
                                s.floats(p.uvs.get(i).unwrap_or(&[0., 0.]));
                            }
                        }
                    }
                    for (mat, (base, _, p, _)) in groups.iter().enumerate() {
                        for t in p.indices.chunks_exact(3) {
                            // RW serializes each triangle as b, a, material, c.
                            for v in [base + t[1], base + t[0], mat as u32, base + t[2]] {
                                s.0.extend((v as u16).to_le_bytes());
                            }
                        }
                    }
                    s.floats(&[0., 0., 0., radius]);
                    s.words(&[1, 1]);
                    for (_, _, p, _) in &groups {
                        for v in &p.positions {
                            s.floats(v);
                        }
                    }
                    for (_, _, p, _) in &groups {
                        for n in &p.normals {
                            s.floats(n);
                        }
                    }
                });
                s.chunk(8, |s| {
                    s.chunk(1, |s| {
                        s.words(&[count]);
                        for _ in &groups {
                            s.words(&[u32::MAX]);
                        }
                    });
                    for (_, rgba, _, texture) in &groups {
                        s.chunk(7, |s| {
                            s.chunk(1, |s| {
                                s.words(&[
                                    0,
                                    u32::from_le_bytes(*rgba),
                                    0,
                                    u32::from(texture.is_some()),
                                ]);
                                s.floats(&[1., 0., 1.]);
                            });
                            if let Some(name) = texture {
                                s.chunk(6, |s| {
                                    s.chunk(1, |s| s.words(&[txd::SAMPLER]));
                                    s.chunk(2, |s| {
                                        s.0.extend(name.as_bytes());
                                        s.0.resize(s.0.len() + 4 - name.len() % 4, 0);
                                    });
                                    s.chunk(2, |s| s.words(&[0]));
                                    s.chunk(3, |_| {});
                                });
                            }
                            s.chunk(3, |_| {});
                        });
                    }
                });
                s.chunk(3, |s| {
                    s.chunk(0x50e, |s| {
                        s.words(&[0, count, triangles as u32 * 3]);
                        for (mat, (base, _, p, _)) in groups.iter().enumerate() {
                            s.words(&[p.indices.len() as u32, mat as u32]);
                            for i in &p.indices {
                                s.words(&[base + i]);
                            }
                        }
                    })
                });
            });
        });
        s.chunk(0x14, |s| {
            s.chunk(1, |s| s.words(&[0, 0, 5, 0]));
            s.chunk(3, |_| {});
        });
        s.chunk(3, |_| {});
    });
    Ok(out.0)
}
