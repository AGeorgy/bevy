# Prior art for substantial algorithms

Before choosing an algorithm, reuse existing research. Keep routine edits local.
Use the active skill's source and URL safety rules. Record findings once in
the existing research artifact. Distinguish evidence from assumptions.

1. Inspect types, defaults, representative callers, tests and history. Search
   upstream open and closed PRs, issues and discussions using domain terms
   and alternative names for the capability.
2. Check relevant ecosystem implementations and a primary mathematical or
   technical reference. Inspect the implementation behind the API where possible.
3. For each close precedent cite the source and revision, the matching behavior,
   differing assumptions and a case that distinguishes it. Identify what is
   reusable, what would violate constraints and gaps in available evidence.
4. During planning, record what to borrow or reject and why. Establish the
   smallest discriminating test before optimizing. A similar plugin does not
   by itself settle whether native support exists.

## From sources to implementation

For each substantial algorithm or optimization, including resumed work, identify
all relevant user-supplied articles, papers, demos, shader examples and discussions.
Read the relevant sections before coding. Reuse verified notes when they capture
the technique and its assumptions. Revisit originals for gaps or disagreements
and check other primary sources where needed. Flag inaccessible portions and
the claims they leave unverified. Distinguish source behavior, project extensions
and user requirements. A reference alone does not expand scope.

Keep a comparison table in the existing research or coverage record. Reuse
existing rows and link by stable ID from tasks and review briefs. For work
outside Spec Kit use the existing design or review notes.

| Source and technique | Assumptions and distinguishing case | Decision and reason | Task, code and test evidence | Status or gap |
|---|---|---|---|---|
| [Link or source ID and section] | [When it works and where it fails] | [Adopt, adapt, reject or defer] | [Links or pending checks] | [Verified, partial, missing or unavailable] |

For SDF UI, use the [source register](../../.specify/assessments/bevy-sdf-ui/research.md#sources),
[source cases](../../specs/008-bevy-sdf-ui/coverage.md#source-by-source-acceptance)
and [optimization catalogue](../../specs/008-bevy-sdf-ui/coverage.md#optimization-coverage).
For example, a correct repeated grid can still upload every placement.
Check both the rendered result and how placement storage scales when compact
storage is required.

## Independent review

Compare the relevant sources with the actual code and tests. Look for overlooked
techniques, unnecessary restrictions, unsupported assumptions and unexplained
departures. For performance claims, verify that the workload exercises the
intended advantage, the optimized path actually ran and the control used matched
inputs. Report unsupported claims and absent measurements explicitly.

Reviewers report findings read-only. The owner records the disposition and
evidence before closure. Keep unmet required behavior or checks open. Track
optional opportunities separately and respect approved deferrals and budgets.
