# RGX-PUBLICATION: Publish at the configured cadence and keep hosted checkout working

## Metadata

- Tree ID: `RGX-PUBLICATION`
- Status: `active`
- Roadmap lane: Publication and hosted validation
- Created: `2026-12-06`
- Last updated: `2026-12-06`
- Owner: RGX maintainers

## Goal

Apply the director's 500-commit push cadence and restore GitHub checkout so the published revision runs tests and deploys the Book.

## Non-goals

- LinkedSpec maintains its submodule and its temporary matcher in its own repository.
- Repository settings and published history stay under the maintainer's control.

## Acceptance criteria

- The commit contract, agent instructions, and Book describe the same 500-commit cadence and explicit exception rule.
- Hosted jobs use their built-in GitHub credentials to check out RGX and its public submodules.
- The public checkout of `bd49eab` and the separate follow-up validation are recorded with their actual status.

## Task tree

- ID: `RGX-PUBLICATION`
  Status: `active`
  Goal: `Keep the publication workflow reproducible and in sync with the director's cadence.`
  Children: `RGX-PUBLICATION.1`, `RGX-PUBLICATION.2`, `RGX-PUBLICATION.3`, `RGX-PUBLICATION.4`, `RGX-PUBLICATION.5`, `RGX-PUBLICATION.6`, `RGX-PUBLICATION.7`, `RGX-PUBLICATION.8`, `RGX-PUBLICATION.9`, `RGX-PUBLICATION.10`, `RGX-PUBLICATION.11`, `RGX-PUBLICATION.12`, `RGX-PUBLICATION.13`

- ID: `RGX-PUBLICATION.1`
  Status: `done`
  Goal: `Record the 500-commit RGX push cadence and the LinkedSpec handoff.`
  Acceptance: `CLAUDE.md and COMMIT.md agree on when an automatic push is authorized. The Book points contributors to the contract.`
  Verification: `Cadence cross-check, Book build, and Book example ratchet passed.`
  Commit: `RGX-PUBLICATION.1 Set the 500-commit push cadence`

- ID: `RGX-PUBLICATION.2`
  Status: `done`
  Goal: `Restore checkout in the CI and Book workflows using GitHub Actions' built-in repository credential.`
  Acceptance: `The CI and Book workflows no longer select the legacy override. Validate the workflow shape, confirm public HTTPS access, and run the local commit checks.`
  Verification: `All four checkout steps use action defaults. Public repository and pin checks, the Book render, and the local gate passed.`
  Commit: `RGX-PUBLICATION.2 Restore default hosted checkout`

- ID: `RGX-PUBLICATION.3`
  Status: `pending`
  Goal: `Confirm hosted CI and the Book deployment on the published checkout repair.`
  Acceptance: `The repair is published under the CI-recovery exception. Both hosted workflows complete and the deployed Book serves the corrected chapter.`
  Verification: `pending`
  Commit: `pending`

- ID: `RGX-PUBLICATION.4`
  Status: `done`
  Goal: `Record the director's automatic exception for pushes that restore failed GitHub CI.`
  Acceptance: `The agent instructions, commit contract, and Book describe the exception and the return to the 500-commit cadence.`
  Verification: `Checked the policy text and built the Book. The example and repository checks passed.`
  Commit: `RGX-PUBLICATION.4 Authorize CI recovery pushes`

- ID: `RGX-PUBLICATION.5`
  Status: `done`
  Goal: `Give both hosted benchmark jobs time to build their dependencies and run measurements on a fresh runner.`
  Acceptance: `Use the workspace job's 45-minute budget for both jobs. Preserve the benchmark commands and regression threshold. Run the local gate, then verify the hosted result in .3.`
  Verification: `Parsed YAML comparison, local gate, Book build, and Book example ratchet passed. Hosted confirmation is tracked in .3.`
  Commit: `RGX-PUBLICATION.5 Allow cold benchmark jobs to finish`

- ID: `RGX-PUBLICATION.6`
  Status: `done`
  Goal: `Propagate benchmark command failures through both CI report pipelines.`
  Acceptance: `A failed benchmark or regression check fails its workflow step while tee still captures the report. Verify the step's Bash exit behavior and run the local gate.`
  Verification: `Both workflow scripts preserved the simulated benchmark's success and failure statuses while writing their reports. Local CI, the C ABI package tests, and the Book checks passed.`
  Commit: `RGX-PUBLICATION.6 Preserve benchmark exit status`

