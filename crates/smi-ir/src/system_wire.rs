use core::fmt;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

/// Version of the generic canonical System IR envelope itself.
///
/// Individual document kinds carry an independent schema version so evolving a graph document does
/// not perturb canonical bytes or content hashes for unrelated module manifests.
pub const SYSTEM_WIRE_ENVELOPE_VERSION: u16 = 1;
const MAX_SYSTEM_DOCUMENT_BYTES: usize = 4 * 1024 * 1024;

/// Error produced by canonical System IR serialization/deserialization.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SystemWireError {
    DocumentTooLarge,
    InvalidJson(String),
    UnsupportedEnvelope(u16),
    UnsupportedDocumentSchema { kind: String, schema: u16 },
    WrongKind { expected: String, actual: String },
    InvalidCanonicalDocument(String),
    NonCanonicalEncoding,
}

impl fmt::Display for SystemWireError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DocumentTooLarge => {
                formatter.write_str("system document exceeds the R1 size limit")
            }
            Self::InvalidJson(error) => write!(formatter, "invalid system JSON: {error}"),
            Self::UnsupportedEnvelope(version) => {
                write!(
                    formatter,
                    "unsupported system wire envelope version {version}"
                )
            }
            Self::UnsupportedDocumentSchema { kind, schema } => {
                write!(
                    formatter,
                    "unsupported '{kind}' document schema version {schema}"
                )
            }
            Self::WrongKind { expected, actual } => {
                write!(
                    formatter,
                    "expected system document kind '{expected}', found '{actual}'"
                )
            }
            Self::InvalidCanonicalDocument(error) => {
                write!(formatter, "invalid canonical system document: {error}")
            }
            Self::NonCanonicalEncoding => {
                formatter.write_str("system document is valid but not canonically encoded")
            }
        }
    }
}

impl std::error::Error for SystemWireError {}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Envelope<T> {
    #[serde(rename = "envelope")]
    wire_version: u16,
    kind: String,
    schema: u16,
    object: T,
}

pub(crate) fn encode_document<T: Serialize>(
    kind: &str,
    schema: u16,
    object: &T,
) -> Result<Vec<u8>, SystemWireError> {
    let bytes = serde_json::to_vec(&Envelope {
        wire_version: SYSTEM_WIRE_ENVELOPE_VERSION,
        kind: kind.to_owned(),
        schema,
        object,
    })
    .map_err(|error| SystemWireError::InvalidJson(error.to_string()))?;
    if bytes.len() > MAX_SYSTEM_DOCUMENT_BYTES {
        return Err(SystemWireError::DocumentTooLarge);
    }
    Ok(bytes)
}

pub(crate) fn decode_document<T: DeserializeOwned>(
    kind: &str,
    schema: u16,
    bytes: &[u8],
) -> Result<T, SystemWireError> {
    if bytes.len() > MAX_SYSTEM_DOCUMENT_BYTES {
        return Err(SystemWireError::DocumentTooLarge);
    }
    let envelope: Envelope<T> = serde_json::from_slice(bytes)
        .map_err(|error| SystemWireError::InvalidJson(error.to_string()))?;
    if envelope.wire_version != SYSTEM_WIRE_ENVELOPE_VERSION {
        return Err(SystemWireError::UnsupportedEnvelope(envelope.wire_version));
    }
    if envelope.kind != kind {
        return Err(SystemWireError::WrongKind {
            expected: kind.to_owned(),
            actual: envelope.kind,
        });
    }
    if envelope.schema != schema {
        return Err(SystemWireError::UnsupportedDocumentSchema {
            kind: kind.to_owned(),
            schema: envelope.schema,
        });
    }
    Ok(envelope.object)
}

pub(crate) fn ensure_canonical<T: Serialize>(
    kind: &str,
    schema: u16,
    object: &T,
    original: &[u8],
) -> Result<(), SystemWireError> {
    let canonical = encode_document(kind, schema, object)?;
    if canonical != original {
        return Err(SystemWireError::NonCanonicalEncoding);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{decode_document, encode_document, SystemWireError};
    use serde::{Deserialize, Serialize};

    #[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
    struct Sample {
        value: u64,
    }

    #[test]
    fn document_schema_is_independent_from_the_envelope() {
        let sample = Sample { value: 7 };
        let bytes = encode_document("sample", 3, &sample).expect("encode sample");
        assert_eq!(
            decode_document::<Sample>("sample", 3, &bytes),
            Ok(sample.clone())
        );
        assert_eq!(
            decode_document::<Sample>("sample", 4, &bytes),
            Err(SystemWireError::UnsupportedDocumentSchema {
                kind: "sample".to_owned(),
                schema: 3,
            })
        );
    }
}
