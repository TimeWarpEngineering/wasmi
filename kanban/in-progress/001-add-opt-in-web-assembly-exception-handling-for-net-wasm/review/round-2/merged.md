# Review round 2 — merged

Written by the host from review/round-2/verdict.json.

- Scope reviewed: 70123b5ac9a8d46715da37d91082c88888ce7254..57d3751ac9198b3396f82b63969f45ed98925a69
- Round: 2
- Axis: merged
- Reviewer: reviewer-codex (gpt-6.3-astra)
- Answer: Done
- Sources: general

## Counts

| Severity | open | fixed | wontfix |
|----------|------|-------|---------|
| bug | 0 | 1 | 0 |
| suggestion | 0 | 2 | 0 |
| nit | 0 | 0 | 1 |

## Issues


### M1 — Severity: bug — Status: fixed

- Axis: general
- Location: crates/wasmi/src/engine/translator/func/stack/operands.rs:925

The preservation iterator now counts skipped operand positions correctly. Regression tests cover one and two constant parameters, caught throws and normal execution across all compilation modes.

### M2 — Severity: suggestion — Status: fixed

- Axis: general
- Location: crates/wasmi/tests/integration/exceptions.rs:507

The new test instantiates one compiled module twice and verifies that a throw from the first instance escapes the second instance's handler. Both instances also catch their own tags. The leaking helper was removed.

### M3 — Severity: suggestion — Status: fixed

- Axis: general
- Location: crates/wasmi/tests/integration/exceptions.rs:104

The rejection helper distinguishes module-level failures from invalid function bodies. Module-level failures require immediate rejection, and deferred Lazy bodies are invoked to verify rejection during first compilation.

### M4 — Severity: nit — Status: wontfix

- Axis: general
- Location: crates/wasmi/tests/integration/exceptions.rs:517

The comment says catch_peer returns -1 when an exception escapes. It returns -1 when the peer returns normally. Reword the comment when next editing this test. Accepted because the assertions correctly distinguish normal return from uncaught propagation, and the comment has no effect on behavior or coverage.

## Reviewer summary

Round 2 verified that M1–M3 are fixed. The translator preserves locals below constant parameters, and the new tests cover same-module instance identity and deferred validation. Reviewed the recorded build, tests, freestanding build, lint, formatting and audit results without rerunning gates. One comment-only nit was accepted. Recorded the disposition in the kitchen and left the changes unstaged.