- ID: `RGX-PUBLICATION.7`
  Status: `done`
  Goal: `Allow the full hosted workspace gate to finish on a cold runner.`
  Acceptance: `Set a cold-run job budget based on the observed workspace run. Keep the same gate command and checks. Verify the YAML, local gate, and hosted result.`
  Verification: `Parsed YAML comparison, full local gate, C ABI package tests, and Book checks passed. Hosted confirmation is tracked in .3.`
  Commit: `RGX-PUBLICATION.7 Allow the cold workspace gate to finish`

- ID: `RGX-PUBLICATION.8`
  Status: `done`
  Goal: `Diagnose the benchmark comparison failure on the first run that reached the measurement with exit status checking enabled.`
  Acceptance: `Explain what the report establishes, identify the revision that produced the tracked baseline, and track a like-for-like comparison that can distinguish a runtime regression from measurement conditions.`
  Verification: `Hosted report contains all 14 cases. Three of the six flagged cases reported lower RGX times than the tracked baseline alongside lower PCRE2 times. Confirmed the source revision, unchanged workload and PCRE2 dependencies, and availability of its pinned parser.`
  Commit: `RGX-PUBLICATION.8 Diagnose the benchmark baseline mismatch`

- ID: `RGX-PUBLICATION.9`
  Status: `done`
  Goal: `Run the historical and candidate benchmarks on the same hosted runner and regenerate the baseline into ignored storage.`
  Acceptance: `Use the fixed source revision that produced the prior baseline, keep all current cases and the 20% threshold, reject incomplete baseline data, and retain reports as CI artifacts. Verify the benchmark workflow locally and the result in .3.`
  Verification: `Parsed workflow control-flow probes, benchmark baseline validation test, C ABI package tests, full local gate, and Book checks passed. Hosted comparison is tracked in .3.`
  Commit: `RGX-PUBLICATION.9 Measure the benchmark reference on the runner`

- ID: `RGX-PUBLICATION.10`
  Status: `done`
  Goal: `Allow the complete Criterion capture on a fresh runner and expose cold release build time separately from measurement.`
  Acceptance: `Use a 75-minute budget, retain the throughput suite and its sampling, and report build and benchmark timing in separate steps. Verify locally and monitor the hosted result in .3.`
  Verification: `Workflow structure, locked Criterion build, full local gate, C ABI package tests, and Book checks passed. Hosted benchmark completion is tracked in .3.`
  Commit: `RGX-PUBLICATION.10 Allow the full Criterion capture to finish`

- ID: `RGX-PUBLICATION.11`
  Status: `done`
  Goal: `Use a reproducible published RGX revision for the same-run benchmark reference.`
  Acceptance: `Use the pre-fix RGX revision that uses the supported bootstrap. Keep the 14 workloads and 20% threshold. Record the unavailable May replay and identify each parser step independently.`
  Verification: `Confirmed the two revisions use the same PGEN pin and benchmark cases. Parsed workflow probes, full local gate, C ABI package tests, and Book checks passed. Hosted comparison is tracked in .3.`
  Commit: `RGX-PUBLICATION.11 Use the published pre-fix benchmark reference`

- ID: `RGX-PUBLICATION.12`
  Status: `done`
  Goal: `Keep the nested benchmark reference's parser package out of the outer Cargo workspace.`
  Acceptance: `Reproduce Cargo's workspace selection failure without inspecting or editing PGEN implementation. Verify that Cargo recognizes the restored standalone parser workspace and the reference RGX workspace separately. Confirm the hosted result in .3.`
  Verification: `The nested Cargo probe reproduced the failure and passed after the exclusion. Full local gate, C ABI package tests, and Book checks passed. Hosted confirmation is tracked in .3.`
  Commit: `RGX-PUBLICATION.12 Isolate the reference parser workspace`

