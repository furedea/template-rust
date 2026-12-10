//! Stateful tests: they start the built binary, so they live in `tests/` instead of `src/`.
#![expect(
    clippy::disallowed_methods,
    reason = "a stateful test starts a process; unit tests in src/ stay pure"
)]

#[cfg(test)]
mod tests {
    use std::process::Command;

    #[test]
    fn binary_prints_the_greeting_for_the_world() {
        let output = Command::new(env!("CARGO_BIN_EXE_template-rust"))
            .output()
            .expect("the built binary starts");

        assert!(output.status.success());
        assert_eq!(output.stdout, b"Hello, world!\n");
    }
}
