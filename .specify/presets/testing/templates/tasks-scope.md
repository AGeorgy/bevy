## Scope and review

Link the scope statement in spec.md. Assign tasks only to approved outcomes or demonstrated
dependencies. Keep inherited defects and optional suggestions out of the implementation
queue. If a requirement conflicts with user intent, flag it before generating dependent work.

During implementation and review, check the smallest equivalent baseline before assigning
regression ownership. Pass scope to independent reviewers. Classify relevance separately
from severity, with evidence and disposition. Reuse prior finding IDs and decisions when
applicable. Follow the scope notices in `docs/agents/scope.md`. Keep unresolved agreed checks open.
Stop when the objective and agreed checks pass.
Use `docs/agents/verification.md` to check test selection and `CODING_STANDARDS.md`
during review. Capture the affected outcome, matched results and disposition for each finding.

For each substantial algorithm or optimization, include a source link or stable
research ID and a distinguishing acceptance check in the task description.
Before coding, check the linked technique and assumptions. Before closure,
require independent comparison of sources with code, tests and benchmark
activation under `docs/agents/prior-art.md`. Record evidence and justified
departures in the existing comparison table. Keep required gaps open.
