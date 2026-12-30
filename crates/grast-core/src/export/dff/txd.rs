//! PC texture dictionary, D3D9 A8R8G8B8, one uncompressed level.
use super::{PolyMesh, Stream};
use crate::Texture;
use std::{collections::BTreeMap, path::Path};

pub(super) const SAMPLER: u32 = 0x1102; // linear filtering, wrap both axes
use crate::texture::decode;

#[derive(Default)]
pub(super) struct Dictionary<'a>(BTreeMap<String, &'a Texture>);

impl<'a> Dictionary<'a> {
    pub(super) fn register(
        &mut self,
        mesh: &'a PolyMesh,
        gid: usize,
    ) -> Result<Option<String>, String> {
        let Some(tex) = mesh
            .materials
            .get(gid)
            .and_then(|m| m.base_color_tex.as_ref())
        else {
            return Ok(None);
        };
        let name = Path::new(&tex.name)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        if name.is_empty()
            || name.len() > 31
            || !name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"_-".contains(&b))
        {
            return Err(format!(
                "TXD: use 1-31 ASCII letters, digits, '_' or '-' for texture '{}'",
                tex.name
            ));
        }
        if let Some(old) = self.0.insert(name.clone(), tex) {
            if old.data != tex.data {
                return Err(format!("TXD: different images share the name '{name}'"));
            }
        }
        Ok(Some(name))
    }
}

pub(crate) fn encode<'a>(
    meshes: impl IntoIterator<Item = &'a PolyMesh>,
) -> Result<Vec<u8>, String> {
    let mut dict = Dictionary::default();
    for mesh in meshes {
        if mesh.materials.is_empty() {
            continue;
        }
        let mut seen = vec![false; mesh.materials.len()];
        for f in &mesh.faces {
            let id = (f.mat_id as usize).min(mesh.materials.len() - 1);
            if !seen[id] {
                dict.register(mesh, id)?;
                seen[id] = true;
            }
        }
    }
    let count = u16::try_from(dict.0.len()).map_err(|_| "TXD: too many textures")?;
    if count == 0 {
        return Err("TXD: no base-color textures; use mat(texture=...)".into());
    }
    let mut out = Stream::default();
    out.words(&[0x16, 0, 0x1803_ffff]);
    out.chunk(1, |s| s.words(&[u32::from(count) | (2 << 16)]));
    for (name, tex) in dict.0 {
        let (w, h, pixels) = decode(tex).map_err(|e| format!("TXD '{name}': {e}"))?;
        if out.0.len() + pixels.len() > 128 * 1024 * 1024 {
            return Err("TXD exceeds 128 MiB".into());
        }
        let alpha = pixels.chunks_exact(4).any(|p| p[3] != 255);
        out.chunk(0x15, |s| {
            s.chunk(1, |s| {
                s.words(&[9, SAMPLER]);
                let mut names = [0u8; 64];
                names[..name.len()].copy_from_slice(name.as_bytes());
                s.0.extend(names);
                s.words(&[0x0500, 21, w | (h << 16)]);
                s.0.extend([32, 1, 4, u8::from(alpha)]);
                s.words(&[pixels.len() as u32]);
                s.0.extend(pixels);
            });
            s.chunk(3, |_| {});
        });
    }
    out.chunk(3, |_| {});
    let len = (out.0.len() - 12) as u32;
    out.0[4..8].copy_from_slice(&len.to_le_bytes());
    Ok(out.0)
}
