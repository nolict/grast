use std::process::Command;

fn word(data: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes(data[offset..offset + 4].try_into().expect("word"))
}

fn chunk<'a>(data: &mut &'a [u8], id: u32) -> &'a [u8] {
    assert_eq!(word(data, 0), id);
    assert_eq!(word(data, 8), 0x1803ffff);
    let (body, rest) = data[12..].split_at(word(data, 4) as usize);
    *data = rest;
    body
}

#[test]
fn static_scene_has_consistent_renderware_meshes() {
    let path = std::env::temp_dir().join(format!("bollard-{}.dff", std::process::id()));
    let result = Command::new(env!("CARGO_BIN_EXE_grast"))
        .args(["eval", "--strict", "--scene", "--out"])
        .arg(&path)
        .arg(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../examples/bollard.grast"
        ))
        .output()
        .expect("eval");
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let bytes = std::fs::read(&path).expect("DFF");
    std::fs::remove_file(path).expect("cleanup");
    let mut file = bytes.as_slice();
    let mut clump = chunk(&mut file, 0x10);
    assert!(file.is_empty());
    assert_eq!(word(chunk(&mut clump, 1), 0), 1);
    chunk(&mut clump, 14);
    let mut list = chunk(&mut clump, 26);
    assert_eq!(word(chunk(&mut list, 1), 0), 1);
    let mut geometry = chunk(&mut list, 15);
    assert!(list.is_empty());
    let data = chunk(&mut geometry, 1);
    let triangles = word(data, 4) as usize;
    let vertices = word(data, 8) as usize;
    // Three cylinders, each with 32 quads and two 32-sided caps.
    assert_eq!(triangles, 3 * (32 * 2 + 2 * (32 - 2)));
    let uv_sets = (word(data, 0) >> 16) & 255;
    let faces = 16 + uv_sets as usize * vertices * 8;
    let positions = faces + triangles * 8 + 24;
    assert_eq!(data.len(), positions + vertices * 24);
    let height = (0..vertices)
        .map(|i| f32::from_bits(word(data, positions + i * 12 + 8)))
        .fold(0.0, f32::max);
    assert!((height - 0.9).abs() < 1e-6);
    let mut materials = chunk(&mut geometry, 8);
    assert_eq!(word(chunk(&mut materials, 1), 0), 3);
    for _ in 0..3 {
        chunk(&mut materials, 7);
    }
    assert!(materials.is_empty());
    let mut extensions = chunk(&mut geometry, 3);
    let bin = chunk(&mut extensions, 0x50e);
    assert_eq!(word(bin, 4), 3);
    assert_eq!(word(bin, 8), (triangles * 3) as u32);
    let mut offset = 12;
    let mut face = faces;
    for mat in 0..3 {
        let indices = word(bin, offset);
        assert_eq!(word(bin, offset + 4), mat);
        offset += 8;
        for _ in 0..indices / 3 {
            let ab = word(data, face);
            let cm = word(data, face + 4);
            assert_eq!(cm & 65535, mat);
            for i in [ab >> 16, ab & 65535, cm >> 16] {
                assert!(i < vertices as u32);
                assert_eq!(word(bin, offset), i);
                offset += 4;
            }
            face += 8;
        }
    }
    assert_eq!(offset, bin.len());
    assert_eq!(face, faces + triangles * 8);
    chunk(&mut clump, 20);
    chunk(&mut clump, 3);
    assert!(clump.is_empty());
}

#[test]
fn barrier_bundle_links_two_materials_to_one_raster() {
    let dir = std::env::temp_dir().join(format!("grast-gta-{}", std::process::id()));
    std::fs::create_dir(&dir).expect("test dir");
    let paths = ["dff", "col", "txd"].map(|ext| dir.join(format!("barrier.{ext}")));
    let mut command = Command::new(env!("CARGO_BIN_EXE_grast"));
    command
        .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
        .args(["eval", "--strict", "--scene", "examples/barrier.grast"]);
    for p in &paths {
        command.arg("--out").arg(p);
    }
    let result = command.output().expect("run eval");
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let [dff, col, txd] = paths.map(|p| {
        let bytes = std::fs::read(&p).expect("output");
        std::fs::remove_file(p).expect("cleanup");
        bytes
    });
    std::fs::remove_dir(dir).expect("empty test dir");
    assert_eq!(&col[..4], b"COL3");
    assert_eq!(word(&col, 4) as usize + 8, col.len());
    assert_eq!(&col[8..16], b"barrier\0");
    assert_eq!(word(&col, 76), 72);
    assert_eq!(word(&col, 80), 2);
    assert_eq!(f32::from_bits(word(&col, 52)), 1.);
    let vertices = word(&col, 96) as usize + 4;
    let faces = word(&col, 100) as usize + 4;
    assert_eq!(vertices, 120);
    assert_eq!(faces - vertices, 48 * 6);
    assert_eq!(col.len() - faces, 72 * 8);
    for f in col[faces..].chunks_exact(8) {
        for i in [0, 2, 4] {
            assert!(u16::from_le_bytes([f[i], f[i + 1]]) < 48);
        }
    }
    let mut file = txd.as_slice();
    let mut dictionary = chunk(&mut file, 0x16);
    assert!(file.is_empty());
    assert_eq!(word(chunk(&mut dictionary, 1), 0), 0x20001);
    let mut native = chunk(&mut dictionary, 0x15);
    let raster = chunk(&mut native, 1);
    assert_eq!(word(raster, 0), 9);
    assert_eq!(&raster[8..15], b"hazard\0");
    assert_eq!(word(raster, 76), 21);
    assert_eq!(word(raster, 80), 128 | (128 << 16));
    assert_eq!(word(raster, 88), 128 * 128 * 4);
    assert_eq!(raster.len(), 92 + 128 * 128 * 4);
    assert_eq!(&raster[92..96], &[25, 188, 254, 255]);
    chunk(&mut native, 3);
    chunk(&mut dictionary, 3);
    assert!(native.is_empty() && dictionary.is_empty());
    let mut clump = chunk(&mut dff.as_slice(), 16);
    chunk(&mut clump, 1);
    chunk(&mut clump, 14);
    let mut list = chunk(&mut clump, 26);
    chunk(&mut list, 1);
    let mut geometry = chunk(&mut list, 15);
    let data = chunk(&mut geometry, 1);
    assert_eq!(word(data, 0), 0x10076);
    assert_eq!(word(data, 4), 72);
    let mut materials = chunk(&mut geometry, 8);
    let count = word(chunk(&mut materials, 1), 0);
    let mut textured = 0;
    for _ in 0..count {
        let mut material = chunk(&mut materials, 7);
        if word(chunk(&mut material, 1), 12) == 1 {
            let mut texture = chunk(&mut material, 6);
            assert_eq!(word(chunk(&mut texture, 1), 0), word(raster, 4));
            assert_eq!(chunk(&mut texture, 2), &raster[8..16]);
            textured += 1;
        }
    }
    assert_eq!(textured, 2);
}
