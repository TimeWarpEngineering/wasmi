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

### Review

Round 1 (general, effort 1) was clean. There were zero bugs, suggestions or nits and no open, fixed or wontfix findings. The single added condition matches the task and the restated goal. PR CI still needs to confirm a green Coverage job and the uploaded artifact. The host records the review in `review/review-framework.md`, `review/round-1/merged.md` and `review/round-1/verdict.json`.

Round 2 (general, effort 1) was clean. Across both rounds there were zero bugs, suggestions or nits and zero open, fixed or wontfix findings. The Cargo files match the merged task 003 base and the workflow is unchanged since round 1. PR #4 run 50778633313 confirmed that Coverage passed, Codecov was skipped and the report was archived. This resolves the earlier checklist question. The recorded local advisory check passed after the base merge. CI on the merged branch remains unconfirmed. See `review/round-2/merged.md` and `review/round-2/verdict.json` for the host's review record.

### How to validate

Smoke: open this task's pull request and look at the `Coverage` job of the `Rust - Continuous Integration` run.

Expect:

- `Generate code coverage` (tarpaulin) runs and passes.
- `Upload to codecov.io` shows as skipped.
- `Archive code coverage results` runs, and the run's artifacts list `code-coverage-report`.
- The `Coverage` job is green.
- `git diff timewarp -- .github/workflows/rust.yml` shows exactly one added line.

## Fix pass 1 (CI red, 2026-12-21)

CI on PR #4, run 50778633313 at head ba460512, went red on `Cargo Deny` and `Audit`. This change did not cause either failure:

