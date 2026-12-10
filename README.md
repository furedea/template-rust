# Project Name

## Testing

- A test is pure unless it lives in `tests/`. Pure tests (unit tests in `src/`, including the `proptest`
    property tests) call no file, environment, process, or network API directly; clippy rejects such
    calls through `disallowed-methods` / `disallowed-types` in `clippy.toml`. It does not see I/O
    inside a dependency: `proptest` itself reads `PROPTEST_*` variables and `proptest-regressions/`. Move such a test to `tests/`
    and opt out there with `#![expect(clippy::disallowed_methods, reason = "...")]`, or extract the
    logic into a pure function. A module that owns I/O opts out the same way.
- `cargo test-pure` runs the pure tests only; pre-commit runs it. `cargo test` runs all tests, pure
    and stateful; CI runs it.
- Commit the `proptest-regressions/` files proptest writes for a failing case, so the case runs
    first in every later run.
- `cargo mutants` runs mutation testing with `.cargo/mutants.toml`. Survivors are listed in
    `mutants.out/missed.txt`.
- `cargo mutants --list` lists the mutants without building or testing them.
- To mutate only the lines a branch changed, run `git diff origin/main > "$TMPDIR/branch.diff"`,
    then `cargo mutants --in-diff "$TMPDIR/branch.diff"`.
