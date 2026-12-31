# Where did the five bytes go?

Run the [focused check](../../crates/mizar-frontend/tests/source_representation.rs)
from the workspace root.

```sh
CARGO_BUILD_JOBS=4 cargo test --frozen -p mizar-frontend --test source_representation -- --nocapture
```

[mirror.miz](src/mirror.miz) stores 102 UTF-8 bytes. The check loads the file
from disk and supplies those same bytes as an open buffer at version 7. Each
`SourceUnit` goes through its own canonical storage codec and back. The codec
stores the 97-byte loaded text and its loading map. The check keeps the
original bytes separately so it can verify each mapped slice.

The ranges below are zero-based and exclude the end. They come from
`SpanBridge::loaded_mapping` on the restored units.

| Text | Loaded bytes | Original bytes | Mapping |
| --- | --- | --- | --- |
| π | 3..5 | 6..8 | Exact |
| First LF | 5..6 | 8..10 (CRLF) | Degraded |
| theorem | 6..13 | 10..17 | Exact |
| Second LF | 52..53 | 56..57 (LF) | Exact |
| LF after proof | 58..59 | 62..64 (CRLF) | Degraded |
| let | 61..64 | 66..69 | Exact |

The leading BOM occupies original bytes 0..3 and has no loaded span.
`LoadingMap` records its removal and maps loaded offset 0 to original offset 3.
Each CRLF becomes one LF. Its range covers both original bytes, so the map
reports `Degraded`. An ordinary LF adds no shift. By EOF, loaded offset 97
maps to original offset 102.

A control supplies the LF-only text without a BOM under the same URI and
version. Its loaded hash matches, but decoding the first buffer's storage
against that input fails. The fresh control has no loading map. Its loaded
span is valid and `original_input` is unavailable. The check never substitutes
a loaded offset for a missing original. It stops at source loading and
mapping, without parsing or verifying the theorem.
