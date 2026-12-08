# Comprehensive Rust — Local Training Workspace

Local training environment for studying Google's **Comprehensive Rust** book ([comprehensive-rust.pdf](./comprehensive-rust.pdf)).

## About This Workspace

This Cargo workspace (`resolver = "2"`) provides a self-contained, zero-dependency practice setup so you can follow along with the course offline—reading the book, running runnable examples, executing unit tests, and linting your code with `clippy` and `rustfmt`.

- **Course Book:** [comprehensive-rust.pdf](./comprehensive-rust.pdf) (downloaded from `https://google.github.io/comprehensive-rust/comprehensive-rust.pdf`)
- **Workspace Root:** `/mnt/storage/rust-course` ([Cargo.toml](./Cargo.toml))
- **Starter Crates:** 5 standalone binary crates under [examples/](./examples) covering fundamentals through ownership, pattern matching, traits/iterators, and scoped concurrency, each paired with unit tests (`#[cfg(test)]`).

## Portable Toolchain (Self-Contained on Disk)

This repository uses a portable, relocatable Rust `1.100.1` (`stable-x86_64-unknown-linux-gnu`) toolchain in `./toolchain` so it works without relying on `$HOME/.cargo` or `$HOME/.rustup`. Because `toolchain/lib/libLLVM.so.23.1-rust-1.100.1-stable` (~199 MB) and `toolchain/lib/librustc_driver-4f6ebaf8368ebbbd.so` (~157 MB) exceed GitHub's 100 MB file limit, `toolchain/` is excluded in [.gitignore](./.gitignore) and restored via [setup-toolchain.sh](./setup-toolchain.sh).

- [setup-toolchain.sh](./setup-toolchain.sh) — Populates `./toolchain` (from a matching local `rustup` install or the official `rust-1.100.1` standalone archive, omitting `share/doc` ~929 MB by default) and creates the `./bin` and `./lib` symlinks.
- `toolchain/` *(gitignored locally)* — Self-contained sysroot (`bin/`, `lib/`, `libexec/`, `etc/`, `share/man`, `share/zsh`), including `libLLVM`, `librustc_driver`, `rustlib` standard library rlibs/so, and `rust-lld` / `gcc-ld`. *(HTML `share/doc` ~929 MB is omitted by default; pass `--with-docs` to `setup-toolchain.sh` if needed, or run `rustup doc --std` if `rustup` is installed on the host.)*
- [bin/](./bin) — Relative symlinks to `../toolchain/bin/*`:
  - `rustc` (`1.100.1`) — Rust compiler
  - `cargo` (`1.100.1`) — Package manager & build/test runner
  - `rustdoc` — Documentation generator
  - `cargo-clippy` / `clippy-driver` — Linter for idiomatic Rust (`cargo clippy --all-targets`)
  - `cargo-fmt` / `rustfmt` — Code formatter (`cargo fmt`)
  - `rust-analyzer` (`1.100.1`) — Language Server Protocol (LSP) for IDE support
  - `rust-gdb`, `rust-gdbgui`, `rust-lldb` — Debugger wrappers
- [lib](./lib) — Relative symlink to `toolchain/lib` so shared library lookup (`$ORIGIN/../lib`) resolves from both `bin/` and `toolchain/bin/`.
- [.cargo/config.toml](./.cargo/config.toml) — Points Cargo at `bin/rustc` and `bin/rustdoc` relative to the workspace root so `./bin/cargo test` and `./bin/cargo run` work even when `bin/` is not in `PATH`.
- [env.sh](./env.sh) — Portable shell helper that adds `<repo>/bin` to `PATH` (recommended for `cargo clippy`, `cargo fmt`, and `rust-analyzer`).

On a fresh clone (when `./toolchain` is not yet populated), run:

```bash
./setup-toolchain.sh
```

Then load the portable toolchain into your current shell (`sh`, `bash`, or `zsh`) with:

```bash
. ./env.sh
```

Or invoke `./bin/cargo build`, `./bin/cargo run`, `./bin/cargo test`, `./bin/rustc`, etc. directly without modifying your shell environment.

## Workspace Structure & Lesson Descriptions

