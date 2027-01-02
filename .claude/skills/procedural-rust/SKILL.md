---
name: procedural-rust
description: Write assaytrum-milter's Rust code in the style and the size limits of assaytrum (QLT-006: match, if let, let-else, ?, loops; no closures, Fn bounds, function pointers, or methods that take a function; no needless allocations; assumptions held in types instead of defaults; #[expect] with a reason; small functions) in pull requests of at most 400 lines of Rust, and without panics, and run the checks. Use when writing any Rust in this repository, or when Clippy reports a disallowed method, a panic lint, or a size lint.
---

# Procedural Rust in assaytrum-milter

The code follows the style and the size limits of assaytrum (QLT-006). ADR 0064 of assaytrum records the style, efficiency, type, exception and function size rules, and ADR 0004 of assaytrum the panic rule. This skill gives the rules on one screen, the limit on the size of your pull requests, the traps, and the checks.

## The rules on one screen

Style:
- Branch with `match`, `if let`, `let ... else`; return errors with `?`; repeat with `for`, `while`, `loop`.
- No method that takes a function. `clippy.toml` lists them under `disallowed-methods`, and CI fails on any call. Methods that take no function (`ok`, `then_some`, `enumerate`, `skip`, `zip`, `collect`) stay allowed, except `unwrap_or` and `unwrap_or_default`. Passing a function name instead of a closure, as in `.map(Selector::new)`, breaks the rule too, even where no check catches it.
- No closures. When an external API needs one, such as `tokio::task::spawn_blocking`, an ADR names it as the exception before the code uses it. `async` blocks are fine; `async |x|` closures are not. Where an API offers a trait beside a function argument, such as `hyper::service::Service`, implement the trait.
- No `Fn`, `FnMut`, `FnOnce` or `AsyncFn*` bounds, and no `Box<dyn Fn...>`.
- No function pointer types (`fn(u8) -> bool`). Use an enum and a `match`.
- Each `use` names every item it brings in: no `use path::*` and no `use Enum::*`, in test modules too (`use super::{Limit, Limits};`). Import a name that only a doc comment links to under `#[cfg(doc)]`, and gate a name that exists only with a feature behind that feature. `wildcard_imports` and `enum_glob_use` check it.

Panics:
- No panics outside tests: no message, DNS answer, store entry, or request may stop the process. Use no `unwrap`, `expect`, `panic!`, `unreachable!`, `todo!`, `unimplemented!`, and no slice indexing (`buf[i]`, `&buf[a..b]`). Use `get`, `split_at_checked`, `strip_prefix`, pattern matching on slices, and checked arithmetic. Tests may use them; `clippy.toml` allows them in tests. `unwrap_or` and `unwrap_or_default` stay disallowed in tests too, because `allow-unwrap-in-tests` doesn't cover `disallowed-methods`.

Assumptions in types:
- A field that always holds a value once its type is built is not an `Option`. Take every required value in the constructor, or give each state its own type.
- Values that are present together are one `Option<(A, B)>`, one `Option` of a struct, or an enum, never two `Option`s.
- An absent value with more than one meaning is an enum, not `Option<Option<T>>`.
- No silent default. Write a `match`. A default that a requirement or a specification gives sits in its own arm with a comment that cites it, such as `// LIM-005: dns_query_time defaults to 5 s`.
- No `else` branch and no `_` arm drops an error. Turn it into the caller's error or into the reply that a requirement gives (FAI-001).

Efficiency:
- Don't `collect` what you only iterate, don't `clone` what you drop next, and take by reference what you only read. Clippy checks these.
- Don't `clone` to get past the borrow checker. Borrow, split the borrow, or move the value.
- Inside a loop over input, don't search a collection that grows with the input (`Vec::contains`, a nested `for` over the same items). Keep a map, a set, an index or sorted data.

Exceptions and size:
- An exception is `#[expect(clippy::lint, reason = "...")]` on the smallest item. `#[allow]` and an `expect` without a reason fail Clippy, and CI fails on an `expect` that no longer matches.
- No `allow` or `expect` of `clippy::disallowed_methods`. `src/lib.rs` forbids the lint, so the compiler rejects one there, unit tests included. `src/main.rs` and each file under `tests/` are separate crates that `lib.rs` doesn't reach: start each of them with `#![forbid(clippy::disallowed_methods)]`.
- A function that only tests call so far is `dead_code` outside `cfg(test)`. Write `#[cfg_attr(not(test), expect(dead_code, reason = "..."))]`. A bare `#[expect(dead_code)]` fails under `cfg(test)`, where the lint doesn't fire.
- A function has at most 80 lines and 4 levels of nesting. The `impl` block and the function body count as one level each, so a method holds at most 2 levels of control structures. Split it, or return early with `let ... else` and `?`.
- A pull request changes at most 400 lines of Rust under `src/` and `tests/`, counting added and removed lines and leaving out generated files. Split larger work, and ask the user before going over the limit.
- The description of each pull request says what the change assumes, which invariants its types hold, and why it takes this approach.

## Traps

- Clippy's `question_mark` rejects `let Some(x) = x else { return None; };`. Write `let x = x?;`.
- `sort_by_key` takes a function. Derive `Ord` and call `sort`.
- proptest's `prop_map` takes a function. Draw the raw values and build the input in the test body.
- Slice patterns replace most indexing: `if let [first, rest @ ..] = bytes { ... }`.
- Arithmetic on lengths from the input can overflow. Use `checked_add` and friends, and turn `None` into an error.
- Clippy catches only `unwrap_or` and `unwrap_or_default`. A fallback such as `if let Some(v) = x { v } else { 0 }`, or a `match` arm with a default and no cited section, passes every check. Before you push, find each default in your diff and confirm that a requirement or a specification gives it and that its arm cites the source.
- A lint that you can't satisfy is a design question first. Change the types or split the function before you write an `expect`.
- Tests follow the procedural style too: no closures, no `iter().any(...)`, no `unwrap_or`. Write the assertion with a loop or a `match`. A table-driven test over 80 lines gets `#[expect(clippy::too_many_lines, reason = "...")]`.
- Clippy reads only `.rs` files. Review the Rust blocks of `docs/tutorials/` and `docs/how-to/` yourself.
- A change that needs a new setting, a new answer of the key API, or a rule that no requirement has is the user's to decide. Stop and ask, with the options and a recommendation.

## Check your code

In the TDD cycle, run only `cargo test` in Red and Green. Run the commands below after Green, fix what they report in Refactor, and run them again after Refactor until they report nothing.

```sh
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test
```

## Fix a finding

1. Rewrite the finding with `match`, `if let`, a loop, a checked operation, or a type that makes the assumption unnecessary. Keep behavior unchanged; the existing scenarios are the safety net. If a rewrite needs a new behavior or a new test, add the scenario to `docs/testing/` first (canon-tdd).
2. Run every check above until it reports nothing.
3. Review the diff as a reviewer would: same behavior on every path, no leftover helper, no new `clone` or default, clear names, doc comments that still match.
