# Rust Port Plan

Track of the C++ → Rust port. Each crate in `rust/` is a port of specific
launcher files, with Qt I/O seamed out behind traits so the pure logic is
testable and buildable without Qt.

## Status snapshot (auto-derive: crates count × coverage)

- C++ sources (excl. `libraries/`): **833 files, ~121k lines**
- Ported files: ~78 of 833 (~9%); crates in `rust/`: 50
- Test suite: `scripts/run_port_tests.sh` (runs all `rust/` crates in WSL Debian)
- **Phase 2 complete** — batch run: 93 test binaries, 266 passed, 0 failed.
  Last crate: `ensuremetadata` (EnsureMetadataTask response handling;
  hashing/NetJob/update-task machinery stays in C++)
- Next: Phase 3 (UI) — cxx-qt toolchain RESOLVED: pinning
  `cxx = "=1.0.176"` (the cxx-qt v0.10.0 workspace lock; crates.io
  1.0.206 rejects `include!` in bridge foreign blocks) plus
  `use cxx_qt::CxxQtType` makes `rust/shaderpackmodel` compile and build
  fully (C++ generation + Qt6 link) in WSL Debian
- Notable preserved quirks this round: MD4 RFC-1320 printed vectors are
  typos (verified against OpenSSL); CF murmur2 filters tab/LF/CR/space;
  `registerOverride` forbids same-id duplicates so wrapped settings live in
  the foreign (global) object; Flame `getLatestVersion` noLoader fallback
  wins only when newer AND exactly two map entries; a parse error in
  `getProjectVersions` returns the partial list UNSORTED; `readOverrides`
  always appends a trailing empty entry; `toPlainTXT` has no emptiness
  check on FileName (empty parens are faithful); `updateMetadata` mutates
  the version inside `m_tempVersions` in place

## Phases

### Phase 1 — pure logic (no Qt)
Files without direct Qt usage. Mostly small; the launch-step files are thin
delegates to Qt-heavy machinery, so value is in the mid-size utility files.

Done: `MMCTime`, `Net/Mode`, `MMCIcon`, `NewsDialog` logic,
`InstanceCreationTask` flow, `IconLabel`, `AssetsUtils`, `TexturePackPage`,
`PageContainer`, `JavaChecker` interpretation, `Version`, `Commandline`,
`ExponentialSeries`, `InstanceCopyPrefs`, `StringUtils::naturalCompare`,
`JavaInstall` ordering, `AssertHelpers`, `Filter` combinators,
`PostLaunchCommand` state machine, `ParseUtils` S3 time.

### Phase 2 — QtCore-adjacent logic with seams
JSON handling (`Json.h/cpp`), `FileSystem` (large), `settings/` INI parsing,
modplatform API models (`ModIndex`, per-platform `*API` classes),
`meta/` entity JSON formats, `minecraft/` version-format parsers
(`MojangVersionFormat`, `OneSixVersionFormat`).
Strategy: port the parsing/decision logic, keep file/net I/O behind traits;
JSON via `serde_json`.

### Phase 3 — UI
`ui/` (~40% of files) is QtWidgets. Options:
1. cxx-qt bridges keeping Qt widgets in C++ and moving logic out (incremental),
2. full rewrite to a Rust UI toolkit (egui/iced/slint) — a separate project.

## Quirks preserved by the ports (do not "fix" them)

- `Version`: numeric sections compare by length (leading zeros stripped at
  parse); PreRelease sorts BELOW release; `+` appendix ignored.
- `splitArgs`: a single `\` inside quotes is consumed as an escape.
- `timeToS3Time`: offset seconds are folded into minutes, not rounded.
- `MMCIcon::remove`: a slot with a theme `key` stays "present" after removal.
- `JavaChecker`: stdout lines with `/bedrock/strata` are skipped (GH-4125).

## Rules

1. Every crate mirrors the original file in its module docs.
2. Every port carries tests; the C++-faithful behavior wins over "nicer"
   Rust semantics.
3. Qt I/O stays behind traits (`Env`, `Fs`, `Hooks`); the seams are named
   after the C++ entry points they replace.
4. Crates are standalone (no workspace), so they can be moved into the
   CMake build one at a time (Phase 4: wire via Corrosion).
