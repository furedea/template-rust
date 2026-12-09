//! Template binary that prints a greeting.

fn main() {
    println!("{}", greeting("world"));
}

fn greeting(name: &str) -> String {
    format!("Hello, {name}!")
}

#[cfg(test)]
mod tests {
    use super::greeting;
    use proptest::prelude::proptest;

    #[test]
    fn greeting_of_world_is_hello_world() {
        assert_eq!(greeting("world"), "Hello, world!");
    }

    proptest! {
        #[test]
        fn greeting_keeps_the_name_between_salutation_and_mark(name in ".*") {
            let greeting = greeting(&name);
            let kept = greeting.strip_prefix("Hello, ").and_then(|rest| rest.strip_suffix('!'));
            assert_eq!(kept, Some(name.as_str()));
        }
    }
}
