## Protect the user's objective

- Use the user's original objective and explicit revisions as the scope boundary. For
  substantial work, record the objective, required behavior, constraints, inherited
  behavior and exclusions once in the existing spec or plan. Apply this silently on
  small tasks. Preserve the smallest working change.
- Before pursuing adjacent work, ask whether the change introduced the problem,
  worsened it, depends on resolving it, must address it to meet an explicit user
  constraint, or could be substantially simplified or improved by addressing it.
  Identify the concrete link and evidence. Proximity, best practice, test failure,
  review feedback and assistant-authored requirements alone do not establish relevance.
- If all five answers are no, exclude automatically and continue. Preserve inherited
  behavior. Do not investigate further, add tests or tasks, create tickets, or ask for
  permission to fix unrelated issues. If uncertain, make the smallest useful comparison
  against the pre-change baseline with equivalent inputs and conditions. An ideal
  reference alone cannot prove a regression. If inconclusive, label it unverified.
  Escalate only if it blocks delivery or required verification.
- Handle in-scope defects and regressions autonomously. Reassess necessity before a
  new subsystem, dependency, shared behavior change, significant runtime cost, large
  supporting infrastructure or repeated attempts at one symptom. Revisit inflated
  requirements before designing workarounds. Compare preserving current behavior with
  the smallest viable alternative and the proposal.
- Apply these rules from assessment through verification. Offer inheritance and
  exclusion during clarification. Trace plans and tasks to approved outcomes. Pass the
  scope statement to every reviewer, including fresh-context agents. Apply the review
  rules below even when the user asks to “address all findings”.
- Within the requested report format, distinguish relevance from severity. Classify
  findings as feature defect, regression, necessary dependency, inherited defect,
  optional improvement, subjective smell, accepted limitation or unverified concern.
  Record evidence and disposition. Reuse IDs and earlier decisions for recurring root
  causes unless new evidence changes them. Keep optional work separate from blockers.
  Keep read-only reviews read-only. Stop once the goal and agreed checks pass.
- Use the standalone notices below with actual facts and the requester's name when
  known. Skip trivial tangents. Use red once for a significant excluded discovery,
  especially when dropping an apparent blocker. No decision or workflow pause follows.
  Use yellow before a material, justified expansion beyond the agreement. Ask one
  question and wait for explicit consent before dependent work. Continue independent
  work. Approval covers only disclosed scope and trade-offs, never an unstated change.

### 🔴 OUT-OF-SCOPE DISCOVERY

**This falls outside the original task.**

- **Original objective** — What you asked for.
- **How we got here** — The step that exposed it.
- **What I discovered** — Evidence, including the baseline when available.
- **Relationship to the feature** — Why it neither affects nor blocks your goal.
- **Cost of pursuing it** — What extra work or risk it would introduce.
- **My decision** — I’m excluding it and continuing with the original task.

**No action required from you.**

### 🟡 SCOPE EXPANSION — DECISION REQUIRED

**This would expand the agreed scope.**

- **Original objective** — What you asked for.
- **How we got here** — The step that exposed the dependency or opportunity.
- **Why it matters** — The affected outcome and whether the expansion is essential or optional.
- **Evidence** — Baseline, constraints, uncertainty and what happens if we stay in scope.
- **Options and trade-offs** — Recommended option first, then the smallest alternative
  and keeping current behavior or revising the goal. State costs and risks.
- **My recommendation** — Why this choice is justified and what would change it.

**Decision needed** — Which option do you want me to take? I’ll wait before expanding scope.

## Agent skills

### Default Cargo commands for all agents

Use Mr Boxington (mbx) by default for local Bevy Cargo commands, including
edits, checks, tests and final verification. This applies to the main agent,
delegated agents and scripts. Follow `docs/agents/rust-tools.md` to verify
activation or invoke the launcher directly. Preserve toolchain and feature
flags. Pass this rule to fresh-context agents. Report any cache bypass.

### Bevy Rust agents

When delegating Rust work, use `rust_dev` for implementation and tests and
`rust_review` for independent, read-only review. Pass the agreed scope and
exclusions to both. Give the developer file ownership and the reviewer the
comparison base. For a review of new work, wait for the edits to finish first.

