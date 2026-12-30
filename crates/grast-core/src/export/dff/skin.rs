//! Single-atomic PC pedestrian rigs. Preserve the template's hierarchy and bind matrices.
use super::Stream;
use crate::bvh4::Bvh4;
use crate::math::{Aabb, Vec3};
use crate::spatial::closest_barycentric_on_tri;
use std::collections::BTreeMap;

type Result<T> = std::result::Result<T, String>;

fn word(data: &[u8], i: usize) -> Result<usize> {
    let bytes = data.get(i..i + 4).ok_or("truncated DFF")?;
    Ok(u32::from_le_bytes(bytes.try_into().expect("four bytes")) as usize)
}

fn number(data: &[u8], i: usize) -> Result<f32> {
    let v = f32::from_bits(word(data, i)? as u32);
    if !v.is_finite() {
        return Err("non-finite DFF value".into());
    }
    Ok(v)
}

fn chunks(mut data: &[u8]) -> Result<Vec<(u32, &[u8])>> {
    let mut parts = Vec::new();
    while !data.is_empty() {
        let id = word(data, 0)? as u32;
        let n = word(data, 4)?;
        if word(data, 8)? != 0x1803ffff || n > data.len() - 12 || parts.len() >= 4096 {
            return Err("expected bounded GTA SA PC RenderWare 3.6.0.3 chunks".into());
        }
        parts.push((id, &data[12..12 + n]));
        data = &data[12 + n..];
    }
    Ok(parts)
}

fn one(data: &[u8], id: u32) -> Result<&[u8]> {
    let mut found = None;
    for (tag, body) in chunks(data)? {
        if tag == id && found.replace(body).is_some() {
            return Err(format!("multiple chunks {id:#x} unsupported"));
        }
    }
    found.ok_or_else(|| format!("missing RenderWare chunk {id:#x}"))
}

struct Mesh<'a> {
    clump: &'a [u8],
    geometry: &'a [u8],
    vertices: Vec<Vec3>,
    faces: Vec<[usize; 3]>,
    offset: usize,
}

impl<'a> Mesh<'a> {
    fn parse(data: &'a [u8]) -> Result<Self> {
        let clump = one(data, 16)?;
        let list = one(clump, 26)?;
        if word(one(clump, 1)?, 0)? != 1
            || word(one(list, 1)?, 0)? != 1
            || word(one(one(clump, 20)?, 1)?, 4)? != 0
        {
            return Err("expected one atomic and one geometry".into());
        }
        let geometry = one(list, 15)?;
        let g = one(geometry, 1)?;
        let flags = word(g, 0)?;
        let (nt, nv) = (word(g, 4)?, word(g, 8)?);
        if flags & 0x01000000 != 0
            || word(g, 12)? != 1
            || !(1..=65535).contains(&nv)
            || !(1..=65535).contains(&nt)
        {
            return Err(
                "expected non-native mesh with one morph target and 1-65535 vertices and triangles"
                    .into(),
            );
        }
        let mut uv = (flags >> 16) & 255;
        if uv == 0 {
            uv = if flags & 128 != 0 {
                2
            } else {
                usize::from(flags & 4 != 0)
            };
        }
        if uv > 8 {
            return Err("too many UV sets".into());
        }
        let start = 16 + nv * (8 * uv + 4 * usize::from(flags & 8 != 0));
        let offset = start + nt * 8 + 24;
        if g.len() != offset + nv * 24 || word(g, offset - 8)? != 1 || word(g, offset - 4)? != 1 {
            return Err("expected positions and normals for every vertex".into());
        }
        let mut faces = Vec::with_capacity(nt);
        for t in g[start..offset - 24].chunks_exact(8) {
            let tri = [2, 0, 6].map(|i| u16::from_le_bytes([t[i], t[i + 1]]) as usize);
            if tri.iter().any(|&i| i >= nv) {
                return Err("triangle index outside mesh".into());
            }
            faces.push(tri);
        }
        let mut vertices = Vec::with_capacity(nv);
        for v in g[offset..].chunks_exact(12) {
            let p = Vec3::from_array([number(v, 0)?, number(v, 4)?, number(v, 8)?].map(f64::from));
            if vertices.len() < nv {
                vertices.push(p);
            }
        }
        one(geometry, 8)?;
        one(one(geometry, 3)?, 0x50e)?;
        Ok(Self {
            clump,
            geometry,
            vertices,
            faces,
            offset,
        })
    }
}

