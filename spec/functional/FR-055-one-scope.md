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
---
# FR-055: One scope for programs and lanes

## Description

ix-board SHALL have one concept for what a program or a lane covers: a **scope**. A
scope is an ordered list of references (`initiative:<uuid>`, `project:<uuid>` and
ticket identifiers such as `QSL-123`), an optional `description`, `set_by` and
`set_at_ms` (milliseconds since the Unix epoch; the relay-core `LaneScope` shape). Each reference stores its id and the name or title it had when it was set.

Each scope has one owner. A **program** keeps its scope in the `[scope]` table of
its scope file ([FR-019](./FR-019-program-scope-check.md)). A **lane** keeps its scope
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
   caller's address as `set_by` and the current time as `set_at_ms`. With neither
   flag the owner is the caller's own lane (`agent-msg whoami`). A program scope is
   written to the program's scope file; a lane scope is written through relay-core.
   `scope show` prints the scope (text or JSON) and `scope clear` removes it.
3. **Reports.** `scope status`, `scope plan`, `scope hygiene` and `scope expand` take
   inline selectors (`--initiative`, `--project`, `--milestone`, `--issue`) or one
   owner (`--program P` or `--lane ADDR`) whose scope is the selection.
4. **Membership.** A ticket is in a scope when a ticket reference names it or one of
   its ancestors, its project is a project reference, or its project belongs to an
   initiative reference, all read from the Linear snapshot.
5. **Current ticket.** The first ticket reference of a lane scope is the lane's
   current ticket. `fleet status` reports each lane's scope as `scope` and its
   current ticket as `current`. The explicit ticket references of every lane scope
   are the tickets reserved to that lane for the coordinator and the tick.
6. **Checks.** A lane whose observed ticket (from its branch or working directory,
   [FR-037](./FR-037-fleet-scope-and-drift.md)) is not in its scope gets an
   `out_of_scope` notice naming both. Two lanes whose scopes share an initiative or
   project reference get one `scope_overlap` notice naming the lanes and the shared
   references.
7. **Programs.** `program show P`, `program create P --coordinator ADDR --workspace WS
   [--linear-team T]`, `program check P`, `program set P [--coordinator ADDR] [--orchestrator ADDR]
   [--planner ADDR] [--workspace WS] [--linear-team T]`, `program repo add P OWNER/NAME
   --purpose TEXT`, `program repo remove P OWNER/NAME`, `program lane add|remove P ADDR`
   and `program lane list P` read and write the program registry and scope files, so no
   agent edits a scope file by hand. `program set` rewrites only the keys it is given;
   every edit goes through the one scope-file writer, which validates the whole file
   before replacing it. `program
   create` writes a new version-2 scope file and appends `[programs.P] scope = …` to the
   configuration without changing the rest of it. `program lane list` reports each
   listed lane's registration and the unlisted sessions of the workspace; an unreadable
   registry is reported in the list, not as a failure.
8. **Program selection.** `fleet status`, `fleet tick`, `fleet saturation`, `next` and
   `coordinator` take `--program P`. Without it the program is the one registered
   program whose `herdr_workspace` is the caller's Herdr workspace; none or several is
   an error listing the registered programs. `[fleet].program` is refused.
9. **Version.** The scope file carries `version = 2`. A file without it or with another
   version is refused with a message to rewrite it as version 2 and set its scope with
   `ix-board scope set --program P`. There is no migration.
10. **JSON contracts.** `scope resolve <name|ref>... --json` prints `{"refs":[…]}` and
    writes nothing; an unknown or ambiguous name exits non-zero and prints
    `{"error":"unknown"|"ambiguous","input":…,"candidates":[{kind,id,label}]}` on
    stdout. `scope show --program P|--lane ADDR --json` prints
    `{"owner":{"kind":"program"|"lane","id":…},"scope":<scope>|null}`. `program show [P]
    --json` prints the program's `program`, `linear_team`, `herdr_workspace`,
    `coordinator`, `orchestrator`, `planner`, `lanes[{address}]`,
    `repos[{name,purpose}]` and `scope` (or null);
    without P it shows the caller's program.
11. **Sent, not stored.** When `fleet assign` has sent the message but the lane scope
    write fails, it exits non-zero, reports `sent, scope not stored`, tells the caller
    not to resend and to rerun `ix-board scope set --lane ADDR <refs>`, and does not
    resend.
