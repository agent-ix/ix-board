// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use ix_trace_rs::trace;

use super::*;

fn fetch(host: &str, tail: &str) -> Result<String, String> {
    match (host, tail) {
        ("titan", ".ix/ix-build/state/builds.jsonl") => Ok("titan-builds\n".to_owned()),
        ("terra", ".ix/locked-build/state/builds.jsonl") => Ok("terra-builds\n".to_owned()),
        (_, RECORDS_AT) if host != "draco" => Ok(format!("{host}-records\n")),
        _ => Err(format!("{host}: {tail} not found")),
    }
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
    assert_eq!(notes.len(), 2, "{notes:?}");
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
