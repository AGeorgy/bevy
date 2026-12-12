# Issue tracker: GitHub

Issues and specs live in AGeorgy/bevy. Use the gh CLI with
--repo AGeorgy/bevy explicitly because this checkout also
has an upstream remote.

## Conventions

- Create: gh issue create --repo AGeorgy/bevy --title "..." --body-file <file>
- Read: gh issue view <number> --repo AGeorgy/bevy --comments
- List: gh issue list --repo AGeorgy/bevy --state open --json number,title,body,labels
- Comment: gh issue comment <number> --repo AGeorgy/bevy --body-file <file>
- Label: gh issue edit <number> --repo AGeorgy/bevy --add-label "..."
- Remove label: gh issue edit <number> --repo AGeorgy/bevy --remove-label "..."
- Close: gh issue close <number> --repo AGeorgy/bevy

Write multiline bodies to a file and pass --body-file.

“Publish to the issue tracker” means create a GitHub issue.
“Fetch the relevant ticket” means read the issue and comments.

## Pull requests as a triage surface

**PRs as a request surface: no.**

## Wayfinding operations

The canonical map is a GitHub issue labeled `wayfinder:map`.
Decision tickets are native sub-issues of the map, labeled
`wayfinder:research`, `wayfinder:prototype`, `wayfinder:grilling`,
or `wayfinder:task`.

- Create the map and tickets before wiring relationships.
- Add a child with `gh api --method POST repos/AGeorgy/bevy/issues/<map>/sub_issues -F sub_issue_id=<child-database-id>`.
- Add a blocker with `gh api --method POST repos/AGeorgy/bevy/issues/<child>/dependencies/blocked_by -F issue_id=<blocker-database-id>`.
- Fetch a database ID with `gh api repos/AGeorgy/bevy/issues/<number> --jq .id`; issue numbers and node IDs are not database IDs.
- Query children with `gh api --paginate repos/AGeorgy/bevy/issues/<map>/sub_issues`. The frontier is open, unassigned children with no open blockers, in map order. Check `issue_dependencies_summary.blocked_by` or fetch each child's blockers.
- Claim before work with `gh issue edit <number> --repo AGeorgy/bevy --add-assignee @me`.
- Resolve by posting an answer as a comment using `--body-file`, closing the ticket, and appending a named link plus a one-line gist to the map's Decisions so far section. Resolution details live in the ticket.

Use native parent/child and blocking relationships. Only when the
tracker lacks the feature, use a map task list plus a parent link
in child bodies, or a `Blocked by` line with named ticket links.
Missing authentication or a connector endpoint is an access blocker,
not evidence that GitHub lacks native relationships.

An authenticated GitHub connector may perform supported operations
when gh is unavailable. Use an authenticated CLI or GitHub UI for
operations the connector does not expose. Verify successful writes;
keep unpublished drafts explicitly marked as drafts.
