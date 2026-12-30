use grast_core::export::skin::{Overrides, Rig};
use std::fs::File;
use std::io::{Read, Write};

fn read(path: &str) -> Result<Vec<u8>, String> {
    let mut data = Vec::new();
    let limit = grast_core::import::max_import_bytes();
    File::open(path)
        .and_then(|f| f.take(limit as u64 + 1).read_to_end(&mut data))
        .map_err(|e| format!("{path}: {e}"))?;
    if data.len() > limit {
        return Err(format!("{path}: exceeds {limit} bytes"));
    }
    Ok(data)
}

fn save(path: &str, data: &[u8]) -> Result<(), String> {
    let mut file = File::create_new(path).map_err(|e| format!("{path}: {e}"))?;
    file.write_all(data).map_err(|e| format!("{path}: {e}"))
}

pub fn run(args: &[String]) -> Result<String, String> {
    let mut args = args.iter().map(String::as_str);
    let template = args
        .next()
        .ok_or("expected rig DFF; see grast help skin")?;
    let (mut mesh, mut edits, mut dump, mut out) = (None, None, None, None);
    let mut z_up = false;
    while let Some(flag) = args.next() {
        let slot = match flag {
            "--mesh" => &mut mesh,
            "--weights" => &mut edits,
            "--dump" => &mut dump,
            "--out" | "-o" => &mut out,
            "--z-up" if !z_up => {
                z_up = true;
                continue;
            }
            _ => return Err(format!("invalid or duplicate option {flag}")),
        };
        if slot.is_some() {
            return Err(format!("duplicate {flag}"));
        }
        *slot = Some(
            args.next()
                .filter(|s| !s.starts_with("--"))
                .ok_or_else(|| format!("missing value for {flag}"))?,
        );
    }
    if out.is_none() && (mesh.is_some() || edits.is_some() || z_up) {
        return Err("binding requires --out".into());
    }
    let data = read(template)?;
    let rig = Rig::read(&data)?;
    let bound;
    let result = if let Some(path) = out {
        let target = mesh.map(read).transpose()?;
        let weights: Overrides = if let Some(file) = edits {
            serde_json::from_slice(&read(file)?).map_err(|e| format!("{file}: {e}"))?
        } else {
            Overrides::new()
        };
        bound = rig.bind(target.as_deref(), z_up, &weights)?;
        let checked = Rig::read(&bound)?;
        save(path, &bound)?;
        checked
    } else {
        rig
    };
    if let Some(path) = dump {
        save(
            path,
            &serde_json::to_vec(&result.weights()).map_err(|e| e.to_string())?,
        )?;
    }
    Ok(result.summary().to_string())
}
