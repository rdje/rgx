# GENERATED-ARTIFACTS: Keep generated output out of Git

## Metadata

- Tree ID: `GENERATED-ARTIFACTS`
- Status: `active`
- Roadmap lane: Repository integrity and reproducible builds
- Created: `2026-12-06`
- Last updated: `2026-12-06`
- Owner: RGX maintainers

## Goal

Every tracked file is an authored source, canonical record, or required input.
Builds and verification regenerate local outputs from repository-owned recipes.

## Non-Goals

- Published Git history changes require explicit coordination. The initial repair operates on the current index and producer workflows.
- PGEN and PCRE2 retain ownership of their submodule policies and pins.

## Acceptance Criteria

- The bootstrap and canonical policy describe generated output storage and the commit workflow.
- Known producers build from a clean checkout into ignored, same-volume locations.
- A check used by pre-commit and CI rejects output in the index, including forced additions. CI also checks unpublished history before publication.
- Reproduction inputs and authored material survive the migration. Historical results carry concise provenance and record any replay gaps.
- The daily cleanup leaves a single dated record.

## Task Tree

- ID: `GENERATED-ARTIFACTS`
  Status: `active`
  Goal: `Repair current tracking and enforce the resulting repository policy.`
  Children: `GENERATED-ARTIFACTS.1`, `GENERATED-ARTIFACTS.2`, `GENERATED-ARTIFACTS.3`, `GENERATED-ARTIFACTS.4`, `GENERATED-ARTIFACTS.5`

- ID: `GENERATED-ARTIFACTS.1`
  Status: `done`
  Goal: `Adopt the policy and run the due same-volume cleanup of verified disposable output.`
  Acceptance: `Bootstrap, commit guidance, and the Book link the canonical policy. Cleanup removes only confirmed disposable entries and records the outcome.`
  Verification: `Book build and example ratchet passed; confirmed only ignored disposable output was removed.`
  Commit: `GENERATED-ARTIFACTS.1 Adopt the policy and record cleanup`

- ID: `GENERATED-ARTIFACTS.2`
  Status: `pending`
  Goal: `Make the Knowledge Map a reproducible ignored index.`
  Acceptance: `A clean clone can generate and query the map from its tracked fact cards and decisions. Hook and CI validate the source and generation without staging output.`
  Verification: `pending`
  Commit: `pending`

- ID: `GENERATED-ARTIFACTS.3`
  Status: `pending`
  Goal: `Move C ABI header output out of the index while preserving source compatibility enforcement and the consumer build path.`
  Acceptance: `An RGX build produces the header locally. ABI checks are grounded in a maintained contract and can still detect incompatible changes. The gate runs the C ABI package tests named in COMMIT.md as well as the header compatibility check.`
  Verification: `pending`
  Commit: `pending`

- ID: `GENERATED-ARTIFACTS.4`
  Status: `pending`
  Goal: `Separate authored PGEN report inputs and recipes from their generated capture files, then remove tracked outputs.`
  Acceptance: `Classify each tracked file under pgen-issues/artifacts by provenance. Keep repro sources and unique input data. Regenerate representative captures locally and record unavailable historical replays. Resolve current links and workflow commands.`
  Verification: `pending`
  Commit: `pending`

- ID: `GENERATED-ARTIFACTS.5`
  Status: `pending`
  Goal: `Enforce declared generated paths at the hook and CI boundaries and check unpublished history.`
  Acceptance: `The check passes for a compliant index and fails when a declared output is staged with git add -f. CI rejects a tracked output in a committed tree. The staged diff and local-only commits are reviewed before pushing.`
  Verification: `pending`
  Commit: `pending`

## Current Frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `GENERATED-ARTIFACTS.2` | `pending` | The hook currently stages a derived index automatically. Redirect that producer first. |
| 2 | `GENERATED-ARTIFACTS.3` | `pending` | The C ABI gate currently depends on a generated header as a tracked baseline. |
| 3 | `GENERATED-ARTIFACTS.4` | `pending` | The issue archive mixes captures, sources, and reproduction recipes. Classify them before changing the index. |
| 4 | `GENERATED-ARTIFACTS.5` | `pending` | Gate the clean resulting index and every forced addition to declared destinations. |

## Decisions

- `2026-12-06`: Use independently verifiable repair slices for each producer. Preserve all unique authored inputs and coordinate any later history rewrite explicitly.
- `2026-12-06`: The recursion fix exposed a gap between `COMMIT.md` and the runner. The header check runs `cargo build -p rgx-capi`, while the commit guide also requires the C ABI tests. `GENERATED-ARTIFACTS.3` owns repair of that gate coverage. [Verification of the recursion fix](RECURSION-CLASS-PREFIX.md)

## Open Questions

- `.4` owns deciding which legacy captures still have a reproducible measurement recipe and input set.

## Blockers

- None for `.2`.

## Verification Log

| Date | Leaf | Checks | Result |
| --- | --- | --- | --- |
| `2026-12-06` | `.1` | `git ls-files KNOWLEDGE_MAP.md rgx-capi/include/rgx.h` and a path census of `pgen-issues/artifacts/` | The index and header are tracked. The issue path contains 530 tracked files, including 27 logs and authored examples and build recipes. |
| `2026-12-06` | `.1` | `mdbook build book`, `./scripts/check-book-examples.sh`, cleanup census | Passed and removed the ignored mdBook build (87 files) and `.DS_Store`. `mdbook build book` regenerates the render. |

## Commit Log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `.1` | `GENERATED-ARTIFACTS.1 Adopt the policy and record cleanup` | Canonical policy and timestamped cleanup record |

## Changelog

- `2026-12-06`: Opened the repair after reproducing the current tracking violations from the Git index.
