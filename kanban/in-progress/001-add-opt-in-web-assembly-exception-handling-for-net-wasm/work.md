## Session

- Filing and dispatch authorized by Steven on 2026-12-20 in the Kiini session.
- Implement oracle: implemented by implementer-claude (claude, vendor anthropic, model claude-opus-5-5, response model claude-opus-5-5), session 31cb53a2-658b-4ac8-9d37-5febfbb35614, max-turns 500, Done — 2026-12-20T15:06:28Z
- Review oracle: review by reviewer-codex (codex, vendor openai, model gpt-6.3-astra), session not reported, max-turns uncapped (no --max-turns flag; bound 80), artifacts verdict.json — 2026-12-20T15:08:47Z
- Implement oracle: implement-fix-2 by implementer-claude (claude, vendor anthropic, model claude-opus-5-5, response model claude-opus-5-5), session ab9f9f4d-acb0-41ff-8f6d-f372b9457feb, max-turns 500, Done — 2026-12-20T15:14:40Z


## Goal (implementer restatement)

- Goal: add an opt-in subset of standardized WebAssembly exception handling to the TimeWarpEngineering Wasmi fork so the NetWasm v0.17.1 fixture's first core module validates.
- Work on the fork's `timewarp` branch line, based on Wasmi v2.0.0 commit `2970aa871cc1001b57b267ccecdcd1e42306199e`; keep the change additive and disabled by default; preserve existing APIs, feature defaults, and behavior when disabled; keep `main` for upstream tracking.
- Support module-local exception tags and their typed payloads, `throw`, and `try_table` with a plain tagged catch.
- Preserve tag identity, payload values and order, correct unwinding across calls, nested handler selection, and uncaught exception behavior; ordinary WebAssembly traps bypass exception catches.
- Reject malformed tag declarations, indices, catch labels and payload types at validation.
- Reject forms outside the implemented surface explicitly, with tests and a record of what is supported.
- Keep the same feature and validation behavior wherever Wasmi admits this surface through its normal entry points.
- Preserve fuel accounting and configured execution and resource limits during throw, catch and unwinding.
- Verify a freestanding build with default features disabled and `validate`, `portable-dispatch`, `stable` enabled (`std` and `wat` disabled).
- Exercise the actual NetWasm v0.17.1 fixture (`engine/fixtures/component-netwasm/component-netwasm.wasm` in Kiini) without editing Kiini, if feasible; record whether validation progresses and any successor diagnostic.
- Report the fork commit, supported exception surface, conformance results, and freestanding build result to Kiini task 1616.

## Review

- Round 1: Blocked — open M1, M2, M3. Round 1 general review of `70123b5ac9a8d46715da37d91082c88888ce7254` required a fix pass. The goal matches the task. Static review found a live local that can lose its value across a catch and gaps in the same-module instance and lazy rejection tests. The reviewer inspected the recorded gates without rerunning them.
- Fix pass 1 (implement-fix-2), addresses M1, M2, M3:
  - M1 (bug, fixed): `PreservedAllLocalsIter::find_next_local` (`crates/wasmi/src/engine/translator/func/stack/operands.rs`) counted `skip` in local operands, not in operand positions, though its doc says it skips the top-most `skip` operands. A constant block parameter on top of a `local.get` therefore left that local unpreserved when a `block`, `loop`, `if` or `try_table` was entered. `skip` now counts operand positions. The fix is in the shared iterator, so `block`, `loop` and `if` get it too. Regression test `locals_below_constant_block_params_survive_a_catch` follows the reviewer's scenario (one and two constant parameters, a caught throw and the normal path). It runs in all three modes. Before the fix it failed (`left: 0, right: 42`).
  - M2 (fixed): new test `tags_are_distinct_across_instances_of_one_module` instantiates one compiled module twice. The second instance imports the first instance's `throw`. The second instance's handler for the same tag index does not catch it, and the error is `UncaughtException(0, [8])`. Each instance still catches its own throw. The `Box::leak` helper and the misleading same-module tail of `tags_are_distinct_across_instances` are removed.
  - M3 (fixed): `assert_rejected` now takes a `Level`. `Level::Module` cases must be rejected by `Module::new` in every mode. `Level::Body` cases export `f`. If `Module::new` accepts one in `CompilationMode::Lazy`, the helper instantiates it and calls `f`, and that first call must fail. The error from that call is the one checked. Any other acceptance fails the test. A temporary probe confirmed that, in Lazy mode, all 17 body-level cases reach the first call and are rejected there.
- Round 2: Done
## Notes

