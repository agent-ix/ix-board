# Scope

A scope is the part of a workspace a program or a lane covers, and the part a
report covers. It is an ordered list of references: `initiative:<uuid>`,
`project:<uuid>` and ticket identifiers such as `QSL-123`. Each reference keeps
the name or title it had when it was set. A stored scope also has an optional
description, the address that set it (`set_by`) and when (`set_at_ms`).

## Owners

Each stored scope has one owner.

| Owner | Where the scope lives | Set by |
| --- | --- | --- |
| Program | `scope` in the program document in ix-relay | `ix-board scope set --program P` |
| Lane | ix-relay lane scope | `ix-board scope set --lane ADDR`, or `ix-board fleet assign` |

```bash
ix-board scope set --program QSL "QSL Core" QSL-12 --description "Compiler alpha"
ix-board scope set --lane host-b:QSL:code project:6a1f… QSL-40
ix-board scope show --program QSL --json
ix-board scope clear --lane host-b:QSL:code
```

With neither `--program` nor `--lane`, `scope set`, `show` and `clear` use the
caller's own lane (`agent-msg whoami`).

Lane writes and clears use the revision the command read. If another writer
changes the lane first, inspect `scope show` before trying again. A cleared
lane retains its revision so a delayed order cannot recreate the old assignment.
`fleet assign` commits the lane scope and message together. When the full ticket
text exceeds 4096 bytes, the message lists the ordered references. Verify them
against the stored scope and read each ticket before acting.

`scope set` resolves each argument against the cached Linear snapshot.
`kind:value` fixes the kind (`initiative:`, `project:`, `ticket:`). A bare ticket
identifier is a ticket. Any other value matches an initiative or project UUID,
identifier or name exactly, ignoring case. No match, or more than one, is an
error that lists the candidates; a reference named twice is an error.
`scope resolve` runs the same resolution and writes nothing:

```bash
ix-board scope resolve "QSL Core" QSL-12 --json
```

```json
{"refs":[{"kind":"initiative","id":"…","label":"QSL Core"},{"kind":"ticket","id":"QSL-12","label":"Parser cleanup"}]}
```

An unknown or ambiguous name exits non-zero and prints
`{"error":"unknown"|"ambiguous","input":"…","candidates":[{"kind":…,"id":…,"label":…}]}`
on standard output.

## Recreating a program

Programs live in ix-relay, one JSON document per program, shared by every host. This
ix-board reads documents with `"version": 1` only and converts nothing. A document of another
version is refused with a message naming its version, and the ix-board configuration may no
longer register programs (`[programs.<P>]` is refused). Recreate a program with commands;
nobody edits the document by hand:

1. Delete any `[programs.<P>]` table from the ix-board configuration, and list the programs
   the relay holds with `ix-board program list`. A document that fails the schema is listed
   under `unreadable` with its revision.
2. If the relay still holds a document for the program, delete it at the revision `program
   list` printed: `ix-board program delete QSL --revision 3`. The delete is refused, and
   names the current revision, when the document changed since you read it. A record that
   does not decode at all is listed with a null revision; delete it without one:
   `ix-board program delete QSL`.
3. Create the program:

   ```bash
   ix-board program create QSL --coordinator host-a:QSL:arch --workspace QSL --linear-team QSL
   ```

4. Set the other roles and the guard mode: `ix-board program set QSL --orchestrator
   host-a:QSL:orch --planner host-a:QSL:plan --enforce false`.
5. Add each lane: `ix-board program lane add QSL host-b:QSL:code-1 --slots 2`.
6. Add each repository: `ix-board program repo add QSL agent-ix/quire --purpose "spec tooling"`.
7. Set the program scope: `ix-board scope set --program QSL "QSL Core" QSL-12`.

Each of these commands reads the document and its revision, applies the change, validates
the whole document and writes it only if the relay still holds that revision. When another
writer got there first it reads again and retries a few times; if writers keep colliding the
command fails and writes nothing. Program names are case-sensitive: `QSL` and `qsl` are
different names, a command given the wrong case is refused with `did you mean`, and
`program create` refuses a name that differs from an existing one only in case.

## Membership

A ticket is in a scope when a ticket reference names it or one of its
ancestors, when its project is a project reference, or when its project belongs
to an initiative reference.

Reference order describes the assignment. `fleet status` shows each lane's
`scope` and independently derives `observed` from hooks. The explicit ticket
references of every lane scope are reserved to that lane. Two checks read lane
scopes:

