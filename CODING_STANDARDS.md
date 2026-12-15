# Bevy review decisions

Use this for review. Run [mechanical checks](docs/agents/verification.md)
separately. Read [scope and notices](docs/agents/scope.md) for dispositions.

- **Ownership.** For a suspected regression give the base and candidate revisions,
  identical inputs and conditions, observed outputs and affected user outcome.
  A difference from an ideal reference identifies a discrepancy. Only a
  comparison to the baseline can show that the feature introduced or worsened it.
  If comparison is infeasible, mark it unverified. For an inherited blocker,
  explain why preserving it prevents an approved outcome.
- **Performance.** Separate hypotheses, measured costs and uncertainty. Compare
  equivalent work and output. Prefer the smaller implementation when it meets
  the contract and no meaningful performance difference is established.
  State the evidence that would change the recommendation.
- **Complexity.** Tie each non-obvious mechanism to a constraint or reproduced
  failure. Consider removing it against that same case. Keep correctness tests
  that catch distinct failures, especially when only a rendered result reveals one.
- **Continuity.** Reuse the finding ID, root cause, status and evidence from
  the task record. Reopen only on new evidence. Report relevance separately
  from severity. The parent records approved changes after a read-only review.

Both Rust agents use the [BeautifulRust skills](https://github.com/morganlinton/BeautifulRust/tree/355776404b0a115df476401f86e3cbe2bc9cd15d/skills)
and bundled Bevy reference under the [MIT license](.agents/BeautifulRust-LICENSE).
