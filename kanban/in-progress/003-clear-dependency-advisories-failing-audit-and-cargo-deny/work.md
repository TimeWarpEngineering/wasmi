# Work: Clear dependency advisories failing Audit and Cargo Deny

## Goal (implementer restatement)

- Goal: the `Audit` and `Cargo Deny` jobs in `.github/workflows/rust.yml` pass on the `timewarp` branch by updating dependencies, not by silencing advisories.
- Check upstream first. If `wasmi-labs/wasmi` `main` already carries a fix, take it (cherry-pick or the same version bumps) so this fork stays close to upstream.
- Otherwise update here: `cargo update` for the crates that have a compatible fixed release, and bump `wasmtime` to a patched release line, with whatever fuzz code changes that needs.
- Record, for `serde_json`, `rustix` and `cap-primitives`, whether each reaches a crate this fork ships (`wasmi` and its non-fuzz dependencies) or only dev, fuzz and CLI tooling.
- Do not silence advisories with ignore lists to get green. An ignore entry is allowed only for an advisory with no fixed release, with the reason written beside it.
- The public API, feature defaults and MSRV of the shipped crates do not change. If a required bump raises the MSRV, stop and record it.
- `Audit` and `Cargo Deny` pass on this task's pull request. The other jobs that pass today still pass.
- Checklist: compare with upstream `main`; update the lockfile; bump `wasmtime` and fix the fuzz crate; record which advisories reached shipped crates; confirm `Audit` and `Cargo Deny` green on the pull request.

## Review

- Round 1: Done

## Notes

