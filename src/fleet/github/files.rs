// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The Markdown files under one directory of a repository at one commit.

use std::io::Read as _;

use ix_trace_rs::implements;
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use super::changes::repository_parts;
use super::{GraphQl, PullRequestReads, USER_AGENT, string_literal};

/// Directories below the searched one a file may lie in.
const MAX_DEPTH: usize = 8;
/// Files read from one directory.
const MAX_FILES: usize = 5000;
/// Files read by one query, and queries sent at once.
const FILES_PER_QUERY: usize = 100;
const QUERIES_AT_ONCE: usize = 4;
/// Git's file mode of a symbolic link.
const LINK_MODE: &str = "120000";
/// The largest file read whole. GraphQL cuts a file at about half a megabyte; a larger one is
/// read through REST up to this size.
const MAX_FILE_BYTES: u64 = 16 * 1024 * 1024;

/// What a conditional read of GitHub answered.
pub(super) enum Conditional<T> {
    /// The answer is the one the caller kept.
    Unchanged,
    /// A new answer, with the tag GitHub gave it.
    Changed(T, Option<String>),
}

/// One Markdown file.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MarkdownFile {
    /// Its path in the repository.
    pub path: String,
    /// Its whole text.
    pub text: String,
}

/// A directory listing with everything below it. GitHub sends more fields.
#[derive(Deserialize)]
struct Tree {
    truncated: bool,
    tree: Vec<Entry>,
}

#[derive(Deserialize)]
struct Entry {
    path: String,
    mode: String,
    #[serde(rename = "type")]
    kind: String,
    sha: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Blob {
    text: Option<String>,
    is_truncated: Option<bool>,
}

impl GraphQl {
    /// `query` inside `repository`, as the object it answers.
    pub(super) fn repository(
        &self,
        (owner, name): (&str, &str),
        query: &str,
    ) -> Result<Value, String> {
        let response = self.post(&format!(
            "query {{ repository(owner: {}, name: {}) {{ {query} }} }}",
            string_literal(owner),
            string_literal(name)
        ))?;
        if let Some(error) = response.errors.first() {
            return Err(response.error_message(&error.message));
        }
        response
            .data
            .and_then(|mut data| data.remove("repository"))
            .filter(Value::is_object)
            .ok_or_else(|| "GitHub repository not readable".to_owned())
    }

    /// One read of GitHub's REST interface below the repository `repository`.
    pub(super) fn rest<T: DeserializeOwned>(
        &self,
        repository: &str,
        path: &str,
        query: &[(&str, &str)],
    ) -> Result<T, String> {
        match self.rest_if_changed(repository, path, query, None)? {
            Conditional::Changed(value, _) => Ok(value),
            Conditional::Unchanged => {
                Err("GitHub answered not modified to an unconditional read".into())
            }
        }
    }

    /// [`Self::rest`] that sends `etag` as `If-None-Match`. GitHub does not count a `304 Not
    /// Modified` answer to an authenticated request against the rate limit.
    pub(super) fn rest_if_changed<T: DeserializeOwned>(
        &self,
        repository: &str,
        path: &str,
        query: &[(&str, &str)],
        etag: Option<&str>,
    ) -> Result<Conditional<T>, String> {
        let base = self
            .endpoint
            .strip_suffix("/graphql")
            .ok_or("GitHub endpoint has no REST base")?;
        let remaining = crate::source::operation::github_timeout(self.remaining()?)?;
        let what = path.split('/').next().unwrap_or_default();
        let mut request = self
            .client
            .get(format!("{base}/repos/{repository}/{path}"))
            .timeout(remaining)
            .query(query)
            .bearer_auth(&self.token)
            .header(reqwest::header::USER_AGENT, USER_AGENT)
            .header(reqwest::header::ACCEPT, "application/vnd.github+json");
        if let Some(etag) = etag {
            request = request.header(reqwest::header::IF_NONE_MATCH, etag);
        }
        let response = request
            .send()
            .map_err(|error| format!("GitHub {what} read: {error}"))?;
        let status = response.status();
        if etag.is_some() && status == reqwest::StatusCode::NOT_MODIFIED {
            return Ok(Conditional::Unchanged);
        }
        if !status.is_success() {
            return Err(super::http_error(
                &format!("{what} read"),
                status,
                response.headers(),
            ));
        }
        let tag = response
            .headers()
            .get(reqwest::header::ETAG)
            .and_then(|value| value.to_str().ok())
            .map(str::to_owned);
        response
            .json()
            .map(|value| Conditional::Changed(value, tag))
            .map_err(|error| format!("GitHub {what} response: {error}"))
    }