/// Vertex index to (skin palette index, weight) pairs. Missing vertices keep their automatic weights.
pub type Overrides = BTreeMap<usize, Vec<(u8, f32)>>;

#[derive(Debug, Clone, Copy)]
struct Influence {
    bones: [u8; 4],
    weights: [f32; 4],
}

fn blend(items: impl IntoIterator<Item = (u8, f32)>, count: usize) -> Result<Influence> {
    let mut sums = BTreeMap::new();
    for (bone, w) in items {
        if bone as usize >= count || !w.is_finite() || !(0.0..=1.0).contains(&w) {
            return Err("invalid bone index or weight".into());
        }
        if w > 0. {
            *sums.entry(bone).or_insert(0f32) += w;
        }
    }
    let mut pairs: Vec<_> = sums.into_iter().collect();
    pairs.sort_by(|a, b| b.1.total_cmp(&a.1));
    pairs.truncate(4);
    let sum: f32 = pairs.iter().map(|x| x.1).sum();
    if sum <= 0. {
        return Err("vertex without positive weights".into());
    }
    let mut out = Influence {
        bones: [0; 4],
        weights: [0.; 4],
    };
    for (i, (id, w)) in pairs.into_iter().enumerate() {
        out.bones[i] = id;
        out.weights[i] = w / sum;
    }
    Ok(out)
}

/// Validated, borrowed pedestrian template.
pub struct Rig<'a> {
    mesh: Mesh<'a>,
    matrices: &'a [u8],
    influences: Vec<Influence>,
    ids: Vec<u32>,
}

impl<'a> Rig<'a> {
    pub fn read(data: &'a [u8]) -> Result<Self> {
        let mesh = Mesh::parse(data)?;
        let skin = one(one(mesh.geometry, 3)?, 0x116)?;
        let header = skin.get(..4).ok_or("missing skin header")?;
        let count = header[0] as usize;
        let used = header[1] as usize;
        let n = mesh.vertices.len();
        if count == 0
            || !(1..=count).contains(&used)
            || !(1..=4).contains(&header[2])
            || skin.len() != 4 + used + n * 20 + count * 64 + 12
            || skin[skin.len() - 12..] != [0; 12]
        {
            return Err("expected unsplit SA skin with 1-4 influences".into());
        }
        let palette = &skin[4..4 + used];
        let matrices = &skin[4 + used + n * 20..skin.len() - 12];
        for matrix in matrices.chunks_exact(64) {
            for i in 0..4 {
                for j in 0..3 {
                    number(matrix, i * 16 + j * 4)?;
                }
            }
        }
        let mut influences = Vec::with_capacity(n);
        for i in 0..n {
            let mut value = Influence {
                bones: [0; 4],
                weights: [0.; 4],
            };
            for j in 0..4 {
                let id = skin[4 + used + 4 * i + j];
                let w = number(skin, 4 + used + 4 * n + 16 * i + 4 * j)?;
                if !(0.0..=1.0).contains(&w)
                    || (w > 0. && (id as usize >= count || !palette.contains(&id)))
                {
                    return Err(format!("invalid skin weight at vertex {i}"));
                }
                value.bones[j] = if w > 0. { id } else { 0 };
                value.weights[j] = w;
            }
            if (value.weights.iter().sum::<f32>() - 1.).abs() > 0.001 {
                return Err(format!("weights at vertex {i} do not sum to one"));
            }
            influences.push(value);
        }
        let frames = one(mesh.clump, 14)?;
        let f = one(frames, 1)?;
        let nf = word(f, 0)?;
        if nf > 4095 || nf < count || f.len() != 4 + nf * 56 {
            return Err("invalid frame list".into());
        }
        let mut ids = vec![None; count];
        let mut nodes = Vec::new();
        let mut frame = 0;
        for (_, ext) in chunks(frames)?.into_iter().filter(|p| p.0 == 3) {
            let parent = word(f, 4 + frame * 56 + 48)?;
            if parent != u32::MAX as usize && parent >= frame {
                return Err("invalid skeleton parent".into());
            }
            frame += 1;
            for (_, h) in chunks(ext)?.into_iter().filter(|p| p.0 == 0x11e) {
                nodes.push(word(h, 4)? as u32);
                let bones = word(h, 8)?;
                if bones == 0 {
                    continue;
                }
                if bones != count || h.len() != 20 + 12 * count {
                    return Err("HAnim and Skin bone counts differ".into());
                }
                for b in h[20..].chunks_exact(12) {
                    let idx = word(b, 4)?;
                    if idx >= count || ids[idx].replace(word(b, 0)? as u32).is_some() {
                        return Err("invalid HAnim palette".into());
                    }
                }
            }
        }
        let ids = ids
            .into_iter()
            .collect::<Option<Vec<_>>>()
            .ok_or("missing HAnim hierarchy")?;
        if frame != nf || ids.iter().any(|id| !nodes.contains(id)) {
            return Err("missing HAnim node frames".into());
        }
        Ok(Self {
            mesh,
            matrices,
            influences,
            ids,
        })
    }

