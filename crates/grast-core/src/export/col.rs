//! GTA SA COL3 triangle collision. Offsets are relative to the end of the FourCC.
use super::{export_indexed_triangles_mapped, PolyMesh, Unit};

pub(crate) fn encode<'a>(
    meshes: impl IntoIterator<Item = &'a PolyMesh>,
    unit: Unit,
    name: &str,
) -> Result<Vec<u8>, String> {
    if name.is_empty()
        || name.len() > 21
        || !name
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"_-".contains(&c))
    {
        return Err("COL: use a model name of 1-21 ASCII letters, digits, '-' or '_'".into());
    }
    let mut vertices = Vec::new();
    let mut faces = Vec::new();
    let mut lo = [i16::MAX; 3];
    let mut hi = [i16::MIN; 3];
    for mesh in meshes {
        let base = vertices.len();
        if base + mesh.verts.len() > 65535 {
            return Err("COL: simplify collision to at most 65535 vertices".into());
        }
        let tris = export_indexed_triangles_mapped(mesh, |v| v * unit.meters_per_unit());
        for xyz in tris.positions.chunks_exact(3) {
            let mut p = [0i16; 3];
            for i in 0..3 {
                let q = (xyz[i] * 128.).round();
                if !(-32768.0..=32767.0).contains(&q) {
                    return Err("COL: position outside fixed-point range [-256, 256) metres".into());
                }
                p[i] = q as i16;
                lo[i] = lo[i].min(p[i]);
                hi[i] = hi[i].max(p[i]);
            }
            vertices.push(p);
        }
        for t in tris.indices.chunks_exact(3) {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| base + i as usize);
            let edge = |v: usize| -> [i64; 3] {
                std::array::from_fn(|i| i64::from(vertices[v][i]) - i64::from(vertices[a][i]))
            };
            let (u, v) = (edge(b), edge(c));
            if (0..3).all(|i| u[i] * v[(i + 1) % 3] == u[(i + 1) % 3] * v[i]) {
                return Err(
                    "COL: triangle collapsed at 1/128 m resolution; simplify collision".into(),
                );
            }
            if faces.len() == 65535 {
                return Err("COL: simplify collision to at most 65535 triangles".into());
            }
            // GTA collision uses clockwise winding.
            faces.push([a as u16, c as u16, b as u16]);
        }
    }
    if faces.is_empty() {
        return Err("COL: no triangles".into());
    }
    const HEADER: usize = 120;
    let face_start = (HEADER + vertices.len() * 6).next_multiple_of(4);
    let size = face_start + faces.len() * 8;
    let mut out = vec![0u8; HEADER];
    out[..4].copy_from_slice(b"COL3");
    out[4..8].copy_from_slice(&((size - 8) as u32).to_le_bytes());
    out[8..8 + name.len()].copy_from_slice(name.as_bytes());
    let min = lo.map(|x| f32::from(x) / 128.);
    let max = hi.map(|x| f32::from(x) / 128.);
    let center: [f32; 3] = std::array::from_fn(|i| (min[i] + max[i]) * 0.5);
    let radius = (0..3)
        .map(|i| (max[i] - center[i]).powi(2))
        .sum::<f32>()
        .sqrt();
    for (slot, f) in out[32..72]
        .chunks_exact_mut(4)
        .zip(min.into_iter().chain(max).chain(center).chain([radius]))
    {
        slot.copy_from_slice(&f.to_le_bytes());
    }
    out[76..78].copy_from_slice(&(faces.len() as u16).to_le_bytes());
    out[80..84].copy_from_slice(&2u32.to_le_bytes());
    out[96..100].copy_from_slice(&((HEADER - 4) as u32).to_le_bytes());
    out[100..104].copy_from_slice(&((face_start - 4) as u32).to_le_bytes());
    for p in vertices {
        for x in p {
            out.extend(x.to_le_bytes());
        }
    }
    out.resize(face_start, 0);
    for face in faces {
        for i in face {
            out.extend(i.to_le_bytes());
        }
        out.extend([0, 0xff]); // Default surface, full day/night brightness.
    }
    Ok(out)
}
