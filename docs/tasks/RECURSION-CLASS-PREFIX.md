# RECURSION-CLASS-PREFIX: Match nested recursive bodies after character classes

## Metadata

- Tree ID: `RECURSION-CLASS-PREFIX`
- Status: `done`
- Roadmap lane: Now — PCRE2 parity and correctness
- Created: `2026-12-06`
- Last updated: `2026-12-06`
- Owner: RGX maintainers

## Goal

Return the full match for balanced recursive bodies following a character
class. LinkedSpec uses these patterns for nested fluent edges and function
bodies. A false negative silently drops a valid construct from its output.

## Non-goals

- LinkedSpec owns removal of its workaround and its submodule update.

## Acceptance criteria

- The public `Regex::compile` and `Regex::find_first` replay returns `0..40` for the nested edge and `0..16` for the nested function. The seven reported controls still agree with their expected outcomes.
- A focused regression covers the affected behavior, and the Book shows how to combine a class prefix with a recursive group.
- Report the verified RGX revision to the downstream maintainer. Record publication status separately.

## Task tree

- ID: `RECURSION-CLASS-PREFIX`
  Status: `done`
  Goal: `Repair the reported public matching failure.`
  Children: `RECURSION-CLASS-PREFIX.1`

- ID: `RECURSION-CLASS-PREFIX.1`
  Status: `done`
  Goal: `Reproduce both false negatives, repair their underlying cause, and verify through the public matching API.`
  Acceptance: `The exact nine-case downstream replay passes, the regression fails on the original code and passes with the fix, and the required RGX gate status is recorded.`
  Verification: `Both new regression tests failed on the pre-fix library. All nine replay cases, 21 public smoke tests, C ABI package tests, and the required local gate passed.`
  Commit: `RECURSION-CLASS-PREFIX.1 Preserve nested character classes`

## Current frontier

The RGX repair is complete. LinkedSpec's pin update depends on release of the
verified revision through the authorized publication workflow.

## Decisions

- `2026-12-06`: LinkedSpec reported the defect via REASONBRAID. RGX owns the fix and tests it in repository-local storage using the public downstream entry points.
- `2026-12-06`: The nested compiler will emit class operands directly into the parent program's class table. This also removes the dependence on opcode and operand widths in a second bytecode walk. The compile boundary owns rejection when that table exceeds the one-byte operand range.

## Open questions

- Inform LinkedSpec of the branch or tag when the verified revision is published. Its maintainers own replay against that revision and removal of the temporary matcher.

## Blockers

- The local verification and commit workflow use the repository-local Lua 5.4 build. Remote publication remains pending.

## Verification log

| Date | Leaf | Check | Result |
| --- | --- | --- | --- |
| `2026-12-06` | `.1` | LinkedSpec report from RGX `f6e5acd` | `\AChild[ ]*(?<block>\{(?:[^{}]++|(?&block))*\})\z` on `Child { if (1) { return(1) } return(2) }` and `\A[A-Za-z_]\w*(?<body>\{(?:[^{}]++|(?&body))*+\})\z` on `collect{{value}}` both compiled and returned `None`. |
| `2026-12-06` | `.1` | Standalone downstream replay, PCRE2 10.48, and inspection of the public compiled program | Local RGX reproduced both misses and all seven controls, and PCRE2 matched both subjects in full. `AltScopeBegin` stopped nested class-ID remapping, leaving the recursive `CharClassNeg` pointed at the prefix class. The new public smoke test failed against the pre-fix RGX library. |
| `2026-12-06` | `.1` | `cargo test -p rgx-core --test api_smoke_test`, standalone replay in `tmp/recursive-class-repro`, `mdbook build book`, and `./scripts/check-book-examples.sh` | All 21 API smoke tests and all nine replay cases passed. The recovered spans are `0..40` and `0..16`. The 256-class boundary accepts ID 255 and rejects a 257th class. The Book example returns the documented named capture. |
| `2026-12-06` | `.1` | Initial `./scripts/run-local-ci.sh` and Lua prerequisite recovery | Default package checks passed. Lua failed to build because `pkg-config` found only system Lua 5.5. Built the checksum-verified Lua 5.4.9 source with `make macosx` under ignored `tmp/native/`, checked `pkg-config --modversion lua54`, and reran the gate with the local `.pc` file. [Lua release checksums](https://www.lua.org/ftp/) |
| `2026-12-06` | `.1` | `RGX_RUN_CONFORMANCE=1 RGX_SKIP_BENCH_TRENDS=1 ./scripts/run-local-ci.sh` and `cargo test -p rgx-capi` | Green receipt matched the tree. PCRE2 conformance held at 12,806 passes and four baseline residuals, with zero panics or skips. The C ABI test run passed 17 Rust tests and one C smoke test. |

## Commit log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `.1` | `RECURSION-CLASS-PREFIX.1 Preserve nested character classes` | Correctness repair, public regressions, and verified Book example |

## Changelog

- `2026-12-06`: Opened after accepting ownership of the LinkedSpec report. The generated-artifact producer migrations remain tracked.
- `2026-12-06`: Proved the cause and fixed both reports with a shared class table. Recorded the compiler invariant in [ADR 0007](../decisions/0007-share-the-vm-character-class-table.md). `GENERATED-ARTIFACTS.2` clears the hook's derive-and-stage behavior before a fact card can be published without tracking a generated map.
