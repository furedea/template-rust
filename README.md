# Project Name

## Testing

- `cargo test` runs the unit tests, including the `proptest` property tests.
- Commit the `proptest-regressions/` files proptest writes for a failing case, so the case runs
    first in every later run.
- `cargo mutants` runs mutation testing with `.cargo/mutants.toml`. Survivors are listed in
    `mutants.out/missed.txt`.
- `cargo mutants --list` lists the mutants without building or testing them.
- To mutate only the lines a branch changed, run `git diff origin/main > "$TMPDIR/branch.diff"`,
    then `cargo mutants --in-diff "$TMPDIR/branch.diff"`.
