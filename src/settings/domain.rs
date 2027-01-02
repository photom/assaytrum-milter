//! Domain names, and the lists of them that an operator sets.

use assaytrum::{DomainError, lookup_form};
use std::collections::HashSet;

/// A domain name in the form in which two of them are compared. Names that
/// differ only in case are equal, and so are an A-label and its U-label.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Domain(String);

impl Domain {
    /// Takes a name as somebody wrote it, such as in the configuration file.
    pub fn new(name: &str) -> Result<Domain, DomainError> {
        // RFC 5891 §5.2 leaves it to the program to change the case first.
        Ok(Domain(lookup_form(&lowercase(name))?))
    }

    /// The name, in the form in which it is compared.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Takes a name from a result of assaytrum, or gives `None` when the name
    /// has no lookup form.
    pub fn from_result(domain: &assaytrum::Domain) -> Option<Domain> {
        match &domain.lookup {
            Some(name) => Domain::new(name).ok(),
            None => None,
        }
    }
}

/// The name in small letters, those outside ASCII included. Each label is a
/// word of its own: the lowercase form of a Greek sigma depends on whether it
/// ends one.
pub fn lowercase(name: &str) -> String {
    let mut labels = Vec::new();
    for label in name.split('.') {
        labels.push(label.to_lowercase());
    }
    labels.join(".")
}

/// A list of domain names.
#[derive(Debug, Clone, Default)]
pub struct Domains(HashSet<String>);

impl Domains {
    /// Adds `domain` to the list.
    pub fn insert(&mut self, domain: Domain) {
        self.0.insert(domain.0);
    }

    /// Whether the list has `domain`. Its subdomains are other domains.
    pub fn contains(&self, domain: &Domain) -> bool {
        self.0.contains(&domain.0)
    }

    /// Whether the list has `domain` or a parent of it.
    pub fn cover(&self, domain: &Domain) -> bool {
        let mut name = domain.0.as_str();
        while !self.0.contains(name) {
            let Some((_, parent)) = name.split_once('.') else {
                return false;
            };
            name = parent;
        }
        true
    }
}
