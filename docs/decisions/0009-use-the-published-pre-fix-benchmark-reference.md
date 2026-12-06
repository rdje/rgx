# 0009 Use the published pre-fix benchmark reference

- Status: accepted
- Date: 2026-12-06

## Context

The same-run benchmark on `2b9692d` checked out both revisions and generated the candidate parser. The original May reference `6872f6e` failed in its published PGEN bootstrap command after seeding the EBNF parser. The job exited before either executable was built. The May comparison remains unavailable through this cold-build recipe. [Hosted regression job](https://github.com/rdje/rgx/actions/runs/47650470552/job/146085109498)

## Decision

Use `f6e5acdc99720349d1e3ecef9f821f365c4db19c`, the published RGX revision immediately before the nested character class fix. It records the PGEN `d9d41c28` revision whose published bootstrap succeeded on the candidate. Keep the 14 measurements and 20% threshold and record both revision IDs in the report. Give each parser bootstrap its own step and retain its exit status while printing a bounded log summary.

## Consequences

The reference measures changes since `f6e5acd`. The historical May snapshot remains available in Git history as a record of that capture. The publication task owns confirmation of the new hosted comparison. [RGX-PUBLICATION](../tasks/RGX-PUBLICATION.md)
