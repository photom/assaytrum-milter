# assaytrum-milter

A mail filter for Postfix and Sendmail, built on [assaytrum](https://github.com/photom/assaytrum) and [miltertrum](https://github.com/photom/miltertrum). As a verifier milter, it checks mail that comes in with SPF, DKIM, DKIM2 and DMARC. As a signer milter, it signs mail that goes out with DKIM and DKIM2.

## Documentation

The documentation follows the [Diátaxis](https://diataxis.fr/) framework, which has four types of documents: tutorials, how-to guides, reference and explanation. If you are new to the milter, start with the [deployment scenarios without DKIM2](docs/explanation/deployment-scenarios-without-dkim2.md).

### Tutorials and how-to guides (learning and tasks)

There are none yet. They will come with the code, because their steps need a running milter.

### [Reference](docs/reference/) (information)

- [Glossary](docs/reference/glossary.md): the words that the documents use with a meaning of their own
- [Requirements](docs/reference/requirements.md): what the milter does, the systems it supports and its limits, with an ID for each rule
- [Constraints](docs/reference/constraints.md): what the milter has to do because of assaytrum, the milter protocol and the mail servers around it
- [Configuration file](docs/reference/configuration.md): each setting with its values and its default
- [Key API](docs/reference/key-api.md): the requests with which a program changes the signing keys
- [Store entry](docs/reference/store-entry.md): the format in which the milter stores original messages
- [Telemetry](docs/reference/telemetry.md): the log entries and the metrics
- [Threat model](docs/reference/threat-model.md): what the milter protects, the threats, and the requirement that answers each one

### [Explanation](docs/explanation/) (understanding)

- [Deployment scenarios without DKIM2](docs/explanation/deployment-scenarios-without-dkim2.md): the mail systems that the milter is made for, and what it does in each one
- [Deployment scenarios with DKIM2](docs/explanation/deployment-scenarios-with-dkim2.md): the same systems when the operator uses DKIM2 too
- [Architecture](docs/explanation/architecture.md): how the program is put together

## Test scenarios

The [test scenarios](docs/testing/README.md) list what the tests check. Each scenario is written before its test.

## Architecture decisions

The [architecture decision records](docs/adr/README.md) say why the milter is designed this way and which other options were considered. Like the test scenarios, they are outside the four types above.
