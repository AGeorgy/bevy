# Spec Kit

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

## Scope at Spec Kit handoffs

Use [the scope rules](scope.md) and constitution VI in Assess, Bug and feature workflows.
Carry the user's goal and exclusions from intake into the handoff. During analysis and
convergence, classify scope before severity or remediation. If a generated requirement
drifts, flag the conflict and resolve the requirement within the authorized scope.
Do not turn inherited limitations into convergence tasks. An unrequested addition by
this change can warrant a task to remove it. Preserve native output formats and gates.
Use the yellow notice with the existing choice prompt for material expansions.
An excluded discovery alone does not trigger a handoff.

## Research at algorithm handoffs

Apply the [prior-art workflow](prior-art.md) to substantial algorithms and
optimizations in new and resumed features. Carry source IDs across handoffs
even when the next agent starts without conversation history.

- **Assess and specify.** Retain supplied sources, scope decisions and unresolved
  evidence. State the observable outcomes the user requires.
- **Plan.** Map each relevant technique to its assumptions, decision, alternatives
  and a distinguishing acceptance case in the existing research or coverage table.
- **Tasks and analysis.** Link each algorithmic task to those rows and its
  acceptance check. Flag missing links, uncovered requirements and benchmarks
  that cannot demonstrate the proposed advantage.
- **Implement.** Revisit the linked evidence before coding. Supply missing links
  on resumed tasks within scope. Record actual behavior, limitations and test
  results against the source, including fallback behavior.
- **Review and converge.** Require independent source comparison before closing
  algorithmic work. Keep required gaps open and report optional opportunities
  separately. Preserve read-only phases, existing approval gates and task formats.

## Interactive Spec Kit handoffs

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
