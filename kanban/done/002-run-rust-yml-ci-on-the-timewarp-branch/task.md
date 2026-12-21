# Run rust.yml CI on the timewarp branch

## Description

`.github/workflows/rust.yml` triggers only on pushes and pull requests to `main`. This fork's default branch is `timewarp`, so a pull request against `timewarp` gets no checks. PR #1 (task 001) opened with an empty check list, and CI had to be started by hand with `gh workflow run rust.yml --ref <task branch>`. A manual run does not show as a check on the pull request.

## Requirements

- Add `timewarp` to the `push` and `pull_request` branch filters in `.github/workflows/rust.yml`. Keep `main`, so upstream tracking still runs CI.
- Change nothing else in the workflow. Keep the diff small so merges from upstream `main` stay easy.
- A pull request against `timewarp` shows the workflow's jobs as checks.

## Checklist

- [x] Add `timewarp` to both branch filters in `rust.yml`.
- [ ] Confirm the task's own pull request against `timewarp` reports checks.

## Session

- Created: 1816675e-d89b-491e-9b48-3afc49f6dea9 (2026-12-20)

## Notes

- Filed by Steven 2026-12-20, "file a task to add timewarp to rust.yml branches".
- Three jobs are red today for reasons outside this task, seen on manual run 50691624345 of the task 001 branch. This task does not fix them, so its pull request will show them red too.
  - Audit and Cargo Deny: advisories in the existing lockfile (RUSTSEC-2026-0638, `rustix` 1.1.4 RUSTSEC-2026-0486, yanked `serde` 1.0.229 and `pin-project-lite` 0.2.17).
  - Coverage: the codecov upload fails with "Repository not found"; the fork is not registered with codecov.
