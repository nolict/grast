use grast_core::export::skin::{Overrides, Rig};
use std::process::Command;

fn words(xs: &[u32]) -> Vec<u8> {
    xs.iter().flat_map(|x| x.to_le_bytes()).collect()
}
fn chunk(id: u32, buf: Vec<u8>) -> Vec<u8> {
    let mut output = words(&[id, buf.len() as u32, 0x1803ffff]);
    output.extend(buf);
    output
}
fn floats(xs: &[f32]) -> Vec<u8> {
    xs.iter().flat_map(|x| x.to_le_bytes()).collect()
}

// A synthetic two-bone triangle. The target adds a fourth vertex midway along the first edge.
fn fixture(rigged: bool, z_up: bool) -> Vec<u8> {
    let mut points = vec![[0., 0., 0.], [1., 0., 0.], [0., 1., 0.]];
    let indices: Vec<u32> = if rigged {
        vec![0, 1, 2]
    } else {
        points.push([0.5, 0., 0.]);
        vec![0, 3, 2, 3, 1, 2]
    };
    let n = points.len() as u32;
    let mut geo = words(&[0x72, indices.len() as u32 / 3, n, 1]);
    for t in indices.chunks_exact(3) {
        geo.extend(words(&[t[1] | (t[0] << 16), t[2] << 16]));
    }
    geo.extend(floats(&[0., 0., 0., 1.]));
    geo.extend(words(&[1, 1]));
    for [x, y, z] in points {
        geo.extend(floats(&if z_up { [z, -y, x] } else { [x, y, z] }));
    }
    for _ in 0..n {
        geo.extend(floats(&if z_up { [1., 0., 0.] } else { [0., 0., 1.] }));
    }
    let mut bin = words(&[0, 1, indices.len() as u32, indices.len() as u32, 0]);
    bin.extend(words(&indices));
    let mut plugins = chunk(0x50e, bin);
    let mut frames = words(&[2]);
    let identity = floats(&[1., 0., 0., 0., 1., 0., 0., 0., 1., 0., 0., 0.]);
    for p in [u32::MAX, 0] {
        frames.extend(&identity);
        frames.extend(words(&[p, 0]));
    }
    let mut frames = chunk(1, frames);
    if rigged {
        frames.extend(chunk(
            3,
            chunk(0x11e, words(&[256, 0, 2, 0, 36, 0, 0, 0, 21, 1, 1])),
        ));
        frames.extend(chunk(3, chunk(0x11e, words(&[256, 21, 0]))));
        let mut skin = vec![2, 2, 1, 0, 0, 1];
        skin.extend([0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0]);
        for _ in 0..3 {
            skin.extend(floats(&[1., 0., 0., 0.]));
        }
        for _ in 0..2 {
            skin.extend(floats(&[
                1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.,
            ]));
        }
        skin.extend([0; 12]);
        plugins.extend(chunk(0x116, skin));
    } else {
        frames.extend(chunk(3, vec![]));
        frames.extend(chunk(3, vec![]));
    }
    let material = chunk(
        7,
        [
            chunk(1, words(&[0, u32::MAX, 0, 0, 0x3f800000, 0, 0x3f800000])),
            chunk(3, vec![]),
        ]
        .concat(),
    );
    let materials = chunk(8, [chunk(1, words(&[1, u32::MAX])), material].concat());
    let geo = chunk(15, [chunk(1, geo), materials, chunk(3, plugins)].concat());
    let atomic = chunk(
        20,
        [
            chunk(1, words(&[0, 0, 5, 0])),
            chunk(3, chunk(0x1f, words(&[0x116, 1]))),
        ]
        .concat(),
    );
    chunk(
        16,
        [
            chunk(1, words(&[1, 0, 0])),
            chunk(14, frames),
            chunk(26, [chunk(1, words(&[1])), geo].concat()),
            atomic,
            chunk(3, vec![]),
        ]
        .concat(),
    )
}

#[test]
fn transfer_interpolates_and_preserves_hierarchy() {
    let bytes = fixture(true, false);
    let rig = Rig::read(&bytes).expect("rig");
    assert_eq!(rig.summary()["bone_ids"], serde_json::json!([0, 21]));
    for z_up in [false, true] {
        let out = rig
            .bind(Some(&fixture(false, z_up)), z_up, &Overrides::new())
            .expect("bind");
        let checked = Rig::read(&out).expect("round trip");
        assert_eq!(checked.weights()[&3], [(0, 0.5), (1, 0.5)]);
        assert_eq!(checked.summary()["max"], serde_json::json!([1.0, 1.0, 0.0]));
    }
    let bad = Overrides::from([(0, vec![(2, 1.)])]);
    assert!(rig.bind(None, false, &bad).is_err());
    assert!(rig
        .bind(None, false, &Overrides::from([(0, vec![(1, 0.)])]))
        .is_err());
    assert!(Rig::read(&bytes[..bytes.len() - 1]).is_err());
    assert!(Rig::read(&fixture(false, false)).is_err());
    let mut bad = bytes.clone();
    let start = bad
        .windows(4)
        .position(|s| s == [2, 2, 1, 0])
        .expect("skin header");
    bad[start + 18..start + 22].copy_from_slice(&f32::NAN.to_le_bytes());
    assert!(Rig::read(&bad).is_err());
}

#[test]
fn cli_applies_manual_weights_and_refuses_overwrite() {
    let dir = std::env::temp_dir().join(format!("grast-skin-{}", std::process::id()));
    std::fs::create_dir(&dir).expect("test dir");
    let template = fixture(true, false);
    std::fs::write(dir.join("rig.dff"), &template).expect("template");
    std::fs::write(dir.join("edit.json"), r#"{"0":[[1,0.8],[0,0.2]]}"#).expect("weights");
    let run = |out: &str| {
        Command::new(env!("CARGO_BIN_EXE_grast"))
            .current_dir(&dir)
            .args([
                "skin",
                "rig.dff",
                "--weights",
                "edit.json",
                "--out",
                out,
                "--dump",
                "result.json",
            ])
            .output()
            .expect("skin")
    };
    let result = run("bound.dff");
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let edited: Overrides =
        serde_json::from_slice(&std::fs::read(dir.join("result.json")).expect("dump"))
            .expect("json");
    assert_eq!(edited[&0], [(1, 0.8), (0, 0.2)]);
    assert!(!run("rig.dff").status.success());
    assert_eq!(
        std::fs::read(dir.join("rig.dff")).expect("original"),
        template
    );
    std::fs::remove_dir_all(dir).expect("cleanup");
}