### 1. [examples/01_hello_types](./examples/01_hello_types/src/main.rs) (`ex01_hello_types`)
- **Focus:** Day 1 — Primitive integer types, control flow (`while`, `if` expressions), array iteration, and overflow-safe checked arithmetic.
- **What's inside:**
  - `collatz_length(mut n: u32) -> u32`: computes the Collatz stopping distance using `is_multiple_of(2)`.
  - `fibonacci(n: u32) -> Option<u64>`: iterative Fibonacci with `checked_add` and `?` propagation.
  - Unit tests: `test_collatz_known_lengths`, `test_fibonacci_sequence`.

### 2. [examples/02_ownership_borrowing](./examples/02_ownership_borrowing/src/main.rs) (`ex02_ownership_borrowing`)
- **Focus:** Day 1–2 — Ownership, move semantics vs borrowing, shared (`&T`) and exclusive mutable (`&mut T`) references, and string slices (`&str`).
- **What's inside:**
  - `magnitude(v: &[f64; 3]) -> f64`: calculates Euclidean vector length via a shared borrow.
  - `normalize(v: &mut [f64; 3])`: normalizes a 3D vector in place via `&mut`, safely guarding against zero vectors.
  - `summarize_word_count(text: &str) -> (usize, usize)`: counts words and Unicode scalar chars without taking ownership of a `String`.
  - Unit tests: `test_magnitude_and_normalize`, `test_zero_vector_safe`.

### 3. [examples/03_pattern_matching_enums](./examples/03_pattern_matching_enums/src/main.rs) (`ex03_pattern_matching_enums`)
- **Focus:** Day 2 — Algebraic data types (`enum`), recursive heap boxing (`Box<Expression>`), exhaustive `match`, and `Result<T, String>` error propagation.
- **What's inside:**
  - `Operation` (`Add`, `Sub`, `Mul`, `Div`) and recursive `Expression` AST (`Op` / `Value`).
  - `eval(expr: &Expression) -> Result<i64, String>`: evaluates nested expressions and returns `Err("division by zero")` cleanly.
  - Unit tests: `test_eval_arithmetic`, `test_eval_division_by_zero`.

### 4. [examples/04_traits_generics_iterators](./examples/04_traits_generics_iterators/src/main.rs) (`ex04_traits_generics_iterators`)
- **Focus:** Day 2–3 — Defining and implementing traits, generic wrapper types with trait bounds, and implementing `std::iter::Iterator`.
- **What's inside:**
  - `Logger` trait, `StdoutLogger`, and generic `VerbosityFilter<L: Logger>` decorator.
  - `PowersOfTwo` custom `Iterator` yielding powers of two up to a limit using `saturating_mul`.
  - Unit tests: `test_verbosity_filter` (using `RefCell<Vec<_>>` mock sink), `test_powers_of_two_iterator`.

### 5. [examples/05_concurrency_error_handling](./examples/05_concurrency_error_handling/src/main.rs) (`ex05_concurrency_error_handling`)
- **Focus:** Day 4 — Safe concurrency (`std::thread::scope`, `mpsc::channel`, `Arc<Mutex<T>>`) and custom error types (`fmt::Display` + `std::error::Error`).
- **What's inside:**
  - `ParseTaskError` (`EmptyInput`, `InvalidNumber(String)`) and `parse_and_square(&str)`.
  - `parallel_sum_of_squares(&[&str])`: fans out parsing/squaring across scoped threads, aggregates via both `Arc<Mutex<u64>>` and an `mpsc` channel, and asserts agreement.
  - Unit tests: `test_parallel_sum_ok`, `test_parallel_sum_error`.

## Quick Commands

Run from `/mnt/storage/rust-course` (either load the portable toolchain with `. ./env.sh` or prefix commands with `./bin/`):

```bash
# Add the portable toolchain bin/ directory to PATH for this shell
. ./env.sh

# Run a specific training example
cargo run -p ex01_hello_types
cargo run -p ex02_ownership_borrowing
cargo run -p ex03_pattern_matching_enums
cargo run -p ex04_traits_generics_iterators
cargo run -p ex05_concurrency_error_handling

# Run all 10 unit tests across the workspace
cargo test

# Lint and format check across all examples
cargo clippy --all-targets -- -D warnings
cargo fmt --check

# Or invoke directly without modifying PATH
./bin/cargo test
```

## Adding Your Own Exercises

To create a new exercise crate and include it in the workspace:

```bash
cargo new examples/06_my_exercise
```

Then add `"examples/06_my_exercise"` to the `members` array in [Cargo.toml](./Cargo.toml).