- Established `timewarp` from Wasmi v2.0.0 and configured it as the organization fork's default branch. The pinned tree has no inherited agent policy file. Steven approved the Ganda workflow on the organization fork and kept `main` for upstream tracking.
- Fixture surface (wasm-tools 1.258 print of core module 0, sha256 `4cd0c945…aa8`): one local tag `(tag (type 0) (param i32))`, 3 `throw 0`, 9 `try_table (catch 0 0)`. No `catch_ref`, `catch_all`, `catch_all_ref`, `throw_ref`, `exnref`, tag imports or exports. `wasm-tools validate --features=-exceptions` fails at offset 0x50c ("exceptions proposal not enabled"), which is the tag section.
- Baseline: the task branch descends from Wasmi v2.0.0 commit `2970aa871cc1001b57b267ccecdcd1e42306199e`; the only commits on top of it are kanban files.
- Refusal reproduced with the unchanged default `Config` (all three compilation modes): `exceptions proposal not enabled (at offset 0x380)` on the extracted core module 0 (sha256 `e1a7850f…b7910`). Offset 0x380 in the core module is the tag section; 0x50c is the same section seen from the component.
- The repo has no `./bin/dev` (it is a Rust workspace). The gates use the cargo commands CI uses.
- Kiini was not edited. The fixture was read from the Kiini checkout and core module 0 was extracted with `wasm-tools` into a scratch directory outside the repo.

## Results

### Review disposition

Round 2 general review (effort 2, turn cap 120, harness uncapped) of `57d3751ac9198b3396f82b63969f45ed98925a69` closes M1–M3. Across two rounds, one bug and two suggestions are fixed, one nit is wontfix and zero findings remain open. Disposition is `accepted-exceptions`. M4 concerns a test comment only. The assertions distinguish normal return from an uncaught exception. The goal matches the task. The reviewer checked the recorded fix-pass gates without rerunning them.

See `review/review-framework.md`, `review/round-2/merged.md`, `review/round-2/verdict.json` and `review/disposition.md`.

### Implementation

Adds an opt-in subset of WebAssembly exception handling to Wasmi, off by default. `Config::wasm_exceptions(true)` turns it on. Module-defined tags with typed payloads, `throw`, and `try_table` with plain `catch` clauses validate, compile in every compilation mode, and execute. A `try_table` compiles to a branch over one landing pad per `catch`. The pads reuse the ordinary `br` translation, so a catch to a `block`, `loop` or function label behaves like a branch carrying the payload. Each function's handler ranges go into an engine-level registry keyed by the function's op buffer. `throw` copies its payload and unwinds the call stack frame by frame. A handler matches only when its tag index matches and the frame belongs to the throwing instance, so tags of different instances stay distinct. When no frame catches, the call returns the new `ErrorKind::UncaughtException` error with the tag index and payload. Traps, host errors and out-of-fuel bypass catches, and exceptions do not cross host functions. `try_table` is charged fuel like `block` and `throw` like `call`, so `OperatorCost` keeps its fields. The recursion limit still applies. Every other exception form is rejected with an explicit error at `Module::new` and `Module::validate`. This includes `catch_ref`, `catch_all`, `catch_all_ref`, `throw_ref`, `exnref` anywhere, tag imports and exports, and the legacy `try`/`catch`/`rethrow`/`delegate` instructions. With the default config nothing changes: these modules fail as before with "exceptions proposal not enabled". The real NetWasm v0.17.1 core module now passes validation and full eager compilation. The next failure is import linking, which Kiini owns. The change also fixes a translator bug that predates it. On entering a `block`, `loop`, `if` or `try_table`, the translator could skip preserving a local that sat below a constant block parameter.

Supported surface (also in the `Config::wasm_exceptions` docs):

- Supported: module-defined tags (`(tag (param ...))`, no results), payloads of any value type Wasmi supports (`i32`, `i64`, `f32`, `f64`, `funcref`, `externref`, `v128` with `simd`), `throw <tag>`, `try_table` with any number of `(catch <tag> <label>)` clauses targeting `block`, `loop`, `if` or the function label.
- Semantics: the innermost enclosing `try_table` whose clause tag matches wins, and its clauses are tried in clause order. Unwinding crosses Wasm frames, tail calls included, but never host frames. An uncaught exception ends the call with `ErrorKind::UncaughtException` (`tag_index()`, `payload()` raw cells), and the store stays usable afterwards.
- Rejected (`TranslationError::UnsupportedExceptionForm` / unsupported value type): `catch_ref`, `catch_all`, `catch_all_ref`, `throw_ref`, `exnref` in any type position, tag imports and tag exports. The legacy exception instructions are rejected the same way, or by the validator.
- Disabled (default): every exception construct fails with "exceptions proposal not enabled", as before.
- Not changed: public API, apart from the new `Config::wasm_exceptions`, `ErrorKind::UncaughtException`, `ErrorKind::as_uncaught_exception` and `errors::UncaughtExceptionError`; feature defaults; `OperatorCost` fields.

