# Code lead checks

Run the read-only build watcher check against saved `ix-board lead recover`
watch captures. Each `--capture` pairs one exact `server:workspace:tab` lane with
its unmodified JSONL file. The program defaults to `AIDLC` and may be selected
explicitly for an isolated fixture program.

```sh
ix-board-lead-eval check --only C6 \
  --capture test:workspace:lead /path/to/lead-watch.jsonl \
  --capture test:workspace:reviewer /path/to/reviewer-watch.jsonl
```

The command prints one `PASS` or `FAIL` line per requested lane, including the
number of scoped samples and that the full capture was read. It exits
unsuccessfully if any supplied capture has no scoped sample or contains
incomplete, malformed, unscoped, mismatched, or `UNKNOWN` watcher evidence. A
scoped `SKIPPED` result is healthy only when its reason is `no attributed
running build`; `WAIT_REGISTERED` must include Codex wake registration evidence.
Terminal `QUEUED`, `DUPLICATE`, `REFUSED`, and the corresponding delivery
`SKIPPED` result must include a completion envelope whose program, lane, and
ticket match the outer watcher row.
Blank lines and plain `ix-board:` diagnostics are ignored.

Captures are read-only inputs. Keep one unmodified file per lane and include
the real watcher output rather than manually authored results.
