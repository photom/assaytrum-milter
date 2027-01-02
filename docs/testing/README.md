# Test scenarios

What the tests of assaytrum-milter check, written before the code (QLT-001). Like the [architecture decision records](../adr/README.md), these documents are outside the Diátaxis structure of the rest of `docs/`.

## Contents

- [Files](#files)
- [Format](#format)
- [Rules](#rules)

## Files

Each [module](../explanation/architecture.md#modules) has a file of its own, which is written before the first code of the module:

| File | Module | Prefix of the IDs |
|---|---|---|
| [action.md](action.md) | `action`: the action for a message, and the reply | `ACTION` |
| [entry.md](entry.md) | `entry`: the Assaytrum ID and the format of a store entry | `ENTRY` |
| [kept.md](kept.md) | `kept`: a kept message, in memory or in a temporary file | `KEPT` |
| [telemetry.md](telemetry.md) | `telemetry`: the log and the metrics | `TELEMETRY` |
| [verifier.md](verifier.md) | `verifier`: the checks on a message, its store entry and its header fields | `VERIFIER` |

## Format

The scenarios use the words of the [glossary](../reference/glossary.md). Each file has them in tables with these columns:

| Column | Content |
|---|---|
| ID | The prefix, a hyphen and three digits, such as `ENTRY-001`. The prefix is the name of the module in capital letters, without underscores. An ID is never used again, and gaps between the numbers leave room for related scenarios |
| Level | One of the levels below |
| Given | What is there at the start |
| When | The one thing that happens |
| Then | The result that the test checks |
| Checks | Links to the requirement or the document behind the scenario, and to the section of an RFC or a draft when one applies |

| Level | What the test is |
|---|---|
| `unit` | A test of one module, without a network |
| `property` | A unit test with many generated inputs |
| `fuzz` | A fuzz target (QLT-005) |
| `integration` | A test in `tests/` that uses sockets or files, and starts the servers that it needs itself |

Byte strings have `\r`, `\n` and `\t` for CR, LF and HTAB. Random numbers of the operating system are written in hexadecimal.

## Rules

1. Each requirement that a test can check has a scenario before its code is written. Some requirements are for the operator, such as ROL-002, and have none.
2. A test is written from its scenario, and fails before the code makes it pass.
3. The name of a test begins with the ID of its scenario in small letters, such as `entry_001_joins_the_three_parts`. `cargo test entry_001` then runs this test alone.
4. A case that somebody finds while writing the code gets a scenario first, and then a test.
5. When a requirement changes, the scenarios that link to it change in the same pull request.
6. When the result of a scenario depends on an open question, its "Then" column begins with "Open:" and names the question. Such a scenario gets its test after the answer.
7. A scenario that turns out to be impossible stays in its table without a test. Its "Then" column begins with "Withdrawn:" and gives the reason.
8. Domains and addresses are under `.test`, and no test needs the internet (QLT-004).
9. Keys of a test are generated while it runs, or are example keys of an RFC.
