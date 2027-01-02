## Summary

<!-- What this pull request changes, and why. -->

## Related issues

<!-- "Closes #123", or "None". -->

## Testing

<!-- How you checked the change. Mark what you ran. -->

- [ ] `cargo fmt --all --check`
- [ ] `cargo clippy --all-targets -- -D warnings`
- [ ] `cargo test`
- [ ] `cargo deny check`
- [ ] `python3 -I .github/scripts/check-links.py`
- [ ] `python3 -I .github/scripts/check-layers.py`

## Checklist

- [ ] Documentation in `docs/` matches the change.
- [ ] A design decision has an ADR in `docs/adr/`.
- [ ] Each new log entry and each new metric has a row in `docs/reference/telemetry.md`.
- [ ] Every new test has a scenario in `docs/testing/` that names the requirement or the section it checks.
- [ ] Email addresses and domains in tests and examples use `.test`.
- [ ] No secrets, private keys (other than RFC example keys or keys generated in a test), or real email addresses are committed.
