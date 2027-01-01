---
id: EVIDENCE-OPERATIONS
title: "Exact evidence operation registry"
type: value_object
object: value_object
---
# Exact evidence operation registry

Normative parsed-variant × execution-context × provider-port × subject-scope × ceiling join for M50 G50.1/M53 G53.1. Grounded in source base1d2a687c, unchanged src/deploy at reviewed draft97146a7d. Values tagged T1 targets are intended new acceptance ceilings, not claims of current enforcement. Current D083/D110 provisional decisions are adopted below; D102/D105 parameters are declared unset for owner configuration before the code ticket, not SPEC holds.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| parsed_variant | String | 1..1 | |
| execution_context | String | 1..1 | |
| canonical_subject_scope | JsonObject | 1..1 | |
| profile | String | 1..1 | |
| request_ceiling | Integer | 1..1 | min: 0 |
| source_budget_seconds | Integer | 1..1 | min: 0 |
| policy_revision | String | 1..1 | |

## Admission join

Workflow role/task-kind identities are open declarations qualified through EVIDENCE-AUTHORITY and actual M12 Assignment/AssignmentCaseBinding when assigned. The closed set below describes parsed source operations, ports, quota caller contexts and scope/ceilings, not allowed workflow role names. New role definitions do not require new command rows when they exercise an existing compatible operation through a checked grant. An autonomous controller must prove its owning no-assignment authority. Operator/background context and native provider/effect authority remain independently authenticated; changing a role name cannot select privileged quota access.

The exact leaves below are the coverage set. Parse global presentation flags before selecting a leaf; no command may be admitted solely from a caller-label family string. A declaration is the join of that leaf, the mode refinements below, execution-context class, exact canonical argument/plan scope, named profile ports/operation IDs and finite ceiling. Unknown leaf, profile, source operation, scope identity, cardinality, clock/policy or native authority refuses the affected external operation. A local-only mode may still run without provider permission.

Each row's scope is the exact selected program revision, ticket IDs, repository/PR/head, lane/epoch/session generation, host, URL, series/period or file interval from parsed arguments and authenticated records. Expanding to other scopes is refused. Free text labels authorize nothing. Native protected-provider rows additionally require the exact private host configuration, authenticated peer, intent/operation and current generation; platform-disabled rows are unavailable.

Physical cost minimum is one request/round per dispatch (304/retry/page/probe included), zero for a verified cache hit or local-only row. Linear complexity estimate is10,000 per request, actual cost settles from provider; no estimate resets a run. Other applicable provider dimensions require their approved typed cost policy/evidence or hold, never an invented zero. Before dispatch, row ceiling/cardinality is reserved through M53. Ceilings expressed as formulas are evaluated from verified selected/changed-set sizes and closed page limits; unknown is defer, not zero.

For legacy source paths without an existing aggregate bound, the declared finite source budget is the sum of admitted port-call ceilings × the stated existing per-call timeout, capped by any smaller inherited RunContext/authorization deadline. This is an explicit new bound, not a claim that legacy source already enforced it. Local processing cannot extend it. Controller/flow30s, controllerGitHub32/Relay16 and changed-set formulas are sourced T1 targets; the current controller already enforces8 Linear observations. Mutations/proofs get an explicitly reserved allowance rather than consuming observation permits silently.

## Exact parsed coverage

Operator/background below is the existing explicit manual caller class for the resolved label; every scheduled cadence/hook context is background regardless of child leaf. The new dispatcher authenticates that context; it does not trust IX_BOARD_REQUEST_CALLER alone. Unlisted native modes fail closed.

