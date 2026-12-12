# Bevy feature development

## I. Authority
Use the feature's spec.md for outcomes, plan.md for design and tasks.md for progress. Spec Kit controls phase selection, question format, approvals, artifacts and task tracking. If AI Hero guidance conflicts, follow the native Spec Kit command and this constitution. Use AI Hero only for compatible engineering techniques. Preserve optional phases and the repository's glossary location. Keep decisions in these artifacts and shared vocabulary in CONTEXT.md. Follow AGENTS.md for ADRs and tracker conventions. Avoid duplicate specs or task lists.

## II. Clarification
Inspect the implementation before asking questions. Explain material choices with examples and a recommendation, one at a time. Resolve material uncertainty before implementation. Record assumptions and seek approval for changes to agreed requirements or architecture.

## III. Design
Follow Bevy's contribution guidance and crate boundaries. Hide implementation details behind small interfaces. Preserve default behavior, document public changes and migration costs, and justify new dependencies or rendering overhead with evidence.

## IV. Execution
Build one observable story at a time. New feature specs explicitly request TDD for behavior changes. Agree on the test interface in the plan, then pair each failing test with its implementation and passing rerun in tasks.md. If automation is infeasible, agree on a reproducible check and record the exception in the plan. Implement only the requested behavior and record results. Keep unrelated checkout changes intact.

## V. Verification
Check acceptance criteria against code, run relevant tests and formatting, and obtain independent standards and spec review before convergence. Distinguish compiled shaders from observed rendering. Keep gaps open in tasks.md.

## Governance
Use these rules for Spec Kit features in this checkout. Amend through a reviewed change recording motivation, version and impact on the preset and templates. Check compliance in planning and review.

Version 1.1.0 • Ratified and amended 2026-12-12
