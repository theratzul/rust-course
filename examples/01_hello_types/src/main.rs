//! Lesson 1: Types, Variables, Control Flow & the Collatz Sequence
//! Aligned with Comprehensive Rust – Day 1 Morning.

/// Computes the length of the Collatz sequence starting at `n` until reaching `1`.
fn collatz_length(mut n: u32) -> u32 {
    let mut len = 1;
    while n > 1 {
        n = if n.is_multiple_of(2) {
            n / 2
        } else {
            3 * n + 1
        };
        len += 1;
    }
    len
}

/// Computes the nth Fibonacci number iteratively using checked arithmetic.
fn fibonacci(n: u32) -> Option<u64> {
    let (mut a, mut b) = (0_u64, 1_u64);
    for _ in 0..n {
        let next = a.checked_add(b)?;
        a = b;
        b = next;
    }
    Some(a)
}

fn main() {
    let greeting = "Welcome to Comprehensive Rust!";
    println!("{greeting}");

    for start in [1, 3, 11, 27] {
        println!("Collatz length({start}) = {}", collatz_length(start));
    }

    let fib10 = fibonacci(10).expect("fib(10) fits in u64");
    println!("fibonacci(10) = {fib10}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_collatz_known_lengths() {
        assert_eq!(collatz_length(1), 1);
        assert_eq!(collatz_length(3), 8);
        assert_eq!(collatz_length(11), 15);
    }

    #[test]
    fn test_fibonacci_sequence() {
        let values: Vec<u64> = (0..8).filter_map(fibonacci).collect();
        assert_eq!(values, vec![0, 1, 1, 2, 3, 5, 8, 13]);
    }
}