| Parsed leaf | Profile | Manual class | Parser source | Platform |
|---|---|---|---|---|
| role-state | LOCAL | background | src/main.rs::Command | all supported platforms |
| next | W | operator | src/main.rs::Command | all supported platforms |
| project-chunk | W | operator | src/main.rs::Command | all supported platforms |
| search | W | operator | src/main.rs::Command | all supported platforms |
| issues | W | operator | src/main.rs::Command | all supported platforms |
| agents | HOST | operator | src/main.rs::Command | all supported platforms |
| __agent-probe | HOST | background | src/main.rs::Command | hidden native |
| drift | W | operator | src/main.rs::Command | all supported platforms |
| roadmap | S | operator | src/main.rs::Command | all supported platforms |
| reconcile | W | operator | src/main.rs::Command | all supported platforms |
| chain | W | operator | src/main.rs::Command | all supported platforms |
| logjam | W | operator | src/main.rs::Command | all supported platforms |
| orphans | W | operator | src/main.rs::Command | all supported platforms |
| review post | REVIEW | background | src/review/mod.rs::Command | all supported platforms |
| review merge-ready | REVIEW | background | src/review/mod.rs::Command | all supported platforms |
| review gate | REVIEW | operator | src/review/mod.rs::Command | all supported platforms |
| review stats | REVIEW | operator | src/review/mod.rs::Command | all supported platforms |
| review approval | REVIEW | operator | src/review/mod.rs::Command | all supported platforms |
| review protected-provider | REVIEW | background | src/review/mod.rs::Command | Linux only |
| lead list | LEAD | operator | src/lead.rs::Command | all supported platforms |
| lead check | LEAD | operator | src/lead.rs::Command | all supported platforms |
| lead defer-cleanup | LEAD | background | src/lead.rs::Command | all supported platforms |
| lead recover | LEAD | operator | src/lead.rs::Command | all supported platforms |
| lead events | LEAD | background | src/lead.rs::Command | all supported platforms |
| lead child-hook | LEAD | background | src/lead.rs::Command | all supported platforms |
| lead declare-child-binding | LEAD | background | src/lead.rs::Command | all supported platforms |
| lead case-adopt | LEAD | operator | src/lead.rs::Command | all supported platforms |
| lead case-close | LEAD | background | src/lead.rs::Command | Linux only |
| lead case-start-build | LEAD | background | src/lead.rs::Command | Linux only |
| lead resume-prepare | LEAD | background | src/lead.rs::Command | all supported platforms |
| lead resume-attest | LEAD | background | src/lead.rs::Command | all supported platforms |
| lead resume-verify | LEAD | background | src/lead.rs::Command | all supported platforms |
| lead stop | LEAD | background | src/lead.rs::Command | all supported platforms |
| problem report | PROBLEM | operator | src/problem_report.rs::Command | all supported platforms |
| problem feature status | BOARD-OWNER | operator | src/problem_report.rs::Command | all supported platforms |
| problem feature reconcile | BOARD-OWNER | operator | src/problem_report.rs::Command | all supported platforms |
| flow replay | LOCAL | background | src/flow/mod.rs::Command | all supported platforms |
| flow check | FLOW | background | src/flow/mod.rs::Command | all supported platforms |
| flow report | METRICS | background | src/flow/mod.rs::Command | all supported platforms |
| flow ticket-report | METRICS | background | src/flow/mod.rs::Command | all supported platforms |
| flow batch-report | METRICS | background | src/flow/mod.rs::Command | all supported platforms |
| flow round | METRICS | background | src/flow/mod.rs::Command | all supported platforms |
| flow metrics | METRICS | background | src/flow/mod.rs::Command | all supported platforms |
| flow snapshot | LOCAL | background | src/flow/mod.rs::Command | all supported platforms |
| flow extract-traces | LOCAL | background | src/flow/mod.rs::Command | all supported platforms |
| schedule reviews | LOCAL | background | src/schedule/mod.rs::Command | all supported platforms |
| schedule obligations | BOARD-OWNER | background | src/schedule/mod.rs::Command | all supported platforms |
| schedule record | BOARD-OWNER | background | src/schedule/mod.rs::Command | all supported platforms |
| schedule reconcile | BOARD-OWNER | background | src/schedule/mod.rs::Command | all supported platforms |
| factory ingest | INGEST | operator | src/factory/cli.rs::Action | all supported platforms |
| factory log | PLAN | operator | src/factory/cli.rs::Action | all supported platforms |
| factory replay | PLAN | operator | src/factory/cli.rs::Action | all supported platforms |
| factory advance | PLAN | operator | src/factory/cli.rs::Action | all supported platforms |
| factory view | PLAN | operator | src/factory/cli.rs::Action | all supported platforms |
| factory forecast | PLAN | operator | src/factory/cli.rs::Action | all supported platforms |
| coordinator check | FLEET | operator | src/coordinator/cli.rs::Command | all supported platforms |
| coordinator hook | FLEET | background | src/coordinator/cli.rs::Command | all supported platforms |
| coordinator retry | FLEET | operator | src/coordinator/cli.rs::Command | all supported platforms |
| failures cluster | LOCAL | background | src/main.rs::FailuresCommand | all supported platforms |
| cache status | LOCAL | background | src/main.rs::CacheCommand | all supported platforms |
| cache requests | LOCAL | operator | src/main.rs::CacheCommand | all supported platforms |
| auth login | LOCAL | operator | src/main.rs::AuthCommand | all supported platforms |
| auth status | LOCAL | operator | src/main.rs::AuthCommand | all supported platforms |
| auth logout | LOCAL | operator | src/main.rs::AuthCommand | all supported platforms |
| fleet status | FLEET | operator | src/main.rs::FleetCommand | all supported platforms |
| fleet assign | FLEET | operator | src/main.rs::FleetCommand | all supported platforms |
| fleet tick | FLEET | operator | src/main.rs::FleetCommand | all supported platforms |
| fleet saturation | FLEET | background | src/main.rs::FleetCommand | all supported platforms |
| fleet contracts check | FLEET | background | src/main.rs::ContractsCommand | all supported platforms |
| fleet saturation collect | FLEET | background | src/main.rs::SaturationCommand | all supported platforms |
| fleet ledger query | LOCAL | background | src/main.rs::LedgerCommand | all supported platforms |
| fleet ledger note | LOCAL | background | src/main.rs::LedgerCommand | all supported platforms |
| fleet ledger route-defect | LOCAL | background | src/main.rs::LedgerCommand | all supported platforms |
| fleet cycle start | LOCAL | operator | src/main.rs::CycleCommand | all supported platforms |
| fleet cycle end | LOCAL | operator | src/main.rs::CycleCommand | all supported platforms |
| fleet capacity status | FLEET | operator | src/main.rs::CapacityCommand | all supported platforms |
| fleet capacity start | FLEET | operator | src/main.rs::CapacityCommand | all supported platforms |
| fleet capacity step | FLEET | operator | src/main.rs::CapacityCommand | all supported platforms |
| fleet capacity window | FLEET | operator | src/main.rs::CapacityCommand | all supported platforms |
| fleet capacity end | FLEET | operator | src/main.rs::CapacityCommand | all supported platforms |
| fleet capacity drain | FLEET | operator | src/main.rs::CapacityCommand | all supported platforms |
| fleet capacity remove | FLEET | operator | src/main.rs::CapacityCommand | all supported platforms |
| cadence due | CADENCE | background | src/main.rs::CadenceCommand | all supported platforms |
| cadence run | CADENCE | background | src/main.rs::CadenceCommand | all supported platforms |
| hygiene check | HOST | operator | src/main.rs::HygieneCommand | all supported platforms |
| hygiene clean | HOST | operator | src/main.rs::HygieneCommand | all supported platforms |
| host check | HOST | background | src/main.rs::HostCommand | all supported platforms |
| build status | HOST | background | src/main.rs::BuildCommand | all supported platforms |
| retro snapshot | HISTORY | background | src/main.rs::RetroCommand | all supported platforms |
| retro delta | LOCAL | background | src/main.rs::RetroCommand | all supported platforms |
| retro backfill | HISTORY | background | src/main.rs::RetroCommand | all supported platforms |
| retro cost-local | LOCAL | background | src/main.rs::RetroCommand | all supported platforms |
| retro eval | HISTORY | background | src/main.rs::RetroCommand | all supported platforms |
| project set-status | PROJECT | operator | src/main.rs::ProjectCommand | all supported platforms |
| project set-priority | PROJECT | operator | src/main.rs::ProjectCommand | all supported platforms |
| scope set | W | operator | src/scope_cli.rs::ScopeCommand | all supported platforms |
| scope resolve | W | operator | src/scope_cli.rs::ScopeCommand | all supported platforms |
| scope show | W | operator | src/scope_cli.rs::ScopeCommand | all supported platforms |
| scope clear | W | operator | src/scope_cli.rs::ScopeCommand | all supported platforms |
| scope status | W | operator | src/scope_cli.rs::ScopeCommand | all supported platforms |
| scope plan | W | operator | src/scope_cli.rs::ScopeCommand | all supported platforms |
| scope hygiene | W | operator | src/scope_cli.rs::ScopeCommand | all supported platforms |
| scope blocks | W | operator | src/scope_cli.rs::ScopeCommand | all supported platforms |
| scope expand | W | operator | src/scope_cli.rs::ScopeCommand | all supported platforms |
| program list | PLAN | operator | src/scope_cli.rs::ProgramCommand | all supported platforms |
| program show | PLAN | operator | src/scope_cli.rs::ProgramCommand | all supported platforms |
| program create | PLAN | operator | src/scope_cli.rs::ProgramCommand | all supported platforms |
| program validate | W | operator | src/scope_cli.rs::ProgramCommand | all supported platforms |
| program activate | W | operator | src/scope_cli.rs::ProgramCommand | all supported platforms |
| program delete | PLAN | operator | src/scope_cli.rs::ProgramCommand | all supported platforms |
| program check | S | operator | src/scope_cli.rs::ProgramCommand | all supported platforms |
| program set | PLAN | operator | src/scope_cli.rs::ProgramCommand | all supported platforms |
| program approve-queue | PROJECT | operator | src/automation.rs::Approval via ProgramCommand::Approval | all supported platforms |
| program revoke-queue | PROJECT | operator | src/automation.rs::Approval via ProgramCommand::Approval | all supported platforms |
| program approve-start | PROJECT | operator | src/automation.rs::Approval via ProgramCommand::Approval | all supported platforms |
| program revoke-start | PROJECT | operator | src/automation.rs::Approval via ProgramCommand::Approval | all supported platforms |
| program lane add | PLAN | operator | src/scope_cli.rs::LaneCommand | all supported platforms |
| program lane bind | PLAN | operator | src/scope_cli.rs::LaneCommand | all supported platforms |
| program lane unbind | PLAN | operator | src/scope_cli.rs::LaneCommand | all supported platforms |
| program lane remove | PLAN | operator | src/scope_cli.rs::LaneCommand | all supported platforms |
| program lane list | PLAN | operator | src/scope_cli.rs::LaneCommand | all supported platforms |
| program repo add | PLAN | operator | src/scope_cli.rs::RepoCommand | all supported platforms |
| program repo remove | PLAN | operator | src/scope_cli.rs::RepoCommand | all supported platforms |
| skills check | LOCAL | background | src/scope_cli.rs::SkillsCommand | all supported platforms |
| plan show | PLAN | operator | src/plan/cli.rs::Action | all supported platforms |
| plan restore-history | PLAN | background | src/plan/cli.rs::Action | all supported platforms |
| plan build-state | PLAN | background | src/plan/cli.rs::Action | all supported platforms |
| plan queue | PLAN | operator | src/plan/cli.rs::Action | all supported platforms |
| plan next | PLAN | operator | src/plan/cli.rs::Action | all supported platforms |
| plan add | PLAN | operator | src/plan/cli.rs::Action | all supported platforms |
| plan order | PLAN | operator | src/plan/cli.rs::Action | all supported platforms |
| plan assign | PLAN | operator | src/plan/cli.rs::Action | all supported platforms |
| plan move | PLAN | operator | src/plan/cli.rs::Action | all supported platforms |
| plan reconcile | PLAN | operator | src/plan/cli.rs::Action | all supported platforms |
| plan reconcile-many | PLAN | operator | src/plan/cli.rs::Action | all supported platforms |
| plan hold | PLAN | operator | src/plan/cli.rs::Action | all supported platforms |
| plan release | PLAN | operator | src/plan/cli.rs::Action | all supported platforms |
| plan controller | CONTROL | background | src/plan/cli.rs::Action | all supported platforms |
| plan eject | PLAN | operator | src/plan/cli.rs::Action | all supported platforms |
| plan batch analysis | PLAN | operator | src/plan/cli.rs::BatchAction | all supported platforms |
| plan batch demand | PLAN | operator | src/plan/cli.rs::BatchAction | all supported platforms |
| plan batch create | PLAN | operator | src/plan/cli.rs::BatchAction | all supported platforms |
| plan batch waits-on | PLAN | operator | src/plan/cli.rs::BatchAction | all supported platforms |
| plan batch build | PLAN | operator | src/plan/cli.rs::BatchAction | all supported platforms |
| plan batch release-activity | PLAN | operator | src/plan/cli.rs::BatchAction | all supported platforms |
| plan batch verify | PLAN | operator | src/plan/cli.rs::BatchAction | all supported platforms |
| plan batch add | PLAN | operator | src/plan/cli.rs::BatchAction | all supported platforms |
| plan batch remove | PLAN | operator | src/plan/cli.rs::BatchAction | all supported platforms |
| plan batch split | PLAN | operator | src/plan/cli.rs::BatchAction | all supported platforms |
| plan batch merge | PLAN | operator | src/plan/cli.rs::BatchAction | all supported platforms |
| plan landing create | PLAN | operator | src/plan/cli.rs::LandingAction | all supported platforms |
| plan landing add | PLAN | operator | src/plan/cli.rs::LandingAction | all supported platforms |
| plan landing test | PLAN | operator | src/plan/cli.rs::LandingAction | all supported platforms |
| plan landing order | PLAN | operator | src/plan/cli.rs::LandingAction | all supported platforms |
| plan radius set | PLAN | operator | src/plan/cli.rs::RadiusAction | all supported platforms |
| plan radius show | PLAN | operator | src/plan/cli.rs::RadiusAction | all supported platforms |
| plan handoff set | PLAN | background | src/plan/handoff/write.rs::Command | all supported platforms |
| plan handoff attest | PLAN | background | src/plan/handoff/write.rs::Command | all supported platforms |
| plan handoff revoke | PLAN | background | src/plan/handoff/write.rs::Command | all supported platforms |
| plan handoff book | PLAN | background | src/plan/handoff/write.rs::Command | all supported platforms |
| plan handoff withdraw-booking | PLAN | background | src/plan/handoff/write.rs::Command | all supported platforms |
| plan handoff show | PLAN | background | src/plan/handoff/write.rs::Command | all supported platforms |
| plan delivery apply | PLAN | background | src/plan/delivery/write.rs::Command | all supported platforms |
| plan delivery deliver | PLAN | background | src/plan/delivery/write.rs::Command | all supported platforms |
| plan delivery need | PLAN | background | src/plan/delivery/write.rs::Command | all supported platforms |
| plan delivery mark | PLAN | background | src/plan/delivery/write.rs::Command | all supported platforms |
| plan delivery show | PLAN | background | src/plan/delivery/write.rs::Command | all supported platforms |

