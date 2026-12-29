// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use ix_trace_rs::trace;

use super::*;

fn fetch(host: &str, tail: &str) -> Result<String, String> {
    match (host, tail) {
        ("titan", ".ix/ix-build/state/builds.jsonl") => Ok("titan-builds\n".to_owned()),
        ("terra", ".ix/locked-build/state/builds.jsonl") => Ok("terra-builds\n".to_owned()),
        (_, RECORDS_AT) if host != "draco" && host != "luna" => Ok(format!("{host}-records\n")),
        (_, STATE_AT) if host != "draco" => Ok(format!("{host}-state\n")),
        ("luna", _) => Err(format!("cat: {tail}: No such file or directory")),
        _ => Err(format!("{host}: {tail} unreachable")),
    }
}

#[test]
#[trace("FR-087-AC-9")]
fn the_live_state_is_fetched_and_a_missing_records_file_is_absent_not_failed() {
    let cache = tempfile::tempdir().unwrap();
    let hosts = ["luna".to_owned()];
    let mut notes = Vec::new();
    let gathered = gather(&hosts, cache.path(), &fetch, &mut |note| {
        notes.push(note.to_owned());
    })
    .unwrap();
    assert_eq!(
        gathered.tokens,
        vec![cache.path().join("luna/session-cost.json")]
    );
    assert_eq!(
        std::fs::read_to_string(cache.path().join("luna/session-cost.json")).unwrap(),
        "luna-state\n"
    );
    assert!(
        !cache
            .path()
            .join("luna/session-cost.records.jsonl")
            .exists()
    );
    assert!(
        notes.iter().all(|note| !note.contains("token")),
        "{notes:?}"
    );
}

#[test]
#[trace("FR-087-AC-9")]
fn a_host_with_no_token_file_at_all_says_none_exist_rather_than_a_failed_fetch() {
    let cache = tempfile::tempdir().unwrap();
    let absent = |_: &str, tail: &str| -> Result<String, String> {
        if tail == RECORDS_AT || tail == STATE_AT {
            Err(format!("cat: {tail}: No such file or directory"))
        } else {
            Ok("builds\n".to_owned())
        }
    };
    let mut notes = Vec::new();
    let gathered = gather(&["luna".to_owned()], cache.path(), &absent, &mut |note| {
        notes.push(note.to_owned());
    })
    .unwrap();
    assert!(gathered.tokens.is_empty());
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert!(notes[0].contains("no token files yet"), "{notes:?}");
    assert!(!notes[0].contains("could be fetched"), "{notes:?}");
}

#[test]
#[trace("FR-087-AC-9")]
fn each_hosts_files_are_fetched_into_the_cache_and_named_as_sources() {
    let cache = tempfile::tempdir().unwrap();
    let hosts = ["titan".to_owned(), "terra".to_owned()];
    let gathered = gather(&hosts, cache.path(), &fetch, &mut |_| {}).unwrap();
    assert_eq!(
        gathered.builds,
        vec![
            cache.path().join("titan/builds.jsonl"),
            cache.path().join("terra/builds.jsonl"),
        ]
    );
    assert_eq!(
        std::fs::read_to_string(&gathered.builds[1]).unwrap(),
        "terra-builds\n"
    );
    assert_eq!(
        gathered.tokens,
        vec![
            cache.path().join("titan/session-cost.json"),
            cache.path().join("terra/session-cost.json"),
        ]
    );
    assert_eq!(
        std::fs::read_to_string(cache.path().join("terra/session-cost.records.jsonl")).unwrap(),
        "terra-records\n"
    );
}

#[test]
#[trace("FR-087-AC-9")]
fn an_unreachable_host_is_noted_and_the_others_are_still_read() {
    let cache = tempfile::tempdir().unwrap();
    let hosts = ["draco".to_owned(), "titan".to_owned()];
    let mut notes = Vec::new();
    let gathered = gather(&hosts, cache.path(), &fetch, &mut |note| {
        notes.push(note.to_owned());
    })
    .unwrap();
    assert_eq!(
        gathered.builds,
        vec![cache.path().join("titan/builds.jsonl")]
    );
    assert_eq!(
        gathered.tokens,
        vec![cache.path().join("titan/session-cost.json")]
    );
    assert_eq!(notes.len(), 3, "{notes:?}");
    assert!(
        notes.iter().all(|note| note.starts_with("draco:")),
        "{notes:?}"
    );
}

#[test]
#[trace("FR-087-AC-9")]
fn a_host_name_that_could_be_an_ssh_option_is_refused() {
    let cache = tempfile::tempdir().unwrap();
    for bad in ["-oProxyCommand=x", "", "a b", "h;rm", ".", "..", ".hidden"] {
        let error = gather(&[bad.to_owned()], cache.path(), &fetch, &mut |_| {}).unwrap_err();
        assert!(error.message.contains("[flow] hosts"), "{error}");
    }
}

#[test]
#[trace("FR-087-AC-9")]
fn a_token_file_not_fetched_this_round_is_not_read_from_the_last_one() {
    let cache = tempfile::tempdir().unwrap();
    let hosts = ["titan".to_owned()];
    gather(&hosts, cache.path(), &fetch, &mut |_| {}).unwrap();
    assert!(cache.path().join("titan/session-cost.json").exists());

    let records_only = |host: &str, tail: &str| {
        if tail == STATE_AT {
            Err(format!("cat: {tail}: No such file or directory"))
        } else {
            fetch(host, tail)
        }
    };
    let gathered = gather(&hosts, cache.path(), &records_only, &mut |_| {}).unwrap();
    assert_eq!(
        std::fs::read_to_string(cache.path().join("titan/session-cost.json")).unwrap(),
        ""
    );
    assert_eq!(gathered.tokens.len(), 1);

    let nothing = |_: &str, tail: &str| -> Result<String, String> {
        Err(format!("cat: {tail}: No such file or directory"))
    };
    let gathered = gather(&hosts, cache.path(), &nothing, &mut |_| {}).unwrap();
    assert!(gathered.tokens.is_empty());
    assert!(
        !cache
            .path()
            .join("titan/session-cost.records.jsonl")
            .exists()
    );
}

#[test]
#[trace("FR-095-AC-3")]
fn a_file_that_is_there_and_not_read_is_a_gap_and_one_a_host_never_kept_is_not() {
    let cache = tempfile::tempdir().unwrap();
    let gaps = |fetch: &Fetch<'_>| {
        gather(&["luna".to_owned()], cache.path(), fetch, &mut |_| {})
            .unwrap()
            .gaps
            .into_iter()
            .map(|gap| gap.source)
            .collect::<Vec<_>>()
    };
    let absent = |_: &str, tail: &str| -> Result<String, String> {
        Err(format!("cat: {tail}: No such file or directory"))
    };
    assert_eq!(gaps(&absent), Vec::<String>::new());
    // The older build file is found, but the newer one timed out.
    let partly = |_: &str, tail: &str| -> Result<String, String> {
        if tail == BUILDS_AT[1] {
            Ok("builds\n".to_owned())
        } else {
            Err("timed out".to_owned())
        }
    };
    assert_eq!(gaps(&partly), [BUILD_RECORDS, TOKEN_RECORDS, TOKEN_RECORDS]);
}