- Upstream `wasmi-labs/wasmi` `main` already fixed this on its v2 line before Wasmi 3.0 work began: #2065 (`wasmtime` 47.0.3 -> 50.0.1), #2115 (-> 50.0.2), #2150 (-> 50.0.4), and #2149 (`serde_json` 1.0.151 -> 1.0.157 in `Cargo.lock`). None of them touched fuzz code. Later upstream commits (#2177 `wasmtime` 51.0.2, #2182 WASI 41.0.4) sit on the 3.0 line with MSRV 1.95, so this task does not take them.
- This change applies the same version bumps rather than cherry-picking, because the upstream lockfile diffs are against later 2.0.x lockfiles and would conflict. `Cargo.toml`: `wasmtime` `47.0.3` -> `50.0.4` (same requirement as upstream #2150). `cargo update -p wasmtime -p serde_json -p rustix@1.1.4 -p cap-primitives -p serde -p serde_core -p serde_derive -p pin-project-lite` resolved `wasmtime` 50.0.5, `serde_json` 1.0.157, `rustix` 1.1.6, `cap-primitives` 3.4.6, `serde`/`serde_core`/`serde_derive` 1.0.230, `pin-project-lite` 0.2.19, along with the `cranelift-*` 0.137.5, `pulley-*` 50.0.5, `wasmparser`/`wasm-encoder`/`wasmprinter` 0.261 and `object` 0.40 that `wasmtime` 50 pulls, plus `syn` 3.0.10.
- `wasmtime` 50.x needs Rust 1.97. That only affects `wasmi_fuzz` and `fuzz`, which already opt out of the workspace `rust-version` (see the comment in `crates/fuzz/Cargo.toml`) and are excluded from the MSRV job. The CI fuzz and clippy jobs use `nightly-2026-06-25` (1.98-nightly), and the other jobs use stable. The shipped crates still check on Rust 1.86.
- No ignore entries were added, and `deny.toml` / `.cargo/audit.toml` are unchanged.
- Locally, `cargo test -p wasmi_wasi` on its own fails to compile its tests (`Module::new` sits behind the `validate` feature, which is only switched on by workspace feature unification). That happens with or without this change and is not related to it; CI runs `--workspace`.

### Which advisories reached shipped crates

Shipped crates are `wasmi` and its non-fuzz dependencies. Checked with `cargo tree -e normal -i <crate> --workspace`.

| Crate | Advisory | Reaches a shipped crate? |
| --- | --- | --- |
| `serde_json` 1.0.151 | RUSTSEC-2026-0649, -0650, -0659 | No. No normal or build edge at all. Only `criterion` (via `tinytemplate`) pulls it, a dev-dependency used for benches. |
| `rustix` 1.1.4 | RUSTSEC-2026-0486 (unsound) | Yes, `wasmi_wasi` (published), via `wasi-common` 36 -> `cap-std` / `cap-primitives` / `system-interface`. Also `wasmi_cli`. Not `wasmi` itself. |
| `cap-primitives` 3.4.5 | RUSTSEC-2026-0482 (sandbox escape via trailing slash) | Yes, `wasmi_wasi` (published), via `wasi-common` 36 -> `cap-std` / `cap-fs-ext` / `cap-time-ext`. Also `wasmi_cli`. Not `wasmi` itself. |
| `wasmtime` 47.0.3 | 48 advisories | No. Only the optional `wasmtime` feature of `wasmi_fuzz` (`publish = false`). |

The fix for this fork is the lockfile, which applies to `wasmi_cli` and to builds of this repository. Downstream users of the published `wasmi_wasi` resolve their own `rustix` / `cap-primitives`, and the semver ranges already allow the fixed versions.

## Checklist additions

- The last checklist item (`Audit` and `Cargo Deny` green on the pull request) can only be ticked once the PR's CI runs. Locally, `cargo audit` and `cargo deny check sources bans advisories` both pass on this tree.

## Results

The `Audit` and `Cargo Deny` jobs failed because the lockfile still held upstream's v2.0.0 dependency set: `wasmtime` 47.0.3 (48 advisories), `serde_json` 1.0.151, `rustix` 1.1.4, `cap-primitives` 3.4.5, and yanked `serde` 1.0.229 and `pin-project-lite` 0.2.17. Upstream `wasmi-labs/wasmi` fixed this on its v2 line (#2065, #2115, #2150, #2149), and this change makes the same bumps. The fuzz-only `wasmtime` dependency goes from `47.0.3` to `50.0.4` (it resolves 50.0.5, a patched line per RUSTSEC-2026-0638), and `cargo update` takes the fixed `serde_json`, `rustix`, `cap-primitives`, `serde*` and `pin-project-lite` releases. No fuzz code changes were needed, no advisory is ignored, and the shipped crates still build on MSRV 1.86. Only `Cargo.toml` and `Cargo.lock` change. `rustix` and `cap-primitives` reached the published `wasmi_wasi` (and `wasmi_cli`) through `wasi-common`. `serde_json` reached only bench dev-dependencies, and `wasmtime` only the unpublished fuzz crate.

### CI on the pull request (fix pass 2)

- PR #3, head `934fb42a`, run 50752646561 (attempt 2): `Audit` and `Cargo Deny` pass. `Build`, `Clippy`, `Miri`, `Miri (spec)`, `Test (ubuntu-latest)`, `Test (windows-latest)`, `Test (Address Sanitizer)`, all three `Fuzz` jobs, `uDeps`, `Documentation`, `Formatting`, `Cfg Policy`, MSRV and all three `Detect Stackoverflow` jobs pass. `Test (macos-latest)` was still queued when this was written.
- The one red check is `Coverage`. `cargo tarpaulin` succeeds. The `codecov/codecov-action` upload step then fails with `Upload queued for processing failed: {"message":"Repository not found"}` because Codecov does not know the `TimeWarpEngineering/wasmi` fork, and `fail_ci_if_error: true` fails the job. The base branch fails the same way (run 50752633647 on `timewarp` head `a5905ba9`, same error). This change did not cause it.
- task.md lists this failure as out of scope ("needs a separate decision (register the fork or drop the upload)"). This pass leaves `.github/workflows/rust.yml` as it is. Unblocking the walk needs that decision: register the fork on Codecov, or file a task that drops the upload or sets `fail_ci_if_error: false`. A person could instead merge PR #3 with `Coverage` red.

### How to validate

Smoke:
- `cargo audit`. Expect: exit 0, no vulnerabilities (before: `error: 52 vulnerabilities found!`).
- `cargo deny check sources bans advisories`. Expect: `advisories ok, bans ok, sources ok` (only the duplicate-crate warnings that were already there).
- `cargo +1.86.0 check --workspace --exclude wasmi_fuzz --exclude fuzz`. Expect: finishes, so MSRV is unchanged.
- `cargo +nightly-2026-06-25 check -p wasmi_fuzz --all-features`, and in `fuzz/` `cargo +nightly-2026-06-25 check --all-features --bins`. Expect: both finish against `wasmtime` 50.
- On the PR: the `Audit` and `Cargo Deny` jobs are green, and the jobs that passed before still pass.

Gates run on this tree:
- `./bin/dev build`: passed (the .NET `wasmi.slnx` has no projects. "Unable to find a project to restore" is a warning, 0 errors).
- Test files: none added or edited. Covering tests: `RUSTFLAGS="-C debug-assertions" cargo +1.97.0 test --workspace --exclude wasmi_wast --locked`: passed, 17 suites, 212 passed, 0 failed. `wasmi_wast` was excluded locally because the spec-test submodule is not checked out in this worktree; CI checks out submodules and runs it.
- `cargo audit`: passed (exit 0).
- `cargo deny check sources bans advisories`: passed.
- `cargo +1.86.0 check --workspace --exclude wasmi_fuzz --exclude fuzz` (MSRV job): passed.
- `cargo +nightly-2026-06-25 clippy --workspace --locked --all-features -- -D warnings`: passed. `fuzz/` `cargo clippy --locked -- -D warnings`: passed.
- `ganda repo audit --fix`: passed, 40 passed, 0 failed, 1 warning (`ci-code-coverage`, already there and not touched by this change). `--fix` changed no files.
- Fix pass 2 (only kanban markdown changed: CI note added, last checklist item ticked): `./bin/dev build` passed (0 errors, the same restore warning). No test files touched. `ganda repo audit --fix` passed, 40 passed, 0 failed, the same 1 warning, and changed no files.

### Review disposition

Round 1 (general, effort 1) was clean. Zero bugs, suggestions or nits and zero open, fixed or waived findings. The dependency updates match the task and its restatement. The recorded local checks cover the changed dependencies. PR CI still needs to confirm Audit, Cargo Deny and the remaining jobs, including the spec tests excluded locally. The host records this review in `review/review-framework.md`, `review/round-1/merged.md` and `review/round-1/verdict.json`.

## Session

- Implement oracle: implemented by implementer-claude (claude, vendor anthropic, model claude-opus-5-5, response model claude-opus-5-5), session 86691c3b-46a0-446c-be8d-bd2a191fc577, max-turns 500, Done — 2026-12-21T07:34:38Z
- Round 1 general reviewer, Codex, effort 1, session 01a29786-6739-7c03-b80b-bcb1c9948b54, uncapped. Read-only dependency search by inspect (gpt-6-luna).
- Review oracle: review by reviewer-codex (codex, vendor openai, model gpt-6.3-astra), session not reported, max-turns uncapped (no --max-turns flag; bound 80), artifacts verdict.json — 2026-12-21T07:36:04Z
- Implement oracle: implement-fix-2 by implementer-claude (claude, vendor anthropic, model claude-opus-5-5, response model claude-opus-5-5), session 62463f6e-36be-4776-9762-00730b963a0d, max-turns 500, Blocked — 2026-12-21T07:57:38Z

## Blocked

2026-12-21: The Coverage CI job fails on the Codecov upload ("Repository not found") on this PR and on the base timewarp branch too. task.md puts this out of scope. A person needs to do one of three things: register TimeWarpEngineering/wasmi on Codecov; file a task that drops the upload or sets fail_ci_if_error: false in .github/workflows/rust.yml; or merge PR #3 with Coverage red, since Audit and Cargo Deny are green. https://github.com/TimeWarpEngineering/wasmi/actions/runs/50752646561/job/156620099167

- https://github.com/TimeWarpEngineering/wasmi/actions/runs/50752646561/job/156620099167