## Closed provider profiles

| Profile | Permitted ports / operations | Request ceiling | Shared deadline | Evidence requirement |
|---|---|---|---|---|
| LOCAL | none | 0 | 0 external deadline | local file/record only |
| BOARD-OWNER | RelaySource.BoardProgramRead, BoardOriginalRead, BoardCompareCommit, BoardCommitReadback. M55 alone uses BoardJournalAppend, BoardJournalCheckpoint or BoardJournalCursorAdvance | 16 read rounds and at most one protected write. Status and obligations query have zero writes. | 30s total, Relay calls at most 10s each and shortened by enclosing grant or run | One authorized program and exact selected subject/operation cut. A scoped duty list is bounded to the program and caller. Unknown or incomplete prefix cannot establish absence. |
| W | LinearSource.workspace; RelaySource.program when scoped | Wdelta capped by source page limits; zero on valid cache hit | 30s × admitted Linear request ceiling + 10s × admitted Relay round ceiling | FreshComplete for decisions; DisplayWithin declared TTL only for display |
| S | LinearSource.summary; RelaySource.program; GitHubSource.repository when validating | Sdelta + one changed-repository validation per named repository | 30s × Linear ceiling + 20s × repository count + 10s × Relay ceiling | Complete current catalog for validation; dated display otherwise |
| PLAN | RelaySource.program/event; GitHubSource.guard; LinearSource.review/completion; BuildSource.declared | one document/log cut; exact guard batch/pages; only declared lifecycle effects | sum over permitted exact requests × source timeout; protected effect expiry caps further | Current pinned revision/head/typed receipt; historical replay retains original cut |
| CONTROL | RelaySource.program/event; GitHubSource.changes/guard; LinearSource.review/completion | Linear observations ≤8; GitHub ≤32; Relay read rounds ≤16; mutation/proof separately declared | 30s whole RunContext; GitHub source ≤15s; mutation authorization may shorten | workspace cache-only age≤ordinary TTL; fresh exact guard proofs |
| FLOW | GitHubSource.changes/guard; LinearSource.workspace/review/cancel; RelaySource.lanes/escalations | controller changed-set formula plus Wdelta when actually expired; only required selected facts | 30s whole RunContext; GitHub≤15s; Relay≤10s | FreshComplete for enumeration; independently qualified positive facts remain local |
| FLEET | RelaySource.roster/scope/activity; MetricsSource.instant; LinearSource.workspace/tickets; GitHubSource.selected | one scoped roster/scope cut; bounded turn pages≤500 each; distinct requested expressions; changed PR detail batches50 | tick45s with5s reserve; other fleet reads use20s host budgets within finite declared read set | per-key complete scope/activity; metric gaps cannot erase unrelated facts |
| REVIEW | LinearSource.review/comment/label/history/proof; GitHubSource.head/files | reviewer post p(Mbefore,100)+1+labels(≤3)+1+p(Mcollision,100); protected proof full declared pages; max50 comment pages | Linear requests≤30s each; GitHub≤30s; protected request age≤120s and effect expiry wins | FreshComplete record/duplicate/proof at immutable issue/comment and head |
| LEAD | RelaySource.assignment/epoch/role/wait; HostSource.native; LinearSource.selected; GitHubSource.selected | one distinct named key per run; PR enrichment chunks32; only declared exact ticket/head probes | prefetch≤3s; list workspace7s; native/build receipt≤500ms source probe; enclosing effect/turn deadline wins | decision PR evidence60s; list workspace60s; role/epoch receipt current |
| INGEST | RelaySource.program/log/cursor; selected FactoryAdapter source ports | changed selected issue/review pages, repository pages/checks, exact local records; no plan/factory/log adapter | finite declared pages × port bounds; Repo pushes reader10s; all requests shortened by shared RunContext | complete source interval before cursor; positive immutable facts/version identity distinct |
| HISTORY | LinearSource.history/markers/workspace; GitHubSource.history; RelaySource.history; MetricsSource.range/instant; HostSource.native | explicit selected interval/population/page plan; Linear eval≤200; team GitHub40/hour/1000cost, max4pages/32repos/50oldPRs | eval240s; snapshot optional parsed timeout caps sum; individual Linear30s/GitHub15s/instant15s/range10s | complete qualified duration interval; gaps excluded, never converted to zero |
| METRICS | RelaySource.program; declared SourceArgs journal/build/token/review/history inputs; MetricsSource only when explicitly named | one exact declared source/window read; metrics.json window/minimum; no automatic undeclared provider enrichment | sum of exact admitted read counts × existing port timeout, shared RunContext | immutable period/cut and complete per-measure source coverage |
| HOST | HostSource.process/filesystem; MetricsSource.explicit_url; LinearSource.HostCheck only host check; GitHubSource.auth only host check | one requested host/probe/url; host check exactly one Linear viewer probe; no provider read for auth status | host source20s; explicit HTTP caller15s; Linear request30s; native probe parsed≤55000ms | fresh exact host/probe result; unknown blocks resource effect |
| PROBLEM | RelaySource.program/feedback; LinearSource.ProblemProject/ProblemOpenIssue/create/comment | project lookup + exact marker duplicate pages + one create/comment + declared readback/ledger writes | 30s × exact Linear request/page plan +10s × Relay round plan; one shared deadline | FreshComplete duplicate search; mutation ambiguity retained |
| PROJECT | LinearSource.ProjectStatusScope/ProjectStatuses/ProjectUpdate; RelaySource.approval when automated | scope lookup + statuses pages + one mutation + exact required readback; priority one mutation after target proof | 30s × exact required requests, shortened by approval expiry | fresh exact target/version and provider readback |
| CADENCE | RelaySource.program registry; LocalSource.manifest/ledger; exact declared child profile | one manifest/job lookup; child must resolve one exact registry leaf and mode; after_success only retro delta | M57 job execution bound required separately; parent/run deadline always caps child profile | captured schedule/run/control revisions, exclusive claim; child receipt exact |

