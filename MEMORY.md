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
- active_work_unit: `BOOK-DRIFT-SYNC` → `.2` (pending). `.1` corrected the architecture chapter and related summaries against the workspace, matching entry points, and PGEN contract.
- next_action: Decide how to prevent the same class of drift in `BOOK-DRIFT-SYNC.2`. The product frontier is `COMPILE-PERF-0078.3` (adapter boundary), then `.4` (lazy C2 build).
- in_flight_uncommitted: none after this slice's commit.
- blockers: none for the next Book leaf. `target/` was absent at startup, so the first Rust verification will build cold.
- References: `docs/tasks/DOCTRINE-ADOPT.md` orders `.3` before `.2` despite the stale index. The pinned PGEN contract and conformance baseline are recorded in the Book's integration and conformance chapters. The whole-attempt safety budget is documented in `docs/knowledge/vm-limits-whole-attempt.md`.
