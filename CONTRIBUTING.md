# Kontribusi Grast

Ikuti [aturan proyek](AGENTS.md) dan [verifikasi di sbx](docs/grast.md). Semua build, lint dan tes dijalankan lewat Docker Sandboxes (`sbx --cloud exec`), bukan di host.

## Struktur

- `crates/grast-core` — kernel mesh, boolean, ops, UV, query spasial, renderer preview, impor/ekspor
- `crates/grast-lang` — DSL `Grast-Pipe`
- `crates/grast-cli` — binary `grast`
- `crates/grast-mcp` — server MCP stdio

## Batasan

1. **Kernel tetap kecil:** dependensi minimal, tanpa GPU.
2. **MCP tetap 4 tools:** `eval`, `inspect`, `tx`, `export`.
3. **Solid tertutup secara default:** `--strict` menolak non-manifold, boundary terbuka, winding terbalik, `NaN`, dan volume nol.
4. **Fokus GTA San Andreas:** tambahan di luar modelling aset statis dan skin karakter tidak masuk repo ini.

## Lisensi

Grast berlisensi [MIT](LICENSE).
