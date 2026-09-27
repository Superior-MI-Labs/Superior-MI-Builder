use core::fmt;

use smi_ir::{
    CapabilityRef, ContractRef, EffectRef, FieldName, InstanceId, RouteId, StateRef, ValueType,
};

/// Semantic owner whose declared contract is unavailable from the definition registry.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ContractOwner {
    Capability(CapabilityRef),
    Effect(EffectRef),
}

/// Stable machine-readable verifier diagnostic.
///
/// Variants carry structured identities rather than preformatted prose so callers can render human,
/// CLI, or future machine-facing diagnostics without parsing strings.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Diagnostic {
    StructuralGraph {
        message: String,
    },
    GraphRevisionUnavailable {
        message: String,
    },
    RouteTypeMismatch {
        route: RouteId,
        source: ValueType,
        destination: ValueType,
    },
    MissingContractDefinition {
        contract: ContractRef,
        owner: ContractOwner,
    },
    MissingProvidedCapabilityDefinition {
        instance: InstanceId,
        capability: CapabilityRef,
    },
    MissingRequiredCapabilityDefinition {
        instance: InstanceId,
        slot: FieldName,
        capability: CapabilityRef,
    },
    MissingEffectDefinition {
        instance: InstanceId,
        effect: EffectRef,
    },
    MissingEffectGrant {
        instance: InstanceId,
        effect: EffectRef,
    },
    MissingStateDefinition {
        instance: InstanceId,
        slot: FieldName,
        state: StateRef,
    },
    ExplicitProviderDoesNotProvideCapability {
        consumer: InstanceId,
        slot: FieldName,
        provider: InstanceId,
        capability: CapabilityRef,
    },
    MissingCapabilityProvider {
        consumer: InstanceId,
        slot: FieldName,
        capability: CapabilityRef,
    },
    AmbiguousCapabilityProvider {
        consumer: InstanceId,
        slot: FieldName,
        capability: CapabilityRef,
        candidates: Vec<InstanceId>,
    },
    DataflowCycle {
        cycle: Vec<InstanceId>,
    },
    CapabilityCycle {
        cycle: Vec<InstanceId>,
    },
    MixedDependencyCycle {
        cycle: Vec<InstanceId>,
    },
}

impl Diagnostic {
    /// Stable short code suitable for tests, logs, and future machine-facing APIs.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::StructuralGraph { .. } => "E3000",
            Self::GraphRevisionUnavailable { .. } => "E3001",
            Self::RouteTypeMismatch { .. } => "E3100",
            Self::MissingContractDefinition { .. } => "E3200",
            Self::MissingProvidedCapabilityDefinition { .. } => "E3210",
            Self::MissingRequiredCapabilityDefinition { .. } => "E3211",
            Self::MissingEffectDefinition { .. } => "E3220",
            Self::MissingEffectGrant { .. } => "E3221",
            Self::MissingStateDefinition { .. } => "E3230",
            Self::ExplicitProviderDoesNotProvideCapability { .. } => "E3300",
            Self::MissingCapabilityProvider { .. } => "E3301",
            Self::AmbiguousCapabilityProvider { .. } => "E3302",
            Self::DataflowCycle { .. } => "E3400",
            Self::CapabilityCycle { .. } => "E3401",
            Self::MixedDependencyCycle { .. } => "E3402",
        }
    }
}

impl fmt::Display for ContractOwner {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Capability(capability) => write!(formatter, "capability '{capability}'"),
            Self::Effect(effect) => write!(formatter, "effect '{effect}'"),
        }
    }
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::StructuralGraph { message } => write!(formatter, "invalid SystemGraph: {message}"),
            Self::GraphRevisionUnavailable { message } => {
                write!(formatter, "graph revision is unavailable: {message}")
            }
            Self::RouteTypeMismatch {
                route,
                source,
                destination,
            } => write!(
                formatter,
                "route '{route}' has incompatible types {source:?} -> {destination:?}"
            ),
            Self::MissingContractDefinition { contract, owner } => write!(
                formatter,
                "contract '{contract}' required by {owner} is missing from the definition registry"
            ),
            Self::MissingProvidedCapabilityDefinition {
                instance,
                capability,
            } => write!(
                formatter,
                "instance '{instance}' provides undefined capability '{capability}'"
            ),
            Self::MissingRequiredCapabilityDefinition {
                instance,
                slot,
                capability,
            } => write!(
                formatter,
                "instance '{instance}' requirement '{slot}' references undefined capability '{capability}'"
            ),
            Self::MissingEffectDefinition { instance, effect } => write!(
                formatter,
                "instance '{instance}' declares undefined effect '{effect}'"
            ),
            Self::MissingEffectGrant { instance, effect } => write!(
                formatter,
                "instance '{instance}' is missing explicit grant for effect '{effect}'"
            ),
            Self::MissingStateDefinition {
                instance,
                slot,
                state,
            } => write!(
                formatter,
                "instance '{instance}' state slot '{slot}' references undefined state '{state}'"
            ),
            Self::ExplicitProviderDoesNotProvideCapability {
                consumer,
                slot,
                provider,
                capability,
            } => write!(
                formatter,
                "explicit provider '{provider}' for '{consumer}.{slot}' does not provide '{capability}'"
            ),
            Self::MissingCapabilityProvider {
                consumer,
                slot,
                capability,
            } => write!(
                formatter,
                "capability requirement '{consumer}.{slot}' has no active provider for '{capability}'"
            ),
            Self::AmbiguousCapabilityProvider {
                consumer,
                slot,
                capability,
                candidates,
            } => write!(
                formatter,
                "capability requirement '{consumer}.{slot}' for '{capability}' is ambiguous across {candidates:?}"
            ),
            Self::DataflowCycle { cycle } => {
                write!(formatter, "dataflow dependency cycle detected: {cycle:?}")
            }
            Self::CapabilityCycle { cycle } => {
                write!(formatter, "capability dependency cycle detected: {cycle:?}")
            }
            Self::MixedDependencyCycle { cycle } => {
                write!(formatter, "mixed structural dependency cycle detected: {cycle:?}")
            }
        }
    }
}
