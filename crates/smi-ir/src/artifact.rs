use core::fmt;
use core::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use sha2::{Digest, Sha256};

const SHA256_HEX_BYTES: usize = 64;

/// Error returned when a SHA-256 digest is not in canonical lower-case hexadecimal form.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DigestError {
    InvalidLength,
    InvalidCharacter { character: char },
    UppercaseCharacter { character: char },
}

impl fmt::Display for DigestError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidLength => {
                formatter.write_str("SHA-256 digest must contain exactly 64 hexadecimal characters")
            }
            Self::InvalidCharacter { character } => {
                write!(
                    formatter,
                    "SHA-256 digest contains invalid character '{character}'"
                )
            }
            Self::UppercaseCharacter { character } => {
                write!(
                    formatter,
                    "SHA-256 digest must be lower-case; found '{character}'"
                )
            }
        }
    }
}

impl std::error::Error for DigestError {}

/// Canonical SHA-256 digest used for immutable content identity.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Sha256Digest(String);

impl Sha256Digest {
    /// Parses a canonical lower-case hexadecimal SHA-256 digest.
    ///
    /// # Errors
    /// Returns [`DigestError`] when the digest is not exactly 64 lower-case hexadecimal characters.
    pub fn new(value: impl Into<String>) -> Result<Self, DigestError> {
        let value = value.into();
        validate_digest(&value)?;
        Ok(Self(value))
    }

    /// Computes a digest for the provided bytes.
    #[must_use]
    pub fn of_bytes(bytes: &[u8]) -> Self {
        const HEX: &[u8; 16] = b"0123456789abcdef";
        let digest = Sha256::digest(bytes);
        let mut encoded = String::with_capacity(SHA256_HEX_BYTES);
        for byte in digest.iter().copied() {
            encoded.push(char::from(HEX[usize::from(byte >> 4)]));
            encoded.push(char::from(HEX[usize::from(byte & 0x0f)]));
        }
        Self(encoded)
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Sha256Digest {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

impl FromStr for Sha256Digest {
    type Err = DigestError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::new(value)
    }
}

impl Serialize for Sha256Digest {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for Sha256Digest {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        Self::new(value).map_err(serde::de::Error::custom)
    }
}

fn validate_digest(value: &str) -> Result<(), DigestError> {
    if value.len() != SHA256_HEX_BYTES {
        return Err(DigestError::InvalidLength);
    }
    for character in value.chars() {
        if character.is_ascii_uppercase() && character.is_ascii_hexdigit() {
            return Err(DigestError::UppercaseCharacter { character });
        }
        if !character.is_ascii_hexdigit() {
            return Err(DigestError::InvalidCharacter { character });
        }
    }
    Ok(())
}

/// Immutable content-addressed artifact reference.
///
/// Paths and URLs deliberately do not participate in identity. Resolution from digest to storage
/// location belongs to an artifact store outside System IR.
#[derive(Clone, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ArtifactRef {
    sha256: Sha256Digest,
    size_bytes: u64,
}

impl ArtifactRef {
    #[must_use]
    pub const fn new(sha256: Sha256Digest, size_bytes: u64) -> Self {
        Self { sha256, size_bytes }
    }

    #[must_use]
    pub const fn sha256(&self) -> &Sha256Digest {
        &self.sha256
    }

    #[must_use]
    pub const fn size_bytes(&self) -> u64 {
        self.size_bytes
    }
}

#[cfg(test)]
mod tests {
    use super::{ArtifactRef, Sha256Digest};

    #[test]
    fn digest_is_stable_and_lowercase() {
        let digest = Sha256Digest::of_bytes(b"superior-mi");
        assert_eq!(digest.as_str().len(), 64);
        assert!(digest
            .as_str()
            .chars()
            .all(|character| character.is_ascii_hexdigit() && !character.is_ascii_uppercase()));
        assert_eq!(digest, Sha256Digest::of_bytes(b"superior-mi"));
    }

    #[test]
    fn digest_rejects_noncanonical_hex() {
        let uppercase = "A".repeat(64);
        assert!(Sha256Digest::new(uppercase).is_err());
        assert!(Sha256Digest::new("g".repeat(64)).is_err());
        assert!(Sha256Digest::new("0".repeat(63)).is_err());
    }

    #[test]
    fn artifact_identity_is_content_addressed() {
        let digest = Sha256Digest::of_bytes(b"artifact");
        let reference = ArtifactRef::new(digest.clone(), 8);
        assert_eq!(reference.sha256(), &digest);
        assert_eq!(reference.size_bytes(), 8);
    }
}