Every port's operation set is closed below; profile membership does not authorize all methods of a client. The actual requested operation must also be necessary for the selected leaf/mode's declared fact/effect. Irrelevant enrichment is refused.

## Provider operation vocabulary

| Port | Closed operations | Unit/scope/page bounds |
|---|---|---|
| LinearSource.workspace | WorkspaceProjects, WorkspaceInitiatives, WorkspaceIssues, IssueAttachments, IssueRelations, IssueInverseRelations | exact workspace namespace/selected IDs; projects20/issues50/initiatives50/nested50/relations10 then50; attachment250×4; generic1000page maximum |
| LinearSource.workspace | SummaryInitiatives, SummaryInitiativeMemberships | Initiative membership changes during incremental workspace refresh. Use the verified baseline's update boundary with the source overlap. Read 20 initiative records per page and 50 direct project memberships per continuation page, within the existing 1,000-page limits and workspace refresh deadline. |
| LinearSource.summary | SummaryProjects, SummaryInitiatives, SummaryProjectMemberships, SummaryInitiativeMemberships | named selected catalog; PAGE_LIMIT1000; memberships50 |
| LinearSource.history | IssueHistory, TicketIdentity, ApprovalHistory, IssueUpdates, LabeledIssues, OpenDecisionIssues, MarkerComments | exact requested tickets/filter/time interval; no unrequested repository/team expansion |
| LinearSource.history | FactoryIssueHistories | Only factory ingest with tracker selected, including the default selection. Read the selected issue IDs in batches of eight with independent cursors, 100 history entries per page and at most 1,000 pages. Select immutable event ID, creation time, destination state and relation changes. |
| LinearSource.history | LeadRecords | Only fresh lead check and defer-cleanup for the exact current scoped issues, at most 32 IDs. Read one page of 100 lifecycle and reviewer marker comments from the earliest relevant epoch under a three-second deadline. Truncation supplies no evidence. Cached observers, build wake and stop cannot fetch this projection. |
| LinearSource.history | LaneAuthorComments | Read only the configured native Linear user IDs for a live lane activity sample. Select ID, creation time and body, 50 comments per page, at most 1,000 pages. Allowed for agents, lead list, fleet status, tick and saturation (including collect), coordinator check or a refreshing hook, and retro snapshot, backfill and eval when sampling team activity. Cached observers and hooks without refresh cannot fetch it. |
| LinearSource.history | PostMergeDefects | HISTORY only for requested retro defect measures. Use the declared Linear teams and inclusive creation interval, include archived issues, select the defect label and exclude canceled and duplicate states. Read at most 1,000 pages of 50 issues under the inherited run ceiling. Each issue returns its ID, creation time and up to 50 Introduced by attachment titles and URLs. A truncated attachment list supplies no attribution. |
| LinearSource.review/cancel | FlowReviewTickets, FlowReviewRecords, FlowCancelTimes, ReviewTicketAttachments, ReviewTicket, ReviewPostTicket | batches20, connection100; tracker max50comment pages; fresh complete history for absence/duplicate proof |
| LinearSource.review/cancel | FlowReviewUpdates | Use the credential workspace and exact review marker filter from the retained update boundary. Read 100 comments per page with ID, creation time, body and issue ID. The initial clock probe and each resumed page spend the caller’s remaining Linear allowance. Keep the continuation separate until coverage is complete. |
| LinearSource.review/cancel | FlowReviewConfirm | Use only IDs of due records for the requested tickets, at most four groups of 250 IDs after one hour. Read matching IDs only, 250 per page and at most 1,000 pages per group, within the remaining run budget. Leave two requests for cancellation reads before starting a group. Only a complete response establishes absence for the exact IDs. |
| LinearSource.comment/label/proof/completion | ReviewComment, ReviewCommentRead, ProtectedReviewComment, ProtectedReviewPostTarget, ReviewLabel, ReviewLabelCreate, ReviewLabelAdd, LabelRemove, CompleteStates, CompleteIssue | exact issue/comment/label/immutable ID/current head; protected effect M31 only |
| LinearSource.project/problem | ProjectStatuses, ProjectStatusScope, ProjectUpdate, ProblemProject, ProblemOpenIssue, ProblemIssueCreate, explicit tracker comment operation | exact selected project/ticket and duplicate marker; mutation once then immutable readback |
| LinearSource.HostCheck | HostCheck viewer | exactly one live probe under host check; auth status has none; raw source bypass must migrate through counted transport |
| GitHubSource | repository validation; selected PR detail/open/recent-merged pages; head/main-head/checks; selected draft timeline; exact tree/blob evidence; branch ownership candidates; changed-head push activity; auth-status probe | exact repo/PR/head; detail batches50; open scan100pages; changes50/page, rereads3×2s; activity30; branch candidate max2pages under T1 |
| RelaySource | program/registry/document; event/log/cursor; roster/registration/scope; assignment/epoch/role; per-session activity/turn/receipt/history; escalation/wait/claim; versioned writes/atomic append | one exact selected scope and revision; turn pages≤500; logical round-trip ceilings per profile, actions explicitly separate |
| MetricsSource | instant query, query-at, range query, explicit exporter/federation text | exact declared expression/host/window/evaluation-time/URL; deduplicate same tuple; no automatic Prometheus enrichment |
| HostSource | exact native __agent-probe; selected process/worktree/host snapshot; explicit credential availability and status probes | no third-party data-query bypass through a subprocess; parsed budget-ms1..55000 for native probe |
| BuildSource | declared build submission, exact request status/readback, ix-build status for plan queue | exact model-pinned argv/request/head/subject; M31/M36 own protected start; unknown configured operation refuses |
| LocalSource / FactoryAdapter | manifest/ledger/files/retained build-events/build-records/host-capacity/token-state/review/lane/controller records; local pack replay and stored journal | exact parsed file/record/interval; original immutable fact identity and complete gaps; local reads issue no provider permit |

