#!/bin/sh
set -eu
IFS= read -r work < .codex/grast-cloud-work
case "$work" in
  /*/grast.*) ;;
  *) echo "Direktori cloud Grast tidak valid" >&2; exit 1 ;;
esac
exec sbx --cloud exec -i -w "$work" build ./target/release/grast-mcp --root "$work"