- `out_of_scope`: the ticket a lane is observed working on (from its branch or
  working directory) is not in its scope.
- `scope_overlap`: two lanes' scopes share an initiative or project reference.

## Selectors

Every report command (`scope status`, `scope plan`, `scope hygiene`, `scope
expand`) takes either a stored scope (`--program P` or `--lane ADDR`) or the
same repeatable inline flags.

| Flag | Accepts | Selects |
| --- | --- | --- |
| `--initiative` | UUID, identifier such as `I-10`, or exact name | The initiative's projects |
| `--project` | UUID, identifier, or exact name | All issues in the project, with or without a milestone |
| `--milestone` | UUID, globally unique name, or `<project>/<milestone>` | Issues assigned to that milestone |
| `--issue` | UUID or identifier | The issue and its descendants |

Selectors are combined as a union and deduplicated. Names match without regard
to case. A project UUID or identifier takes precedence over a project that has
the same name. A milestone name that occurs in more than one project fails and
lists the candidates; qualify it as `<project identifier or name>/<milestone
name>` to choose one. A slash may appear inside either name. A selector that
matches nothing, or an empty scope, is an error and produces no partial report.

Parent and child issues are related by parent links, which are separate from
blocker relations. A selected issue includes its descendants.

## Blocker layers

For every issue in the scope, ix-board follows the full transitive `blocked-by`
graph. The closure includes blockers from other projects and teams, and blockers
that are completed or canceled. Layer 0 holds issues without blockers. Every
other issue is one layer above its deepest blocker. Blockers that are not part of
the scope stay visible and are marked as blocker-only. A blocker without a record
still takes layer 0, so nothing that waits on it is in layer 0 (see
[unavailable references](#unavailable-references)). A dependency cycle is an
error.

## Unavailable references

A snapshot can hold an issue that points at a record the snapshot does not hold,
such as an archived parent or blocker, or a milestone that its project does not
list. The read succeeds, keeps the issue in its counts, and adds one warning for
each such reference.

| Warning kind | Effect on the issue |
|--------------|---------------------|
| `unavailable_milestone` | Counted at project level, with no milestone |
| `unavailable_project` | Not ready; counted outside every project row |
| `unavailable_parent` | Ancestry ends at the issue |
| `unavailable_blocker` | The issue and its dependents are not ready |

A blocker without a record appears as `<uuid> (unavailable)` in the layers of
`expand` and `project-chunk` and in `project-chunk`'s `blocked_by`. `status`
keeps its layer without a row.

```json
"warnings": [
  {
    "kind": "unavailable_milestone",
    "issue": "ENG-44",
    "milestone": "1b6c…",
    "project": "8f20…"
  }
]
```

The `warnings` member is omitted when there is nothing to report, and terminal
output lists the same entries under `Warnings:`. `status` counts the selected
issues that no project row holds, including issues without a project, in
`outside_projects`, so project rows plus that group equal the whole scope. Their
activity events name the project `<uuid> (unavailable)` or `no project`. `next`
prints its warnings as diagnostics on standard error, in the format set by
`--diagnostics-format`, and `agents` lists them in `ready_queue_warnings`. A
parent cycle or a dependency cycle is still an error.

Linear does not mark a project as updated when a milestone is added to it. An
incremental refresh therefore adds a new milestone from the changed issues that
name it. A cache that missed a milestone before this behavior keeps reporting it
until one of its issues changes or the daily full reconciliation runs.

## Work milestones

`--work-milestone` narrows the work that `scope status` and `scope plan`
consider, without changing which issues are in the scope. It accepts an exact
milestone ID or name among the selected projects and can be repeated. Blocker
roots and ready issues are limited to issues in those milestones. The full
prerequisite closure of those issues stays visible, and progress counts keep the
whole scope as their denominator. A value that matches no milestone in the
scope fails before any report is printed.

Use `--milestone` when the milestone belongs in the scope. Use
`--work-milestone` for a temporary view of a broader scope.

## Reports

### status

```bash
ix-board scope status --initiative "Initiative name"
```

For each selected project and each milestone, `status` reports the target date,
leaf progress, the open issue count by state, and the issues in progress. It
then lists blocker layers with each blocker's state and the scope issues that
depend on it, followed by the ready queue for the scope.

- Progress counts leaf tasks. Completed leaves count as done, canceled and
  duplicate leaves are excluded, and parent issues are not counted. A group with
  no leaves has a null percentage.
- Open counts by state include parent issues.
- A project with some of its issues outside the scope is labeled
  `(selected scope only)`.
- The ready queue applies the [readiness rules](how-it-works.md#readiness) to
  scope issues only.
- `--closed-since <duration>` (default `48h`; units s, m, h) sets the window for
  recent activity. Each project, milestone and no-milestone group lists
  `recently_closed` issues (completed inside the window, newest first, at most
  50), and the top-level `activity` list holds merged, closed and opened events
  (newest first, at most 200, one per kind, issue and pull request). Every
  scope issue carries `assignee`, `started_at`, `completed_at` and `prs`: the
  GitHub pull requests Linear has attached, with `repo`, `number`, `status`
  (`open`, `draft`, `merged`, `closed`, or `unknown` when Linear gave no
  metadata), `draft`, `created_at` and `merged_at`. A ticket whose attachments
  Linear truncated still reports the pull requests it returned.
- Each project, milestone, no-milestone group and the outside-projects group
  carries integer `blocked` and `stalled` counts, printed as `blocked N` and
  `stalled N` on its progress line. `blocked` counts open issues in a started
  workflow state with a direct `blocked by` issue that is not completed or
  canceled. Backlog issues do not count as blocked. `stalled` counts started issues whose
  `last_activity_at` is older than `--stalled-after <duration>` (default `4h`;
  units s, m, h). Every scope issue carries `last_activity_at`, an RFC 3339
  string: the latest of the issue's update time and its pull requests'
  `created_at`, `updated_at` and `merged_at`, or null when none is known. A
  `Paused` issue is not in progress, stalled, blocked or ready.

Example output, with invented names:

```text
Scope snapshot fetched at 2026-10-28T09:12:03Z (2 min ago)
Project ENG-P1 — Billing rewrite
  Target date: 2026-11-30
  Progress: 6/14 leaf tasks, excluding parents (42.9%)
  Open by state, including parents:
    Backlog: 3
    Coding: 2
  In progress:
    ENG-41 [Coding] Export invoices
  Milestone M1 Ledger — 1b6c…
    Target date: 2026-11-01
    Progress: 5/8 leaf tasks, excluding parents (62.5%)
Blocker layers:
  0:
    ENG-17 [Coding / Open] roots: ENG-41 — Ledger schema
Ready scope issues:
  ENG-44 — Tax rules (project ENG-P1 is Started; …)
```

### hygiene

```bash
ix-board scope hygiene --project "Project name" --stale-days 30
```

`hygiene` checks every issue in the scope, including completed ones, and prints
five groups of findings and a diff.

| Group | Finding |
| --- | --- |
| Missing scope | An issue with no project, no milestone, or neither |
| Overdue milestones | A milestone whose target date has passed and that still has open issues |
| Pull requests | `done_with_open_pr` or `open_with_merged_pr`, from GitHub pull requests linked by Linear attachments |
| Stale issues | An open issue not updated for more than `--stale-days` days (default 30) |
| Near-duplicate titles | Issues whose titles share most of their content words |

The near-duplicate check is a review signal. It lowercases titles, drops a fixed
list of stop words, and groups issues that share at least three words and at
least 75% of the smaller title's words. It never changes an issue.

Each group prints `checked` or `incomplete`. A group is incomplete when a source
it needs is missing, for example when `GITHUB_TOKEN` is not set for the pull
request check. An incomplete group never means that nothing was found.

The diff compares the scope with the previous successful report for the same
workspace and selectors. It lists issues that entered or left the scope, were
created or closed, and changed state, project, milestone or blockers. The first
run has no baseline, so the diff is `unavailable` with reason `no_prior_report`.
ix-board keeps only the latest baseline and replaces it only after a complete
read.

### plan

```bash
ix-board scope plan --initiative "Initiative name" --size 5
```

`scope plan` lists the open issues of the scope in dependency order, for handing
a block of work to the next lead. Rows are ordered by blocker layer, then project
order, then milestone order within the project (issues without a milestone
last), then issue identifier. `--size` limits the number of rows; without it the
chunk holds every open scope issue.

Each row shows the issue, its layer, its milestone, whether it is ready and why,
the open scope issues it unblocks, and an acceptance-criteria excerpt. The
excerpt is the first 280 characters under the first heading named `Acceptance
Criteria`, or null when there is none. Rows for issues that are not ready, such
as one in `Todo`, say so and give the reason.

### expand

`scope expand` prints the resolved projects, milestones, issues and blocker
layers without status or readiness, which is useful for checking what a set of
selectors covers.
