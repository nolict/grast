<p align="center">
  <a href="README.md">English</a> · <a href="README.id.md"><strong>Bahasa Indonesia</strong></a>
</p>

<p align="center">
  <img src="assets/logo/grast-icon.svg" width="112" alt="Grast">
</p>

<h1 align="center">Grast</h1>

<p align="center">
  Modelling 3D headless untuk aset statis dan skin karakter GTA San Andreas PC.<br>
  Satu skrip -> DFF, TXD, COL3, GLB dan preview PNG. Kernel Rust murni, CLI dan server MCP.
</p>

<p align="center">
  <a href="#build-sendiri"><strong>Build sendiri</strong></a> ·
  <a href="AGENTS.md">Aturan agen</a> ·
  <a href="skills/grast/SKILL.md">Skill</a> ·
  <a href="#verifikasi">Verifikasi</a>
</p>

## Yang dibuat

| Aset | Output | Status |
| --- | --- | --- |
| Objek statis | `.dff` `.txd` `.col` `.glb` `.png` | Eksperimental |
| Skin karakter | `.dff` ber-skeleton lewat `grast skin` | Eksperimental |

Exporter menulis DFF RenderWare 3.6.0.3: posisi dalam meter, Z sebagai atas, satu mesh atomik dengan kelompok material. TXD menyimpan satu raster BGRA 32-bit per tekstur untuk Direct3D 9. COL3 menyimpan segitiga mesh dengan permukaan default. GLB mempertahankan part terpisah untuk Blender. Uji setiap aset di game sebelum distribusi.

## Contoh

`examples/barrier.grast` memasang `examples/hazard.png` pada dua papan:

```bash
grast eval --strict --critique --profile visual --scene \
  --out barrier.txd,barrier.col,barrier.dff,barrier.glb \
  --render barrier.png --view quad --size 768 examples/barrier.grast
```

Jalankan dari root repo karena path tekstur relatif terhadap direktori kerja. Pembatas jalan punya enam bagian, tinggi 1 m dan 72 segitiga. DFF mereferensikan `hazard` dua kali, TXD berisi satu raster 128x128, COL3 berisi satu model `barrier` dengan 48 vertex.

Untuk objek tanpa gambar seperti `examples/bollard.grast`, hilangkan `.txd` dari `--out`.

## Build sendiri

Semua build, Cargo, lint, tes dan binary proyek dijalankan di Docker Sandboxes Cloud. Periksa sandbox, salin sumber terbaru dan build di sana.

```bash
sbx --cloud ls

set -eo pipefail
work=$(sbx --cloud exec build bash -c 'mktemp -d "$HOME/grast.XXXXXXXX"')
echo "$work"
tar -czf - Cargo.toml Cargo.lock clippy.toml crates grammar examples skills docs scripts |
  sbx --cloud exec -i -w "$work" build tar -xzf -
sbx --cloud exec -w "$work" build cargo build --locked --release
```

Binary ada di `$work/target/release/grast` dan `$work/target/release/grast-mcp`.

## Verifikasi

```sh
sbx --cloud exec -w "$work" build cargo fmt --all -- --check
sbx --cloud exec -w "$work" build cargo check --workspace --locked
sbx --cloud exec -w "$work" build cargo clippy --workspace --locked --all-targets -- -D warnings
sbx --cloud exec -w "$work" build cargo test --workspace --locked --profile ci
sbx --cloud exec -w "$work" build cargo build --release --locked
```

Lalu jalankan contoh di atas dan periksa enam bagian, tinggi 1 m, 72 segitiga dan dua papan bergaris hazard. Struktur biner diperiksa oleh `crates/grast-cli/tests/dff.rs`.

## Workspace

| Path | Fungsi |
| --- | --- |
| `crates/grast-core` | Kernel mesh, boolean, bevel, UV, query spasial, renderer PNG, impor/ekspor |
| `crates/grast-lang` | Evaluator `Grast-Pipe` |
| `crates/grast-cli` | CLI `grast`: `eval`, `lint`, `inspect`, `convert`, `spec`, `skin` |
| `crates/grast-mcp` | Server stdio JSON-RPC 2.0 `grast-mcp`: `eval`, `inspect`, `tx`, `export` |
| `examples/` | Skrip modelling dan tekstur |
| `grammar/` | Grammar GBNF untuk decoding terbatas |
| `skills/grast/` | Resep alur kerja agent |
| `sandbox/` | Pembungkus Python tanpa dependensi |

Lihat [docs/grast.md](docs/grast.md), [referensi CLI](docs/reference/cli.md), [referensi MCP](docs/reference/apis.md) dan [panduan skin](docs/skin.md).

## Kontribusi

Baca [AGENTS.md](AGENTS.md) dan [CONTRIBUTING.md](CONTRIBUTING.md). Perubahan wajib lolos verifikasi sbx di atas.

## Lisensi

Grast dirilis dengan [MIT License](LICENSE).
