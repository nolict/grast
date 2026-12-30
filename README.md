<p align="center">
  <a href="README.md"><strong>English</strong></a> · <a href="README.id.md">Bahasa Indonesia</a>
</p>

<p align="center">
  <img src="assets/logo/grast-icon.svg" width="112" alt="Grast">
</p>

<h1 align="center">Grast</h1>

<p align="center">
  Headless 3D modelling for static assets and character skin GTA San Andreas PC.<br>
  One script -> DFF, TXD, COL3, GLB and PNG preview. Pure-Rust kernel, CLI and MCP server.
</p>

<p align="center">
  <a href="#build-it-yourself"><strong>Build it yourself</strong></a> ·
  <a href="AGENTS.md">Agent rules</a> ·
  <a href="skills/grast/SKILL.md">Skill</a> ·
  <a href="#verification">Verification</a>
</p>

## What it makes

| Asset | Output | Status |
| --- | --- | --- |
| Static object | `.dff` `.txd` `.col` `.glb` `.png` | Experimental |
| Character skin | skinned `.dff` via `grast skin` | Experimental |

The exporter writes RenderWare 3.6.0.3 DFF: positions in meters, Z-up, one atomic mesh with material groups. TXD stores one 32-bit BGRA raster per texture for Direct3D 9. COL3 stores triangles with the default surface. GLB keeps parts separate for Blender. Test every asset in game before distribution.

## Example

`examples/barrier.grast` puts `examples/hazard.png` on two boards:

```bash
grast eval --strict --critique --profile visual --scene \
  --out barrier.txd,barrier.col,barrier.dff,barrier.glb \
  --render barrier.png --view quad --size 768 examples/barrier.grast
```

Run from the repo root: texture paths are relative to the working directory. The barrier has six parts, is 1 m tall and has 72 triangles. DFF references `hazard` twice, TXD holds one 128x128 raster, COL3 holds one `barrier` model with 48 vertices.

For objects without images such as `examples/bollard.grast`, drop `.txd` from `--out`.

## Build it yourself

All builds, Cargo, lint, tests and project binaries run in Docker Sandboxes Cloud. Check the sandbox, copy a fresh source tree and build there.

```bash
sbx --cloud ls

set -eo pipefail
work=$(sbx --cloud exec build bash -c 'mktemp -d "$HOME/grast.XXXXXXXX"')
echo "$work"
tar -czf - Cargo.toml Cargo.lock clippy.toml crates grammar examples skills docs scripts |
  sbx --cloud exec -i -w "$work" build tar -xzf -
sbx --cloud exec -w "$work" build cargo build --locked --release
```

Binary lands in `$work/target/release/grast` and `$work/target/release/grast-mcp`.

## Verification

```sh
sbx --cloud exec -w "$work" build cargo fmt --all -- --check
sbx --cloud exec -w "$work" build cargo check --workspace --locked
sbx --cloud exec -w "$work" build cargo clippy --workspace --locked --all-targets -- -D warnings
sbx --cloud exec -w "$work" build cargo test --workspace --locked --profile ci
sbx --cloud exec -w "$work" build cargo build --release --locked
```

Then run the example above and check the six parts, height 1 m, 72 triangles and both hazard-striped boards. Binary structure is covered by `crates/grast-cli/tests/dff.rs`.

## Workspace

| Path | Purpose |
| --- | --- |
| `crates/grast-core` | Mesh kernel, booleans, bevel, UV, spatial queries, PNG renderer, import/export |
| `crates/grast-lang` | `Grast-Pipe` evaluator |
| `crates/grast-cli` | `grast` CLI: `eval`, `lint`, `inspect`, `convert`, `spec`, `skin` |
| `crates/grast-mcp` | `grast-mcp` stdio JSON-RPC 2.0 server: `eval`, `inspect`, `tx`, `export` |
| `examples/` | Modeling scripts and textures |
| `grammar/` | GBNF grammar for constrained decoding |
| `skills/grast/` | Agent workflow recipes |
| `sandbox/` | Zero-dependency Python wrapper |

See [docs/grast.md](docs/grast.md), [CLI reference](docs/reference/cli.md), [MCP reference](docs/reference/apis.md) and [skin guide](docs/skin.md).

## Contributing

Read [AGENTS.md](AGENTS.md) and [CONTRIBUTING.md](CONTRIBUTING.md). Changes must pass the sbx verification above.

## License

Grast is released under the [MIT License](LICENSE).
