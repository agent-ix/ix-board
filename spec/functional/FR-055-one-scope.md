---
id: FR-055
title: One scope for programs and lanes
type: FR
relationships:
  - target: "ix://agent-ix/ix-board/FR-019"
    type: constrains
  - target: "ix://agent-ix/ix-board/FR-035"
    type: constrains
  - target: "ix://agent-ix/ix-board/FR-037"
    type: constrains
  - target: "ix://agent-ix/ix-board/FR-054"
    type: constrains
  - target: "ix://agent-ix/ix-relay/FR-072"
    type: depends_on
  - target: "ix://agent-ix/ix-relay/FR-077"
    type: depends_on
---
# FR-055: One scope for programs and lanes

## Description

ix-board SHALL have one concept for what a program or a lane covers: a **scope**. A
scope is an ordered list of references (`initiative:<uuid>`, `project:<uuid>` and
ticket identifiers such as `QSL-123`), an optional `description`, `set_by` and
`set_at_ms` (milliseconds since the Unix epoch; the relay-core `LaneScope` shape). Each reference stores its id and the name or title it had when it was set.

Each scope has one owner. A **program** keeps its scope in the `scope` field of
its program document in the relay ([FR-019](./FR-019-program-scope-check.md)). A **lane** keeps its scope
in the relay (`relay-core` lane scope). ix-board SHALL NOT keep a lane scope or a
program scope anywhere else, and the word "focus" SHALL NOT name a command, flag or
JSON field.

## Behavior

1. **Resolve.** `scope set` and `fleet assign` take names or references. `kind:value`
   fixes the kind; a bare ticket identifier is a ticket and passes through (its title
   is the label when the Linear snapshot holds it); any other bare value is matched
   exactly, ignoring case, against initiative and project UUIDs, identifiers and
   names. No match, or more than one, is an error that lists the candidates; a
   reference named twice is an error.
2. **Set, show, clear.** `scope set [--program P | --lane ADDR] <name|ref>...
   [--description TEXT]` resolves the references and writes the scope with the
   caller's address as `set_by` and the current time as `set_at_ms`. Without
   `--description` the owner's current description is kept; `--description ""`
   clears it; any other text replaces it. `fleet assign` writes a lane scope by the
   same rule. Each owner keeps its description at the revision read before
   the write. The relay rejects stale lane writes, including clears.
   Text and JSON output show the resulting description. With neither
   flag the owner is the caller's own lane (`agent-msg whoami`). A program scope is
   written to the program document; a lane scope is written through relay-core.
   `scope set --lane` refuses a ticket reference that another lane's scope already
   reserves, with the same check `fleet assign` applies.
   `scope show` prints the scope (text or JSON) and `scope clear` removes it.
3. **Reports.** `scope status`, `scope plan`, `scope hygiene` and `scope expand` take
   inline selectors (`--initiative`, `--project`, `--milestone`, `--issue`) or one
   owner (`--program P` or `--lane ADDR`) whose scope is the selection.
4. **Membership.** A ticket is in a scope when a ticket reference names it or one of
   its ancestors, its project is a project reference, or its project belongs to an
   initiative reference, all read from the Linear snapshot.
5. **Assignment order.** Reference order describes the assignment. `fleet status`
   reports each lane's scope as `scope` and independently derives `observed` from
   execution evidence. The explicit ticket references of every lane scope
   are the tickets reserved to that lane for the coordinator and the tick.
6. **Checks.** A lane whose observed ticket (from its branch or working directory,
   [FR-037](./FR-037-fleet-observed-ticket-and-drift.md)) is resolved and not in its scope
   gets an `out_of_scope` notice naming both. An observed ticket absent from the snapshot,
   or read against a snapshot older than the freshness bound, is `unresolved` and gets no
   `out_of_scope` notice. Two lanes whose scopes share an initiative or
   project reference get one `scope_overlap` notice naming the lanes and the shared
   references.
