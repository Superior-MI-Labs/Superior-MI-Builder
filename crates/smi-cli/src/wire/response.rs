use serde::{Deserialize, Serialize};
use smi_compiler::{CatalogEntry, ToolsmithReason};
use smi_ir::{
    CapabilityDescriptor, CapabilityRef, ContractDescriptor, EffectDescriptor, EffectRef,
    FieldName, GraphDelta, GraphRevision, InstanceId, ModuleKey, ModuleManifest, RuntimeValue,
    StateDescriptor,
};
use smi_runtime::TraceEvent;

use crate::BuilderBundle;

use super::BuilderWireError;

pub const BUILDER_RESPONSE_SCHEMA: u16 = 1;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum WireCatalogEntry {
    Contract {
        descriptor: ContractDescriptor,
    },
    Capability {
        descriptor: CapabilityDescriptor,
        providers: Vec<ModuleKey>,
    },
    Effect {
        descriptor: EffectDescriptor,
    },
    State {
        descriptor: StateDescriptor,
    },
    Module {
        key: ModuleKey,
        manifest: Box<ModuleManifest>,
    },
}

impl From<CatalogEntry> for WireCatalogEntry {
    fn from(value: CatalogEntry) -> Self {
        match value {
            CatalogEntry::Contract(descriptor) => Self::Contract { descriptor },
            CatalogEntry::Capability {
                descriptor,
                providers,
            } => Self::Capability {
                descriptor,
                providers,
            },
            CatalogEntry::Effect(descriptor) => Self::Effect { descriptor },
            CatalogEntry::State(descriptor) => Self::State { descriptor },
            CatalogEntry::Module { key, manifest } => Self::Module { key, manifest },
        }
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "reason", rename_all = "snake_case", deny_unknown_fields)]
pub enum WireToolsmithReason {
    CapabilityDefinitionMissing,
    CapabilityContractMissing { contract: smi_ir::ContractRef },
    ProviderModuleMissing,
}

impl From<&ToolsmithReason> for WireToolsmithReason {
    fn from(value: &ToolsmithReason) -> Self {
        match value {
            ToolsmithReason::CapabilityDefinitionMissing => Self::CapabilityDefinitionMissing,
            ToolsmithReason::CapabilityContractMissing { contract } => {
                Self::CapabilityContractMissing {
                    contract: contract.clone(),
                }
            }
            ToolsmithReason::ProviderModuleMissing => Self::ProviderModuleMissing,
        }
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct WireDiagnostic {
    code: String,
    message: String,
}

impl WireDiagnostic {
    #[must_use]
    pub fn new(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
        }
    }

    #[must_use]
    pub fn code(&self) -> &str {
        &self.code
    }

    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct WireInstanceOutputs {
    pub(super) instance: InstanceId,
    pub(super) values: Vec<(FieldName, RuntimeValue)>,
}

impl WireInstanceOutputs {
    #[must_use]
    pub const fn instance(&self) -> &InstanceId {
        &self.instance
    }

    #[must_use]
    pub fn values(&self) -> &[(FieldName, RuntimeValue)] {
        &self.values
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct WireStateCell {
    pub(super) instance: InstanceId,
    pub(super) slot: FieldName,
    pub(super) value: RuntimeValue,
}

impl WireStateCell {
    #[must_use]
    pub const fn instance(&self) -> &InstanceId {
        &self.instance
    }

    #[must_use]
    pub const fn slot(&self) -> &FieldName {
        &self.slot
    }

    #[must_use]
    pub const fn value(&self) -> &RuntimeValue {
        &self.value
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "event", rename_all = "snake_case", deny_unknown_fields)]
pub enum WireTraceEvent {
    RunStarted {
        source_revision: GraphRevision,
        program_sha256: smi_ir::Sha256Digest,
    },
    InstanceStarted {
        instance: InstanceId,
    },
    StateRead {
        instance: InstanceId,
        slot: FieldName,
        value: RuntimeValue,
    },
    StateWrite {
        instance: InstanceId,
        slot: FieldName,
        previous: Option<RuntimeValue>,
        value: RuntimeValue,
    },
    EffectCall {
        instance: InstanceId,
        effect: EffectRef,
        arguments: Vec<RuntimeValue>,
        results: Vec<RuntimeValue>,
    },
    InstanceCompleted {
        instance: InstanceId,
        outputs: Vec<(FieldName, RuntimeValue)>,
    },
    Cancelled,
    RunCompleted,
}

impl From<&TraceEvent> for WireTraceEvent {
    fn from(value: &TraceEvent) -> Self {
        match value {
            TraceEvent::RunStarted {
                source_revision,
                program_sha256,
            } => Self::RunStarted {
                source_revision: source_revision.clone(),
                program_sha256: program_sha256.clone(),
            },
            TraceEvent::InstanceStarted { instance } => Self::InstanceStarted {
                instance: instance.clone(),
            },
            TraceEvent::StateRead {
                instance,
                slot,
                value,
            } => Self::StateRead {
                instance: instance.clone(),
                slot: slot.clone(),
                value: value.clone(),
            },
            TraceEvent::StateWrite {
                instance,
                slot,
                previous,
                value,
            } => Self::StateWrite {
                instance: instance.clone(),
                slot: slot.clone(),
                previous: previous.clone(),
                value: value.clone(),
            },
            TraceEvent::EffectCall {
                instance,
                effect,
                arguments,
                results,
            } => Self::EffectCall {
                instance: instance.clone(),
                effect: effect.clone(),
                arguments: arguments.clone(),
                results: results.clone(),
            },
            TraceEvent::InstanceCompleted { instance, outputs } => Self::InstanceCompleted {
                instance: instance.clone(),
                outputs: outputs.clone(),
            },
            TraceEvent::Cancelled => Self::Cancelled,
            TraceEvent::RunCompleted => Self::RunCompleted,
        }
    }
}

/// Stable structured response for agent automation.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "status", rename_all = "snake_case", deny_unknown_fields)]
pub enum BuilderResponse {
    Catalog {
        entries: Vec<WireCatalogEntry>,
        truncated: bool,
    },
    CapabilityAvailable {
        capability: CapabilityRef,
        providers: Vec<ModuleKey>,
    },
    ToolsmithRequired {
        capability: CapabilityRef,
        reason: WireToolsmithReason,
    },
    Proposal {
        delta: GraphDelta,
    },
    Verification {
        revision: GraphRevision,
        valid: bool,
        diagnostics: Vec<WireDiagnostic>,
    },
    Simulation {
        revision: GraphRevision,
        outputs: Vec<WireInstanceOutputs>,
        final_state: Vec<WireStateCell>,
        trace: Vec<WireTraceEvent>,
    },
    Applied {
        revision: GraphRevision,
        bundle: Box<BuilderBundle>,
    },
    Error {
        code: String,
        message: String,
    },
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct BuilderResponseDocument {
    schema_version: u16,
    response: BuilderResponse,
}

impl BuilderResponseDocument {
    #[must_use]
    pub const fn new(response: BuilderResponse) -> Self {
        Self {
            schema_version: BUILDER_RESPONSE_SCHEMA,
            response,
        }
    }

    #[must_use]
    pub const fn response(&self) -> &BuilderResponse {
        &self.response
    }

    #[must_use]
    pub fn from_error(error: &BuilderWireError) -> Self {
        Self::new(BuilderResponse::Error {
            code: error.code().to_owned(),
            message: error.to_string(),
        })
    }
}
