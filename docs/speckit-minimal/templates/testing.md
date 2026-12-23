## Scope statement

Use the original request and explicit revisions. Distinguish assumptions from agreed scope.

- **Objective** — [What the user wants to accomplish]
- **Required behavior** — [Observable outcomes the user needs]
- **Constraints** — [Explicit user constraints and verified project constraints with sources]
- **Inherited behavior** — [What remains as it works today, including relevant limitations]
- **Exclusions** — [Adjacent work this change does not own]

## Verification policy

This specification explicitly requests test-driven development (TDD) for each behavior change.
For each story, identify an observable acceptance case. Plan a failing automated test before
the corresponding implementation and rerun it afterward. For behavior that cannot be automated,
agree on a reproducible check and document the exception in the plan.

Compare unchanged behavior with the pre-change system under equivalent conditions. A difference
from ideal behavior alone does not prove a regression. Keep acceptance criteria tied to the
objective. For adjacent gaps, consider inheriting current behavior or excluding the case.

For substantial algorithms and optimizations, link the supplied sources or their
register and state which observable outcomes are required. Separate optional
techniques and unavailable evidence from requirements.
