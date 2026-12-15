//! staging-lib, staging's test publisher: a small library released
//! through timber, for the follow suites' test drives. The publisher test
//! drive holds it; staging-app, the test follower, pins it on stable. What
//! it does matters to no suite: a suite reads which version a follower
//! pins, never what the library answers, so a fix merged here only has to
//! change a file under src/ for timber to publish a version.

/// The greeting staging-lib gives `name`. An empty name is left out,
/// with its commas: `greeting("")` is `"Hello from staging-lib."`.
///
/// ```
/// assert_eq!(staging_lib::greeting("staging-app"), "Hello, staging-app, from staging-lib.");
/// ```
pub fn greeting(name: &str) -> String {
    if name.is_empty() {
        return "Hello from staging-lib.".to_string();
    }
    format!("Hello, {name}, from staging-lib.")
}

#[cfg(test)]
mod tests {
    use super::greeting;

    #[test]
    fn greets_by_name() {
        assert_eq!(greeting("suite"), "Hello, suite, from staging-lib.");
    }

    #[test]
    fn greets_an_empty_name() {
        assert_eq!(greeting(""), "Hello from staging-lib.");
    }
}
