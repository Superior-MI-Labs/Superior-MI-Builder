use smi_ir::{CapabilityRef, FieldName, GraphRevision, InstanceId};

/// How one capability requirement acquired its provider.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ResolutionSource {
    /// The `SystemGraph` explicitly names the provider for this requirement slot.
    Explicit,
    /// Exactly one compatible provider existed, so no policy choice was required.
    UniqueProvider,
}

/// One resolved provider assignment for a named capability requirement slot.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedCapabilityBinding {
    consumer: InstanceId,
    slot: FieldName,
    capability: CapabilityRef,
    provider: InstanceId,
    source: ResolutionSource,
}

impl ResolvedCapabilityBinding {
    #[must_use]
    pub const fn new(
        consumer: InstanceId,
        slot: FieldName,
        capability: CapabilityRef,
        provider: InstanceId,
        source: ResolutionSource,
    ) -> Self {
        Self {
            consumer,
            slot,
            capability,
            provider,
            source,
        }
    }

    #[must_use]
    pub const fn consumer(&self) -> &InstanceId {
        &self.consumer
    }

    #[must_use]
    pub const fn slot(&self) -> &FieldName {
        &self.slot
    }

    #[must_use]
    pub const fn capability(&self) -> &CapabilityRef {
        &self.capability
    }

    #[must_use]
    pub const fn provider(&self) -> &InstanceId {
        &self.provider
    }

    #[must_use]
    pub const fn source(&self) -> ResolutionSource {
        self.source
    }
}

/// Deterministic semantic provider resolution for one exact graph revision.
///
/// This is derived data, not System IR and not an execution/deployment plan.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CapabilityResolution {
    graph_revision: GraphRevision,
    bindings: Vec<ResolvedCapabilityBinding>,
}

impl CapabilityResolution {
    #[must_use]
    pub const fn new(
        graph_revision: GraphRevision,
        bindings: Vec<ResolvedCapabilityBinding>,
    ) -> Self {
        Self {
            graph_revision,
            bindings,
        }
    }

    #[must_use]
    pub const fn graph_revision(&self) -> &GraphRevision {
        &self.graph_revision
    }

    #[must_use]
    pub fn bindings(&self) -> &[ResolvedCapabilityBinding] {
        &self.bindings
    }
}
