# Upstream contributions

Before designing an upstream contribution, drafting public material and again
before submission, check the target revision's [CONTRIBUTING.md](../../CONTRIBUTING.md),
[PR template](../../.github/pull_request_template.md), current
[contribution guide](https://bevy.org/learn/contribute/introduction/),
[PR workflow](https://bevy.org/learn/contribute/helping-out/opening-pull-requests/)
and [AI policy](https://bevy.org/learn/contribute/policies/ai/).

- Explain constraints early. Check rules for generated code, media, prose,
  disclosure, attribution and personal responsibility. When sources disagree,
  surface both and resolve the conflict before relying on permission. Bevy's
  PR guide restricts code generation while its AI policy describes limited
  human-driven assistance. Ask maintainers for clarification through the human
  contributor if that difference matters.
- Where AI-written prose is prohibited, supply private technical facts and
  measurements. The contributor writes public docs, the PR body, disclosure and
  replies. Editing or approving generated text does not establish human authorship.
  Keep the provenance of code, evidence and text distinct. Check the human
  author understands the implementation and can explain its trade-offs.
- For public changes check [migration guidance](../../_release-content/migration_guides.md),
  [release notes](../../_release-content/release_notes.md) and example registration.
  Compare against the last released API and verify version and PR references.
- Follow [branch verification](branching.md). Confirm the exact base, head,
  destination, approval and draft state. Check for an existing submission.
  Preserve the user's live text and verify the resulting diff. Review CI and
  human feedback separately. Passing CI cannot clear an authorship issue.