    /// The text of the blob `sha` of the repository, through REST: GraphQL cuts a large file
    /// short, and REST sends it whole. A file over `MAX_FILE_BYTES` or not UTF-8 is an error.
    fn blob_text(&self, (owner, name): (&str, &str), sha: &str) -> Result<String, String> {
        let base = self
            .endpoint
            .strip_suffix("/graphql")
            .ok_or("GitHub endpoint has no REST base")?;
        let remaining = crate::source::operation::github_timeout(self.remaining()?)?;
        let response = self
            .client
            .get(format!("{base}/repos/{owner}/{name}/git/blobs/{sha}"))
            .timeout(remaining)
            .bearer_auth(&self.token)
            .header(reqwest::header::USER_AGENT, USER_AGENT)
            .header(reqwest::header::ACCEPT, "application/vnd.github.raw+json")
            .send()
            .map_err(|error| format!("GitHub blob read: {error}"))?;
        let status = response.status();
        if !status.is_success() {
            return Err(super::http_error("blob read", status, response.headers()));
        }
        if response
            .content_length()
            .is_some_and(|length| length > MAX_FILE_BYTES)
        {
            return Err(format!("the file is over {MAX_FILE_BYTES} bytes"));
        }
        // Read no more than the limit and one byte: a larger answer is refused without being held.
        let mut bytes = Vec::new();
        std::io::Read::take(response, MAX_FILE_BYTES + 1)
            .read_to_end(&mut bytes)
            .map_err(|error| format!("GitHub blob response: {error}"))?;
        if bytes.len() as u64 > MAX_FILE_BYTES {
            return Err(format!("the file is over {MAX_FILE_BYTES} bytes"));
        }
        String::from_utf8(bytes).map_err(|_| "the file is not UTF-8 text".to_owned())
    }

