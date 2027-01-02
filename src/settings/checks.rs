//! The checks that the operator has turned on.

use assaytrum::{DmarcMode, Kind};
use std::error::Error;
use std::fmt::{self, Display, Formatter};

/// The checks that the verifier milter runs on each message (VFY-001). At
/// least one is on, and DMARC is on only together with SPF and DKIM.
#[derive(Debug, Clone, Copy)]
pub struct Checks {
    spf: bool,
    dkim: bool,
    dkim2: bool,
    dmarc: Option<DmarcMode>,
}

impl Checks {
    /// Takes the switches of the operator. `dmarc` has the RFC that DMARC
    /// follows (VFY-004), or `None` when DMARC is off.
    pub fn new(
        spf: bool,
        dkim: bool,
        dkim2: bool,
        dmarc: Option<DmarcMode>,
    ) -> Result<Checks, InvalidChecks> {
        if dmarc.is_some() && !(spf && dkim) {
            return Err(InvalidChecks::DmarcAlone);
        }
        if !(spf || dkim || dkim2) {
            return Err(InvalidChecks::NoneOn);
        }
        Ok(Checks {
            spf,
            dkim,
            dkim2,
            dmarc,
        })
    }

    /// The checks in the words of assaytrum.
    pub fn kinds(&self) -> Vec<Kind> {
        let mut kinds = Vec::new();
        if self.spf {
            // Both or none (VFY-007).
            kinds.extend([Kind::SpfHelo, Kind::SpfMailFrom]);
        }
        if self.dkim {
            kinds.push(Kind::Dkim);
        }
        if self.dkim2 {
            kinds.push(Kind::Dkim2);
        }
        if self.dmarc.is_some() {
            kinds.push(Kind::Dmarc);
        }
        kinds
    }

    /// The RFC that DMARC follows, or `None` when DMARC is off.
    pub fn dmarc(&self) -> Option<DmarcMode> {
        self.dmarc
    }
}

/// Why the switches can't be [`Checks`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InvalidChecks {
    /// No check is on, so the verifier milter would have no result to write.
    NoneOn,
    /// DMARC is on without SPF or without DKIM, whose results it needs.
    DmarcAlone,
}

impl Display for InvalidChecks {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            InvalidChecks::NoneOn => "no check is on",
            InvalidChecks::DmarcAlone => "DMARC needs SPF and DKIM",
        })
    }
}

impl Error for InvalidChecks {}

#[cfg(test)]
mod tests {
    use super::{Checks, InvalidChecks};
    use assaytrum::{DmarcMode, Kind};

    const SPF: [Kind; 2] = [Kind::SpfHelo, Kind::SpfMailFrom];

    /// Each way to turn SPF, DKIM and DKIM2 on or off, with the kinds of
    /// assaytrum that are on.
    const CASES: [(bool, bool, bool, &[Kind]); 8] = [
        (false, false, false, &[]),
        (false, false, true, &[Kind::Dkim2]),
        (false, true, false, &[Kind::Dkim]),
        (false, true, true, &[Kind::Dkim, Kind::Dkim2]),
        (true, false, false, &SPF),
        (true, false, true, &[SPF[0], SPF[1], Kind::Dkim2]),
        (true, true, false, &[SPF[0], SPF[1], Kind::Dkim]),
        (true, true, true, &[SPF[0], SPF[1], Kind::Dkim, Kind::Dkim2]),
    ];

    #[test]
    fn verifier_039_runs_the_checks_that_are_on() {
        for (spf, dkim, dkim2, kinds) in CASES {
            let checks = Checks::new(spf, dkim, dkim2, None);
            if kinds.is_empty() {
                assert_eq!(checks.unwrap_err(), InvalidChecks::NoneOn);
                continue;
            }
            let checks = checks.unwrap();
            assert_eq!(checks.kinds(), kinds);
            assert_eq!(checks.dmarc(), None);
        }
    }

    #[test]
    fn verifier_039_runs_dmarc_only_with_spf_and_dkim() {
        let mode = DmarcMode::Rfc7489;
        for (spf, dkim, dkim2, kinds) in CASES {
            let checks = Checks::new(spf, dkim, dkim2, Some(mode));
            if !(spf && dkim) {
                assert_eq!(checks.unwrap_err(), InvalidChecks::DmarcAlone);
                continue;
            }
            let checks = checks.unwrap();
            assert_eq!(checks.kinds(), [kinds, &[Kind::Dmarc]].concat());
            assert_eq!(checks.dmarc(), Some(mode));
        }
    }

    #[test]
    fn verifier_039_says_what_is_wrong() {
        for (error, text) in [
            (InvalidChecks::NoneOn, "no check is on"),
            (InvalidChecks::DmarcAlone, "DMARC needs SPF and DKIM"),
        ] {
            assert_eq!(error.to_string(), text);
        }
    }
}
