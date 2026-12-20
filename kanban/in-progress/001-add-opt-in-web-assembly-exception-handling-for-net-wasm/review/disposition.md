# Disposition — task 001

**Outcome:** accepted-exceptions
**Rounds:** 2
**Final open count:** 0

M1–M3 are fixed. The general reviewer verified the fixes and the recorded validation at `57d3751ac9198b3396f82b63969f45ed98925a69`.

## Disposition notes

M4 is wontfix. The comment above `catch_peer` misstates when the function returns -1. The test explicitly asserts both normal return and propagation, so the comment does not affect coverage or behavior.
