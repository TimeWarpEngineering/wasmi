# Review round 2 — general

Written by the host from review/round-2/verdict.json.

- Scope reviewed: 70123b5ac9a8d46715da37d91082c88888ce7254..57d3751ac9198b3396f82b63969f45ed98925a69
- Round: 2
- Axis: general
- Reviewer: reviewer-codex (gpt-6.3-astra)
- Answer: Done

## Findings


### M1 — Severity: bug — Status: fixed

- Location: crates/wasmi/src/engine/translator/func/stack/operands.rs:925

The preservation iterator now counts skipped operand positions correctly. Regression tests cover one and two constant parameters, caught throws and normal execution across all compilation modes.

### M2 — Severity: suggestion — Status: fixed

- Location: crates/wasmi/tests/integration/exceptions.rs:507

The new test instantiates one compiled module twice and verifies that a throw from the first instance escapes the second instance's handler. Both instances also catch their own tags. The leaking helper was removed.

### M3 — Severity: suggestion — Status: fixed

- Location: crates/wasmi/tests/integration/exceptions.rs:104

The rejection helper distinguishes module-level failures from invalid function bodies. Module-level failures require immediate rejection, and deferred Lazy bodies are invoked to verify rejection during first compilation.

### M4 — Severity: nit — Status: wontfix

- Location: crates/wasmi/tests/integration/exceptions.rs:517

The comment says catch_peer returns -1 when an exception escapes. It returns -1 when the peer returns normally. Reword the comment when next editing this test. Accepted because the assertions correctly distinguish normal return from uncaught propagation, and the comment has no effect on behavior or coverage.

## Reviewer notes

Reviewed the fix delta against the original task, the matching implementer restatement, and all three prior findings. Verified operand accounting, cross-instance tag isolation, and rejection behavior across compilation modes. The recorded fix-pass results cover 79 integration tests, 57 library tests, 18 exception tests and 19 with SIMD, alongside the required freestanding build and other gates. The unavailable WAST submodules remain covered by CI according to the record. No open correctness or coverage findings remain. Disposition is accepted-exceptions for M4.
