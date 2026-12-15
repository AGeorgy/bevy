# Bevy feature development

## Core Principles

### I. Authority

The user's objective and explicit revisions govern scope. Use spec.md for agreed outcomes,
plan.md for design and tasks.md for progress. Spec Kit controls phase selection, question
format, approvals, artifacts and task tracking. Use AI Hero techniques only where compatible.
Keep shared vocabulary in CONTEXT.md and follow AGENTS.md for ADRs and tracker conventions.
Avoid duplicate specs and task lists.

### II. Clarification

Inspect the implementation before asking. Distinguish user requirements, verified constraints
and assumptions. For adjacent gaps, consider inheriting existing behavior or excluding the
case. Offer a recommendation and a concrete example. Resolve material uncertainty one question
at a time. Obtain approval before changing agreed requirements or architecture.

### III. Design

Choose the smallest implementation that achieves the objective. Follow Bevy's contribution
guidance and crate boundaries. Hide details behind small interfaces. Preserve defaults,
document public changes and migration costs, and justify new dependencies or rendering
overhead with evidence. Compare against keeping existing behavior.

### IV. Execution

Build one observable story at a time. New specs explicitly request TDD for behavior changes.
Agree on the test interface in the plan. Pair each failing test with its implementation and
passing rerun in tasks.md. If automation is infeasible, agree on a reproducible check and
record the exception in the plan. Keep unrelated checkout changes intact.

### V. Verification

Verify acceptance criteria against code, run relevant tests and formatting, and obtain
independent standards and spec reviews before convergence. Distinguish compiled shaders from
observed rendering. Keep unresolved requirements and checks open in tasks.md. Pass the scope
statement to reviewers. Separate relevance from severity and preserve earlier dispositions.

### VI. Scope discipline

Every substantial feature MUST record its objective, required behavior, constraints, inherited
behavior and exclusions in spec.md. Carry that statement through assessment, clarification,
planning, tasks, implementation, review and handoff. Each task MUST trace to an approved
outcome or a demonstrated dependency. Use existing artifacts for resumed features. Do not
require a new document for routine work.

## Scope decisions

Follow [scope decisions and both standalone notices](../../docs/agents/scope.md).
Before labeling a regression, compare matched inputs and record the result or
the limit of the evidence. Use [review standards](../../CODING_STANDARDS.md)
for recurring findings. Keep unverified claims open.

## Governance

Apply these rules to Spec Kit work in this checkout. Review compliance during planning
and review. Amend by a reviewed change recording motivation, version and effects on the
preset and templates. Use a major version for breaking changes, minor for new or expanded
principles, and patch for clarifications. Keep the notice templates in docs/agents/scope.md.

The 1.2.1 clarification centralizes scope decisions to avoid divergent copies.
The testing preset and its source templates now reference the shared notices,
prior-art research and focused verification. Phase gates are unchanged.

**Version**: 1.2.1 | **Ratified**: 2026-12-12 | **Last Amended**: 2026-12-15