12. **Stored names.** The fleet ledger (schema version 14) names the ticket a lane is observed
    working on `observed` (`drift_finding.observed`, `lane_interval.observed`); a ledger of another
    version is refused and is reset by hand. The read cache keeps a layout version; a cache of
    another version has its snapshot and hygiene-baseline tables discarded and rebuilt on open,
    and nothing is converted.
13. **Selecting the caller's program.** Without `--program`, only the registered program whose
    scope file names the caller's Herdr workspace is loaded in full; another program's file that
    is invalid or unreadable does not affect the caller. When no registered program uses the
    workspace the command exits 2 and, with `--json`, prints
    `{"error":"no_program","workspace":…}` on stdout. A named or matched program whose scope
    file cannot be loaded exits 3.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-055-AC-1 | No ix-board command, flag or JSON field contains the word `focus`; `ix-board focus` is not a command. | Test |
| FR-055-AC-2 | Names resolve exactly and ignoring case to an initiative or project reference with its label; a ticket identifier passes through; `kind:value` fixes the kind; an unknown name lists near candidates, an ambiguous name lists every match, and a reference named twice is refused. | Test |
| FR-055-AC-3 | `scope set --program P` writes `[scope]` (refs with id and label, description, set_by, set_at_ms) to the program's scope file and `scope show --program P` reads it back; `scope clear --program P` removes it. | Test |
| FR-055-AC-4 | A ticket is in scope through an explicit ticket reference or an ancestor's, a project reference, or an initiative reference's projects, and not otherwise. | Test |
| FR-055-AC-5 | `scope status`, `scope plan`, `scope hygiene` and `scope expand` with `--program P` report the selection of the program's scope references. | Test |
| FR-055-AC-6 | The first ticket reference of a lane scope is the lane's `current` ticket in `fleet status`, and the lane's explicit ticket references are its reserved tickets. | Test |
| FR-055-AC-7 | An observed ticket outside the lane scope gives one `out_of_scope` notice naming both; two lanes sharing a project or initiative reference give one `scope_overlap` notice naming both lanes and the shared references. | Test |
| FR-055-AC-8 | A scope file without `version = 2` is refused with a message naming its version and `ix-board scope set`. | Test |
| FR-055-AC-9 | Without `--program`, the program is the single registered program whose Herdr workspace is the caller's; no match, several, or an unknown caller is an error listing the registered programs; `[fleet].program` is refused. | Test |
| FR-055-AC-10 | `program create` writes a new scope file and appends a registry entry that leaves the rest of the configuration byte for byte; `program lane add` and `program lane remove` rewrite the roster; `program lane list` reports unregistered lanes without failing. | Test |
| FR-055-AC-11 | `fleet assign LANE <refs>...` resolves the references, refuses a caller that is not the program's `orchestrator`, and writes the lane scope through relay-core. | Test |
| FR-055-AC-12 | `scope resolve --json` prints the resolved refs and writes nothing; an unknown or ambiguous name exits non-zero with the `error`, `input` and `candidates` JSON on stdout. | Test |
| FR-055-AC-13 | `scope show --json` prints the owner kind and id with the scope or null, and `program show --json` prints the program's roles, lanes and scope. | Test |
| FR-055-AC-14 | A `fleet assign` whose message was sent but whose scope write failed exits non-zero, says `sent, scope not stored` and `do not resend`, names `scope set --lane`, and sends once. | Test |
| FR-055-AC-15 | The ledger has schema version 14 and no table, view or column named with the retired word; a cache of another layout version is discarded on open and its entries are not served, while other tables in the file are kept. | Test |
| FR-055-AC-16 | Without `--program`, an invalid or unreadable scope file of another program does not affect selection; the matched program's invalid file is an error; no matching program exits 2 with `{"error":"no_program","workspace":…}` under `--json`, and a load failure exits 3. | Test |
| FR-055-AC-17 | `program set` rewrites only the role, workspace and team keys it is given and keeps every other key of the scope file; no key, an empty value or a role that is not `server:workspace:tab` is refused and leaves the file unchanged. | Test |
| FR-055-AC-18 | `program repo add` appends a `[[repos]]` entry with its purpose and `program repo remove` deletes one; adding a listed repository, removing an unlisted one, an invalid `owner/name` or an empty purpose is refused; `program show` lists each repository with its purpose. | Test |

## Dependencies

- relay-core lane scopes: `set_lane_scope`, `clear_lane_scope`, `lane_scope`,
  `lane_scopes`, and `assign` taking a lane scope (ix-relay SWM-797).
