# Bevy development

## Scope

Follow the user's objective and explicit revisions. Before adjacent work, a
repeated fix, a material expansion or a review finding, read
[scope and notices](docs/agents/scope.md). Check the same input on the
pre-change baseline before claiming a regression. Preserve unrelated behavior.
Use the standalone red and yellow notices there. Wait for explicit approval
before expanding. Keep read-only reviews read-only.

## Start here

- Before exploring code read [domain navigation](docs/agents/domain.md).
- Before significant design choices read [design decisions](docs/agents/design.md).
  Surface public API, compatibility, dependency, performance and architecture
  trade-offs before settling them.
- Before planning upstream work, writing public material or opening a PR read
  [upstream contributions](docs/agents/upstream-contributions.md).
- Before starting, refreshing or submitting a feature read
  [branching](docs/agents/branching.md). Develop on `feature/<slug>` from
  `speckit`. Submit only approved changes via `pr/<slug>` from clean `main`.
- For Spec Kit use the native skills, [workflow and handoffs](docs/agents/speckit.md)
  and [.specify/memory/constitution.md](.specify/memory/constitution.md).
- For every substantial algorithm or optimization, follow the
  [prior-art workflow](docs/agents/prior-art.md) before design and implementation.
  Give implementers and independent reviewers the relevant user sources,
  decisions and acceptance cases. Require independent source comparison before
  closing the work. This applies outside Spec Kit too.
- Before working with AGeorgy/bevy tickets read [issue tracker](docs/agents/issue-tracker.md).
  Before triage read [the five default labels](docs/agents/triage-labels.md).

## Implementation and review

- Default to LLVM with Mr Boxington (mbx) for local Bevy work, including
  native SDF UI development, tests and the showcase. On this Mac leave
  `CARGO_TARGET_DIR` unset for [managed targets](docs/agents/rust-tools.md#managed-targets).
  For nested SDF manifests use `--target-dir "$PWD/target"` only after
  verifying the managed root link. Keep evidence in fresh directories under
  `.cargo/bevy-evidence/`. Forge remains optional via `docs/agents/sdf-forge`.
  Never stack it with mbx. Stop at the [50 GiB target guard](docs/agents/rust-tools.md#target-size-guard).
  Leave automatic collection to mbx. Do not bypass the guard or delete
  outputs yourself. Pass the backend, target policy and original flags
  to fresh-context agents.
- Before handing off Rust changes follow [focused verification](docs/agents/verification.md).
  For rendering or performance claims use [rendering checks](docs/agents/rendering-verification.md).
- For all SDF UI development, the coordinating agent must delegate implementation
  and tests to `rust_dev`, including shader, example and benchmark changes.
  Assign explicit file ownership. Before handoff, the coordinator must have
  `rust_review` independently review the changes in read-only mode against a
  specified comparison base. Route fixes through `rust_dev` and have
  `rust_review` recheck them. Give both agents the scope and exclusions.
  For algorithmic work, `rust_dev` must check the source techniques before
  coding and `rust_review` must independently check their coverage and evidence.
- For other Bevy work, when delegating Rust edits and tests, use `rust_dev`
  with explicit file ownership and `rust_review` for independent read-only
  review after edits. Give the reviewer the comparison base and both agents
  the scope and exclusions.
- For reviews read [coding standards](CODING_STANDARDS.md). Report scope
  separately from severity and keep unresolved checks visible.
