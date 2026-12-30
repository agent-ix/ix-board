// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! A close needs the stored registration and accepted Stop, even when delivery is unready.

use relay_core::CodexWakeLeaseV2;

use super::*;

const RECORD_LIMIT: usize = 64 * 1024;

#[derive(Deserialize)]
#[serde(untagged)]
enum StoredResume {
    Request { scoped: CodexWakeLeaseV2 },
    Attempt { scoped: CodexWakeLease },
    Shared(CodexWakeLease),
}

fn read_stored_resume(
    conn: &mut redis::Connection,
    prefix: &str,
    lane: &str,
) -> Result<Option<StoredResume>, String> {
    let key = format!("{prefix}codex-wake:{}", lane.to_lowercase());
    let (exists, bytes): (bool, Vec<u8>) = redis::pipe()
        .atomic()
        .cmd("EXISTS")
        .arg(&key)
        .cmd("GETRANGE")
        .arg(&key)
        .arg(0)
        .arg(RECORD_LIMIT)
        .query(conn)
        .map_err(|_| "case closure could not read the protected resume registration")?;
    if !exists {
        return Ok(None);
    }
    if bytes.len() > RECORD_LIMIT {
        return Err("the protected resume registration exceeds its read bound".into());
    }
    serde_json::from_slice(&bytes)
        .map(Some)
        .map_err(|_| "the protected resume registration is unreadable".into())
}

fn same_ticket(case: &CaseRecord, program: &str, lane: &str, ticket: &str, epoch: i64) -> bool {
    program == case.program
        && lane.eq_ignore_ascii_case(&case.lane)
        && ticket == case.ticket
        && epoch == case.assignment_epoch_ms
}

fn pending_record(case: &CaseRecord, record: Option<StoredResume>) -> bool {
    match record {
        Some(StoredResume::Request { scoped }) => same_ticket(
            case,
            &scoped.request.program,
            &scoped.request.lane,
            &scoped.request.ticket,
            scoped.request.ticket_epoch_ms,
        ),
        Some(StoredResume::Attempt { scoped } | StoredResume::Shared(scoped)) => same_ticket(
            case,
            &scoped.request.program,
            &scoped.request.lane,
            &scoped.request.ticket,
            scoped.request.ticket_epoch_ms,
        ),
        None => false,
    }
}

pub(crate) fn verify_case_resumes_settled(case: &CaseRecord) -> Result<(), String> {
    let settings =
        load_core(Default::default()).map_err(|_| "case resume source is unavailable")?;
    let timeout = Duration::from_millis(350);
    let mut conn = redis::Client::open(settings.url.value.as_str())
        .and_then(|client| client.get_connection_with_timeout(timeout))
        .map_err(|_| "case resume source is unavailable")?;
    conn.set_read_timeout(Some(timeout))
        .and_then(|()| conn.set_write_timeout(Some(timeout)))
        .map_err(|_| "case resume source is unavailable")?;
    if pending_record(
        case,
        read_stored_resume(&mut conn, &settings.prefix.value, &case.lane)?,
    ) {
        return Err("the exact case still has a protected registered build resume".into());
    }
    let context = StopContext {
        program: &case.program,
        lane: &case.lane,
        session: &case.binding.session,
        child: None,
    };
    let Some(stop) = saved_declared_stop(&context, case.scope_set_at_ms)? else {
        return Ok(());
    };
    let accepted_request = request::accepted_evidence(&stop.decision, case.scope_set_at_ms)
        .is_some_and(|(_, proof)| {
            let request = &proof.lease.request;
            request.case_id == case.case_id
                && same_ticket(
                    case,
                    &request.program,
                    &request.lane,
                    &request.ticket,
                    request.ticket_epoch_ms,
                )
        });
    let accepted_attempt =
        accepted_wait_for_scope(&stop, case.scope_set_at_ms).is_some_and(|wait| {
            wait.ticket == case.ticket
                && wait.evidence.ticket_epoch_ms == case.assignment_epoch_ms
                && wait.evidence.declared_case.as_ref().is_some_and(|proof| {
                    proof.case_id == case.case_id
                        && proof.assignment_generation == case.scope_revision
                })
        });
    if (accepted_request || accepted_attempt)
        && case.facts.get("registered_resume_settled") != Some(&Some(true))
    {
        return Err("the exact accepted case resume has no protected settlement readback".into());
    }
    Ok(())
}

