# ADR 0032: A directory store spreads its store entries over 1,024 subdirectories

- Status: Accepted
- Date: 2026-12-30
- Affects: STO-002, STO-006 and the format of a store entry

## Context

A store entry stays for 14 days by default (LIM-002). An operator that gets a million messages with DKIM2 a day then has 14 million files.

File systems limit the size of a directory. On ext4, the feature `large_dir` raises this limit (ext4(5)). Without it, published estimates say that a directory takes about 10 million files. We didn't test this.

The signer milter has only the Assaytrum ID to find a store entry (ORG-005).

## Options considered

- (a) All files in one directory.
- (b) Subdirectories named after the first two characters of the random part.
- (c) One subdirectory for each day.

## Decision

Option (b). Two characters of base32 give 1,024 names, and the random part spreads the files over them evenly. With 14 million files, a subdirectory has about 13,700.

With option (a), a large operator would reach the limit of the file system. The verifier milter would then defer the mail with DKIM2 (STO-007). Option (c) would let the milter delete a whole day at once. But the Assaytrum ID has no date, so the signer milter would have to look in up to 15 subdirectories, or the Assaytrum ID would need a fourth part.

S3 needs no subdirectories, because its keys are plain names without directories.

## Consequences

Positive:

- The number of store entries doesn't depend on the limit of a directory.

Negative:

- To delete expired store entries, the verifier milter has to go through 1,024 subdirectories.
- An operator needs the random part of the Assaytrum ID to find a file by hand, or a search through all subdirectories.

## References

- [Store entry: Place in the store](../reference/store-entry.md#place-in-the-store)
- [Requirements: Stores](../reference/requirements.md#stores)
