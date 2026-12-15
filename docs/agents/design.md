# Make significant design choices visible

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
