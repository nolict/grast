# Arsitektur dan pengujian Grast

## Keputusan arsitektur

Grast memakai workspace Rust edisi 2021 dengan minimum 1.82 sesuai Cargo.toml. mise.toml memilih stable. Cargo.lock mengunci dependensi.

CLI dan MCP menerima perintah. grast-lang mengevaluasi Grast-Pipe. grast-core menangani geometri, material, UV, render dan ekspor. Nama crate, binary dan sintaks tetap sama untuk menjaga kompatibilitas skrip.

Exporter DFF memakai triangulasi dan pemisahan vertex yang sama dengan GLB. DFF mempertahankan sumbu Z dan menggabungkan part menjadi satu atomic RenderWare 3.6.0.3. GLB mempertahankan part terpisah untuk Blender. Modul CAD tambahan, FEM, sheet metal, cetak 3D, HTTP dan WASM keluar dari workspace.

## Verifikasi

Setelah [setup](../README.md), jalankan dari host.

```sh
sbx --cloud exec -w "$work" build cargo fmt --all -- --check
sbx --cloud exec -w "$work" build cargo check --workspace --locked
sbx --cloud exec -w "$work" build cargo clippy --workspace --locked --all-targets -- -D warnings
sbx --cloud exec -w "$work" build cargo test --workspace --locked --profile ci
sbx --cloud exec -w "$work" build cargo build --release --locked
```

Jalankan contoh di README. Periksa enam bagian, tinggi 1 m, 72 segitiga dan dua papan bergaris kuning-hitam. DFF harus memiliki dua referensi ke `hazard`, TXD satu raster 128×128 dan COL3 satu model `barrier` dengan 48 vertex. Tes integrasi di `crates/grast-cli/tests/dff.rs` memeriksa struktur biner. Periksa juga aset di game sebelum distribusi.
