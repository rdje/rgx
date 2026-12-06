# 0008 Measure the CI benchmark reference on the runner

- Status: superseded by [0009](0009-use-the-published-pre-fix-benchmark-reference.md)
- Date: 2026-12-06

## Context

The hosted regression check on `73c209b` reported six ratios over the 20% threshold against the May 13 snapshot. The snapshot records the timings and ratios. Hardware and runtime are unspecified. Current timings were lower for both engines in the character-class first-match and two URL cases, with PCRE2's time decreasing more. Measuring both RGX revisions under the same conditions is necessary to distinguish an RGX regression from a change in measurement conditions. [Hosted benchmark job](https://github.com/rdje/rgx/actions/runs/47642176898/job/146058820385)

## Decision

Measure the original baseline source `6872f6ed40543457a9bcd51748896669ebe5ee2a` and the candidate on the same runner with the same compiler and system dependencies. Use their existing public parser builds. The historical revision has the same benchmark workloads and PCRE2 dependency declarations as the recovery revision. Keep the 20% threshold for every measured case and treat missing or invalid baseline measurements as errors. Generate each baseline into ignored repository-local storage and retain the reports through GitHub Actions.

## Consequences

The job requires a second checkout and build. The fixed reference preserves the original control across pushes. Subsequent reference or fixture changes must keep the comparisons meaningful and cite measurements that establish the change. Track the implementation and hosted verification in the publication tree. [RGX-PUBLICATION](../tasks/RGX-PUBLICATION.md)
