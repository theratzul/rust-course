//! Lesson 4: Traits, Generics & Custom Iterators
//! Aligned with Comprehensive Rust – Day 2 Afternoon & Day 3.

trait Logger {
    /// Logs a message at the given verbosity level (0 = critical, higher = noisier).
    fn log(&self, verbosity: u8, message: &str);
}

struct StdoutLogger;

impl Logger for StdoutLogger {
    fn log(&self, verbosity: u8, message: &str) {
        println!("[v{verbosity}] {message}");
    }
}

/// Generic decorator around any `Logger` that drops messages exceeding `max_verbosity`.
struct VerbosityFilter<L> {
    max_verbosity: u8,
    inner: L,
}

impl<L: Logger> Logger for VerbosityFilter<L> {
    fn log(&self, verbosity: u8, message: &str) {
        if verbosity <= self.max_verbosity {
            self.inner.log(verbosity, message);
        }
    }
}

/// Custom `Iterator` yielding powers of two up to a limit.
struct PowersOfTwo {
    current: u64,
    limit: u64,
}

impl PowersOfTwo {
    fn up_to(limit: u64) -> Self {
        Self { current: 1, limit }
    }
}

impl Iterator for PowersOfTwo {
    type Item = u64;

    fn next(&mut self) -> Option<Self::Item> {
        if self.current > self.limit {
            return None;
        }
        let value = self.current;
        self.current = self.current.saturating_mul(2);
        Some(value)
    }
}

fn main() {
    let logger = VerbosityFilter {
        max_verbosity: 3,
        inner: StdoutLogger,
    };
    logger.log(5, "FYI: filtered out debug trace");
    logger.log(2, "Important milestone reached");

    let powers: Vec<u64> = PowersOfTwo::up_to(256).collect();
    println!("Powers of two <= 256: {powers:?}");
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    struct VecLogger(RefCell<Vec<(u8, String)>>);

    impl Logger for VecLogger {
        fn log(&self, verbosity: u8, message: &str) {
            self.0.borrow_mut().push((verbosity, message.to_string()));
        }
    }

    #[test]
    fn test_verbosity_filter() {
        let sink = VecLogger(RefCell::new(Vec::new()));
        let filtered = VerbosityFilter {
            max_verbosity: 2,
            inner: sink,
        };
        filtered.log(1, "keep");
        filtered.log(3, "drop");
        filtered.log(2, "keep too");
        let recorded = filtered.inner.0.borrow();
        assert_eq!(recorded.len(), 2);
        assert_eq!(recorded[0], (1, "keep".to_string()));
        assert_eq!(recorded[1], (2, "keep too".to_string()));
    }

    #[test]
    fn test_powers_of_two_iterator() {
        let sum: u64 = PowersOfTwo::up_to(64).sum();
        assert_eq!(sum, 127);
    }
}

