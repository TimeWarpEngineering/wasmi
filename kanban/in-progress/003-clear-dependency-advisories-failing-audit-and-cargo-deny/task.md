# Clear dependency advisories failing Audit and Cargo Deny

## Description

The `Audit` and `Cargo Deny` jobs in `.github/workflows/rust.yml` fail on every run of the `timewarp` branch. The lockfile is upstream's v2.0.0 lockfile, last changed 2026-09-01, and the advisory database has moved on since. Runs 50691624345 and 50700335465 show the same result. Neither task 001 nor task 002 changed a dependency.

What `cargo audit` reported on run 50700335465:

| Crate | Version | Findings |
| --- | --- | --- |
| `wasmtime` | 47.0.3 | 48 advisories |
| `serde_json` | 1.0.151 | 3 advisories |
| `rustix` | 1.1.4 | 1, unsound (RUSTSEC-2026-0486), patched in 1.1.6 |
| `cap-primitives` | 3.4.5 | 1 advisory |
| `serde`, `serde_core`, `serde_derive` | 1.0.229 | yanked |
| `pin-project-lite` | 0.2.17 | yanked |

`wasmtime` is a workspace dependency (`Cargo.toml` line 53) used only as an optional feature of `crates/fuzz`, as a comparison engine. It has no patched 47.x release. RUSTSEC-2026-0638 names the fixed versions: `>=36.0.24, <37.0.0`, `>=48.0.11, <49.0.0`, `>=50.0.4, <51.0.0`, or `>=51.0.1`.

## Requirements

- Check upstream first. If `wasmi-labs/wasmi` `main` already carries a fix, take it (cherry-pick or the same version bumps) so this fork stays close to upstream.
- Otherwise update here: `cargo update` for the crates that have a compatible fixed release, and bump `wasmtime` to a patched release line, with whatever fuzz code changes that needs.
- Record, for `serde_json`, `rustix` and `cap-primitives`, whether each reaches a crate this fork ships (`wasmi` and its non-fuzz dependencies) or only dev, fuzz and CLI tooling.
- Do not silence advisories with ignore lists to get green. An ignore entry is allowed only for an advisory with no fixed release, with the reason written beside it.
- The public API, feature defaults and MSRV of the shipped crates do not change. If a required bump raises the MSRV, stop and record it.
- `Audit` and `Cargo Deny` pass on this task's pull request. The other jobs that pass today still pass.

## Checklist

- [x] Compare with upstream `main` and record whether a fix exists there.
- [x] Update the lockfile for the crates with compatible fixed releases.
- [x] Bump `wasmtime` to a patched line and fix the fuzz crate if it breaks.
- [x] Record which advisories reached shipped crates.
- [ ] Confirm `Audit` and `Cargo Deny` are green on the pull request.

## Session

- Created: 1816675e-d89b-491e-9b48-3afc49f6dea9 (2026-12-20)

## Notes

- Filed by Steven 2026-12-20 after asking why the updates had not been made.
- Dependabot is configured in `.github/dependabot.yml` but GitHub leaves it off on forks, and it is not enabled on this one. Turning it on is a repo setting, not part of this task.
- The `Coverage` job also fails: the codecov upload returns "Repository not found". That needs a separate decision (register the fork or drop the upload) and is out of scope here.
- `Cargo.lock` will differ from upstream after this, so later syncs from upstream `main` will conflict on that file.
- Until timewarp-ganda task 908 lands, a walk here fails at open-pr and the pull request is opened and merged by hand.