Conformance (`crates/wasmi/tests/integration/exceptions.rs`, every test runs in the `Eager`, `LazyTranslation` and `Lazy` modes): typed payloads keep values and order (`i32 i64 f32 f64`, plus `v128` with `simd`), and reference payloads keep identity. Tags are distinct within a module, across modules, and across two instances of one compiled module. A local below constant block parameters keeps its value across a catch. Nested handlers select the innermost match, and the first matching clause wins. The tests also cover unwinding through deep recursion, tail calls, and catches to `return` and `loop` labels, and frame state surviving a catch. Traps and host errors bypass catches, and exceptions do not cross host functions. Fuel is charged, and out-of-fuel (including resumable) still traps. The recursion limit applies while unwinding and the frames are released afterwards. Malformed tags, indices, labels and payload types are rejected, unsupported and legacy forms are rejected, exceptions are disabled by default, and other behavior with the opt-in is unchanged. Unchecked modules reject unsupported forms. `CompilationMode::Lazy` validates function bodies on first call, as it does for any invalid body. For body-level cases the tests therefore call the exported function and require that first call to fail. Module-level cases must be rejected by `Module::new` in every mode.

Freestanding build: `cargo build -p wasmi --lib --target x86_64-unknown-none --no-default-features --features validate,portable-dispatch,stable` succeeds with no warnings, and so do the same build on the host target, the variant without `validate`, and the variant with `simd`.

Real fixture (Kiini `engine/fixtures/component-netwasm/component-netwasm.wasm`, component sha256 `4cd0c945a2600603cd70f784e580645adb3d89919bb5103b02079831bded9aa8`, core module 0). A scratch binary outside the repo built against this tree gave these results:

- Exceptions off (default): `exceptions proposal not enabled (at offset 0x380)`, unchanged.
- Exceptions on with Kiini's feature set (`validate,portable-dispatch,stable`, no `simd`): validation moves past the tag section and the exception code. It then fails with `unexpected SIMD opcode: 0xfd (at offset 0x1d97)`: the module uses SIMD, which needs Wasmi's `simd` feature.
- Exceptions on with `validate,portable-dispatch,stable,simd` (and with default features + `simd`): `Module::validate` is `Ok`. `Module::new` is `Ok` in all three modes, Eager included, so every function body translates. That gives 14 imports and 4 exports (`cm32p2_memory`, `cm32p2_realloc`, `cm32p2_initialize`, `cm32p2|wasi:cli/run@0.3|run`).
- Successor diagnostic (empty linker): `cannot find definition for import (cm32p2|wasi:cli/environment@0.3,get-environment)`. This is import linking, which Kiini task 1616 owns.

Handoff to Kiini task 1616:

- Fork commit: `ff232c3f` (`feat(wasmi): add opt-in Wasm exception handling subset`) on branch `task/001-add-opt-in-web-assembly-exception-handling-for-net` of TimeWarpEngineering/wasmi. It reaches the fork's `timewarp` branch when this task's pull request merges; pin the merge commit then.
- To enable: `Config::wasm_exceptions(true)`, and add Wasmi's `simd` feature to the freestanding set. The fixture needs SIMD, and `simd` builds for `x86_64-unknown-none`.
- Supported surface, conformance results and freestanding build result: as listed above.

### How to validate

Smoke: `cargo test -p wasmi --test mod exceptions`

Expect: 18 tests pass (19 with `--features simd`), each covering all three compilation modes.

Gates run on the committed tree (product commit `ff232c3f`) (no `./bin/dev` in this repo; cargo equivalents):

