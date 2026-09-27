use core::fmt;
use core::str::FromStr;
use serde::{Deserialize, Serialize};

const MAX_QUALIFIED_NAME_BYTES: usize = 128;

/// Error returned when a semantic identifier is not in canonical form.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum NameError {
    Empty,
    TooLong,
    EmptySegment,
    InvalidSegmentStart { segment: String },
    InvalidCharacter { segment: String, character: char },
}

impl fmt::Display for NameError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => formatter.write_str("qualified name is empty"),
            Self::TooLong => formatter.write_str("qualified name exceeds 128 bytes"),
            Self::EmptySegment => formatter.write_str("qualified name contains an empty segment"),
            Self::InvalidSegmentStart { segment } => {
                write!(
                    formatter,
                    "segment '{segment}' must start with a lowercase ASCII letter"
                )
            }
            Self::InvalidCharacter { segment, character } => {
                write!(
                    formatter,
                    "segment '{segment}' contains invalid character '{character}'"
                )
            }
        }
    }
}

impl std::error::Error for NameError {}

/// Canonical semantic identifier such as `speech.generate` or `state.session_memory`.
///
/// Identifiers are intentionally stricter than human-facing names. Each dot-separated
/// segment starts with `a-z`; remaining characters may be `a-z`, `0-9`, `_`, or `-`.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct QualifiedName(String);

impl QualifiedName {
    /// Parses and validates a canonical qualified name.
    ///
    /// # Errors
    /// Returns [`NameError`] when the name is empty, too long, or not canonical.
    pub fn new(value: impl Into<String>) -> Result<Self, NameError> {
        let value = value.into();
        validate_qualified_name(&value)?;
        Ok(Self(value))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for QualifiedName {
    type Error = NameError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl From<QualifiedName> for String {
    fn from(value: QualifiedName) -> Self {
        value.0
    }
}

impl fmt::Display for QualifiedName {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

impl FromStr for QualifiedName {
    type Err = NameError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::new(value)
    }
}

fn validate_qualified_name(value: &str) -> Result<(), NameError> {
    if value.is_empty() {
        return Err(NameError::Empty);
    }
    if value.len() > MAX_QUALIFIED_NAME_BYTES {
        return Err(NameError::TooLong);
    }

    for segment in value.split('.') {
        if segment.is_empty() {
            return Err(NameError::EmptySegment);
        }

        let mut chars = segment.chars();
        let first = chars.next().ok_or(NameError::EmptySegment)?;
        if !first.is_ascii_lowercase() {
            return Err(NameError::InvalidSegmentStart {
                segment: segment.to_owned(),
            });
        }

        for character in chars {
            if !(character.is_ascii_lowercase()
                || character.is_ascii_digit()
                || character == '_'
                || character == '-')
            {
                return Err(NameError::InvalidCharacter {
                    segment: segment.to_owned(),
                    character,
                });
            }
        }
    }

    Ok(())
}

/// Semantic contract version. This is deliberately independent of crate/package versions.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SemanticVersion {
    major: u16,
    minor: u16,
    patch: u16,
}

impl SemanticVersion {
    #[must_use]
    pub const fn new(major: u16, minor: u16, patch: u16) -> Self {
        Self {
            major,
            minor,
            patch,
        }
    }

    #[must_use]
    pub const fn major(self) -> u16 {
        self.major
    }

    #[must_use]
    pub const fn minor(self) -> u16 {
        self.minor
    }

    #[must_use]
    pub const fn patch(self) -> u16 {
        self.patch
    }
}

impl fmt::Display for SemanticVersion {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

/// Error returned when parsing a semantic version string.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VersionParseError;

impl fmt::Display for VersionParseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("semantic version must be exactly MAJOR.MINOR.PATCH using u16 values")
    }
}

impl std::error::Error for VersionParseError {}

impl FromStr for SemanticVersion {
    type Err = VersionParseError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let mut parts = value.split('.');
        let major = parts
            .next()
            .ok_or(VersionParseError)?
            .parse()
            .map_err(|_| VersionParseError)?;
        let minor = parts
            .next()
            .ok_or(VersionParseError)?
            .parse()
            .map_err(|_| VersionParseError)?;
        let patch = parts
            .next()
            .ok_or(VersionParseError)?
            .parse()
            .map_err(|_| VersionParseError)?;
        if parts.next().is_some() {
            return Err(VersionParseError);
        }
        Ok(Self::new(major, minor, patch))
    }
}

