# Agent bootstrap (read this first, whatever AI / harness you are)

This is the tool-neutral entrypoint. Every harness auto-reads a different file
(`CLAUDE.md`, `.cursorrules`, `.github/copilot-instructions.md`, …); they all
point here so discovery is solved once.

**Generated outputs stay out of Git.** Follow [the generated-artifact policy](docs/GENERATED_ARTIFACTS.md) for builds, checks, cleanup, and commit review. Keep needed outputs in ignored repository-local storage and commit their source inputs and recipes.

1. Read `README.md` (project objective, layout, build/test commands).
2. Read `MEMORY_ARCHITECTURE.md` (how memory + continuity work here — **MANDATORY**).
3. Resume from `MEMORY.md` — the bounded **layer-A resume pointer** (current
   state + next action) → then the active task-tree's frontier
   (`docs/TASK_TREE.md`; high-level board `LIVE_ACHIEVEMENT_STATUS.md`).
4. Track **all** work in task-trees under `docs/tasks/`; record durable facts in
   `docs/decisions/` (layer C); commit per `COMMIT.md` with the work-unit (leaf)
   id in the subject. **Every code change must be owned by a task-tree leaf**
   (the Code-Change Doctrine — `CLAUDE.md` / `docs/TASK_TREE.md`).
5. Read `DOCTRINE_ENFORCEMENT.md` — RGX's doctrines are **mechanically
   enforced**, not advisory. `scripts/check_doctrines.sh` is the registry +
   driver; the pre-commit hook (E3) and `./scripts/run-local-ci.sh` (E4, what CI
   runs) both gate on it. Run it yourself any time:
   `./scripts/check_doctrines.sh`.
6. Before committing: for gate-affecting (Rust / Cargo / CI / scripts) changes
   run `./scripts/run-local-ci.sh` — it stamps the green receipt the
   `GATE-RECEIPT` doctrine requires. Activate the local hooks once per clone:
   `./scripts/setup-hooks.sh`.

Memory layers: **A** `MEMORY.md` (resume pointer) · **B** task-trees
(`docs/tasks/`) · **C** decision records (`docs/decisions/`) · **D** git history.
Nothing important may live only in this conversation — route it to a layer and
commit before the turn ends.

**Before re-deriving any fact from code or runtime, grep `KNOWLEDGE_MAP.md`** —
the question-keyed retrieval index (Knowledge Map, `knowledge-map/KNOWLEDGE_MAP_ARCHITECTURE.md`).
Re-deriving an already-logged structural/causal fact is *archaeology*; if you do
have to establish a new durable fact, write a card under `docs/knowledge/`
(copy `knowledge-map/templates/FACT_TEMPLATE.md`) so nobody derives it twice.
