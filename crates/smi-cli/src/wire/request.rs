use serde::{Deserialize, Serialize};
use smi_compiler::CatalogKind;
use smi_ir::{
    CapabilityRef, EffectRef, FieldName, GraphDelta, InstanceId, ModuleKey, RuntimeValue,
};

pub const BUILDER_REQUEST_SCHEMA: u16 = 1;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum WireCatalogKind {
    Contract,
    Capability,
    Effect,
    State,
    Module,
}

impl From<WireCatalogKind> for CatalogKind {
    fn from(value: WireCatalogKind) -> Self {
        match value {
            WireCatalogKind::Contract => Self::Contract,
            WireCatalogKind::Capability => Self::Capability,
            WireCatalogKind::Effect => Self::Effect,
            WireCatalogKind::State => Self::State,
            WireCatalogKind::Module => Self::Module,
        }
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PipelineStageSpec {
    pub(super) label: FieldName,
    pub(super) module: ModuleKey,
}

impl PipelineStageSpec {
    #[must_use]
    pub const fn new(label: FieldName, module: ModuleKey) -> Self {
        Self { label, module }
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct StateSeedSpec {
    pub(super) instance: InstanceId,
    pub(super) slot: FieldName,
    pub(super) value: RuntimeValue,
}

impl StateSeedSpec {
    #[must_use]
    pub const fn new(instance: InstanceId, slot: FieldName, value: RuntimeValue) -> Self {
        Self {
            instance,
            slot,
            value,
        }
    }
}

/// One bounded structured command accepted by the AI Builder transport.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "command", rename_all = "snake_case", deny_unknown_fields)]
pub enum BuilderCommand {
    Catalog {
        kind: WireCatalogKind,
        prefix: Option<String>,
        limit: usize,
    },
    Capability {
        capability: CapabilityRef,
    },
    ComposePipeline {
        scope: InstanceId,
        stages: Vec<PipelineStageSpec>,
    },
    ComposeReplicas {
        scope: InstanceId,
        module: ModuleKey,
        count: u16,
    },
    ComposeEffect {
        instance: InstanceId,
        module: ModuleKey,
        grants: Vec<EffectRef>,
    },
    VerifyDelta {
        delta: GraphDelta,
    },
    SimulateDelta {
        delta: GraphDelta,
        state_seeds: Vec<StateSeedSpec>,
    },
    ApplyVerifiedDelta {
        delta: GraphDelta,
    },
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct BuilderRequestDocument {
    pub(super) schema_version: u16,
    pub(super) request: BuilderCommand,
}

impl BuilderRequestDocument {
    #[must_use]
    pub const fn new(request: BuilderCommand) -> Self {
        Self {
            schema_version: BUILDER_REQUEST_SCHEMA,
            request,
        }
    }

    #[must_use]
    pub const fn schema_version(&self) -> u16 {
        self.schema_version
    }

    #[must_use]
    pub const fn request(&self) -> &BuilderCommand {
        &self.request
    }
}