macro_rules! define_semantic_id {
    ($name:ident, $doc:literal) => {
        #[doc = $doc]
        #[derive(Clone, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
        pub struct $name(QualifiedName);

        impl $name {
            /// Creates a validated typed identifier.
            ///
            /// # Errors
            /// Returns [`NameError`] when the identifier is not canonical.
            pub fn new(value: impl Into<String>) -> Result<Self, NameError> {
                QualifiedName::new(value).map(Self)
            }

            #[must_use]
            pub fn as_name(&self) -> &QualifiedName {
                &self.0
            }

            #[must_use]
            pub fn as_str(&self) -> &str {
                self.0.as_str()
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                self.0.fmt(formatter)
            }
        }
    };
}

define_semantic_id!(
    ContractId,
    "Typed identity for a behavioral/structural contract."
);
define_semantic_id!(
    CapabilityId,
    "Typed identity for a provider-independent capability."
);
define_semantic_id!(EffectId, "Typed identity for an explicit external effect.");
define_semantic_id!(
    StateId,
    "Typed identity for a versioned mutable-state definition."
);
define_semantic_id!(
    TypeId,
    "Typed identity for a dialect- or module-defined value type."
);
define_semantic_id!(
    ModuleId,
    "Typed identity for a versioned module implementation manifest."
);

/// A version-bound reference to a typed semantic identity.
#[derive(Clone, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(deny_unknown_fields)]
pub struct VersionedRef<I> {
    id: I,
    version: SemanticVersion,
}

impl<I> VersionedRef<I> {
    #[must_use]
    pub const fn new(id: I, version: SemanticVersion) -> Self {
        Self { id, version }
    }

    #[must_use]
    pub const fn id(&self) -> &I {
        &self.id
    }

    #[must_use]
    pub const fn version(&self) -> SemanticVersion {
        self.version
    }

    #[must_use]
    pub fn into_id(self) -> I {
        self.id
    }
}

impl<I: fmt::Display> fmt::Display for VersionedRef<I> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}@{}", self.id, self.version)
    }
}

pub type ContractRef = VersionedRef<ContractId>;
pub type CapabilityRef = VersionedRef<CapabilityId>;
pub type EffectRef = VersionedRef<EffectId>;
pub type StateRef = VersionedRef<StateId>;
pub type TypeRef = VersionedRef<TypeId>;
pub type ModuleRef = VersionedRef<ModuleId>;

#[cfg(test)]
mod tests {
    use super::{CapabilityId, ContractId, QualifiedName, SemanticVersion, VersionedRef};
    use core::str::FromStr;

    #[test]
    fn canonical_names_accept_namespaced_values() {
        let name = QualifiedName::new("speech.generate_v2").expect("valid name");
        assert_eq!(name.as_str(), "speech.generate_v2");
    }

    #[test]
    fn canonical_names_reject_ambiguous_values() {
        for invalid in [
            "",
            ".speech",
            "speech.",
            "Speech.generate",
            "speech..generate",
            "speech/generate",
        ] {
            assert!(
                QualifiedName::new(invalid).is_err(),
                "{invalid} should be rejected"
            );
        }
    }

    #[test]
    fn typed_ids_are_not_interchangeable() {
        let contract = ContractId::new("speech.generate").expect("valid contract id");
        let capability = CapabilityId::new("speech.generate").expect("valid capability id");
        assert_eq!(contract.as_str(), capability.as_str());

        let contract_ref = VersionedRef::new(contract, SemanticVersion::new(1, 0, 0));
        assert_eq!(contract_ref.to_string(), "speech.generate@1.0.0");
    }

    #[test]
    fn semantic_version_parses_canonically() {
        let version = SemanticVersion::from_str("12.3.4").expect("valid semantic version");
        assert_eq!(version, SemanticVersion::new(12, 3, 4));
        assert!(SemanticVersion::from_str("1.2").is_err());
        assert!(SemanticVersion::from_str("1.2.3.4").is_err());
        assert!(SemanticVersion::from_str("1.x.3").is_err());
    }
}
