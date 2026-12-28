# Architecture decision records

Decisions that shape assaytrum-milter's design and specification, with their context and consequences. These records sit outside the Diátaxis structure of the rest of `docs/`: each one is a dated record of a decision, kept as it was made.

| ADR | Title | Status |
|-----|-------|--------|
| [0001](0001-the-milter-answers-dns-questions-with-a-resolver-of-its-own.md) | The milter answers DNS questions with a resolver of its own | Accepted |
| [0002](0002-the-verifier-milter-drives-each-check-itself-and-runs-the-lookups-in-tasks-of-their-own.md) | The verifier milter drives each check itself and runs the lookups in tasks of their own | Accepted |
| [0003](0003-the-milter-sends-s3-requests-with-hyper-and-rustls-and-signs-them-itself.md) | The milter sends S3 requests with `hyper` and `rustls` and signs them itself | Accepted |
| [0004](0004-a-kept-message-is-in-memory-up-to-a-limit-and-in-a-temporary-file-above-it.md) | A kept message is in memory up to a limit and in a temporary file above it | Accepted |
| [0005](0005-the-signer-milter-prepares-the-signatures-that-a-message-may-need-and-picks-one-at-the-end.md) | The signer milter prepares the signatures that a message may need, and picks one at the end | Accepted |
| [0006](0006-one-server-runs-the-listeners-of-both-roles.md) | One server runs the listeners of both roles | Accepted |
| [0007](0007-the-metrics-go-out-through-the-crates-of-opentelemetry.md) | The metrics go out through the crates of OpenTelemetry | Accepted |

Conventions:
- One file per decision, named `NNNN-short-title.md`, numbered in order.
- Sections: status and date, context, options considered, decision, consequences, references.
- Status is `Proposed`, `Accepted`, `Superseded by ADR NNNN`, or `Deprecated`.
- An accepted record is not rewritten; only its status line changes, and the target of a link when the linked text moves.
- When a decision turns out wrong or changes, a new ADR restates the whole decision, so that it can be read alone. The old record's status becomes `Superseded by ADR NNNN`, and its body stays as it was.
- Specifications and other documents link only to records in force, and describe current behavior without its history.