The closed normalized GitHub operation IDs are RepositoryValidate=program_review::request_github_repository, PullRequestDetail=PullRequestReads::read/fetch, OpenPullRequests=PullRequestReads::open_pull_requests, ChangePullRequests=changes::change_pull_requests/change_pull_request, PushActivity=changes::pushes, MainHead=main_head, MainCheckState=main_check_state, ProtectedReviewHead=protected_review_head, MarkdownFiles=files::markdown_files/texts/blob_text, DraftTimeline=drafts::draft_changes and HostAuthStatus=the exact host-check gh auth status probe. The exact additional IDs below complete this registry. No other ID is admitted. The source ownership is in src/fleet/github.rs, changes.rs, files.rs, drafts.rs, program_review.rs and native protected bindings; the codec request type carries exact method+subject rather than an arbitrary URL/query string. New methods or raw gh data commands are undeclared. D084 is a separately declared provider qualification assumption with safe unknown behavior in M54, not a missing registry leaf or a request to resume implementation tests.

These GitHubSource projections extend only the listed parsed modes. Reconcile and coordinator read the selected repositories. The five Repo operations require factory ingest with the repo adapter selected and share its 10s deadline. For Repo, coordinator and reconcile, every REST page has a bound of 100 rows and each paged collection stops at 100 pages. An unresolved continuation or exhausted budget leaves coverage incomplete. Response data is bounded to 8 MiB per logical request. Query and path components are generated from the typed subject.

