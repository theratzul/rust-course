//! Lesson 5: Concurrency (`thread::scope`, `mpsc`, `Arc<Mutex<T>>`) & Custom Errors
//! Aligned with Comprehensive Rust – Day 4.

use std::fmt;
use std::sync::{mpsc, Arc, Mutex};
use std::thread;

#[derive(Debug, PartialEq, Eq)]
enum ParseTaskError {
    EmptyInput,
    InvalidNumber(String),
}

impl fmt::Display for ParseTaskError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseTaskError::EmptyInput => write!(f, "input cannot be empty"),
            ParseTaskError::InvalidNumber(s) => write!(f, "invalid integer: '{s}'"),
        }
    }
}

impl std::error::Error for ParseTaskError {}

fn parse_and_square(raw: &str) -> Result<u64, ParseTaskError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(ParseTaskError::EmptyInput);
    }
    let val: u64 = trimmed
        .parse()
        .map_err(|_| ParseTaskError::InvalidNumber(trimmed.to_string()))?;
    Ok(val * val)
}

fn parallel_sum_of_squares(inputs: &[&str]) -> Result<u64, ParseTaskError> {
    let shared_total = Arc::new(Mutex::new(0_u64));
    let (tx, rx) = mpsc::channel();

    thread::scope(|s| {
        for &item in inputs {
            let tx = tx.clone();
            let shared_total = Arc::clone(&shared_total);
            s.spawn(move || {
                let res = parse_and_square(item);
                if let Ok(sq) = res {
                    let mut guard = shared_total.lock().expect("mutex not poisoned");
                    *guard += sq;
                }
                tx.send(res).expect("receiver alive");
            });
        }
    });
    drop(tx);

    let mut channel_sum = 0_u64;
    for res in rx {
        channel_sum += res?;
    }

    let mutex_sum = *shared_total.lock().expect("mutex not poisoned");
    assert_eq!(channel_sum, mutex_sum);
    Ok(channel_sum)
}

fn main() {
    let items = ["2", "4", "6", "8"];
    match parallel_sum_of_squares(&items) {
        Ok(total) => println!("Parallel sum of squares for {items:?} = {total}"),
        Err(err) => eprintln!("Error: {err}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parallel_sum_ok() {
        assert_eq!(parallel_sum_of_squares(&["1", "2", "3", "4"]), Ok(30));
    }

    #[test]
    fn test_parallel_sum_error() {
        assert_eq!(
            parallel_sum_of_squares(&["3", "oops", "5"]),
            Err(ParseTaskError::InvalidNumber("oops".to_string()))
        );
        assert_eq!(parse_and_square("   "), Err(ParseTaskError::EmptyInput));
    }
}