- ID: `RGX-PUBLICATION.13`
  Status: `done`
  Goal: `Investigate the short first-match readings and standardize the reference and candidate measurements.`
  Acceptance: `Trace the fixtures, build the same workload and driver at both revisions, and require a minimum duration per sample. Keep the 20% threshold and all 14 cases. Verify hosted timing under .3.`
  Verification: `Both matched release builds, the baseline and sample-duration tests, full local gate, C ABI package tests, and Book checks passed. Comparative timing awaits the hosted run.`
  Commit: `RGX-PUBLICATION.13 Use matched benchmark drivers and longer samples`

## Current frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `RGX-PUBLICATION.3` | `pending` | Publish the matched benchmark repair and confirm both hosted workflows. |

## Decisions

- `2026-12-06`: Push RGX when `main` reaches 500 commits ahead of `origin/main` after verifying the outgoing range and running full local CI. The director can authorize an earlier push explicitly.
- `2026-12-06`: A failed GitHub CI run opens an exception for verified recovery pushes. The regular cadence resumes when the required hosted checks pass.
- `2026-12-06`: The exceptional push published `bd49eab4bcedd40c051837fec8d673cc5e49978a` on `origin/main`. LinkedSpec independently confirmed the exact published SHA and owns updating its RGX pin and verifying removal of the temporary matcher.
- `2026-12-06`: Use the workspace job's 45-minute limit for both benchmark jobs. All three include recursive checkout and generation of the pinned parser before executing RGX checks.
- `2026-12-06`: Raise workspace checks to 75 minutes after the 45-minute cold run timed out during the gate. The additional 30 minutes allows the whole feature matrix to run after the observed 18m24s of setup.
- `2026-12-06`: Use the source revision that produced the tracked benchmark baseline as the fixed same-run reference. [Decision 0008](../decisions/0008-measure-the-ci-benchmark-reference-on-the-runner.md)

## Open questions

- LinkedSpec's new commit and downstream verification are pending its maintainer's reply.
- [RUNTIME-REMEASURE.3](RUNTIME-REMEASURE.md) owns representative matching inputs for the four generic text cases, alongside the existing no-match measurements. It is scheduled after hosted recovery.

## Blockers

- None for `.3`. The failed hosted run activates the authorized recovery exception.

## Verification log