- `Coverage` passed. `Generate code coverage` passed, `Upload to codecov.io` was skipped, and `Archive code coverage results` passed. The run's artifacts list `code-coverage-report`. The second checklist item is ticked from this run.
- `Cargo Deny` fails on advisories in `Cargo.lock`: RUSTSEC-2026-0482 (`cap-primitives` 3.4.5) and RUSTSEC-2026-0649, -0650 and -0659 (`serde_json` 1.0.151). `Audit` fails for the same reason. The `timewarp` base fails the same way (run 50778617367 at 8e71bd34).
- Task 003 (PR #3) owns those lockfile bumps. On PR #3, `Audit` and `Cargo Deny` pass, and its only red check is `Coverage`, which this PR fixes.

No product change in this pass. Repeating task 003's `Cargo.lock` bumps here would duplicate that work and give the two PRs conflicting `Cargo.lock` changes. The task also limits this change to the one workflow line. The two PRs block each other, so a person has to merge one of them by hand. For example, merge PR #3, then merge `timewarp` into this branch so CI reruns green. Or merge PR #4 by hand, since its own check (`Coverage`) is green, and then PR #3's Coverage goes green.

Gates (fix pass 1 tree): `./bin/dev build` passed with 0 errors. No test files were added or edited. `ganda repo audit --fix` passed with 40 passed, 0 failed and 1 warning (`ci-code-coverage`, which predates this change), and `--fix` changed no files.

## Fix pass 2 (Cargo Deny red, 2026-12-21)

The findings name `Cargo Deny` red on PR #4, run 50778633313 at head ba460512. That failure came from the lockfile advisories that task 003 fixes. PR #3 has now merged into `timewarp` (b387f544), so this pass merges `origin/timewarp` into the task branch. That brings in task 003's `Cargo.lock` and `Cargo.toml` bumps. The merge was clean. After it, `git diff origin/timewarp` shows only the one added line in `.github/workflows/rust.yml`. No other product change.

Gates (fix pass 2 tree):

- `./bin/dev build`: passed, 0 errors (1 warning: NuGet found no project to restore, which predates this change).
- Test files: none added or edited. The change is a CI workflow line with no C# test coverage.
- `cargo deny check advisories` (local spot check of the failed CI check): `advisories ok`.
- `ganda repo audit --fix`: passed, 40 passed, 0 failed, 1 warning (`ci-code-coverage`, which predates this change). `--fix` changed no files.

## Fix pass 3 (CI cancelled, 2026-12-21)

The findings name `Detect Stackoverflow (macos-latest)` as cancelled on PR #4, run 50785670700 (attempt 2), at head 04ab43fb. This change did not cause that failure. The run's annotation reads "The job was not acquired by Runner of type hosted even after multiple attempts", with GitHub's notice that macOS arm64 runners face capacity limits. The job never started, so it ran no steps and has no log. Every other check in that run passed, including `Coverage` (Codecov skipped, `code-coverage-report` archived), `Audit` and `Cargo Deny`.

No product change in this pass. The task limits the diff to the one Codecov line, so changing the macOS job is out of scope. This pass merges `origin/timewarp` into the branch, which brings in two kanban-only land commits. After the merge, `git diff origin/timewarp` still shows only the one added line in `.github/workflows/rust.yml`. Pushing the merge gives CI a fresh run. If macOS runners are still short on capacity, a person can rerun that job.

Gates (fix pass 3 tree):

- `./bin/dev build`: passed, 0 errors (1 warning: NuGet found no project to restore, which predates this change).
- Test files: none added or edited. The change is a CI workflow line with no C# test coverage.
- `ganda repo audit --fix`: passed, 40 passed, 0 failed, 1 warning (`ci-code-coverage`, which predates this change). `--fix` changed no files.

## Review

- Round 1: Done
- Round 2: Done
## Notes

- The second checklist item (Coverage green on the PR, artifact uploaded) can only be confirmed after the host opens the PR and CI runs; it is left unticked for the review/merge gate.

## Session

- Round 2 general review by Codex, effort 1, session 01a29840-fa3f-7940-854c-11b7c7e22257, uncapped, 2026-12-21.

- General review by Codex, effort 1, session 01a2981a-7724-7451-b244-14bb682f333d, uncapped, 2026-12-21.

- Implement oracle: implemented by implementer-claude (claude, vendor anthropic, model claude-opus-5-5, response model claude-opus-5-5), session edc61783-443d-4b66-b1fd-e803e8fce35e, max-turns 500, Done — 2026-12-21T10:16:22Z
- Review oracle: review by reviewer-codex (codex, vendor openai, model gpt-6.3-astra), session not reported, max-turns uncapped (no --max-turns flag; bound 80), artifacts verdict.json — 2026-12-21T10:17:18Z
- Implement oracle: implement-fix-2 by implementer-claude (claude, vendor anthropic, model claude-opus-5-5, response model claude-opus-5-5), session 5815c52f-7dab-4333-8d44-d8bfa4aac3ec, max-turns 500, Blocked — 2026-12-21T10:37:36Z
- Implement oracle: implement-fix-2 by implementer-claude (claude, vendor anthropic, model claude-opus-5-5, response model claude-opus-5-5), session 6e8418cc-7711-4433-85fe-45338b60771f, max-turns 500, Done — 2026-12-21T10:58:26Z
- Implement oracle: implement-fix-3 by implementer-claude (claude, vendor anthropic, model claude-opus-5-5, response model claude-opus-5-5), session 838ebd4c-c792-4f04-8618-82afe7e285dc, max-turns 500, Done — 2026-12-21T11:35:02Z

## Blocked

2026-12-21: A person needs to merge PR #3 (task 003) or PR #4 by hand to break the deadlock. PR #4 fails only `Audit` and `Cargo Deny`, from lockfile advisories that PR #3 fixes. PR #3 fails only `Coverage`, which PR #4 fixes. After PR #3 merges, merge `timewarp` into this branch and resume. https://github.com/TimeWarpEngineering/wasmi/pull/3

- https://github.com/TimeWarpEngineering/wasmi/pull/3

## Parked

2026-12-21 at ci: budget exhausted on ci--Red-->implement

No failing command output.
