#!/bin/bash
# Export the exact candidate base without touching any stock workspace.
set -euo pipefail
cd "$(dirname "$0")"
sha=$(sed -n 's/^revision = "\([0-9a-f]*\)"$/\1/p' Cargo.toml)
test "$(git rev-parse "$sha^{commit}")" = "$sha"
git merge-base --is-ancestor "$sha" HEAD
if [[ -e upstream || -L upstream ]]; then
    echo "Expected a new upstream link. Check the existing baseline before replacing it." >&2
    exit 1
fi
tree=$(mktemp -d "${TMPDIR:-/tmp}/sdf-stock.XXXXXX")
git -C "$(git rev-parse --show-toplevel)" archive "$sha" | tar -xf - -C "$tree"
cp -n ../features/Cargo.lock Cargo.lock
ln -s "$tree" upstream
echo "$sha exported at $tree"
