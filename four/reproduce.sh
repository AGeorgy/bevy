#!/usr/bin/env bash
set -euo pipefail
harness=$(cd "$(dirname "$0")" && pwd)
root=$(git rev-parse --show-toplevel)
cd "$root"
out=$(mktemp -d)
echo "$out"
export CARGO_TARGET_DIR="$out/target" CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0
cp "$harness"/{run,analyze}.py "$out/"
cp "$harness/Cargo.lock" "$out/"
for id in A B C D; do
  src="$out/$id-src"
  mkdir "$src"
  git archive 2dd36e64b | tar -xf - -C "$src"
  cp "$out/Cargo.lock" "$src/"
  if [[ $id == A || $id == B ]]; then
    git diff 37a48e309^ 37a48e309 -- crates | (cd "$src" && git apply -R)
  fi
  if [[ $id == B || $id == D ]]; then
    ref=bc18e4fec
    if [[ $id == B ]]; then ref=cbffda7a5; fi
    git archive "$ref" crates/bevy_ui/src/gradients.rs crates/bevy_ui_render/src/gradient.{rs,wesl} | tar -xf - -C "$src"
  fi
  python3 - "$src" "$harness/$id.json" <<'PY'
import hashlib,json,pathlib,sys
src=pathlib.Path(sys.argv[1])
for path,checksum in json.load(open(sys.argv[2])).items():
    assert hashlib.sha256((src/path).read_bytes()).hexdigest()==checksum,path
PY
  cp "$harness/$id.rs" "$src/examples/testbed/ui.rs"
  (cd "$src" && cargo +1.100.0 test --locked --example testbed_ui --no-run --message-format=json) >"$out/$id.jsonl"
  python3 - "$out" "$id" <<'PY'
import json,pathlib,shutil,sys
out=pathlib.Path(sys.argv[1])
executable,=[j['executable'] for j in map(json.loads,(out/(sys.argv[2]+'.jsonl')).open())
             if j.get('executable') and j['target']['name']=='testbed_ui']
shutil.copy2(executable,out/sys.argv[2])
PY
done
python3 "$out/run.py"
python3 "$out/analyze.py"
