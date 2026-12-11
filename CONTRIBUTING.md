# Contributing to Pastey

Thank you for your interest in contributing to Pastey! Here are some guidelines to help you get started.

## Project Goals

One of our main goals is to ensure that Pastey is a drop-in replacement for the paste crate. It should
not change the behavior or names of existing modifiers. For new behavior, please create a new modifier.

For this we have a special test crate named [paste-compat](./paste-compat/), it is always appreciated
to add more test cases here that works on paste crate.

## Testing

Run `./test.sh` for testing your code. It runs three test suites:

- the unit and doc tests of the `pastey` crate itself,
- [`pastey-test-suite`](./pastey-test-suite/) — the macro expansion and compile-fail tests,
- [`paste-compat`](./paste-compat/) — the same tests against both `paste` and `pastey`.

### Code Coverage

**The codebase is kept at 100% line and region coverage, and CI enforces it.** The `coverage` job
fails the build when either metric drops below 100%:

```sh
cargo +nightly llvm-cov --workspace --branch --exclude-from-report pastey-test-suite \
    --features internal-coverage-helpers --doctests --lcov --output-path lcov.info \
    --fail-under-lines 100 --fail-under-regions 100
```

Branch coverage is enforced in a second step, from the JSON summary of the same profiling data
(`cargo llvm-cov` has no `--fail-under-branches`), so it costs no extra test run.

Use the plain `--features internal-coverage-helpers`, not `--features pastey/...`: the
`package/feature` form names a *dependency*, so it only resolves for a workspace member and is
rejected when `pastey` is the package being built.

So any new code needs tests in the same pull request. To check coverage locally you need the nightly
toolchain and [`cargo-llvm-cov`](https://github.com/taiki-e/cargo-llvm-cov):

```sh
rustup toolchain install nightly --component llvm-tools-preview
cargo +nightly install cargo-llvm-cov

# HTML report in target/llvm-cov/html/index.html
RUSTFLAGS="-C llvm-args=-pgo-warn-missing-function" \
    cargo +nightly llvm-cov --workspace --branch --exclude-from-report pastey-test-suite \
    --features internal-coverage-helpers --doctests --html
```

`cargo llvm-cov` passes the instrumentation flags itself, so `RUSTFLAGS` only carries the extra
`-C llvm-args` one.

Note that `pastey-test-suite` is excluded from the report (it is test-only code), but its tests still
drive coverage of `pastey` itself, so run the whole workspace.

#### Code that cannot be covered through the public API

`pastey` is a proc macro crate, so there are two recurring problems:

1. `proc_macro` is unavailable outside a proc macro execution context, so plain `#[test]` unit tests
   cannot construct a `TokenStream`.
2. Most error paths of the internal helpers are pre-validated before they are reachable from
   `paste!`, so they cannot be triggered from a normal test.

For those cases, add the exercising code to [`src/test_helpers.rs`](./src/test_helpers.rs), which is
compiled behind the internal `internal-coverage-helpers` feature and driven by the hidden
`paste_test!` macro. A cargo feature rather than a bare cfg, so that `cargo clippy --all-features`
and a plain `cargo build --all-features` still compile these helpers: code only the nightly coverage
job ever builds rots unnoticed.

**Every case in there asserts on its outcome** (`expect_err` with the exact message, or `expect_ok`).
Executing a function without checking what it returned raises the coverage number while protecting
nothing.

If a line is genuinely unreachable or untestable (a `panic!` guard, an internal test helper), opt it
out instead of leaving it uncovered:

```rust
#[cfg_attr(coverage_nightly, coverage(off))]
```

Always add a comment explaining why the code is opted out. But note that `coverage(off)` applies at
function scope at the smallest, so extracting one uncoverable match arm into its own function also
drops coverage tracking of everything else in it. Before reaching for it, try instead to:

- restructure so the unreachable case cannot be expressed (if the only remaining cases are
  reachable, there is nothing left to exclude), or
- split the logic into a free function over plain types (`&str`, `String`) that a normal `#[test]`
  can call directly — `is_quoted_string_or_char` and `try_convert_unicode_escape` are both covered
  that way, defensive branches included.

Reach for `coverage(off)` only for code that genuinely cannot be executed by either route, and keep
it off production logic.

## How to Contribute

1. **Fork the repository**: Click the "Fork" button at the top right of the repository page.
2. **Clone your fork**:

   ```sh
   git clone https://github.com/your-username/pastey.git
   cd pastey
   ```

3. **Create a new branch**:

   ```sh
   git checkout -b my-feature-branch
   ```

4. **Make your changes**: Implement your feature or bug fix.
5. **Commit your changes**:

   ```sh
   git commit -am 'Add new feature'
   ```

6. **Push to your branch**:

   ```sh
   git push origin my-feature-branch
   ```

7. **Create a Pull Request**: Go to the repository on GitHub and click "New Pull Request".

### Pull Request Checklist

- `./test.sh` passes.
- New code is covered by tests, keeping line and region coverage at 100%.
- `cargo clippy --tests --all-features -- -Dclippy::all -Dclippy::pedantic` is clean.
- `cargo fmt` has been run.
- The MSRV still holds: `cargo +1.54 check` for the `pastey` crate.

[CHANGELOG.md](./CHANGELOG.md) is written by the maintainer at release time, so you do not need to
edit it — but give the pull request a title that can be used as a changelog line.

## Code Style

Please follow the existing code style and conventions. Ensure your code is well-documented and tested.

- **Prefer `core` over `std`.** `pastey` emits no runtime code, so it is usable from `no_std` crates,
  and the crate internals follow the same spirit: import from `core` wherever an equivalent exists
  (`core::iter`, `core::mem`, `core::str::FromStr`, `core::result::Result`, …). Only reach for `std`
  when `core` has no equivalent — currently `std::panic` and `std::env` ([#37]).
- **Respect the MSRV.** The `pastey` crate must compile on Rust 1.54 (checked by the `msrv` CI job);
  the test crates require 1.56. Do not use APIs or syntax newer than that. The test crates are
  workspace members, so they share the root `Cargo.lock` and a new dev-dependency of theirs can
  break the 1.56 job — `test.sh` pins the versions that still build there.
- **Documentation lives in the README.** `src/lib.rs` pulls in [README.md](./README.md) as the crate
  docs, so a new modifier is documented there, with a runnable example. Doc examples are run as
  doctests and count towards coverage.

[#37]: https://github.com/AS1100K/pastey/pull/37

## Reporting Issues

If you find a bug or have a feature request, please create an issue on GitHub. Provide as much detail as
possible to help us understand and address the issue.

## License

By contributing to Pastey, you agree that your contributions will be licensed under the same license as the project: either the Apache License, Version 2.0 or the MIT license.

Thank you for your contributions!
