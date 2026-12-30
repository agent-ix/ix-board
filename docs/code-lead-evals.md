# Code lead checks

Run the read-only build watcher check against one saved `ix-board lead recover`
watch capture per lane. The lane argument binds each file to the exact
`server:workspace:tab` address that the capture must contain.

```sh
ix-board-lead-eval check --only C6 \
  --capture titan:dev:aidlc-session /path/to/aidlc-session-watch.jsonl \
  --capture titan:dev:aidlc-core /path/to/aidlc-core-watch.jsonl
```

The command prints one `PASS` or `FAIL` line per requested lane and exits
unsuccessfully if any lane has incomplete, malformed, unscoped, mismatched, or
`UNKNOWN` watcher evidence. A scoped `SKIPPED` result with `no attributed
running build` is valid evidence that the watcher read an empty inventory.
Lines that are plain text diagnostics are ignored.

Captures are read-only inputs. Keep one unmodified file per lane and include
the real watcher output rather than manually authored results.
