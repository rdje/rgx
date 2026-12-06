# MEMORY — resume pointer (layer A; overwrite-only, keep ≤ ~50 lines)

This file is **layer A** of the memory architecture (`MEMORY_ARCHITECTURE.md`):
a bounded, overwrite-only pointer to *where we are now*. It is **not a log** —
durable history lives in the task-trees (layer B, `docs/tasks/`), the decision
records (layer C, `docs/decisions/`), and git (layer D, `git log`). The former
~4,785-line append-only session log is preserved in git history (read it with
`git show <old-commit>:MEMORY.md` or `git log -- MEMORY.md`); it is no longer
carried forward.

## How to resume
- Read `MEMORY_ARCHITECTURE.md` (memory system) + `README.md` (project).
- Work is tracked in task-trees under `docs/tasks/` (index: `docs/TASK_TREE.md`;
  high-level board: `LIVE_ACHIEVEMENT_STATUS.md`); follow `COMMIT.md`. Every
  code change is owned by a task-tree leaf (Code-Change Doctrine, `CLAUDE.md`).
- Durable facts/decisions: `docs/decisions/` (layer C).

## Current state (OVERWRITE this block each update — do not append)
- latest_commit: `git log -1 --oneline`.
- active_work_unit: `RGX-PUBLICATION` → `.3` (hosted verification). LinkedSpec owns its pending RGX pin update.
- next_action: Check whether the same-driver benchmark repair is published under the CI-recovery exception. Push it if pending, then monitor both hosted workflows. After green, resume the 500-commit cadence and the `PCRE2-1047-SYNTAX.1` status audit. `RUNTIME-REMEASURE.3` owns the matching benchmark inputs.
- in_flight_uncommitted: none after the benchmark measurement repair commit.
- blockers: the tentative local timing windows were released to let peers finish their verification. Coordinate a fresh runtime window via REASONBRAID after recovery. Local checks use `PKG_CONFIG_PATH="$PWD/tmp/native/lua-5.4.9/pkgconfig"` and the ignored Cargo cache under `tmp/cargo`.
- References: `docs/tasks/DOCTRINE-ADOPT.md` orders `.3` before `.2` despite the stale index. The pinned PGEN contract and conformance baseline are recorded in the Book's integration and conformance chapters. The whole-attempt safety budget is documented in `docs/knowledge/vm-limits-whole-attempt.md`.