    pub fn summary(&self) -> serde_json::Value {
        let mut bounds = Aabb::empty();
        for &p in &self.mesh.vertices {
            bounds.min = bounds.min.min(p);
            bounds.max = bounds.max.max(p);
        }
        serde_json::json!({"vertices":self.mesh.vertices.len(),"triangles":self.mesh.faces.len(),
            "bone_ids":self.ids,"bones":self.ids.len(),"min":bounds.min.to_array(),"max":bounds.max.to_array()})
    }

    /// Dump the actual palette indices, not the animation node IDs.
    pub fn weights(&self) -> Overrides {
        self.influences
            .iter()
            .enumerate()
            .map(|(i, v)| {
                (
                    i,
                    v.bones
                        .into_iter()
                        .zip(v.weights)
                        .filter(|(_, w)| *w > 0.)
                        .collect(),
                )
            })
            .collect()
    }

    fn transfer(
        &self,
        points: &[Vec3],
        overrides: &Overrides,
        keep: bool,
    ) -> Result<Vec<Influence>> {
        if overrides.keys().any(|&i| i >= points.len()) {
            return Err("weight override outside mesh".into());
        }
        let tris: Vec<_> = self
            .mesh
            .faces
            .iter()
            .map(|tri| tri.map(|i| self.mesh.vertices[i]))
            .collect();
        let bvh = Bvh4::build(
            tris.len(),
            |i| {
                let [a, b, c] = tris[i];
                Aabb {
                    min: a.min(b).min(c),
                    max: a.max(b).max(c),
                }
            },
            |i| tris[i][0] + tris[i][1] + tris[i][2],
        );
        let mut result = Vec::with_capacity(points.len());
        for (i, &p) in points.iter().enumerate() {
            if let Some(edit) = overrides.get(&i) {
                if edit.len() > 4 {
                    return Err(format!("vertex {i}: maximum four influences"));
                }
                result.push(blend(edit.iter().copied(), self.ids.len())?);
                continue;
            }
            if keep {
                result.push(self.influences[i]);
                continue;
            }
            let mut nearest = None;
            let mut limit = 0.25_f64.powi(2);
            bvh.traverse_closest(&Aabb { min: p, max: p }, &mut limit, true, |leaf, best| {
                for &index in leaf {
                    let j = index as usize;
                    if let Some((distance, w)) = closest_barycentric_on_tri(p, &tris[j]) {
                        if distance <= *best {
                            *best = distance;
                            nearest = Some((j, w));
                        }
                    }
                }
                false
            });
            let (j,bary)=nearest.ok_or_else(||format!("vertex {i} farther than 0.25 m from rig; align bind pose, check --z-up or supply weights"))?;
            let items = self.mesh.faces[j]
                .into_iter()
                .zip(bary)
                .flat_map(|(v, factor)| {
                    let w = self.influences[v];
                    w.bones
                        .into_iter()
                        .zip(w.weights.map(|x| x * factor as f32))
                });
            result.push(blend(items, self.ids.len())?);
        }
        Ok(result)
    }

