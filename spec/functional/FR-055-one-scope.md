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
   `scope set --lane` refuses a ticket reference that another lane's scope already
   reserves, with the same check `fleet assign` applies.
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
   [FR-037](./FR-037-fleet-observed-ticket-and-drift.md)) is resolved and not in its scope
   gets an `out_of_scope` notice naming both. An observed ticket absent from the snapshot,
   or read against a snapshot older than the freshness bound, is `unresolved` and gets no
   `out_of_scope` notice. Two lanes whose scopes share an initiative or
   project reference get one `scope_overlap` notice naming the lanes and the shared
   references.
7. **Programs.** `program show P`, `program create P --coordinator ADDR --workspace WS
   [--linear-team T]`, `program check P`, `program set P [--coordinator ADDR] [--orchestrator ADDR]
   [--planner ADDR] [--workspace WS] [--linear-team T]`, `program repo add P OWNER/NAME
   --purpose TEXT`, `program repo remove P OWNER/NAME`, `program lane add|remove P ADDR`
   and `program lane list P` read and write the program registry and scope files, so no
   agent edits a scope file by hand. `program set` rewrites only the keys it is given.
   Every edit goes through the one scope-file writer: it takes an advisory lock on
   `<file>.lock`, reads the file again under the lock, applies the edit, validates the
   whole file, writes a uniquely named temporary file in the same directory, syncs it and
   renames it over the file, so concurrent edits are serialized and none is lost. Comments
   and layout of keys the edit does not change are kept. The configuration file is written
   the same way. `program
   create` refuses a scope file that exists (there is no `--force`) and writes a new
   version-2 scope file and appends `[programs.P] scope = …` to the
   configuration without changing the rest of it. `program lane list` reports each
   listed lane's registration and the unlisted sessions of the workspace; an unreadable
   registry is reported in the list, not as a failure.
8. **Program selection.** `fleet status`, `fleet tick`, `fleet saturation`, `next`,
   `program show` and `coordinator` take `--program P`. Without it the caller's program
   is chosen from the caller's `server:workspace:tab` address: first the registered
   programs that list the caller in `[[lanes]]` or as `coordinator`, `orchestrator` or
   `planner`; when none does, the programs whose `herdr_workspace` is the caller's Herdr
   workspace. One candidate is the program. Several exit 3 with `pass --program` and the
   candidates. None exits 2 (`no_program`). `[fleet].program` is refused.
   `program list [--mine] --json` prints
   `{"programs":[<program show object>…],"unreadable":[{"program","path","error"}…]}` and
   exits 0, also when both lists are empty. `unreadable` holds the registered programs whose
   scope file cannot be loaded; each is also warned about on stderr, and text output prints
   them. `--mine` keeps the programs the selection rule picks and returns every one of them
   instead of failing on several; its `unreadable` holds only files that may be the
   caller's: the file's raw roster, roles or workspace match the caller, or the file is not
   TOML at all. A caller of the panel treats a non-empty `unreadable` as an error.
9. **Version.** The scope file carries `version = 2`. A file without it or with another
   version is refused with a message that names its version and gives the command path:
   move the file aside, then `ix-board program create P …`, `program set`, `program lane
   add`, `program repo add` and `scope set --program P`, as docs/scope.md describes.
   There is no converter and no migration.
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
13. **Selecting the caller's program.** Without `--program`, the selection reads only the
    role, lane and workspace keys of each registered scope file, and only the chosen
    program's file is loaded in full; another program's file that fails validation does not
    affect the caller. A registered file that cannot be read or parsed as TOML may be the
    caller's, so when no program matches and such a file exists the command exits 3 naming
    it. When no registered program matches and every file was read the command exits 2 and,
    with `--json`, prints `{"error":"no_program","workspace":…}` on stdout. A named or chosen
    program whose scope file cannot be loaded exits 3.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-055-AC-1 | No ix-board command, flag or JSON field contains the word `focus`; `ix-board focus` is not a command. | Test |
