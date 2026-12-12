# Minimal Spec Kit for Bevy

This setup uses the native Codex commands, Assess and Bug. The [project constitution](../../.specify/memory/constitution.md) governs engineering decisions. The [testing preset](preset.yml) appends one [verification policy](templates/testing.md) to new feature specs. It registers no commands, hooks or skills.

Use the native workflow. Agree on observable test cases and interfaces during planning. Pair each behavior change with a failing test and passing rerun. Record any agreed manual exception in the plan. Arrange independent review before convergence. Clarification, analysis and other optional phases remain available. AI Hero tools can be invoked separately when useful.

## Local checks

With Specify CLI 1.5.0 installed via uv, run these from the repository root. The CLI's Python provides PyYAML for template resolution.

```sh
export SPECKIT_PYTHON_EXECUTABLE="$(uv tool dir)/specify-cli/bin/python3"
specify preset list
.specify/scripts/bash/resolve-template.sh spec-template
```

To install the minimal preset in a fresh Spec Kit checkout, run `specify preset add --dev ./docs/speckit-minimal` from its root. The CLI copies the preset. After editing this source, refresh with `specify preset remove testing` followed by the same add command.
