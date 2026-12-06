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
  Children: `RGX-PUBLICATION.1`, `RGX-PUBLICATION.2`, `RGX-PUBLICATION.3`

- ID: `RGX-PUBLICATION.1`
  Status: `done`
  Goal: `Record the 500-commit RGX push cadence and the LinkedSpec handoff.`
  Acceptance: `CLAUDE.md and COMMIT.md agree on when an automatic push is authorized. The Book points contributors to the contract.`
  Verification: `Cadence cross-check, Book build, and Book example ratchet passed.`
  Commit: `RGX-PUBLICATION.1 Set the 500-commit push cadence`

- ID: `RGX-PUBLICATION.2`
  Status: `pending`
  Goal: `Restore checkout in the CI and Book workflows using GitHub Actions' built-in repository credential.`
  Acceptance: `The CI and Book workflows no longer select the legacy override. Validate the workflow shape, confirm public HTTPS access, and run the local commit checks.`
  Verification: `pending`
  Commit: `pending`

- ID: `RGX-PUBLICATION.3`
  Status: `blocked`
  Goal: `Confirm hosted CI and the Book deployment on the published checkout repair.`
  Acceptance: `The repair is published under the cadence or an explicit exception. Both hosted workflows complete and the deployed Book serves the corrected chapter.`
  Verification: `pending`
  Commit: `pending`

## Current frontier

| Order | Leaf | Status | Why next |
| --- | --- | --- | --- |
| 1 | `RGX-PUBLICATION.2` | `pending` | All hosted jobs stopped at checkout before running their tests. |

## Decisions

- `2026-12-06`: Push RGX when `main` reaches 500 commits ahead of `origin/main` after verifying the outgoing range and running full local CI. The director can authorize an earlier push explicitly.
- `2026-12-06`: The exceptional push published `bd49eab4bcedd40c051837fec8d673cc5e49978a` on `origin/main`. LinkedSpec independently confirmed the exact published SHA and owns updating its RGX pin and verifying removal of the temporary matcher.

## Open questions

- LinkedSpec's new commit and downstream verification are pending its maintainer's reply.

## Blockers

- `.3` requires the checkout repair to reach the remote under the 500-commit cadence or an explicit exception.

## Verification log

| Date | Leaf | Check | Result |
| --- | --- | --- | --- |
| `2026-12-06` | `.1` | `git push origin refs/heads/main:refs/heads/main` and anonymous HTTPS `git ls-remote` | Confirmed `bd49eab4bcedd40c051837fec8d673cc5e49978a` on `refs/heads/main`. The local gate, C ABI package tests, and pre-push trend capture passed. |
| `2026-12-06` | `.2` | Hosted job steps and fetch logs for [CI](https://github.com/rdje/rgx/actions/runs/47628603904) and [Deploy Book](https://github.com/rdje/rgx/actions/runs/47628603912) | Root RGX checkout failed before submodule updates or tests. The configured legacy override takes precedence over GitHub's built-in credential. Anonymous HTTPS checkout of RGX and PGEN succeeds. |

## Commit log

| Leaf | Commit subject or reference | Notes |
| --- | --- | --- |
| `.1` | `RGX-PUBLICATION.1 Set the 500-commit push cadence` | Cadence and handoff |
| `.2` | `pending` | Hosted checkout repair |

## Changelog

- `2026-12-06`: Recorded the successful RGX push, accepted ownership of the hosted checkout failure, and opened the cadence follow-up.