Both agents use the [BeautifulRust skills](https://github.com/morganlinton/BeautifulRust/tree/355776404b0a115df476401f86e3cbe2bc9cd15d/skills)
in `.agents/skills/` and the bundled Bevy reference. The local copy includes
the skill instructions and references under the [MIT license](.agents/BeautifulRust-LICENSE).

### Issue tracker

Issues live in GitHub Issues for AGeorgy/bevy. Before working
with tickets, read `docs/agents/issue-tracker.md`.

### Triage labels

Use the five default triage labels. Before triaging,
read `docs/agents/triage-labels.md`.

### Domain docs

Use a single-context layout. Before exploring the codebase,
read `docs/agents/domain.md`.

### Make significant design choices visible

- Before settling on a design, separate user requirements, verified project
  constraints and your own assumptions. Cite the source of each constraint
  that rules out a simpler design. Treat speculative future uses as optional.
- Inspect existing types, defaults and representative callers. Compare the
  simplest viable approach with the strongest alternative against the same
  requirements. Show a short usage example and a case where the outcomes
  differ, including what happens when defaults or inputs change.
- Surface choices that affect public interfaces, behavior, compatibility,
  data formats, dependencies, rendering cost or hard-to-reverse architecture
  in chat before treating them as settled. Give a recommendation, the
  trade-off and what evidence would change it. Ask one question at a time
  when the choice depends on user intent. Keep independent work moving.
- In the plan or design notes, distinguish agreed decisions from proposals.
  At handoff, highlight material choices, migration costs and remaining
  assumptions in the summary. Approval of a goal or a workflow transition
  alone does not establish approval of an unstated design choice.
- When a decision changes, check the spec, plan, contracts, examples, tests
  and tasks for stale assumptions. Reconcile affected artifacts within the
  authorized scope and flag any remaining conflicts before implementation.
  Keep routine, reversible details autonomous.

### Spec Kit

Use the native Codex Spec Kit skills and read .specify/memory/constitution.md.
For each shell running Spec Kit scripts with a uv tool installation, set
`export SPECKIT_PYTHON_EXECUTABLE="$(uv tool dir)/specify-cli/bin/python3"`
so the preset resolver can import PyYAML. See docs/speckit-minimal/README.md.

When resuming an existing feature in a fresh checkout, respect an explicit
feature directory first. Otherwise, for a branch named `feature/<slug>`,
match its slug exactly against `specs/<number>-<slug>/spec.md`. If exactly
one directory matches, export its repository-relative path as
`SPECIFY_FEATURE_DIRECTORY` in each Spec Kit shell. This takes precedence
over stale local state. Ask if the feature is ambiguous. Keep
`.specify/feature.json` local. Do not select a previous feature when starting
a new specification.

#### Branches for Bevy features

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

Before opening or updating a PR, inspect the commits and full diff from the
intended base to `pr/<slug>`. Compare the submitted files with `feature/<slug>`
and verify the clean branch independently. Exclude Spec Kit changes, including
`.agents/`, `.codex/agents/`, `.specify/`, `specs/`, `AGENTS.md`, `docs/agents/` and
`docs/speckit-minimal/`. Use `pr/<slug>` as the source for both fork drafts
and upstream submissions. Opening a fork draft does not authorize submission upstream.

When refreshing an existing feature, rebase `speckit` onto updated `main`,
`feature/<slug>` onto the refreshed `speckit`, and `pr/<slug>` directly onto
`main`. Before rewriting published history, get explicit approval, preserve
backup refs and use explicit force-with-lease checks against the verified remote tips.

#### Scope at Spec Kit handoffs

Use the scope rules above and constitution VI in Assess, Bug and feature workflows.
Carry the user's goal and exclusions from intake into the handoff. During analysis and
convergence, classify scope before severity or remediation. If a generated requirement
drifts, flag the conflict and resolve the requirement within the authorized scope.
Do not turn inherited limitations into convergence tasks. An unrequested addition by
this change can warrant a task to remove it. Preserve native output formats and gates.
Use the yellow notice with the existing choice prompt for material expansions.
An excluded discovery alone does not trigger a handoff.

#### Interactive Spec Kit handoffs

- Use guided mode by default for feature, assessment and bug workflows.
  At a phase boundary, summarize the result, link the artifact and mention
  unresolved issues. Before finishing the turn, use the native Codex choice
  prompt (`request_user_input_async` when available) for the next decision.
  If unavailable, offer the same choices in chat. Never require command copying.
- Put the recommended action first and explain why. Offer relevant alternatives
  such as reviewing the artifact, revising it or stopping. Keep optional phases
  optional. For example, after Define, offer “Shape options”, “Review the
  problem”, “Resolve open questions” and “Stop here”.
- Ask one clarification at a time with a concrete example. Preserve the native
  skill's options, limits, reporting requirements and approval gates. When
  verification fails, show the evidence and offer appropriate recovery choices.
  Keep unresolved checks open.
- Wait for an explicit selection or free-text reply before taking a dependent
  action. A default selection or silence is not consent. On selection, invoke
  the corresponding native skill with the current feature directory, assessment
  or bug slug and agreed decisions. Check the context if it is ambiguous.
- Honor an explicit request to stop, run a single phase or proceed autonomously
  within an agreed scope. Do not prompt again for approved transitions. When
  the workflow is complete, report the outcome without forcing another choice.
