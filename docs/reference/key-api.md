# Key API

The requests with which a rotation system changes the signing keys of a signer milter, and the answers that it gets. IDs such as ROT-001 are [requirements](requirements.md), which say what the milter does with a request. [Configuration file](configuration.md#key-api) lists the settings of the API, and the [glossary](glossary.md#signing-keys) explains words such as selected key. The architecture shows [a rotation with two hosts](../explanation/architecture.md#signing-keys).

## Contents

- [Requests](#requests)
- [Form of requests and answers](#form-of-requests-and-answers)
- [The description of a key](#the-description-of-a-key)
- [Add or replace a key](#add-or-replace-a-key)
- [List the keys](#list-the-keys)
- [Select keys](#select-keys)
- [Remove a key](#remove-a-key)
- [Errors](#errors)
- [States of a key](#states-of-a-key)

## Requests

| Request | What it does |
|---|---|
| `PUT /v1/domains/{domain}/keys/{selector}` | Adds a key, or replaces the key under this selector |
| `GET /v1/domains/{domain}/keys` | Lists the keys of the signing domain |
| `PUT /v1/domains/{domain}/selection` | Selects the keys that sign |
| `DELETE /v1/domains/{domain}/keys/{selector}` | Removes a key |

`{domain}` is the `name` of a signing domain with `"api"` in `keys_from`. `{selector}` is a selector of RFC 6376 §3.1. An internationalized name is written with A-labels. Capital letters count like small ones, and the answers have small ones.

## Form of requests and answers

| Part | Form |
|---|---|
| Protocol | HTTP/1.0 or HTTP/1.1 |
| Token | Each request has the field `Authorization` with the word `Bearer`, a space and the token (RFC 6750 §2.1; ROT-003) |
| Body of a `PUT` request | A JSON object (RFC 8259) of the type `application/json`, no larger than LIM-025 |
| Body of a `GET` or `DELETE` request | None |
| Body of an answer | A JSON object of the type `application/json`. An answer with the status 204 has none |

The milter checks requests as strictly as the configuration file (CFG-006). A member that this page doesn't name, a member that occurs twice and a value in another form are errors.

## The description of a key

The answers describe a key with these members:

| Member | Value |
|---|---|
| `selector` | The selector |
| `algorithm` | `"rsa-sha256"`, `"ed25519-sha256"`, `"nistp384-sha384"` or `"mldsa44"` |
| `fingerprint` | The SHA-256 hash of the public key, as 64 hexadecimal digits with small letters. It is the hash of the bytes that `p=` holds in base64 |
| `dns_record` | The text of the key record to publish in DNS, with the tags `v=`, `k=` and `p=` ([draft-ietf-dkim-dkim2-dns-04 §4](https://datatracker.ietf.org/doc/html/draft-ietf-dkim-dkim2-dns-04#section-4)). In a zone file, it has to be cut into strings of at most 255 bytes |
| `sign_with` | A list of `"dkim"` and `"dkim2"` for a selected key. The list is empty for any other key |
| `last_selected` | The time when a selection left out this key, such as `"2027-01-01T09:30:00Z"`. It is `null` for a selected key and for one that was never selected |

Two hosts have the same key under a selector when the two fingerprints are equal. No answer holds a private key (PRT-006).

## Add or replace a key

The body of the request:

| Member | Value | Default |
|---|---|---|
| `private_key` | The text of a [key file](configuration.md#key-files), with its line breaks | Required |
| `force` | `true` replaces a key before the 14 days of ROT-009 have passed | `false` |

| What is under the selector | Answer |
|---|---|
| No key | 201, and the description of the new key, when ROT-009 allows it |
| The same key | 200, and its description. Nothing changes |
| Another key that isn't selected | 200, and the description of the new key, when ROT-009 allows it. The old private key is gone |
| Another key that is selected | 409 (ROT-008), also with `force` |

The new key isn't selected (ROT-006).

## List the keys

The answer has the status 200 and these members:

| Member | Value |
|---|---|
| `domain` | The signing domain |
| `keys` | A list with the [description](#the-description-of-a-key) of each key, in the order of the selectors. It is empty when there is no key |

## Select keys

The body of the request has one member, `keys`. It is a list with one object for each key that signs from now on:

| Member | Value | Default |
|---|---|---|
| `selector` | The selector of a key that the milter has. It occurs only once in the list | Required |
| `sign_with` | A list with `"dkim"`, `"dkim2"` or both | Required |

The list holds at least one key. It replaces the whole old selection, so a key that isn't in it no longer signs.

The answer has the status 200 and the same members as the [list of keys](#list-the-keys). By then, the milter has made the checks of ROT-007.

## Remove a key

The answer has the status 204. The milter deletes the private key. The public key has to stay in DNS for as long as mail with a signature of this key can be on its way.

## Errors

After an error, the keys and the selection are as they were before the request. The answer has these members:

| Member | Value |
|---|---|
| `error` | One of the codes below |
| `message` | A text for a person. It names the selector or the member that caused the error |

The milter checks the token first, so a request without the right one learns nothing about the signing domains.

| Status | `error` | When |
|---|---|---|
| 400 | `bad_request` | The path or the body doesn't have the form of this page |
| 401 | `unauthorized` | The request has no token or a wrong one. The answer has the field `WWW-Authenticate` with the value `Bearer realm="assaytrum-milter"`. After a wrong token, `error="invalid_token"` follows, separated by a comma (RFC 6750 §3) |
| 404 | `not_found` | The API has no such path |
| 404 | `unknown_domain` | The configuration file has no signing domain with this name and `"api"` in `keys_from` |
| 404 | `unknown_key` | The signing domain has no key with this selector. A selection or a removal can cause this |
| 405 | `method_not_allowed` | The path exists, but not with this method. The field `Allow` of the answer names the methods |
| 408 | `timeout` | The request didn't arrive in time (LIM-026) |
| 409 | `key_selected` | The request would replace or remove a selected key (ROT-008) |
| 409 | `selector_in_use` | The 14 days of ROT-009 haven't passed. The message says when they end |
| 409 | `too_many_keys` | The signing domain already has as many keys as LIM-013 allows |
| 413 | `too_large` | The body is larger than LIM-025 |
| 415 | `unsupported_media_type` | The body doesn't have the type `application/json` |
| 422 | `invalid_key` | `private_key` isn't a [key file](configuration.md#key-files) that the milter takes |
| 422 | `invalid_selection` | The selection breaks one of the [rules between settings](configuration.md#rules-between-settings) |
| 422 | `dns_mismatch` | DNS has no key record for a selected key, or a signature doesn't verify with it (ROT-007) |
| 500 | `not_saved` | The milter couldn't write to the key directory (ROT-005) |
| 503 | `dns_unavailable` | DNS gave no answer (ROT-007) |

After `timeout`, `not_saved` and `dns_unavailable`, the rotation system can send the same request again. The other errors need another request, or a change in DNS or in the configuration file.

## States of a key

```mermaid
stateDiagram-v2
    state "Stored, never selected" as new
    state "Selected" as selected
    state "Left out of the selection" as old
    [*] --> new: Add
    new --> new: Replace
    new --> selected: Select
    selected --> old: Select other keys
    old --> selected: Select again
    old --> new: Replace, after 14 days<br/>or with force
    new --> [*]: Remove
    old --> [*]: Remove
```