- Build: `cargo build --workspace` passed with no warnings.
- `crates/wasmi/tests/integration/exceptions.rs`: `cargo test -p wasmi --test mod exceptions`: 16 passed. With `--features simd`: 17 passed. `--release`: 16 passed. `--release --features portable-dispatch`: 16 passed. `--features indirect-dispatch`: 16 passed.
- `crates/wasmi/src/engine/exception.rs` unit test: `cargo test -p wasmi --lib exception`: 1 passed.
- Freestanding: `cargo build -p wasmi --lib --target x86_64-unknown-none --no-default-features --features validate,portable-dispatch,stable` passed. The variants without `validate` and with `simd` passed too.
- Clippy, the CI matrix: `cargo clippy --workspace --locked [""|--all-features|--no-default-features|--no-default-features --features indirect-dispatch|--no-default-features --features portable-dispatch,indirect-dispatch] -- -D warnings` was clean. `cargo clippy -p wasmi -p wasmi_ir --lib --tests --features simd -- -D warnings` was clean. The workspace `--all-targets` clippy cannot build here: the spec testsuite submodule and the bench inputs are not checked out, so CI runs it.
- Formatting: `cargo +nightly fmt --all -- --check` was clean. The repo's `rustfmt.toml` needs nightly; stable rustfmt rewrites import layout.
- Docs: `RUSTDOCFLAGS="-D warnings" cargo doc -p wasmi --no-deps` was clean.
- cfg policy: `cargo wasmi-cfg-policy -p wasmi` (default, `--no-default-features`, `--all-features`) holds.
- Audit: `ganda repo audit --fix` passed with 38 checks and 1 warning (`ci-code-coverage`: the Cargo CI has no .NET coverage run), committed as `e0cee3c0`.
  - The first run scaffolded the TimeWarp repo baseline: `.editorconfig`, `.envrc`, `.vscode/tasks.json`, `.gitignore` entries, `BannedSymbols.txt`, `Directory.Build.props`, `Directory.Packages.props`, `msbuild/`, `source/`, `tests/`, `documentation/`, `skills/`, `tools/dev-cli/`, `wasmi.slnx`, `glossary.md`, `assets/wasmi-avatar.svg`, `.github/workflows/workflow.yml`, and the suppression baseline. That scaffold is committed. `./bin/dev build` passes on it (empty solution), and the Cargo build is unaffected.
  - It left 3 failures. `kebab-path-names` (70 upstream paths, Rust module files among them) and `workflow-pwsh-shell` (the upstream bash CI workflows) are turned off under `[ganda.audit]` in `.editorconfig`, with reasons and this task id, following the Roslynk upstream-fork precedent. `source-file-line-cap` was failing on the upstream `CHANGELOG.md` (2450 lines), which is now recorded in `.tools/timewarp/ganda/audit/line-cap-baseline.json`.
  - With those two checks off, two of their first-run fixes were undone because they broke the Rust repo. One renamed `README.md` to `readme.md`, but the root `Cargo.toml` names `README.md`. The other set `shell: pwsh` defaults on the four upstream workflows, whose steps are bash (`$GITHUB_PATH`, `[ ]` tests, `$FEATURES`). The rerun of `--fix` did not reapply either.
- The full `cargo test` suite was not run here; CI runs it.

Fix pass 1 gates, run on the tree committed with M1–M3 (cargo equivalents, as above):

- Build: `cargo build --workspace` passed with no warnings.
- `crates/wasmi/tests/integration/exceptions.rs`: `cargo test -p wasmi --test mod exceptions::`: 18 passed. With `--features simd`: 19 passed. `--release --features portable-dispatch`: 18 passed.
- Translator coverage for the `PreservedAllLocalsIter` change: `cargo test -p wasmi --test mod` (whole wasmi integration target): 79 passed. `cargo test -p wasmi --lib`: 57 passed. The wast spec and wasmi suites (`crates/wast/tests/spec`, `crates/wast/tests/wasmi`) are submodules that are not checked out here, so CI runs them.
- Clippy: `cargo clippy --workspace --locked -- -D warnings`, `cargo clippy --workspace --locked --no-default-features -- -D warnings` and `cargo clippy -p wasmi -p wasmi_ir --lib --tests --features simd -- -D warnings` were clean.
- Formatting: `cargo +nightly fmt --all -- --check` was clean.
- Freestanding: `cargo build -p wasmi --lib --target x86_64-unknown-none --no-default-features --features validate,portable-dispatch,stable` passed.
- Audit: `ganda repo audit --fix` passed with 40 checks and 1 warning (`ci-code-coverage`). `--fix` changed nothing.

## Checklist additions

- None.

## Refactor proposal

- `LazyFuncTranslator` and `Module::validate` repeat the exception-surface checks that `FuncTranslator` makes inline (block types, `select`, `ref.null`, `try_table`, `throw_ref`, legacy ops). This is needed because Lazy validation and the validation-only path never run `FuncTranslator`. A shared operator visitor that only checks the unsupported surface would remove the triplication. It is a follow-up, not needed for this task.
- `OperatorCost` could get dedicated `throw` and `try_table` costs in a future breaking release; today they reuse `call` and `block`.

## Spec corrections

- None.

## Parked

2026-12-20 at ci: Refusing --into 'timewarp': origin-home stays a human-merge Gate (cockpit /tw-merge). Use ganda pr merge without --into.

No failing command output.
