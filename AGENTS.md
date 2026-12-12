## Agent skills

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