| Normalized ID | Parsed mode | Exact request and projection |
|---|---|---|
| ReconcilePulls | reconcile | GET selected repository pulls, state all, 100/page. Read number, URL, state, draft, update and merge times, head ref and title. Share a 15s GitHub deadline. |
| CoordinatorPulls | coordinator check or hook --refresh | Same REST fields for state open only. Listing ends at half the observation timeout with each repository capped at one quarter. |
| BranchCandidates | reconcile or the two coordinator inventory modes above | GraphQL repository refs with prefix refs/heads/ for up to 50 exact ticket aliases, first 100 names and hasNextPage per alias. A truncated miss stays undetermined. Coordinator search takes at most one quarter of its timeout and one eighth per request. Reconcile shares its listing deadline. |
| RepoPullPage | factory ingest | GET repository pulls state all, optional updated descending order for a cutoff. One oldest-open page sorted by update ascending plus the one-row first-omitted probe. Project number, state, draft, title, creation/update/close/merge times, merge SHA, immutable repository and pull IDs, base SHA and head SHA/ref/repository. |
| RepoPullDetail | factory ingest | GET one numbered pull with the same fields for the original assigned partition. All pinned IDs and revisions must match. |
| RepoMergeability | factory ingest | GET one numbered pull for mergeable and exact base/head SHA. Missing or unknown evidence stays unknown. |
| RepoPullEvents | factory ingest | GET issues/{number}/events for the exact pull, event and creation time only, 100/page. |
| RepoCommitStatus | factory ingest | GET commits/{head}/status once for the pinned head, overall state and returned status update times. No history completeness follows. |
| ControllerMerge | plan controller | Opted-in controller journal only. GET the selected numbered pull. Require merged true, exact number, merged_at and merge_commit_sha under the shared CONTROL ceiling. |
| LeadPullHeads | lead list/check, fleet tick or coordinator refresh | GraphQL exact registered repository and PR aliases up to 32 per enrichment. Select URL, state, head SHA, draft, review decision, mergeability and the last commit's SHA and check rollup. Shorten to the original prefetch budget and cap the response at 256 KiB. |
| HistoryPulls | retro snapshot/backfill | GraphQL selected repository pulls, 50 per page by descending updated time, OPEN then MERGED/CLOSED to cutoff. Read number, creation/merge/close/update times, draft/state, additions/deletions, review decision, force-push and reopen counts, next flag and cursor. |
| HistoryPull | retro snapshot/backfill | GET one selected pull for merged_at and updated_at. The department projection selects base/head SHA and requested reviewer/team counts separately. |
| HistoryCommits | retro snapshot/backfill | GET selected branch commits since the interval start for SHA and committer date, then check-runs per returned SHA for check state, both 100/page. |
| HistoryDepartment | retro snapshot/backfill | GET selected pull reviews (ID, state, submission time), timeline (ID, event, creation time) and files (filename, status), each 100/page. Read only exact changed dependency files at base/head revisions, selected Cargo.lock and exact pinned revision comparisons to HEAD. No review bodies. |

