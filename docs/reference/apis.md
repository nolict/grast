# Referensi MCP Grast

Untuk paket GTA SA PC, jalankan `target/release/grast-mcp --root .` dari root Grast di sandbox cloud `build`. Kirim isi skrip sebagai `code` ke tool `eval`. Contoh argumen berikut memakai gambar di repo.

```json
{
  "code": "panel = box(2,0.1,0.5) | box_uv(1) | mat(\"warning\",color=(1,1,1),texture=\"examples/hazard.png\")",
  "strict": true,
  "scene": true,
  "out": ["panel.txd", "panel.col", "panel.dff", "panel.png"]
}
```

Lihat [batas format dan pengaturan UV](../../README.md#tekstur-dan-collision).

Grast hanya menyediakan MCP native (`crates/grast-mcp`).

## MCP stdio JSON-RPC 2.0 API

- **Executable**: `grast-mcp` (`crates/grast-mcp`).
- **Transport**: newline-delimited JSON-RPC 2.0 over stdin/stdout.
- **Frame limit**: a single request line larger than 16 MiB is rejected with JSON-RPC error `-32600`; the rest of the line is drained and the session stays usable.
- **Protocol version**: `"2024-11-05"`.
- **Server identity**: `{ "name": "grast-mcp", "version": "0.6.0" }`.
- **Supported methods**: `initialize`, `ping`, `tools/list`, `tools/call`.
- **File-access roots (opt-in)**: start with `--root DIR` (repeatable) or `GRAST_MCP_ROOT=DIR[:DIR]` to confine `eval.out`, `export.path`/`paths`, and `load()`/`import()` files to those folders. Symlinks (including dangling links) are resolved and `..` is collapsed before the check; a request with any path outside the roots is refused whole, before anything is written. Without a root the server keeps its unrestricted behaviour. The server exits 2 when a root is blank, a `--root` has no folder, or a root is not an existing folder. Recommended whenever an agent can be steered by untrusted content.
- **Relative paths** in `grast-mcp` resolve from the launch folder if it is inside any configured root. When launched outside all configured roots, the server uses the first root for exports and imports. For example, `out: ["b.glb"]` writes `<first-root>/b.glb`.
- **Session journals** set via `--log` or `GRAST_MCP_LOG` keep relative paths anchored to the launch folder. If a write fails, the server warns once on stderr and keeps trying to log later calls.

### MCP tools

| Tool | Arguments | Defaults / behavior |
| --- | --- | --- |
| `eval` | `{ code: string, strict?: boolean, out?: string[], part?: string, scene?: boolean, size?: integer, view?: "quad" \| "front" \| "back" \| "right" \| "left" \| "top" \| "iso", mode?: "shaded" \| "section" \| "wire" \| "scale", inline?: boolean }` | Runs `Grast-Pipe` as one transaction: an error, or a strict failure (`strict` defaults to `true`), restores the earlier scene. Scalars stay defined for later calls and follow `tx`; mesh variables that start with `_` exist only within their script. The tool description includes the language spec. `out` exports or renders to each path in the same call, and PNGs are also returned inline unless `inline: false`. `scene: true` covers every named part. `size`, `view` and `mode` apply to PNG previews. |
| `inspect` | `{ topic?: "deform" \| "curves" \| "uv" \| "normals" \| "remesh" \| "scene", part?: string, lint?: boolean }` | With no `topic`, `part`, or `lint`, returns compact scene state, invariants, and tags. `part` returns that part's compiled features. `lint: true` runs Layer A craftsmanship checks and the pairwise contact graph. With `topic`, returns the domain specification for that topic. |
| `tx` | `{ action: "checkpoint" \| "rollback" \| "undo" \| "reset", tag?: string }` | `tag` defaults to `"default"`. Mutates or restores O(1) `Arc<PolyMesh>` scene snapshots (including scalar variables and `Scene.unit`). |
| `export` | `{ path?: string, paths?: string[], part?: string, scene?: boolean, size?: integer, view?: "quad" \| "front" \| "back" \| "right" \| "left" \| "top" \| "iso", mode?: "shaded" \| "section" \| "wire" \| "scale", inline?: boolean }` | Writes `.glb`, `.step`, `.3mf`, `.stl`, `.obj`, `.svg`, `.blend` (needs a local Blender) or `.png`. Give `path` or a non-empty `paths`; otherwise the call fails with `ERR: missing 'path' or non-empty 'paths'`. `scene: true` includes every named part. For PNGs, `size` defaults to `512`, `view` picks the camera, `mode` the render style, and `inline: false` leaves the image out of the reply. If one path of a batch fails, the reply lists the files already written and later paths are skipped. |

The server rejects unknown arguments and incorrect types before executing the tool. For example, `"scene": "true"` returns `ERR: 'scene' must be a boolean, got "true"`. Omit optional settings or pass `null` to use their defaults. For exports, choose either a named `part` or `scene: true`. A failed argument check leaves the scene and output files unchanged.
