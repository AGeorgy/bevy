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

Before pursuing adjacent work, test whether the change introduced or worsened the problem,
whether it blocks the requested capability, whether an explicit user constraint requires it,
or whether it substantially simplifies or improves the requested implementation itself.
Require evidence for the connection. A test failure, review finding or requirement written by
an agent cannot establish relevance on its own.

- **Unclear** — Run the smallest useful check. Where feasible, compare the pre-change baseline
  and candidate with identical inputs and conditions. An ideal reference alone cannot establish
  a regression. Mark inconclusive evidence unverified. Raise it only if it blocks the goal or
  required verification.
- **Unrelated** — Exclude automatically. Preserve inherited limitations. Do not add a test,
  task, ticket, further investigation or approval request. Continue the original work.
- **In scope** — Address defects and regressions within the approved design. A pre-existing
  defect can be relevant if it prevents delivery. Explain that dependency.
- **Material expansion** — Reassess before adding a subsystem, dependency, shared behavior
  change, major runtime cost, disproportionate supporting infrastructure or repeated work on
  one symptom. Trace the need back to the user. Revisit inflated criteria before proposing
  workarounds. An optional improvement needs separate justification. For a justified expansion
  outside the agreement, obtain explicit consent before dependent work and continue independent
  work. Phase approval, silence or a commit request cannot authorize an undisclosed expansion.

Classify findings as feature defect, regression, necessary dependency, inherited defect,
optional improvement, subjective smell, accepted limitation or unverified concern. Give each
a disposition and supporting evidence. Reuse IDs for recurring root causes. “Address all
findings” covers disposition within scope. Preserve accepted decisions absent new evidence.
Flag conflicts with the user's intent, reconcile authorized changes across affected artifacts,
and stop when the objective and agreed checks are satisfied.

## Scope notices

Use the following standalone notices. Fill in the facts and use the requester's name when
known. Skip trivial tangents. Use red once for a significant excluded discovery, especially
when dropping an apparent blocker. Use yellow for a material, justified expansion requiring
a decision. Ask only the yellow question and wait for an explicit answer.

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

## Governance

Apply these rules to Spec Kit work in this checkout. Review compliance during planning
and review. Amend by a reviewed change recording motivation, version and effects on the
preset and templates. Use a major version for breaking changes, minor for new or expanded
principles, and patch for clarifications. Keep the two notices aligned with AGENTS.md.

**Version**: 1.2.0 | **Ratified**: 2026-12-12 | **Last Amended**: 2026-12-13