#[cfg(all(test, feature = "declared-lead-policy"))]
mod tests {
    use super::*;
    use crate::lead::assignment_epoch_tests::PrivateRedis;
    use serde_json::json;

    #[test]
    #[ix_trace_rs::trace("FR-057-AC-27")]
    fn a_live_protected_lease_holds_close_without_watcher_readiness() {
        let directory = tempfile::tempdir().unwrap();
        let server = PrivateRedis::start(directory.path());
        let prefix = "close-resume:";
        let mut relay = relay_core::Relay::connect(&server.url, Duration::from_secs(1))
            .unwrap()
            .with_prefix(prefix);
        let now = relay.relay_now_ms().unwrap();
        let lane = "titan:dev:lead";
        let binding = json!({
            "address":lane,"machine":"titan","pane":"w1:p1","kind":"codex",
            "session":"01a2c791-2dbc-7110-9e33-27b9cf3292c2","process_id":1
        });
        let case: CaseRecord = serde_json::from_value(json!({
            "schema":1,"program":"AIDLC","lane":lane,"ticket":"SWM-1389","case_id":"case-fixture",
            "binding":binding,"scope_revision":"1","scope_set_at_ms":42,"assignment_epoch_ms":42,
            "revision":1,"state":"Merged","dependencies":[],"facts":{},"triggers":{},
            "transition":{"operation":"adopt","from":"","to":"Merged","actor":"titan:dev:coord",
                "evidence":["linear:SWM-1389"],"at_ms":now}
        }))
        .unwrap();
        let record = json!({
            "scoped":{
                "id":"codex-wake-v2:fixture","scope_revision":1,"retained_tickets":["SWM-1389"],
                "request":{"version":2,"program":"AIDLC","program_revision":1,"lane":lane,
                    "ticket":"SWM-1389","ticket_epoch_ms":42,"scope_set_at_ms":42,
                    "case_id":"case-fixture","request_id":"request","provider":{"host":"titan","store_id":"store"},
                    "queued_at_ms":now,"observed_at_ms":now},
                "recipient":binding,"watcher":binding,"observed_at_ms":now,
                "expires_at_ms":now+60_000,"admission":null,"claim":"fixture"
            }
        });
        let mut raw = redis::Client::open(server.url.as_str())
            .unwrap()
            .get_connection()
            .unwrap();
        let key = format!("{prefix}codex-wake:{lane}");
        redis::cmd("SET")
            .arg(&key)
            .arg(record.to_string())
            .arg("PX")
            .arg(60_000)
            .exec(&mut raw)
            .unwrap();
        assert!(relay.read_current_codex_wake(lane).unwrap().is_none());
        assert!(pending_record(
            &case,
            read_stored_resume(&mut raw, prefix, lane).unwrap()
        ));
        let mut unrelated = case.clone();
        unrelated.ticket = "SWM-1390".into();
        assert!(!pending_record(
            &unrelated,
            read_stored_resume(&mut raw, prefix, lane).unwrap()
        ));
        redis::cmd("SET")
            .arg(&key)
            .arg("{}")
            .exec(&mut raw)
            .unwrap();
        assert!(read_stored_resume(&mut raw, prefix, lane).is_err());
        redis::cmd("DEL").arg(&key).exec(&mut raw).unwrap();
        assert!(!pending_record(
            &case,
            read_stored_resume(&mut raw, prefix, lane).unwrap()
        ));
    }
}
