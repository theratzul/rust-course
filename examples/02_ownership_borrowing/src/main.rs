//! Lesson 2: Ownership, Borrowing, Slices & Geometry Magnitude
//! Aligned with Comprehensive Rust – Day 1 Afternoon & Day 2.

/// Computes the Euclidean magnitude of a 3D vector borrowed via shared slice `&[f64; 3]`.
fn magnitude(v: &[f64; 3]) -> f64 {
    let sum_sq: f64 = v.iter().map(|coord| coord * coord).sum();
    sum_sq.sqrt()
}

/// Normalizes a 3D vector in place via an exclusive mutable reference `&mut [f64; 3]`.
fn normalize(v: &mut [f64; 3]) {
    let mag = magnitude(v);
    if mag > 0.0 {
        for coord in v.iter_mut() {
            *coord /= mag;
        }
    }
}

/// Demonstrates move semantics vs borrowing on `String` and `&str`.
fn summarize_word_count(text: &str) -> (usize, usize) {
    let words = text.split_whitespace().count();
    let chars = text.chars().count();
    (words, chars)
}

fn main() {
    let unit_probe = [0.0, 1.0, 0.0];
    println!("Magnitude of a unit vector: {}", magnitude(&unit_probe));

    let mut vector = [1.0, 2.0, 2.0];
    println!("Magnitude of {vector:?}: {}", magnitude(&vector));
    normalize(&mut vector);
    println!(
        "After normalize: {vector:?}, magnitude = {:.6}",
        magnitude(&vector)
    );

    // Ownership stays with `owned_notes` because we pass an immutable `&str` slice.
    let owned_notes = String::from("Ownership borrowing and slices in Rust");
    let (words, chars) = summarize_word_count(&owned_notes);
    println!("'{owned_notes}' -> {words} words, {chars} chars");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_magnitude_and_normalize() {
        let mut v = [3.0, 4.0, 0.0];
        assert!((magnitude(&v) - 5.0).abs() < 1e-12);
        normalize(&mut v);
        assert!((magnitude(&v) - 1.0).abs() < 1e-12);
        assert!((v[0] - 0.6).abs() < 1e-12);
        assert!((v[1] - 0.8).abs() < 1e-12);
    }

    #[test]
    fn test_zero_vector_safe() {
        let mut zero = [0.0, 0.0, 0.0];
        normalize(&mut zero);
        assert_eq!(zero, [0.0, 0.0, 0.0]);
    }
}
