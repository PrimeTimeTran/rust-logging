# logger

One `tracing` call goes to two places: a **printer** (stderr, now) and a
**recorder** (memory, to look at later). The REPL reads the recorder.

```text
tracing::info!(...)   #[tracing::instrument]
          \               /
        registry  (tracks which span is active)
          /               \
   printer layer        recorder layer
   RUST_LOG filter      no filter, newest 10,000 spans + 10,000 events
   SourceFormatter      Recording { spans, events, totals }
          |                   |
       stderr              Browser  (where you are; moves and text)
                           /       \
                 repl.rs            browse_keys.rs
                 typed lines        single keys
```

## Files

| File | Job | Knows about |
|---|---|---|
| `init.rs` | Connects both layers, returns the `Recorder` | everything on the logging side |
| `format.rs`, `preset.rs` | Choices for how a printed line looks | nothing |
| `source_formatter.rs` | Turns an event into a printed line | `format`, `colors` |
| `recorder.rs` | Stores spans and events | `tracing` only |
| `browser.rs` | Position in the span tree, and its text | `recorder` |
| `browse_keys.rs` | Arrow keys and drawing | `browser` |
| `repl.rs` | Reads a line, runs a command | nothing |
| `_demo_io.rs` | Defines the commands; joins REPL and `Browser` | `repl`, `browser`, `browse_keys` |
| `_demo_*.rs` | Sample logs and spans | |

## Rules

- Logs go to stderr. Program output goes to stdout.
- Formatting affects the printer only. The recorder stores raw values.
- `RUST_LOG` affects the printer only.
- `init.rs` decides once whether to use colours. `SourceFormatter` never looks at
  the terminal.
- An event belongs to the innermost span open when it was logged, and only that
  one. A parent does not include its children's events.
- `Browser::current` is where you are *looking*. It does not open a span, so
  `log` typed at the prompt is recorded at the top level wherever you are.
- Never log while holding `recorder.read()`. It deadlocks.
- Moving (`up`, `down`) never prints. Printing never moves.

## Where to change things

| To | Edit |
|---|---|
| Change how printed lines look | `format.rs`, then `source_formatter.rs` |
| Record something new | `SpanRecord` / `EventRecord`, and the hook that fills it |
| Add a command | a function and a `.command(...)` line in `_demo_io.rs` |
| Add a key | the `match key.code` in `browse_keys.rs` |
| Make a function a navigable section | `#[tracing::instrument]` above it |
