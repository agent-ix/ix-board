// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::{io::Write, net::Shutdown};

use ix_trace_rs::trace;
use serde_json::{Value, json};

use super::*;
use crate::{
    host_socket::{FRAME_TIMEOUT, tests::current_peer},
    review::protected::{MAX_BODY, tests as fixture},
};

fn encoded(request: &Value) -> Vec<u8> {
    let mut bytes = serde_json::to_vec(request).unwrap();
    bytes.push(b'\n');
    bytes
}

fn submit(mut client: UnixStream, request: &[u8]) -> Value {
    client.set_read_timeout(Some(FRAME_TIMEOUT)).unwrap();
    client.set_write_timeout(Some(FRAME_TIMEOUT)).unwrap();
    client.write_all(request).unwrap();
    client.shutdown(Shutdown::Write).unwrap();
    serde_json::from_reader(client).unwrap()
}

#[test]
#[trace("FR-066-AC-12")]
fn service_spends_one_writer_and_serves_both_escaped_body_reads() {
    let mut body = fixture::body();
    body.push('\n');
    body.push_str(&"\"".repeat(MAX_BODY - body.len()));
    let mut write_request = fixture::envelope("post_reserved_review");
    write_request["request"]["operation"]["target"]["body"] = json!(body);
    let mut config = Config {
        schema: SCHEMA,
        mode: Mode::Writer,
        socket: PathBuf::new(),
        runtime: current_peer(),
        scope: fixture::scope(),
    };
    let writer = fixture::Replies::of([
        fixture::identity("author-1"),
        fixture::page(vec![], None),
        json!({"commentCreate": {"success": true, "comment": {"id": "comment-original"}}}),
    ]);
    let (first_client, first_server) = UnixStream::pair().unwrap();
    let (mut second_client, second_server) = UnixStream::pair().unwrap();
    second_client
        .write_all(&encoded(&fixture::envelope("post_reserved_review")))
        .unwrap();
    second_client.shutdown(Shutdown::Write).unwrap();
    let mut writer_connections = [Ok(first_server), Ok(second_server)].into_iter();
    let posted = std::thread::scope(|threads| {
        let first = threads.spawn(move || submit(first_client, &encoded(&write_request)));
        serve_connections(&mut writer_connections, &config, &writer, &fixture::head).unwrap();
        first.join().unwrap()
    });
    assert!(
        writer_connections.next().is_some(),
        "the second writer connection was accepted"
    );
    assert_eq!(
        writer
            .0
            .calls
            .borrow()
            .iter()
            .filter(|(query, _)| query.trim_start().starts_with("mutation"))
            .count(),
        1
    );
    assert_eq!(posted["result"]["submitted_body"], body);

    let mut read_request = fixture::envelope("read_review_snapshot");
    read_request["request"]["operation"]["target"]["body"] = json!(body);
    read_request["request"]["posted"] = posted["result"].clone();
    let read_frame = encoded(&read_request);
    assert!(
        read_frame.len() > 128 * 1024,
        "fixture must exceed the failed frame bound"
    );
    let mut proof = fixture::proof("author-1");
    proof["comment"]["body"] = json!(body);
    let page = fixture::page(vec![fixture::comment("comment-original", &body)], None);
    let reader = fixture::Replies::of([proof.clone(), page.clone(), proof, page]);
    config.mode = Mode::Reader;
    let (first_client, first_server) = UnixStream::pair().unwrap();
    let (second_client, second_server) = UnixStream::pair().unwrap();
    let results = std::thread::scope(|threads| {
        let reads = threads.spawn(|| {
            let first = submit(first_client, &read_frame);
            let second = submit(second_client, &read_frame);
            [first, second]
        });
        let result = serve_connections(
            [Ok(first_server), Ok(second_server)],
            &config,
            &reader,
            &fixture::head,
        );
        assert!(
            matches!(result, Err(ServiceError::Socket)),
            "reader fixture must run until its connections are exhausted"
        );
        reads.join().unwrap()
    });
    for response in results {
        assert_eq!(response["result"]["comments"][0]["body"], body);
    }
    let reads = reader.0.calls.borrow();
    assert_eq!(reads.len(), 4);
    assert!(
        reads
            .iter()
            .all(|(query, _)| query.trim_start().starts_with("query"))
    );
}