7. **Programs.** `program show P`, `program create P --coordinator ADDR --workspace WS
   [--linear-team T]`, `program check P`, `program set P [--coordinator ADDR] [--orchestrator ADDR]
   [--planner ADDR] [--workspace WS] [--linear-team T] [--enforce true|false]`,
   `program delete P [--revision N]`, `program repo add P OWNER/NAME
   --purpose TEXT`, `program repo remove P OWNER/NAME`, `program lane add|remove P ADDR`
   and `program lane list P` read and write the program document in the relay, so no agent
   edits a program by hand. `program set` rewrites only the keys it is given, and
   `--enforce true|false` sets whether the coordinator guard blocks ([FR-054](./FR-054-coordinator-guard.md)).
   A program document is one JSON object in the relay (relay-core program documents,
   ix-relay FR-077): `version` (1), `program`, the roles, `herdr_workspace`, `linear_team`,
   `enforce`, `lanes`, `repos` and `scope`, with no other key. Every edit reads the
   document and its revision, applies the edit, validates the whole document and writes it
   back only if the relay still holds that revision; on a revision mismatch it reads again
   and retries, a bounded number of times, so concurrent edits all land and none is lost.
   When the retries run out the edit fails and nothing is written. Retries wait a growing
   delay with a random part. `program create` only creates: a program that exists, or one
   whose name differs from the new name only in case, is refused (there is no `--force`).
   `program delete P --revision N` removes the document only while the relay holds revision
   N, valid or not; at another revision it is refused, names the current revision and
   removes nothing. `program delete P` without `--revision` removes only a record that does
   not decode, which has no revision to check (relay-core's repair delete); for a valid
   document it is refused naming `--revision` and the current revision, and a revision given
   for a record that does not decode is refused naming the form without it. Every refusal of
   a program that cannot be read names the delete form that repairs it. Replacing a program
   is `program delete` and then `program create`.
   Programs are not registered in the ix-board configuration: a configuration with a
   `[programs.<P>]` or `[coordinator.programs.<P>]` table is refused at load with a message
   that programs live in the relay, naming `ix-board program list`. `program lane list`
   reports each listed lane's registration and the unlisted sessions of the workspace; an
   unreadable registry is reported in the list, not as a failure.
   Program names are case-sensitive, as the relay compares them: every command finds a
   program by its exact name. A name that matches no program but differs from one only in
   case is refused with `no program X; did you mean Y`.
8. **Program selection.** `fleet status`, `fleet tick`, `fleet saturation`, `next`,
   `program show` and `coordinator` take `--program P`. Without it the caller's program
   is chosen from the caller's `server:workspace:tab` address: first the registered
   programs that list the caller in `lanes` or as `coordinator`, `orchestrator` or
   `planner`; when none does, the programs whose `herdr_workspace` is the caller's Herdr
   workspace. One candidate is the program. Several exit 3 with `pass --program` and the
   candidates. None exits 2 (`no_program`). `[fleet].program` is refused.
   The caller is read from `agent-msg whoami --json`, which answers either a placed lead's
   identity or exactly `{"lead":false}` for a session that is not a Herdr-placed lead (a cold
   `claude -p`, ssh or cron); any other answer is invalid and exits 3. A session that is not a
   placed lead, and a lead whose `address` is null, have no identity: no program is their own,
   so the default-program commands exit 2 with `no_program` (with `--json`,
   `{"error":"no_program","workspace":""}`), saying the session is not a placed lead or has no
   verified address, and to pass `--program P`; `program list --mine` exits 0 with
   no programs and lists as unreadable only the records that do not decode; and a fleet
   command's own-lane check has no lane to compare.
   `program list [--mine] --json` prints
   `{"programs":[<program show object>…],"unreadable":[{"program","revision","error"}…]}` and
   exits 0, also when both lists are empty. `unreadable` holds the program documents in the
   relay whose body fails the schema, with their revision, and the records that do not
   decode at all, with a null revision and the relay's decode reason; each is also warned
   about on stderr, and text output
   prints them. One such record never stops the others from being listed, read or edited.
   `--mine` keeps the programs the selection rule picks and returns every one of
   them instead of failing on several; its `unreadable` holds only documents that may be the
   caller's: the raw JSON roster, roles or workspace match the caller, or the record does not
   decode at all. A caller of the panel treats a non-empty `unreadable` as an error.
9. **Version.** This reader accepts program schema version 1. A read and an unrelated edit
   preserve the stored version; no edit silently opts a program into a newer schema. A missing,
   malformed or future version is refused before mutation, names the stored and supported
   versions and reader capabilities, says the document was left unchanged, and advises upgrading ix-board for a future
   version. It never recommends deleting or recreating a program to recover a version mismatch.
10. **JSON contracts.** `scope resolve <name|ref>... --json` prints `{"refs":[…]}` and
    writes nothing; an unknown or ambiguous name exits non-zero and prints
    `{"error":"unknown"|"ambiguous","input":…,"candidates":[{kind,id,label}]}` on
    stdout. `scope show --program P|--lane ADDR --json` prints
    `{"owner":{"kind":"program"|"lane","id":…},"scope":<scope>|null}`. `program show [P]
    --json` prints the program's `program`, `linear_team`, `herdr_workspace`,
    `coordinator`, `orchestrator`, `planner`, `enforce`, `revision`, `lanes[{address}]`,
    `repos[{name,purpose}]` and `scope` (or null);
    without P it shows the caller's program.
11. **Atomic assignment.** Relay reserves the scope and queues one receipted
    delivery together, checking the original lane revision, operator pause and
    verified recipient. Replaying the same current order for that session
    reuses its original scope timestamp.
12. **Stored names.** The fleet ledger (schema version 14) names the ticket a lane is observed
    working on `observed` (`drift_finding.observed`, `lane_interval.observed`); a ledger of another
    version is refused and is reset by hand. The read cache keeps a layout version; a cache of
    another version has its snapshot and hygiene-baseline tables discarded and rebuilt on open,
    and nothing is converted.
13. **Selecting the caller's program.** Without `--program`, the selection reads only the
    role, lane and workspace fields of each program document's raw JSON, and only the chosen
    program's document is validated in full; another program's document that fails
    validation does not affect the caller. When no program matches and no record fails to
    decode the command exits 2 and, with `--json`, prints
    `{"error":"no_program","workspace":…}` on stdout; when no program matches and a record
    does not decode, it may be the caller's and the command exits 3 naming it. A named or
    chosen program whose document fails validation or does not decode exits 3. A relay that
    cannot be read exits 3, with one exception: `fleet status` without `--program` then runs
    unscoped and reports the relay as an `unreadable_source` defect, as it does when the
    relay cannot be read for lane data. `fleet tick` and `fleet saturation` exit 3 on any
    program read error.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-055-AC-1 | No ix-board command, flag or JSON field contains the word `focus`; `ix-board focus` is not a command. | Test |
| FR-055-AC-2 | Names resolve exactly and ignoring case to an initiative or project reference with its label; a ticket identifier passes through; `kind:value` fixes the kind; an unknown name lists near candidates, an ambiguous name lists every match, and a reference named twice is refused. | Test |
| FR-055-AC-3 | `scope set --program P` writes `scope` (refs with id and label, description, set_by, set_at_ms) to the program document and `scope show --program P` reads it back; `scope clear --program P` removes it. | Test |
| FR-055-AC-4 | A ticket is in scope through an explicit ticket reference or an ancestor's, a project reference, or an initiative reference's projects, and not otherwise. | Test |
| FR-055-AC-5 | `scope status`, `scope plan`, `scope hygiene` and `scope expand` with `--program P` report the selection of the program's scope references. | Test |
| FR-055-AC-6 | Fleet status preserves the ordered scope and reports activity only through `observed`, with no `current` field or inference from reference order. The lane's explicit ticket references remain its reserved tickets. | Test |
| FR-055-AC-7 | A resolved observed ticket outside the lane scope gives one `out_of_scope` notice naming both, and an observed ticket missing from the snapshot or read against a stale snapshot gives none under ticket, project and initiative scopes; two lanes sharing a project or initiative reference give one `scope_overlap` notice naming both lanes and the shared references. | Test |
| FR-055-AC-8 | Program schema version 1 is readable and ordinary edits preserve its version. A missing, invalid or future version is refused before a write, names the observed and supported versions and reader capabilities, and never recommends deleting or recreating the document; a future version gives upgrade advice. Writes that introduce `batch.planning` require an explicit `--allow-incompatible-readers` after older readers are confirmed compatible. `program show --json` exposes the stored document schema version, this reader's supported version and preserved plan capabilities. `program create` refuses a program that exists and a name that differs from an existing one only in case. | Test |
| FR-055-AC-9 | Without `--program`, a program that lists the caller in `lanes` or as a role is chosen over one that only shares its Herdr workspace; several candidates at the deciding step exit 3 naming them; an unknown caller is an error; `[fleet].program` is refused. | Test |
| FR-055-AC-10 | `program create` writes a new version-1 program document at revision 1 in the relay and refuses one that exists; program names are case-sensitive: two documents differing only in case are each reached by their exact name, and a name that matches neither is refused with `no program X; did you mean Y`; a configuration with a `[programs.<P>]` or `[coordinator.programs.<P>]` table is refused, saying programs live in the relay; `program lane add` and `program lane remove` rewrite the roster; `program lane list` reports unregistered lanes without failing. | Test |
| FR-055-AC-11 | `fleet assign LANE <refs>...` resolves the references, refuses a caller that is not the program's `orchestrator` (else its `coordinator`), and writes the lane scope through relay-core; `scope set --lane` and `fleet assign` refuse a ticket another lane's scope reserves through one shared check. | Test |
| FR-055-AC-12 | `scope resolve --json` prints the resolved refs and writes nothing; an unknown or ambiguous name exits non-zero with the `error`, `input` and `candidates` JSON on stdout. | Test |
| FR-055-AC-13 | `scope show --json` prints the owner kind and id with the scope or null, and `program show --json` prints the program's roles, lanes, scope, stored document schema version, reader's supported schema version and reader capabilities. | Test |
| FR-055-AC-14 | A competing scope edit invalidates a stale set, clear or assignment. A refused assignment exits non-zero and queues nothing. | Test |
| FR-055-AC-15 | The ledger has schema version 14 and no table, view or column named with the retired word; a cache of another layout version is discarded on open and its entries are not served, while other tables in the file are kept. | Test |
| FR-055-AC-16 | Without `--program`, another program's document that fails validation or does not decode does not affect selection; the chosen program's invalid document is an error that exits 3 for `fleet status`, `fleet tick` and `fleet saturation`; no matching program exits 2 with `{"error":"no_program","workspace":…}` under `--json`, or 3 naming a record that does not decode; an unreachable relay exits 3, except `fleet status` without `--program`, which runs unscoped with the relay reported as an `unreadable_source` defect. | Test |
| FR-055-AC-17 | `program set` rewrites only the role, workspace, team and `enforce` keys it is given and keeps every other field of the program document; no key, an empty value or a role that is not `server:workspace:tab` is refused and leaves the document unchanged. | Test |
| FR-055-AC-18 | `program repo add` appends a `repos` entry with its purpose and `program repo remove` deletes one; adding a listed repository, removing an unlisted one, an invalid `owner/name` or an empty purpose is refused; `program show` lists each repository with its purpose. | Test |
| FR-055-AC-19 | Concurrent edits of one program document all land through the relay revision check; an edit that meets a revision mismatch reads again and retries, and one that still meets other writers after the bounded retries fails without writing. | Test |
| FR-055-AC-20 | `program list --json` prints every valid program document as a `program show` object under `programs`, every document whose body fails the schema under `unreadable` (`program`, `revision`, `error`) and every record that does not decode with a null `revision` and its decode reason, and exits 0, with empty lists when the relay holds none; a record that does not decode does not stop the other programs from being listed or edited; `--mine` returns every program the selection rule picks for the caller and lists as unreadable only documents whose raw roster, roles or workspace match the caller or that do not decode, never another program's invalid document. | Test |
| FR-055-AC-21 | `program delete P --revision N` removes the document at revision N, also one that fails the schema, after which `program create P` succeeds; at another revision it is refused naming the current revision and nothing is removed; `program delete P` without `--revision` removes a record that does not decode and refuses a valid document naming `--revision` with its revision; a revision given for a record that does not decode is refused naming the form without it; a missing program is refused, suggesting a name that differs only in case. | Test |
| FR-055-AC-22 | `agent-msg whoami --json` answering exactly `{"lead":false}`, or a lead identity whose `address` is null, means the caller has no identity: `program list --mine` exits 0 with no programs and only records that do not decode under `unreadable`, `program show` and the other default-program commands (including `coordinator check` and `fleet status`) exit 2 with `no_program` naming that the session is not a placed lead or has no verified address and `--program P`, and a named program still resolves; a lead identity is read as before, and any other answer, `{"lead":true}` or `{"lead":false}` with another field included, is invalid. | Test |
| FR-055-AC-23 | `scope set --program P` and `scope set --lane ADDR` without `--description` keep the owner's current description, `--description ""` clears it and other text replaces it; `fleet assign` keeps, clears or replaces a lane's description the same way; `scope set`, `scope show` and `fleet assign` print the resulting description in text (`description: (none)` when there is none) and JSON. A lane description kept or given by a writer without `--block` loses a leading Block token ([FR-069](./FR-069-blocks.md)). | Test |
| FR-055-AC-24 | `program set P --assignment <blocks\|chunks\|ready_queue>` changes the assignment mode under the revision check, and `program show` prints the mode, `ready_queue` included. | Test |
| FR-055-AC-25 | `program lane remove` clears the removed lane's relay scope at the revision it read, when no other program lists the lane. A failed clear exits 4 naming the lane; the roster edit stands. | Test |
| FR-055-AC-26 | `scope set --lane <lane> --block <slug> <refs>` is refused unless the lane's program is in `blocks` mode and the caller is its orchestrator (else its coordinator), and refuses a ticket with an incomplete label list or another Block's label, all before any write. It then adds the missing `block/<slug>` labels and writes the lane scope with the description led by `block/<slug>: `. It sends no relay message, writes no ledger row and posts no comment. A relay refusal removes exactly the labels this run added. | Test |
| FR-055-AC-27 | A mandatory handoff refusal or unavailable evaluation prevents a fleet assignment from sending, including without `--require-plan`. Legacy programs retain the warning behavior for optional plan recording. | Test |
| FR-055-AC-28 | Before every coordination write, including writes to a program with an existing owner tip, Board checks the operator-controlled deployment enrollment for that exact program and activation. The operator publishes a closed Deployment v1 record at `board:deployment:<program>` and an independent complete installed reader-to-release map at `board:installed:<program>`. Board watches both records, compares the roster for exact equality and installs the operator's bytes at `board:readers:<program>` starting at revision one. Updates and revocations require the next revision and a distinct operator original. Any pending change or revocation immediately holds writes. The enrollment binds a positive revision, the complete installed roster and each reader's verified release and codecs. All readers must support `program.owner-tip`, `plan.owner-recorded.board`, `board.coordination.v1` and each emitted event codec. Missing, partial, revoked, stale or concurrently changed enrollment blocks the entire write. | Test |
| FR-055-AC-29 | Only the deployment owner can attest a virgin namespace with a single-use `board:bootstrap:v1` grant naming the first enrollment original. Board consumes it and installs the shared index and permanent installation marker atomically with the first enrollment. An existing marker, index or installed reader record forbids bootstrap. Loss after installation requires verified restoration of the original shared state and holds every program until restored. Board compares the exact original stream prefix, physical program revision, governing activation and shared custody indexes in one commit. Case, lane, role, slot and campaign claims exclude competing programs. A lost reply resolves by the original operation and exact payload. A mismatched replay or missing original holds authority. | Test |

## Dependencies

- relay-core lane scopes use `lane_scope_versioned` to supply the expected revision
  to `set_lane_scope`, `clear_lane_scope` and `assign` (ix-relay FR-057, FR-072).
  Read-only consumers use `lane_scope` and `lane_scopes`.
- relay-core program documents: `program_doc`, `program_doc_results`, `put_program_doc` with
  an expected revision, `delete_program_doc`, `delete_undecodable_program_doc`,
  `is_program_name` (ix-relay FR-077).
