# Minimal Spec Kit for Bevy

This setup uses native Codex commands, Assess and Bug. The shared rules live in
`AGENTS.md` and `.specify/memory/constitution.md`. The [preset](preset.yml) appends
scope and TDD guidance to specs, a scope check to plans, review instructions to tasks and
a scope reminder to checklists. It adds no commands, hooks or skills.

## Working within scope

Carry the user's objective, required behavior, constraints, inherited behavior and exclusions
from assessment into the spec. Reference that statement from the plan, tasks and reviewer
briefs. Compare equivalent inputs on the pre-change baseline and candidate before calling a
failure a regression. Preserve scoped TDD, native approval gates and read-only review modes.

For example, when adding a focal offset, compare the same clipped border in both builds.
If both lose the same pixel and that does not block placement, exclude the clipping bug.
If only the candidate loses it, fix the regression. If independent placement truly requires
a new rendering resource, present the demonstrated dependency, alternatives and cost before
proceeding. See the red and yellow notices in AGENTS.md. Do not repeat a notice for an
unchanged finding.

Review findings retain their native types and severity. Give each a relevance classification
and a disposition within the requested format. Include the scope statement and previous
decisions in fresh reviewer prompts. A confirmed scope violation introduced by this work
can require removal. An unrelated inherited issue does not justify a new task.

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
scope statement and one verification policy.

The active feature pointer is local. For an existing feature, set
`SPECIFY_FEATURE_DIRECTORY` to its exact repository-relative directory
under `specs/` before invoking Spec Kit scripts. The branch matching rule
in the root `AGENTS.md` describes how to identify it. Clear that
override before starting a different feature.

## Local checks

With Specify CLI 1.5.0 installed via uv, run these from the repository root. The CLI's Python provides PyYAML for template resolution.

```sh
export SPECKIT_PYTHON_EXECUTABLE="$(uv tool dir)/specify-cli/bin/python3"
specify preset list
for template in spec plan tasks checklist; do
  .specify/scripts/bash/resolve-template.sh "${template}-template"
done
```

To install the minimal preset in a fresh Spec Kit checkout, run `specify preset add --dev ./docs/speckit-minimal` from its root. The CLI copies the preset. After editing this source, refresh with `specify preset remove testing` followed by the same add command.