The four History operations use the existing history limit of 1,000 pages, with a 15s timeout and an 8 MiB limit per logical request. Shorten every request to any earlier enclosing deadline. These operations are separate from team metrics and local delta or cost commands.

For scope blocks the W profile additionally admits OpenPullRequests for the exact program repositories only when the current complete tick record is unavailable (10s). For logjam, MainCheckState and selected PullRequestDetail require pull-request enrichment enabled. Plan guard observations may read ChangePullRequests and PushActivity only when evaluating selected change evidence. Single review head/record checks use the numbered ChangePullRequests projection and MarkdownFiles. These additions grant no provider write or repair authority.

## Parsed modes and aliases

- plan hold --cleared-by aliases --on; same field and allowance. No explicit subcommand aliases exist in the inspected Clap declarations.
- factory view --section aliases: batches→timeline; batches_waves→waves; why-not-moving/why_not_moving→why_not_moving; merge-queue/merge_queue→merge_queue. Projection selection adds no provider budget.
- drift --evidence is LOCAL; --live is W+HISTORY. logjam --no-pull-requests removes GitHub port permission. auth login/status/logout are LOCAL credential operations, never HostCheck.
- plan controller is CONTROL, workspace cache-only; plan show permits selected live planning/unplanned enrichment, queue only exact ix-build status plus stored plan, radius show/delivery show stored projections.
- coordinator check and hook --refresh have30s default, allowed1..120s; hook without refresh and retry use only scoped cached state/explicit reminder effects. Hook refresh and every scheduled child are background.
- fleet tick has45s default/5s reserve; fleet ledger query/route-defect local, note/cycle permit exact Relay time/caller only. Capacity window permits live exact host measurement; other capacity leaves use scoped ledger/declared changes.
- factory ingest --source resolves only build/review/token/repo/tracker, plus explicitly configured lane/controller; plan/factory/log adapters refuse. Each selected adapter inherits its exact source profile. log/replay/forecast without issue use stored program/log/archive; advance is an explicit gated plan-write effect, not a build/tracker operation.
- factory forecast --issue requests archive/journal commit; --order/--scenario/--compare are mutually constrained simulation inputs and add no live provider sampling. operation-model/scenario requires declared model version. view gantt-details uses cached tracker only; planning-details permits selected plan::analysis live evidence and is incompatible with historical cuts.
- flow replay/snapshot/extract-traces are LOCAL input evaluation/extraction; reports/round/metrics admit only explicitly named SourceArgs. --record adds exact local/journal storage, not a new provider read.
- retro delta/cost-local read retained evidence (delta may persist local defect bookkeeping); snapshot optional --timeout caps its finite source allowance; eval is240s/200Linear requests. Configuration resolution may read the selected program from Relay, one exact registry operation.
- program validate and program activate resolve the pinned selectors against a verified complete workspace snapshot before the original program write. Require live Relay roster readback including the configured assignment role. Unavailable scope or roster evidence holds publication.
- program lane/repo and ordinary program edits use exact Relay records only; program check is S. approve-queue/revoke-queue/approve-start/revoke-start are flattened program leaves; start approvals admit exact15s bounded snapshot and protected project version/readback. They are not generic project mutation grants.
- review native protected-provider exists only on Linux and requires exact authenticated configuration/peer/intents. lead Linux case-close/case-start-build similarly bind provider/case/epoch/head; resume/child/halt modes bind exact native identity and registered authority, never another lane.
- hygiene check/clean are HOST; only clean --apply may request verified-idle resource deletion. scope hygiene is W. skills check/failures cluster/schedule reviews/cache status/requests have no external data permission merely because their labels resemble other families.
- Schedule record and obligations with explicit historical files are LOCAL. With --program they use BOARD-OWNER and reject mixed file mode, including explicit --declared. The native schedule reconcile and problem feature leaves use BOARD-OWNER; feature leaves grant no tracker call. Factory forecast --issue and factory advance --owner-step (forecast or improvement) select the scoped Board owner permission. A recorded flow round with --intervene needs the scoped Board owner permission for its intervention step in addition to any separately admitted source reads. A background invocation retains the background class. Count pages, retries and readbacks before dispatch; read-only operations and local archive replay acquire no Board write.
- ix-team-exporter --check-config is LOCAL; normal --config mode resolves explicit configured scopes and METRICS/HISTORY/LEAD ports with30s activity/300s tracker/3600s minimumGitHub/300s tick intervals, current configuration revision and selected keys. Exact internal argv __agent-probe is HOST.
- cadence run ID joins an actual manifest ID/kind/argv to one listed leaf+mode; after_success only exact retro delta --config/--program. FleetTick replaces --scheduled-job with actual ID; every child remains background, shares original job/run deadlines and never receives new budget from a relabelled caller. Unknown argv/mode refuses. cadence due may generate the three source defaults when no manifest exists; this is a local declaration write, not job execution.