    fn texts(
        &self,
        parts: (&str, &str),
        directory: &str,
        files: &[Entry],
    ) -> Result<Vec<MarkdownFile>, String> {
        let mut query = String::new();
        for (at, file) in files.iter().enumerate() {
            query.push_str(&format!(
                "f{at}: object(oid: {}) {{ ... on Blob {{ text isTruncated }} }} ",
                string_literal(&file.sha)
            ));
        }
        let mut answer = self.repository(parts, &query)?;
        files
            .iter()
            .enumerate()
            .map(|(at, file)| {
                let path = format!("{directory}/{}", file.path);
                let blob = answer
                    .get_mut(format!("f{at}"))
                    .map(Value::take)
                    .ok_or_else(|| format!("{path} was not read"))?;
                let blob: Option<Blob> = serde_json::from_value(blob)
                    .map_err(|error| format!("{path} was not read: {error}"))?;
                match blob {
                    Some(Blob {
                        text: Some(text),
                        is_truncated: Some(false),
                    }) => Ok(MarkdownFile { path, text }),
                    // GraphQL cuts a large file short: REST sends it whole.
                    Some(Blob {
                        is_truncated: Some(true),
                        ..
                    }) => self
                        .blob_text(parts, &file.sha)
                        .map(|text| MarkdownFile {
                            path: path.clone(),
                            text,
                        })
                        .map_err(|error| {
                            format!("{path} cannot be read whole and as text: {error}")
                        }),
                    _ => Err(format!("{path} cannot be read whole and as text")),
                }
            })
            .collect()
    }
}

/// The `.md` files of a listing. A link or a submodule is not followed.
fn markdown(listing: Tree, directory: &str) -> Result<Vec<Entry>, String> {
    if listing.truncated {
        return Err(format!("{directory}/ has more entries than GitHub lists"));
    }
    let files: Vec<Entry> = listing
        .tree
        .into_iter()
        .filter(|entry| {
            entry.kind == "blob" && entry.mode != LINK_MODE && entry.path.ends_with(".md")
        })
        .collect();
    if files.len() > MAX_FILES {
        return Err(format!(
            "{directory}/ holds more than {MAX_FILES} .md files"
        ));
    }
    match files
        .iter()
        .find(|file| file.path.matches('/').count() > MAX_DEPTH)
    {
        Some(file) => Err(format!(
            "{directory}/{} lies more than {MAX_DEPTH} directories deep",
            file.path
        )),
        None => Ok(files),
    }
}

impl PullRequestReads {
    /// Every `.md` file under `directory` of `repository` (`owner/name`) at `commit`; none when
    /// the commit has no such directory.
    ///
    /// # Errors
    ///
    /// A file may exist and was not read: GitHub did not answer, the commit is unknown, a limit
    /// was passed or a file is not whole text. Nothing partial is returned.
    #[implements("FR-067-AC-11", "FR-072-AC-5")]
    pub fn markdown_files(
        &self,
        repository: &str,
        commit: &str,
        directory: &str,
    ) -> Result<Vec<MarkdownFile>, String> {
        crate::source::operation::Port::MarkdownFiles.admit()?;
        let graphql = self.graphql.as_ref().map_err(Clone::clone)?;
        let parts = repository_parts(repository)?;
        let found = graphql.repository(
            parts,
            &format!(
                "commit: object(oid: {}) {{ oid }} directory: object(expression: {}) {{ __typename oid }}",
                string_literal(commit),
                string_literal(&format!("{commit}:{directory}"))
            ),
        )?;
        if found.get("commit").is_none_or(Value::is_null) {
            return Err(format!("{repository} has no commit {commit}"));
        }
        let root = found
            .get("directory")
            .ok_or_else(|| format!("{directory}/ was not read"))?;
        if root.is_null() {
            return Ok(Vec::new());
        }
        let oid = match (root["__typename"].as_str(), root["oid"].as_str()) {
            (Some("Tree"), Some(oid)) => oid,
            // A file or a link of that name is no directory.
            (Some(_), Some(_)) => return Ok(Vec::new()),
            _ => return Err(format!("{directory}/ was not read")),
        };
        let listing: Tree = graphql.rest(
            repository,
            &format!("git/trees/{oid}"),
            &[("recursive", "1")],
        )?;
        let entries = markdown(listing, directory)?;
        let batches: Vec<&[Entry]> = entries.chunks(FILES_PER_QUERY).collect();
        let mut files = Vec::with_capacity(entries.len());
        for round in batches.chunks(QUERIES_AT_ONCE) {
            let answers = std::thread::scope(|scope| {
                let running: Vec<_> = round
                    .iter()
                    .map(|batch| scope.spawn(|| graphql.texts(parts, directory, batch)))
                    .collect();
                running
                    .into_iter()
                    .map(|read| {
                        read.join()
                            .unwrap_or_else(|_| Err("a file read stopped".to_owned()))
                    })
                    .collect::<Result<Vec<_>, _>>()
            })?;
            files.extend(answers.into_iter().flatten());
        }
        Ok(files)
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use ix_trace_rs::trace;
    use serde_json::json;

    use super::super::fixture;
    use super::*;

    fn read(bodies: Vec<Value>) -> (Result<Vec<MarkdownFile>, String>, Vec<String>) {
        read_bodies(bodies.iter().map(ToString::to_string).collect())
    }

    /// `read` with each answer sent exactly as given, for a body that is not JSON.
    fn read_bodies(bodies: Vec<String>) -> (Result<Vec<MarkdownFile>, String>, Vec<String>) {
        read_answers(bodies.into_iter().map(|body| (200, body)).collect())
    }

    /// `read_bodies` with the HTTP status of each answer.
    fn read_answers(
        answers: Vec<(u16, String)>,
    ) -> (Result<Vec<MarkdownFile>, String>, Vec<String>) {
        let (address, server) = fixture::serve_with_status(answers);
        let reads = PullRequestReads::new(
            &format!("http://{address}/graphql"),
            Some("test-token".to_owned()),
            Duration::from_secs(5),
        );
        let files = reads.markdown_files("example-org/example", &"a".repeat(40), "spec");
        (files, server.join().unwrap())
    }

    fn found(commit: Value, directory: Value) -> Value {
        json!({"data": {"repository": {"commit": commit, "directory": directory}}})
    }

    fn root() -> Value {
        found(
            json!({"oid": "c"}),
            json!({"__typename": "Tree", "oid": "t"}),
        )
    }

    fn entry(path: &str, mode: &str, kind: &str) -> Value {
        json!({"path": path, "mode": mode, "type": kind, "sha": path, "size": 1, "url": "u"})
    }

    fn file(path: &str) -> Value {
        entry(path, "100644", "blob")
    }

    fn listing(truncated: bool, tree: &[Value]) -> Value {
        json!({"sha": "t", "url": "u", "truncated": truncated, "tree": tree})
    }

    fn texts(blobs: Value) -> Value {
        json!({"data": {"repository": blobs}})
    }

    #[test]
    #[trace("FR-067-AC-11")]
    fn every_markdown_file_below_the_directory_is_read_and_no_link_is_followed() {
        let deep = "a/".repeat(8) + "deep.md";
        let (files, requests) = read(vec![
            root(),
            listing(
                false,
                &[
                    entry("assurance", "040000", "tree"),
                    file("assurance/AP-001.md"),
                    entry("link.md", "120000", "blob"),
                    entry("module.md", "160000", "commit"),
                    file("notes.txt"),
                    file(&deep),
                ],
            ),
            texts(json!({
                "f0": {"text": "one", "isTruncated": false},
                "f1": {"text": "two", "isTruncated": false},
            })),
        ]);
        let named: Vec<_> = files
            .unwrap()
            .into_iter()
            .map(|file| (file.path, file.text))
            .collect();
        assert_eq!(
            named,
            [
                ("spec/assurance/AP-001.md".to_owned(), "one".to_owned()),
                (format!("spec/{deep}"), "two".to_owned()),
            ]
        );
        assert!(requests[0].contains(&format!("{}:spec", "a".repeat(40))));
        assert!(
            requests[1].starts_with("GET /repos/example-org/example/git/trees/t?recursive=1 "),
            "{}",
            requests[1]
        );
        assert!(!requests[2].contains("link.md") && !requests[2].contains("module.md"));
    }

    #[test]
    #[trace("FR-067-AC-11")]
    fn a_repository_without_the_directory_has_no_file() {
        for directory in [Value::Null, json!({"__typename": "Blob", "oid": "b"})] {
            let (files, _) = read(vec![found(json!({"oid": "c"}), directory)]);
            assert_eq!(files, Ok(Vec::new()));
        }
    }

    #[test]
    #[trace("FR-067-AC-11", "FR-072-AC-5")]
    fn a_file_that_may_be_unread_is_an_error() {
        let one = |blob: Value| vec![root(), listing(false, &[file("x.md")]), texts(blob)];
        let too_many: Vec<_> = (0..=MAX_FILES)
            .map(|at| file(&format!("{at}.md")))
            .collect();
        let too_deep = "a/".repeat(MAX_DEPTH + 1) + "x.md";
        for (bodies, reason) in [
            (vec![found(Value::Null, Value::Null)], "has no commit"),
            (
                vec![json!({"data": null, "errors": [{"message": "no such repository"}]})],
                "no such repository",
            ),
            (vec![json!({"data": {"repository": null}})], "not readable"),
            (vec![root(), json!({"message": "x"})], "GitHub git response"),
            (vec![root(), listing(true, &[])], "more entries"),
            (vec![root(), listing(false, &too_many)], "more than 5000"),
            (
                vec![root(), listing(false, &[file(&too_deep)])],
                "more than 8 directories",
            ),
            (one(json!({})), "spec/x.md was not read"),
            (one(json!({"f0": null})), "spec/x.md cannot be read"),
            (
                one(json!({"f0": {"text": null, "isTruncated": false}})),
                "spec/x.md cannot be read",
            ),
            (
                one(json!({"f0": {"text": "half", "isTruncated": true}})),
                "spec/x.md cannot be read",
            ),
        ] {
            let (files, _) = read(bodies);
            let error = files.expect_err(reason);
            assert!(error.contains(reason), "{reason}: {error}");
        }
    }

    #[test]
    #[trace("FR-067-AC-11")]
    fn a_file_that_graphql_cuts_short_is_read_whole_through_rest() {
        // The size of the file that gave no verdict on filament-specification (SWM-1066).
        let whole = format!("# FR-322\n{}", "x".repeat(867_287 - 9));
        let (files, requests) = read_bodies(vec![
            root().to_string(),
            listing(false, &[file("objects/big.md"), file("small.md")]).to_string(),
            texts(json!({
                "f0": {"text": "half", "isTruncated": true},
                "f1": {"text": "small", "isTruncated": false},
            }))
            .to_string(),
            whole.clone(),
        ]);
        let files = files.unwrap();
        assert_eq!(files.len(), 2);
        assert_eq!(files[0].path, "spec/objects/big.md");
        assert_eq!(files[0].text, whole);
        assert_eq!(files[1].text, "small");
        assert!(
            requests[3].starts_with("GET /repos/example-org/example/git/blobs/objects/big.md "),
            "{}",
            requests[3]
        );
        assert!(
            requests[3]
                .to_ascii_lowercase()
                .contains("application/vnd.github.raw+json"),
            "{}",
            requests[3]
        );
    }

    #[test]
    #[trace("FR-067-AC-11", "FR-072-AC-5")]
    fn a_file_over_the_limit_is_still_an_error() {
        let cut = texts(json!({"f0": {"text": "half", "isTruncated": true}}));
        let over = "x".repeat(usize::try_from(MAX_FILE_BYTES).unwrap() + 1);
        let (files, _) = read_bodies(vec![
            root().to_string(),
            listing(false, &[file("x.md")]).to_string(),
            cut.to_string(),
            over,
        ]);
        let error = files.expect_err("over the limit");
        assert!(
            error.contains("spec/x.md cannot be read whole and as text")
                && error.contains("is over"),
            "{error}"
        );
    }

    #[test]
    #[trace("FR-067-AC-11", "FR-072-AC-5")]
    fn a_refused_rest_read_is_an_error_and_never_the_files_text() {
        let cut = texts(json!({"f0": {"text": "half", "isTruncated": true}}));
        for status in [403, 404] {
            let (files, _) = read_answers(vec![
                (200, root().to_string()),
                (200, listing(false, &[file("x.md")]).to_string()),
                (200, cut.to_string()),
                (
                    status,
                    json!({"message": "API rate limit exceeded"}).to_string(),
                ),
            ]);
            let error = files.expect_err("a refused read");
            assert!(
                error.contains("spec/x.md cannot be read whole and as text")
                    && error.contains(&status.to_string()),
                "{error}"
            );
        }
    }

    #[test]
    #[trace("FR-067-AC-11")]
    fn files_beyond_one_query_are_all_read() {
        let entries: Vec<_> = (0..FILES_PER_QUERY + 1)
            .map(|at| file(&format!("{at}.md")))
            .collect();
        // The two queries may arrive in either order, so both get the longer answer.
        let answer: serde_json::Map<String, Value> = (0..FILES_PER_QUERY)
            .map(|at| (format!("f{at}"), json!({"text": "t", "isTruncated": false})))
            .collect();
        let answer = texts(Value::Object(answer));
        let (files, requests) = read(vec![
            root(),
            listing(false, &entries),
            answer.clone(),
            answer,
        ]);
        assert_eq!(files.unwrap().len(), FILES_PER_QUERY + 1);
        assert_eq!(requests.len(), 4);
    }
}
