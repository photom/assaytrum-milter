# assaytrum-milter

A mail filter for Postfix and Sendmail, built on [assaytrum](https://github.com/photom/assaytrum) and [miltertrum](https://github.com/photom/miltertrum). As a verifier milter, it checks mail that comes in with SPF, DKIM, DKIM2 and DMARC. As a signer milter, it signs mail that goes out with DKIM and DKIM2.

The deployment scenarios show the mail systems that the milter is made for and what it does in each one, [without DKIM2](docs/explanation/deployment-scenarios-without-dkim2.md) and [with DKIM2](docs/explanation/deployment-scenarios-with-dkim2.md). [Requirements](docs/reference/requirements.md) lists what the milter does, the systems it supports and its limits. [Constraints](docs/reference/constraints.md) lists what the milter has to do because of assaytrum, the milter protocol and the mail servers around it. The [glossary](docs/reference/glossary.md) explains the milter's own words.