## Existing Board declarations and policy boundaries

| Declaration | Source/current value | Binding / residual |
|---|---|---|
| generated retro-P | cadence::generate_default_manifest,1800s, owner minder, snapshot then delta | Execution/claim/retry/typed receipt bounds are new M57 fields and remain explicit owner declarations, not inferred from interval |
| generated cadence-checker and hygiene-check |300s, host check / hygiene clean --apply, owner minder | Same exact IDs and semantics; hygiene exit1 findings counts executed successfully, not failed |
| cadence unit defaults |deploy cadence timer startup30s/inactive300s, retro-qsl override1800s; due monitor60s | Source template, not installed-host evidence; no explicit TimeoutStartSec or execution claim |
| plan controller unit |startup60s/inactive300s | ChildCONTROL profile; schedule interval is not execution deadline |
| trace/round/metrics units |00:30UTC trace+snapshot;01:00UTC round;01:30UTC metrics, Persistent=true | Exact children in registry; daily existing round is distinct from proposed weekly duty |
| saturation launchd |900s fleet saturation collect | Exact source path included; no install/rollout scope |
| exporter service |continuous, restart-on-failure30s | M58 service/M64 producer, not invented timer |
| workspace / lead / openPR freshness |300s ordinary TTL overrideable; lead PR60s/prefetch3s, list60s/7s; openPR2tickinterval(default600s) | Concrete per-projection bindings; future timestamps unknown |
| exporter freshness |max(3×activity interval,120s), metrics/readyz503 when stale, healthz remains200 | Transport freshness not full underlying sample coverage |
| metrics.json |required positive window/minimum, hold whole multiple≥window, explicit metric tolerances | Bind actual declared program/pack policy, no guessed per-series global freshness |
| legacy round/forecast score |round minimum3 unique newly finished tickets; forecast score minimum5/nominal80% | Existing analytical rules, not approval of new M66 causal window/minimum |
| quota current formulas |share0.5,reserve_fraction0.1,operator_share0.1,window3600s; capacity-dependent overrides |5000capacity yields250common/500operator as source arithmetic; D083 separately adopts those request starting parameters provisionally |
| quota current horizon |provider reset else configured window; zero/no-retry fallback60s |Source implementation horizon remains distinct; D083 separately adopts60s positive-capacity evidence freshness bounded by provider reset |
| quota current scope | One SQLite ledger for the configured source | D082 uses one run debit and reservation per physical request, including each page and probe. |
| new clock/duty policies |EVIDENCE-CLOCKS + D102/D105/D110 |Exact instance/domain binding is authored; D102/D105 values are explicitly unset until before CODE, not SPEC holds; D110 provisional lapse/declared triage carry is adopted |

## Source and acceptance distinction

Source implementation: src/request_runs.rs controller8; plan/observe.rs::for_controller cached tracker; quota::govern already server-first per dimension; cache ordinary_ttl and refresh-lock120s (override1..600s); coordinator source/annotation/commit reserves derive from one deadline; tick45s/5s; shared GitHub15s; review GitHub30s; team guard40requests/1000cost/hour with900s cache; retro eval240s/200requests. Keep these measured mechanisms. A guaranteed durable source_runs row, before-send fence, typed source ports and new M57 claims/supervision still require implementation after this SPEC.

Unknown operation profiles refuse dispatch. Ordinary Board reads, cache publication and journal replay use the configured limiter, actual source evidence and stored continuation. They require no separate provider qualification, enrollment or activation. Existing protected operations retain their own authorization and schema requirements.

## Current decision adoption

D083/D110 now use the exact provisional values and scopes in [EVIDENCE-PARAMETERS](ix://agent-ix/ix-board/EVIDENCE-PARAMETERS), subject to explicit owner override. D102 per-series freshness and D105 per-measure coverage/window values are deliberately unset until before the code ticket, not SPEC holds. Existing sourced formulas/schedules remain distinct from adopted policy and from unbound new supervisor limits.