| Date | Leaf | Check | Result |
| --- | --- | --- | --- |
| `2026-12-06` | `.1` | `git push origin refs/heads/main:refs/heads/main` and anonymous HTTPS `git ls-remote` | Confirmed `bd49eab4bcedd40c051837fec8d673cc5e49978a` on `refs/heads/main`. The local gate, C ABI package tests, and pre-push trend capture passed. |
| `2026-12-06` | `.2` | Hosted job steps and fetch logs for [CI](https://github.com/rdje/rgx/actions/runs/47628603904) and [Deploy Book](https://github.com/rdje/rgx/actions/runs/47628603912) | Root RGX checkout failed before submodule updates or tests. The configured legacy override takes precedence over GitHub's built-in credential. Anonymous HTTPS checkout of RGX and PGEN succeeds. |
| `2026-12-06` | `.2` | Workflow YAML structure, public revision checks, `mdbook build book`, and `RGX_SKIP_BENCH_TRENDS=1 ./scripts/run-local-ci.sh` | The three CI checkout steps and the Book checkout step retained recursive submodule checkout and repository read permission. The exact PGEN and PCRE2 revisions were publicly available. Pages reports a workflow source, and the local gate passed. [Checkout action inputs](https://github.com/actions/checkout/blob/v4/action.yml) |
| `2026-12-06` | `.3` | [CI](https://github.com/rdje/rgx/actions/runs/47631113530) and [Deploy Book](https://github.com/rdje/rgx/actions/runs/47631113608) on `1ec8687` | All four checkout steps passed. The [regression job](https://github.com/rdje/rgx/actions/runs/47631113530/job/146023638368) hit its 15-minute limit during PGEN bootstrap and the [Criterion job](https://github.com/rdje/rgx/actions/runs/47631113530/job/146023638362) hit its 30-minute limit during the benchmark step. Book doctests and deployment passed, and the [published contributor chapter](https://rdje.github.io/rgx/internals/contributing.html) served the updated recovery-push policy. |
| `2026-12-06` | `.5` | Parsed YAML comparison, `mdbook build book`, `./scripts/check-book-examples.sh`, and `RGX_SKIP_BENCH_TRENDS=1 ./scripts/run-local-ci.sh` | Only the two benchmark job limits changed. Book build, 34-chapter ratchet, and local gate passed. |
| `2026-12-06` | `.6` | `/bin/bash -e` versus `/bin/bash --noprofile --norc -eo pipefail`, running `false \| tee /dev/null` | The default shell used by both benchmark jobs returned 0 for the failed command. Explicit Bash returned 1. This can hide a build or benchmark regression failure. [GitHub Actions shell behavior](https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax#jobsjob_idstepsshell) |
| `2026-12-06` | `.6` | Both parsed workflow scripts with a stand-in `cargo` returning 0 and 42, `./scripts/run-local-ci.sh`, `cargo test -p rgx-capi`, and `mdbook build book` | Both steps preserved the benchmark's exit status and wrote the report. The local gate, C ABI package tests, and Book build passed. |
| `2026-12-06` | `.7` | Compare [timed-out workspace job](https://github.com/rdje/rgx/actions/runs/47631113530/job/146023638310) with [previous green CI](https://github.com/rdje/rgx/actions/runs/27547375836) | The cold job spent 18m24s in setup and 26m52s in the test gate before GitHub cancelled it. The previous green job spent 6m38s in setup and 19m43s running the gate. |
| `2026-12-06` | `.7` | Parsed YAML comparison, `./scripts/run-local-ci.sh`, `cargo test -p rgx-capi`, `mdbook build book`, and `./scripts/check-book-examples.sh` | Only the workspace job time limit changed. The full local gate including trend capture, C ABI package tests, and Book checks passed. |
| `2026-12-06` | `.8` | [Regression job and report](https://github.com/rdje/rgx/actions/runs/47642176898/job/146058820385), baseline source history, and published [Book](https://rdje.github.io/rgx/internals/contributing.html) | Checkout and Book deployment passed on `73c209b`. The benchmark job measured all 14 cases and failed on six ratios. The character-class first match and both URL cases had lower RGX times and lower PCRE2 times than the historical snapshot. A same-run comparison is needed to attribute the differences. |
| `2026-12-06` | `.3` | [Workspace job on 73c209b](https://github.com/rdje/rgx/actions/runs/47642176898/job/146058820406) | Workspace checks passed after 50m38s, including 34m51s in the gate. The Book also deployed. The two benchmark jobs still require hosted verification after the repairs. |
| `2026-12-06` | `.9` | Parsed workflow shell probe, `cargo test --locked -p rgx-bench --bin regression_check`, `cargo test -p rgx-capi`, `./scripts/run-local-ci.sh`, and Book checks | The reference runs first and a failure in either executable reaches GitHub Actions. The binary rejects absent and invalid measurements. All local checks passed. The baseline and report now use ignored paths and the obsolete generated snapshot leaves the index. |
| `2026-12-06` | `.10` | [Criterion job](https://github.com/rdje/rgx/actions/runs/47642176898/job/146058820130) steps and annotation | The job spent 18m51s in setup and 26m22s in the combined cargo bench step before GitHub cancelled it at the 45-minute limit. |
| `2026-12-06` | `.10` | Parsed workflow comparison, `cargo bench --locked -p rgx-bench --bench throughput --no-run`, `cargo test -p rgx-capi`, `./scripts/run-local-ci.sh`, and Book checks | The cold Criterion build completed locally in 18m29s. Both workflow steps select the same locked suite. The full local gate and documentation checks passed. |
| `2026-12-06` | `.11` | [Regression job on 2b9692d](https://github.com/rdje/rgx/actions/runs/47650470552/job/146085109498) and the tail of its job log | The candidate parser generated successfully. The May reference ran its documented `regex_parser_bootstrap` command, reached the rebuild after seeding `generated/ebnf.rs`, and exited with status 2 before benchmarking. |
| `2026-12-06` | `.11` | Compared Git submodule entries, lockfiles, and fixtures, verified both Bash bootstrap steps, and ran the full local gate, C ABI package tests, and Book checks | The pre-fix reference `f6e5acd` and the candidate have the same PGEN pin and PCRE2 dependencies. Each parser step reports its own outcome, including a failure passed through the log filter. All local checks passed. |
| `2026-12-06` | `.12` | [Regression job on f2acf29](https://github.com/rdje/rgx/actions/runs/47655310947/job/146100297075) | The candidate bootstrap passed. The reference bootstrap reached its first Cargo invocation, which named the outer RGX manifest as the workspace for the inner parser package. |
| `2026-12-06` | `.12` | `cargo metadata --offline` on a disposable nested Cargo workspace with the reference layout | Reproduced the exact outer-workspace error before the exclusion. After the change, Cargo resolved the parser as standalone, the reference as its own workspace, and the five existing RGX workspace members. The synthetic sources and outputs were removed. [Cargo workspace exclusion](https://doc.rust-lang.org/cargo/reference/workspaces.html#the-members-and-exclude-fields) |
| `2026-12-06` | `.12` | `./scripts/run-local-ci.sh`, `cargo test -p rgx-capi`, `mdbook build book`, and `./scripts/check-book-examples.sh` | The full local gate, C ABI package tests, and Book checks passed with the reference exclusion. |
| `2026-12-06` | `.13` | [Regression job on 0ef0afc](https://github.com/rdje/rgx/actions/runs/47659932236/job/146114902748) report and generated reference | Both RGX builds used Rust 1.95 and system PCRE2 10.46 on the same x86_64 runner. The character-class and capture-group first-match timings were approximately 23 ns versus 13 ns and 21 ns versus 13 ns. All other cases, including both corresponding `find_all` cases, were within tolerance. |
| `2026-12-06` | `.13` | Inspect the benchmark inputs and compare engine paths between `f6e5acd` and `0ef0afc` | Both flagged inputs exercise no-match paths. The benchmark's 10,000 calls represent just 0.13–0.23 ms per sample in those cases. The engine entry points and fixture source are identical across revisions. The CI builds used different versions of the measurement harness. |
| `2026-12-06` | `.13` | Workflow harness copy verified byte for byte, two locked release builds, `cargo test --locked -p rgx-bench --bin regression_check`, full local gate, C ABI package tests, and Book checks | Both revisions built the matched harness successfully. The new sampling floor and baseline-validation tests passed. Local comparative timing was deferred while peer verification ran. |

## Commit log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `.1` | `RGX-PUBLICATION.1 Set the 500-commit push cadence` | Cadence and handoff |
| `.2` | `RGX-PUBLICATION.2 Restore default hosted checkout` | Hosted checkout configuration and corresponding documentation. Remote verification awaits the next authorized push. |
| `.4` | `RGX-PUBLICATION.4 Authorize CI recovery pushes` | Record the CI-recovery exception |
| `.5` | `RGX-PUBLICATION.5 Allow cold benchmark jobs to finish` | Apply the 45-minute budget to both benchmark jobs |
| `.6` | `RGX-PUBLICATION.6 Preserve benchmark exit status` | Propagate benchmark and build errors to the workflow |
| `.7` | `RGX-PUBLICATION.7 Allow the cold workspace gate to finish` | Apply the 75-minute workspace budget |
| `.8` | `RGX-PUBLICATION.8 Diagnose the benchmark baseline mismatch` | Establish the fixed historical benchmark source and the limits of the hosted result |
| `.9` | `RGX-PUBLICATION.9 Measure the benchmark reference on the runner` | Same-run comparison with a generated baseline and strict validation |
| `.10` | `RGX-PUBLICATION.10 Allow the full Criterion capture to finish` | Separate the cold build and measurement under a 75-minute budget |
| `.11` | `RGX-PUBLICATION.11 Use the published pre-fix benchmark reference` | Use the supported published bootstrap and separate the parser steps |
| `.12` | `RGX-PUBLICATION.12 Isolate the reference parser workspace` | Keep the inner parser package independent of the outer RGX workspace |
| `.13` | `RGX-PUBLICATION.13 Use matched benchmark drivers and longer samples` | Share fixtures and driver source and require a 5 ms sample duration |

## Changelog

- `2026-12-06`: Recorded the successful RGX push, accepted ownership of the hosted checkout failure, and opened the cadence follow-up.
