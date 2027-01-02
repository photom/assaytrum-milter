---
name: rust-master
description: Project Rust conventions for naming, module layout, error handling, async code, and enforcing Bounded Contexts with Rust's privacy and module system. Use when writing or reviewing Rust code in this repository.
---

# Rust conventions

## Naming and the Ubiquitous Language

### Standard Rust naming

- Types and traits: `UpperCamelCase`
- Variables, functions, and modules: `snake_case`
- Constants and statics: `SCREAMING_SNAKE_CASE`

### Domain language

- Do not repeat the module name in a type name.
- Type names must match the domain term exactly, with no technical padding or suffix.
- Write domain terms in full. Abbreviate only where the domain itself does.
- Keep names of a specification as the specification spells them, for example DKIM2 tag names such as `nd` and milter constants such as `SMFIR_PROGRESS`.

## Error handling

- Give each module its own typed error enum. Do not use `Box<dyn Error>` outside tests.
- Implement `Display` and `Error` for these enums. The text names the setting, the file, or the limit that caused the error, and holds nothing that PRT-004 or PRT-006 keeps out of the log.
- Do not call `unwrap`, `expect`, `panic!`, `unreachable!`, or slice indexing. Clippy denies them outside tests, because no message, DNS answer, store entry, or request may stop the process.
- Propagate errors with `?`.

## Modern Rust baseline

- Use edition 2024 and the toolchain that `rust-toolchain.toml` pins.
- Write `async fn` in traits directly (Rust 1.75 or later) and do not add the `async-trait` crate. In a public trait whose futures must be `Send`, for example because callers spawn them on a multi-threaded Tokio runtime, declare `fn method(&self) -> impl Future<Output = T> + Send`. rustc's `async_fn_in_trait` lint warns about `async fn` in public traits.
- Pin with `std::pin::pin!` (Rust 1.68 or later) in place of `tokio::pin!` or `futures::pin_mut!`.
- Use `std::sync::LazyLock` (Rust 1.80) and `OnceLock` (Rust 1.70) in place of `lazy_static` and `once_cell`.
- Suppress lints with `#[expect(lint, reason = "...")]` (Rust 1.81 or later) in place of `#[allow]`. The compiler then reports a suppression that is no longer needed.

## Async code

The program runs on Tokio with one worker thread for each processor core ("Threads and memory" in `docs/explanation/architecture.md`). A check or a signing of assaytrum holds no future and no socket: the program drives it and answers its questions.

### Cancellation and shutdown

- The MTA can end a message at any time (FAI-003). Write each future so that a drop at any `.await` leaves nothing behind: no temporary file, no held memory in `compare_memory`, and no message state.
- A DNS lookup belongs to no message. It runs in a task of its own and goes on when a message that waits for it ends.
- Stop long-running tasks with `tokio::select!` and a cancellation signal. After `SIGTERM`, FAI-004 says what still ends normally.

### Executor safety

- Do not run synchronous file I/O, the comparison of two messages, or signing on the worker threads. "Threads and memory" lists what goes to Tokio's threads for blocking work.
- Do not hold a `std::sync` mutex guard across an `.await`. The guard makes the future `!Send`.

### Async tests

- Use `#[tokio::test]` for async unit tests. Pause the clock with `tokio::time::pause` where a test checks a time limit, so it does not wait for real.

## Bounded Contexts in modules

### Privacy

- Keep types and fields private unless code outside the module needs them.
- Use `pub(crate)` for crate-wide visibility and `pub(super)` for the parent module.
- The library part of the package exists for the tests and the fuzz targets. Make a module's items public only when one of them needs it.

### Module isolation

- Group related domain objects in one module.
- Code outside the module talks only to the Aggregate Root.
- Implementation details stay private to the module.

### Layout

- The program is one package. "Folders" in `docs/explanation/architecture.md` says where each kind of file goes.
- A module never uses a layer above its own.

## Tooling and quality

### Before every commit

- Run `cargo fmt`.
- Run `cargo clippy` and fix every warning.
- Make sure all tests pass.

### Documentation

- Give every public item a rustdoc comment that says what it holds or does and cites the requirement behind it.
- Write no `unsafe` code. The lints forbid it.
- Explain design decisions that are not obvious in the module-level docs.

## Related skills

- canon-tdd: TDD for Rust development.
- design-master: the Bounded Context strategy behind the module rules.
- external-integration: the resolver, the store, the HTTP client, retries and time limits.
