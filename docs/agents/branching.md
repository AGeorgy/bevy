# Branches for Bevy features

Use the same slug across the feature, PR and optional evidence branches.
Here, `upstream` is `bevyengine/bevy` and `origin` is `AGeorgy/bevy`.

- Keep `main` a clean mirror of `upstream/main`. Before starting a feature,
  fetch upstream, fast-forward `main` and rebase `speckit` onto it as needed.
- Keep reusable workflows, templates, skills and agent guidance on `speckit`.
  Commit shared changes there separately from feature work.
- Start `feature/<slug>` from `speckit`. Develop here and keep the feature's
  assessment, specs, plans, tasks and verification records with its implementation.
- Create `pr/<slug>` directly from clean `main`. Transfer only approved Bevy
  changes, including relevant tests, examples and migration guides. Cherry-pick
  focused commits or select hunks from mixed commits. Never merge `speckit` or
  `feature/<slug>` into the PR branch. Apply follow-up fixes on the feature
  branch first, then transfer them the same way.
- Use `evidence/<slug>` when screenshots, benchmark data or other review
  artifacts need hosting. Link them from the PR without adding them to its diff.

Before opening or updating a PR, read [upstream contributions](upstream-contributions.md).
Inspect the commits and full diff from the
intended base to `pr/<slug>`. Compare the submitted files with `feature/<slug>`
and verify the clean branch independently. Exclude Spec Kit changes, including
`.agents/`, `.codex/agents/`, `.specify/`, `specs/`, `AGENTS.md`, `docs/agents/`,
`docs/speckit-minimal/` and `CODING_STANDARDS.md`. Use `pr/<slug>` as the source
for both fork drafts
and upstream submissions. Opening a fork draft does not authorize submission upstream.

When refreshing an existing feature, rebase `speckit` onto updated `main`,
`feature/<slug>` onto the refreshed `speckit`, and `pr/<slug>` directly onto
`main`. Before rewriting published history, get explicit approval, preserve
backup refs and use explicit force-with-lease checks against the verified remote tips.

## Verify before handoff

From a checkout with the tools, use `python3 .agents/tools/pr-branch.py verify SLUG`
for a fork PR or add `--base upstream/main` for upstream. Refresh the intended
remote refs first. The tool reads local refs only. Inspect the reported base,
commit list, complete diff and any unmatched changes. A feature-only change
may be deliberate, but requires disposition before submission. Run the
[focused checks](verification.md) against the actual submission tree.

Preserve the live PR text. Recheck the head and body just before any authorized
update and verify the resulting diff. Never infer publishing permission from a
commit request. Recheck all remote tips affected by an authorized push.
