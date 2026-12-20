# Review round 1 — merged

Written by the host from review/round-1/verdict.json.

- Scope reviewed: 2970aa871cc1001b57b267ccecdcd1e42306199e..70123b5ac9a8d46715da37d91082c88888ce7254
- Round: 1
- Axis: merged
- Reviewer: reviewer-codex (gpt-6.3-astra)
- Answer: Blocked
- Sources: general

## Counts

| Severity | open | fixed | wontfix |
|----------|------|-------|---------|
| bug | 1 | 0 | 0 |
| suggestion | 2 | 0 | 0 |
| nit | 0 | 0 | 0 |

## Issues


### M1 — Severity: bug — Status: open

- Axis: general
- Location: crates/wasmi/src/engine/translator/func/visit.rs:327

Typed try_table entry passes the parameter count to preserve_all_locals, but PreservedAllLocalsIter::find_next_local in stack/operands.rs decrements skip only for local operands. A constant parameter can therefore leave a live outer local unpreserved. For example, put local.get 0 and i32.const 1 before an enclosing block and nested try_table that both take an i32 parameter. Drop the parameter, call a function that throws a zero-payload tag caught by the enclosing block, then translate local.set 0 on the normal path. The catch bypasses the spill emitted for local.set and the function can return a stale temporary instead of its original argument. Count skipped operand positions correctly or preserve all live locals before entering the try_table. Add a regression test across compilation modes.

### M2 — Severity: suggestion — Status: open

- Axis: general
- Location: crates/wasmi/tests/integration/exceptions.rs:467

The test claims to verify tag identity between two instances of the same module, but catcher_module builds a different module and the second instance only catches its own throw. An implementation that keyed tags by compiled module instead of instance would pass. Instantiate one compiled module twice and route a throw from one instance into a handler in the other, asserting that it escapes. Remove the unnecessary Box::leak helper.

### M3 — Severity: suggestion — Status: open

- Axis: general
- Location: crates/wasmi/tests/integration/exceptions.rs:90

assert_rejected accepts any successful Module::new in Lazy mode and returns the separate Module::validate error without exercising deferred compilation. This leaves unsupported forms and malformed exception bodies unverified on the lazy execution path, and also permits accidental acceptance of module-level invalid inputs. Separate module-level rejection cases from deferred body cases, require immediate rejection for module-level failures, and invoke exported invalid functions in Lazy mode to verify rejection on first compilation.

## Reviewer summary

Round 1 found one correctness bug and two conformance test gaps. The implementer’s goal matches the original task. Reviewed the recorded Cargo build, exception tests, freestanding builds, audit, and NetWasm fixture results without rerunning gates. Recorded the review disposition in work.md and left it unstaged.

## Reviewer detail

fix pass needed for open findings M1 M2 M3
