# Minimal Spec Kit for Bevy

This setup uses the native Codex commands, Assess and Bug. The [project constitution](../../.specify/memory/constitution.md) governs engineering decisions. The [testing preset](preset.yml) appends one [verification policy](templates/testing.md) to new feature specs. It registers no commands, hooks or skills.

Use the native workflow. Agree on observable test cases and interfaces during planning. Pair each behavior change with a failing test and passing rerun. Record any agreed manual exception in the plan. Arrange independent review before convergence. Clarification, analysis and other optional phases remain available. AI Hero tools can be invoked separately when useful.

## Branch workflow

Keep the fork's `main` aligned with upstream. The `speckit` branch adds shared
skills, scripts, templates, extensions, project instructions and the constitution.
Start each `feature/<slug>` branch from `speckit`. Keep that feature's assessment
and numbered specification on its own branch. Compare the feature with
`speckit` to review only its changes.

To refresh the shared branch, fetch the fork and merge the updated `origin/main`
into `speckit` before publishing. This keeps existing feature branches and
other devices on the same history. If you choose a rebase instead, coordinate
the rewrite across checkouts and retain the old base for replaying only the
feature commits. For an upstream contribution, start a clean branch from
upstream and cherry-pick only the intended implementation commits.

## Resume in a fresh checkout

Select the pushed feature branch in a repository-connected session. The
skills and testing preset are included. The execution environment needs
Bash and Python 3 with PyYAML for preset composition. With the uv tool
installation, use the interpreter below. Otherwise use a Python 3
interpreter with PyYAML. Check that the resolved spec contains exactly one
verification policy.

The active feature pointer is local. For an existing feature, set
`SPECIFY_FEATURE_DIRECTORY` to its exact repository-relative directory
under `specs/` before invoking Spec Kit scripts. The branch matching rule
in [AGENTS.md](../../AGENTS.md) describes how to identify it. Clear that
override before starting a different feature.

## Local checks

With Specify CLI 1.5.0 installed via uv, run these from the repository root. The CLI's Python provides PyYAML for template resolution.

```sh
export SPECKIT_PYTHON_EXECUTABLE="$(uv tool dir)/specify-cli/bin/python3"
specify preset list
.specify/scripts/bash/resolve-template.sh spec-template
```

To install the minimal preset in a fresh Spec Kit checkout, run `specify preset add --dev ./docs/speckit-minimal` from its root. The CLI copies the preset. After editing this source, refresh with `specify preset remove testing` followed by the same add command.
