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
  For substantial algorithms check [prior art](docs/agents/prior-art.md) first.
- Before working with AGeorgy/bevy tickets read [issue tracker](docs/agents/issue-tracker.md).
  Before triage read [the five default labels](docs/agents/triage-labels.md).

## Implementation and review

- For native SDF UI development and tests on this Mac, use
  `docs/agents/sdf-forge` in place of `cargo`, including for the showcase.
  Keep LLVM with Mr Boxington (mbx) for release builds and other Bevy work.
  Follow [Rust tools](docs/agents/rust-tools.md) and pass the backend choice
  and original flags to fresh-context agents.
- Before handing off Rust changes follow [focused verification](docs/agents/verification.md).
  For rendering or performance claims use [rendering checks](docs/agents/rendering-verification.md).
- Delegate Rust edits and tests to `rust_dev` when delegating. Give it file
  ownership. After edits, use `rust_review` for delegated independent read-only
  review. Give it the comparison base. Pass both the scope and exclusions.
- For reviews read [coding standards](CODING_STANDARDS.md). Report scope
  separately from severity and keep unresolved checks visible.
