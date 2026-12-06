# Generated artifact policy

Git tracks authored source, recipes, dependency declarations, hand-authored inputs, and canonical documentation. Keep generated output in an ignored location derived from the repository root on the same filesystem volume.

Build products, caches, generated code and headers, test and benchmark output, logs, traces, reports, diagnostic captures, snapshots, proof and recovery archives, Git packs, and derived indexes are generated outputs. Compression, encoding, names, size, and prior tracking do not change their classification. Declare producer destinations in `.gitignore` and make each producer recreate its outputs on demand.

Review the staged diff and path list before committing. The pre-commit and CI checks must inspect the Git index so they also catch forced additions. Before publishing, inspect all unpublished commits in the outgoing range. A later deletion leaves the artifact blob in the earlier commit. Coordinate any rewrite of published history explicitly.

When a tracked output is found, open or update a task-tree leaf and schedule its removal from the index. Repair the producer and consumers, retain authored material and unique source data, and verify regeneration. Record concise outcomes, provenance, and reproduction commands. State when historical replay is unavailable. The [repair task tree](tasks/GENERATED-ARTIFACTS.md) records which producer migrations and enforcement checks have landed.

Check [the cleanup record](ARTIFACT_CLEANUP.md) at startup. When it is absent or older than 24 hours, use an owned task to check for disposable outputs. Delete only entries proven safe to regenerate or discard and replace the record with the date and a one-line outcome.
