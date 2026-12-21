# Work — 004 Stop the codecov upload failing the Coverage job on this fork

## Goal (implementer restatement)

- Goal: stop the `Upload to codecov.io` step failing the `Coverage` job in `.github/workflows/rust.yml` on this fork.
- Run the `Upload to codecov.io` step only in the upstream repository: add `if: github.repository == 'wasmi-labs/wasmi'` to that step. In this fork the step is skipped.
- Keep everything else in the job. Tarpaulin still runs here, and `cobertura.xml` is still archived as the `code-coverage-report` artifact.
- Change no other job and no other line of the workflow.
- The `Coverage` job is green on this task's pull request.

## Results

The `Coverage` job in `.github/workflows/rust.yml` failed on every run in this fork because the `Upload to codecov.io` step (with `fail_ci_if_error: true`) got `Repository not found` from Codecov. The step now carries `if: github.repository == 'wasmi-labs/wasmi'`, so it runs only upstream and is skipped here. Tarpaulin still runs and `cobertura.xml` is still archived as the `code-coverage-report` artifact, so a broken tarpaulin run still fails the job. The diff is one added line; no other job or line changed, so upstream syncs stay easy.

Gates (this tree):

- `./bin/dev build` — passed (0 errors).
- Test files — none added or edited; the change is a CI workflow line with no C# test coverage.
- `ganda repo audit --fix` — passed: 40 passed, 0 failed, 1 warning (`ci-code-coverage`: the .NET CI test run does not collect coverage; predates this change). `--fix` changed no files.

### How to validate

Smoke: open this task's pull request and look at the `Coverage` job of the `Rust - Continuous Integration` run.

Expect:

- `Generate code coverage` (tarpaulin) runs and passes.
- `Upload to codecov.io` shows as skipped.
- `Archive code coverage results` runs, and the run's artifacts list `code-coverage-report`.
- The `Coverage` job is green.
- `git diff timewarp -- .github/workflows/rust.yml` shows exactly one added line.

## Notes

- The second checklist item (Coverage green on the PR, artifact uploaded) can only be confirmed after the host opens the PR and CI runs; it is left unticked for the review/merge gate.

## Session

- Implement oracle: implemented by implementer-claude (claude, vendor anthropic, model claude-opus-5-5, response model claude-opus-5-5), session edc61783-443d-4b66-b1fd-e803e8fce35e, max-turns 500, Done — 2026-12-21T10:16:22Z
