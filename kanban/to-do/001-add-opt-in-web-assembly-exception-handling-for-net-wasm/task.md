# Add opt-in WebAssembly exception handling for NetWasm

## Description

Add an opt-in subset of standardized WebAssembly exception handling to the TimeWarpEngineering Wasmi fork. Kiini task 1616 owns integration and acceptance on its hosted product path. The NetWasm v0.17.1 command in Kiini currently fails during validation of its first core module, before import linking.

## Requirements

- Work on the fork's `timewarp` branch line, based on Wasmi v2.0.0 commit `2970aa871cc1001b57b267ccecdcd1e42306199e`. Keep the change additive and disabled by default. Preserve existing APIs (application programming interfaces), feature defaults, and behavior when disabled. Keep `main` available for upstream tracking.
- Support module-local exception tags and their typed payloads, `throw`, and `try_table` with a plain tagged catch. The pinned fixture has a local tag with one `i32` parameter. Preserve tag identity, payload values and order, correct unwinding across calls, nested handler selection, and uncaught exception behavior. Ordinary WebAssembly traps bypass exception catches.
- Reject malformed tag declarations, indices, catch labels and payload types at validation. Reject forms outside the implemented surface explicitly, with tests and a record of what is supported. Keep the same feature and validation behavior wherever Wasmi admits this surface through its normal entry points.
- Preserve fuel accounting and configured execution and resource limits during throw, catch and unwinding. Verify a freestanding build with default features disabled and with `validate`, `portable-dispatch`, and `stable` enabled. Keep `std` and `wat` disabled for that check.
- Exercise the actual NetWasm v0.17.1 fixture from `engine/fixtures/component-netwasm/component-netwasm.wasm` in Kiini, if feasible without editing Kiini. Record whether validation progresses and any successor diagnostic. Kiini task 1616 owns dependency pinning, host wiring, boot checks, and mission input updates.
- Report the fork commit, supported exception surface, conformance results, and freestanding build result to Kiini task 1616. This task authorizes work through the organization's fork workflow. Upstream contributions and a release require separate authorization.

## Checklist

- [ ] Verify the v2.0.0 baseline, reproduce the refusal, and record the precise exception surface required by the pinned fixture.
- [ ] Implement opt-in validation and execution for the supported exception constructs.
- [ ] Run conformance tests for typed payloads, tag identity, nested handlers, unwinding through calls, traps, invalid inputs, and disabled or unsupported forms.
- [ ] Verify fuel and limits, the freestanding build, and unchanged default behavior.
- [ ] Try the real fixture without Kiini changes where feasible, and hand off the tested fork revision and results to Kiini task 1616.

## Session

- Filed from TimeWarp.Kiini task 1616 on 2026-12-20.