| FR-055-AC-2 | Names resolve exactly and ignoring case to an initiative or project reference with its label; a ticket identifier passes through; `kind:value` fixes the kind; an unknown name lists near candidates, an ambiguous name lists every match, and a reference named twice is refused. | Test |
| FR-055-AC-3 | `scope set --program P` writes `[scope]` (refs with id and label, description, set_by, set_at_ms) to the program's scope file and `scope show --program P` reads it back; `scope clear --program P` removes it. | Test |
| FR-055-AC-4 | A ticket is in scope through an explicit ticket reference or an ancestor's, a project reference, or an initiative reference's projects, and not otherwise. | Test |
| FR-055-AC-5 | `scope status`, `scope plan`, `scope hygiene` and `scope expand` with `--program P` report the selection of the program's scope references. | Test |
| FR-055-AC-6 | The first ticket reference of a lane scope is the lane's `current` ticket in `fleet status`, and the lane's explicit ticket references are its reserved tickets. | Test |
| FR-055-AC-7 | A resolved observed ticket outside the lane scope gives one `out_of_scope` notice naming both, and an observed ticket missing from the snapshot or read against a stale snapshot gives none under ticket, project and initiative scopes; two lanes sharing a project or initiative reference give one `scope_overlap` notice naming both lanes and the shared references. | Test |
| FR-055-AC-8 | A scope file without `version = 2` is refused with a message naming its version, the command path (`program create`, `program set`, `program lane add`, `program repo add`, `scope set --program`) and docs/scope.md; `program create` refuses an existing scope file. | Test |
| FR-055-AC-9 | Without `--program`, a program that lists the caller in `[[lanes]]` or as a role is chosen over one that only shares its Herdr workspace; several candidates at the deciding step exit 3 naming them; an unknown caller is an error; `[fleet].program` is refused. | Test |
| FR-055-AC-10 | `program create` writes a new scope file and appends a registry entry that leaves the rest of the configuration byte for byte; `program lane add` and `program lane remove` rewrite the roster; `program lane list` reports unregistered lanes without failing. | Test |
| FR-055-AC-11 | `fleet assign LANE <refs>...` resolves the references, refuses a caller that is not the program's `orchestrator`, and writes the lane scope through relay-core; `scope set --lane` and `fleet assign` refuse a ticket another lane's scope reserves through one shared check. | Test |
| FR-055-AC-12 | `scope resolve --json` prints the resolved refs and writes nothing; an unknown or ambiguous name exits non-zero with the `error`, `input` and `candidates` JSON on stdout. | Test |
| FR-055-AC-13 | `scope show --json` prints the owner kind and id with the scope or null, and `program show --json` prints the program's roles, lanes and scope. | Test |
| FR-055-AC-14 | A `fleet assign` whose message was sent but whose scope write failed exits non-zero, says `sent, scope not stored` and `do not resend`, names `scope set --lane`, and sends once. | Test |
| FR-055-AC-15 | The ledger has schema version 14 and no table, view or column named with the retired word; a cache of another layout version is discarded on open and its entries are not served, while other tables in the file are kept. | Test |
| FR-055-AC-16 | Without `--program`, a scope file of another program that fails validation does not affect selection; the chosen program's invalid file is an error; a file that is not TOML with no match exits 3 naming it; no matching program with every file read exits 2 with `{"error":"no_program","workspace":…}` under `--json`, and a load failure exits 3. | Test |
| FR-055-AC-17 | `program set` rewrites only the role, workspace and team keys it is given and keeps every other key of the scope file; no key, an empty value or a role that is not `server:workspace:tab` is refused and leaves the file unchanged. | Test |
| FR-055-AC-18 | `program repo add` appends a `[[repos]]` entry with its purpose and `program repo remove` deletes one; adding a listed repository, removing an unlisted one, an invalid `owner/name` or an empty purpose is refused; `program show` lists each repository with its purpose. | Test |
| FR-055-AC-19 | Concurrent edits of one scope file through the writer all land; a hand comment and the layout of an unchanged key survive an edit; the temporary file is unique per writer and the configuration write of `program create` uses the same writer. | Test |
| FR-055-AC-20 | `program list --json` prints every loadable registered program as a `program show` object under `programs` and every registered program whose scope file cannot be loaded under `unreadable` (`program`, `path`, `error`), and exits 0, with empty lists when none is registered; `--mine` returns every program the selection rule picks for the caller and lists as unreadable only files whose raw roster, roles or workspace match the caller or that are not TOML, never another program's broken file. | Test |

## Dependencies

- relay-core lane scopes: `set_lane_scope`, `clear_lane_scope`, `lane_scope`,
  `lane_scopes`, and `assign` taking a lane scope (ix-relay SWM-797).
