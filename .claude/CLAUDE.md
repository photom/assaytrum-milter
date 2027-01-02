# Working rules

These rules apply to every task in this repository.

## 1. Instructions and reporting

- Follow the requirements and instructions you are given for the whole task.
- Report progress as you go. When you hit a problem or a blocker, tell the user at once and do not push on without them.

## 2. Problem solving

- When an error occurs, find the root cause yourself and propose a fix.
- When several approaches are possible, present them and say which one you recommend.
- If the problem lies outside the source code, for example in the environment, the configuration, or the requirements, say so.

## 3. Existing code

- Follow the existing code style, naming conventions, and architecture.
- Before a major architectural change, explain why and get approval.

## 4. Two-strike rule

- If a fix or a test fails twice in a row, stop and summarize where things stand.
- Do not retry the same logic a third time. Re-examine the approach and propose a new hypothesis or solution.

## Practices

- Start small and grow the change step by step.
- Avoid over-abstraction. Readable, maintainable code comes first.
- Prefer strong type definitions to complex runtime checks. Hold an assumption in a type instead of filling a missing value with a default that no requirement gives, or an `Option` that is only `None` while a value is built.
- Keep each pull request within 400 lines of Rust under `src/` and `tests/`, and split larger work. Ask the user before going over the limit. In the description of each pull request, explain what the change assumes, which invariants its types hold, and why it takes this approach.
- Match the sophistication of the approach to the size of the task.
- Check the output or logs to confirm each command did what you expected.
- Follow test-driven development (see the canon-tdd skill).
- Design and write the code with Domain-Driven Design, Clean Architecture and SOLID (see the design-master skill).
- Review a change before you push it. After you have opened the pull request, review all of it again.
- Apply the humanizer and stop-slop skills whenever you write or revise prose: skills, documentation, README files, commit messages, and PR descriptions. Keep code, identifiers, commands, and technical meaning unchanged.

## Specifications

- Requirements, design, and tests for sender authentication come only from the specifications that ENV-006 names, the specifications that these cite, and the documents of assaytrum. For the other parts, use the documents of miltertrum, the documentation and the source code of Postfix and Sendmail, and the specification or the official documentation of what the program uses, such as DNS, S3, OpenTelemetry, and systemd. Each test cites the requirement or the section it checks.
- Do not refer to any sender-authentication product other than assaytrum. Do not read, copy, or use its design, its specifications, or its code, do not compare behavior against it, and do not cite it in documents, tests, or commit messages.
- When a newer revision of a draft in ENV-006 appears, ask the user before you follow it.
- Published conformance test data may be used after a license check. The documentation records each source and its license.
- Test messages and DNS names use domains under `.test`. No test needs the internet (QLT-004).

## Documentation

- Maintain all documentation under Diátaxis (see the diataxis skill). Each document is exactly one type: tutorial (`docs/tutorials/`), how-to guide (`docs/how-to/`), reference (`docs/reference/`), or explanation (`docs/explanation/`). Do not mix types in one document; link between them instead.
- State each rule once, next to its requirement ID in `docs/reference/requirements.md`, and cite the ID everywhere else.
- Use the words of `docs/reference/glossary.md` with the meaning they have there.
- Design documents and specifications hold only the decision in force. Options, rejected alternatives, and the measurements behind a decision go into an ADR.
- Record architecture decisions as ADRs in `docs/adr/`, outside the Diátaxis structure (see `docs/adr/README.md`). Do not rewrite an accepted ADR; supersede it with a new one.
- Write test scenarios in `docs/testing/`, outside the Diátaxis structure, as Given/When/Then tables with IDs that link to requirements (see `docs/testing/README.md`). Add a scenario before writing its test.
- When a design departs from a MUST or SHOULD of a specification, name the section and the word in the document.
- A document with two or more sections opens with a contents list. ADRs keep the form they were accepted in.
- Write diagrams in Mermaid. Do not draw ASCII diagrams.
- Do not write code in documentation, except example code. Put example code in tutorials (`docs/tutorials/`) and how-to guides (`docs/how-to/`). Reference documents and the README link to them instead.

## Security and confidentiality

### Restricted files and data

Do not read, modify, or expose the following. If a task requires changing one of them, contact the user first.

- `.env` files
- files under `src/env`
- secrets configuration, such as `*/config/secrets.*`
- private keys and certificates, such as `*/.pem` and `*/.key`
- any file that contains API keys, tokens, or credentials

Tests may use keys generated while the test runs, and the example keys published in the RFCs. Never commit any other private key.

### Security rules

- Do not hardcode secrets such as private keys, tokens, or S3 credentials. The program reads each of them from a file of its own (CFG-004).
- Never commit sensitive files. Keep `.gitignore` up to date.
- Validate all outside input: milter commands, messages, DNS answers, store entries, answers of S3, and requests to the key API. Check a value from a message before it becomes a part of a file name, an S3 key, or a log entry.
- Keep credentials and secrets out of logs, console output, and error messages.
- Private keys never appear in traces, errors, logs, answers of the key API, or `Debug` output (PRT-006).

### Vulnerability detection

- Run the standard static analysis (SAST) tools for the language.
- Scan third-party dependencies automatically and alert on known vulnerabilities (CVEs).
- Design with Zero Trust and least privilege.
- Run the security automation in the CI pipeline.

## Architecture

- Zero Trust: trust no entity, internal or external, by default. Verify everything.
- Least privilege: grant each function only the access it needs.
- A module never uses a layer above its own (`docs/explanation/architecture.md`, "Modules").
- Each outside crate is code that somebody else can change. Ask the user before you add one that the architecture does not list.

## Skills

Skills do not load automatically. Invoke one when its domain knowledge is needed:

- `/canon-tdd`: Kent Beck's TDD workflow (red, green, refactor)
- `/rust-master`: Rust conventions, error handling, async code on Tokio
- `/procedural-rust`: the style, efficiency, type, exception and size rules of QLT-006, the panic rule, and how to check and fix code
- `/design-master`: DDD, Clean Architecture, SOLID, system design
- `/docs-first`: documentation-first design with Mermaid diagrams
- `/diataxis`: technical documentation with the Diátaxis framework
- `/external-integration`: reliability patterns for DNS, the store, and HTTP
- `/humanizer`: remove AI writing patterns from prose
- `/stop-slop`: quick checks against AI writing patterns
