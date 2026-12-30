# Dokumentasi Grast

Mulai dari [panduan Grast](grast.md), [setup sbx](../README.md), [CLI](reference/cli.md), [API dan MCP](reference/apis.md) dan [bahasa serta format](reference/language-and-formats.md). Untuk skin karakter, baca [panduan skin](skin.md).

## Workspace

- `crates/grast-core` — geometri, material, UV, render dan ekspor (termasuk DFF, TXD, COL3, GLB)
- `crates/grast-lang` — evaluator Grast-Pipe
- `crates/grast-cli` — binary `grast` (`eval`, `lint`, `inspect`, `convert`, `spec`, `skin`)
- `crates/grast-mcp` — server stdio JSON-RPC 2.0 (`eval`, `inspect`, `tx`, `export`)

## Aset

- `examples/` — skrip contoh, termasuk [pembatas jalan](examples/barrier.grast), [patok jalan](examples/bollard.grast) dan [body](examples/body.grast)
- `grammar/grast_pipe.gbnf` — grammar GBNF untuk decoding terbatas
- `skills/grast/SKILL.md` — resep alur kerja agent
- `sandbox/grast.py` — pembungkus Python tanpa dependensi
