# assaytrum-milter

A DKIM/DKIM2 signer milter and an SPF, DKIM, DKIM2 and DMARC verifier milter, built on [assaytrum](https://github.com/photom/assaytrum) and [rust-milter](https://github.com/photom/rust-milter).

[Requirements](docs/reference/requirements.md) lists what the milter does, the systems it supports, its limits and the open questions. [Constraints](docs/reference/constraints.md) lists what the milter has to do because of assaytrum, the milter protocol and the mail servers around it.