    /// Bind a static DFF in the template's rest pose, or edit the original skin in place in memory.
    pub fn bind(&self, target: Option<&[u8]>, z_up: bool, edits: &Overrides) -> Result<Vec<u8>> {
        let mut other;
        let mesh = if let Some(bytes) = target {
            other = Mesh::parse(bytes)?;
            if chunks(one(other.geometry, 3)?)?
                .iter()
                .any(|p| p.0 == 0x116)
            {
                return Err("--mesh expects a static DFF".into());
            }
            if z_up {
                for p in &mut other.vertices {
                    *p = Vec3::new(p.z, -p.y, p.x);
                }
            }
            &other
        } else {
            if z_up {
                return Err("--z-up requires --mesh".into());
            }
            &self.mesh
        };
        let weights = self.transfer(&mesh.vertices, edits, target.is_none())?;
        let mut used = std::collections::BTreeSet::new();
        let mut max = 0;
        for w in &weights {
            let active: Vec<_> = w
                .bones
                .into_iter()
                .zip(w.weights)
                .filter(|v| v.1 > 0.)
                .map(|v| v.0)
                .collect();
            max = max.max(active.len());
            used.extend(active);
        }
        let mut data = one(mesh.geometry, 1)?.to_vec();
        if z_up {
            // Rotate bounding sphere center, positions and normals. Radius is unchanged.
            let (prefix, vectors) = data.split_at_mut(mesh.offset);
            for v in prefix[mesh.offset - 24..mesh.offset - 12]
                .chunks_exact_mut(12)
                .chain(vectors.chunks_exact_mut(12))
            {
                let x = number(v, 0)?;
                let y = number(v, 4)?;
                let z = number(v, 8)?;
                v[..4].copy_from_slice(&z.to_le_bytes());
                v[4..8].copy_from_slice(&(-y).to_le_bytes());
                v[8..].copy_from_slice(&x.to_le_bytes());
            }
        }
        let mats = one(mesh.geometry, 8)?;
        let plugins = chunks(one(mesh.geometry, 3)?)?;
        let clump = chunks(self.mesh.clump)?;
        let mut out = Stream::default();
        out.chunk(16, |s| {
            for (id, body) in clump {
                if id != 26 {
                    s.chunk(id, |s| s.0.extend_from_slice(body));
                    continue;
                }
                s.chunk(26, |s| {
                    s.chunk(1, |s| s.words(&[1]));
                    s.chunk(15, |s| {
                        s.chunk(1, |s| s.0.extend_from_slice(&data));
                        s.chunk(8, |s| s.0.extend_from_slice(mats));
                        s.chunk(3, |s| {
                            for &(k, p) in &plugins {
                                if k != 0x116 {
                                    s.chunk(k, |s| s.0.extend_from_slice(p));
                                }
                            }
                            s.chunk(0x116, |s| {
                                s.0.extend([self.ids.len() as u8, used.len() as u8, max as u8, 0]);
                                s.0.extend(used.iter().copied());
                                for v in &weights {
                                    s.0.extend(v.bones);
                                }
                                for v in &weights {
                                    s.floats(&v.weights);
                                }
                                s.0.extend_from_slice(self.matrices);
                                s.words(&[0; 3]);
                            });
                        });
                    });
                });
            }
        });
        Ok(out.0)
    }
}
