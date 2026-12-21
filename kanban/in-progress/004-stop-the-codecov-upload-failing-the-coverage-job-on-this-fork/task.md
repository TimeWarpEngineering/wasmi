# Stop the codecov upload failing the Coverage job on this fork

## Description

The `Coverage` job in `.github/workflows/rust.yml` fails on every run in this fork. Tarpaulin runs and writes `cobertura.xml`, then the `Upload to codecov.io` step fails because the fork is not registered with Codecov:

```text
error - Upload queued for processing failed: {"message":"Repository not found"}
```

The step sets `fail_ci_if_error: true`, so the whole job goes red. It is the only red job left on PR #3 (task 003), run 50755677015, and it parked that walk: a walk does not merge on red CI.

## Requirements

- Run the `Upload to codecov.io` step only in the upstream repository: add `if: github.repository == 'wasmi-labs/wasmi'` to that step. In this fork the step is skipped.
- Keep everything else in the job. Tarpaulin still runs here, and `cobertura.xml` is still archived as the `code-coverage-report` artifact, so a coverage regression that breaks the tarpaulin run still fails the job.
- Change no other job and no other line of the workflow. The diff stays small so syncs from upstream `main` stay easy.
- The `Coverage` job is green on this task's pull request.

## Checklist

- [x] Add the repository condition to the codecov upload step.
- [x] Confirm `Coverage` is green on the pull request and the artifact is uploaded.

## Session

- Created: 1816675e-d89b-491e-9b48-3afc49f6dea9 (2026-12-21)

## Notes

- Filed by Steven 2026-12-21, choosing this over registering the fork on Codecov.
- If the fork is registered on Codecov later, remove the condition.
- Once this merges, PR #3 needs `timewarp` merged into its branch (or a rebase) for its Coverage check to go green.
