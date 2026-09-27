#![doc = "Bounded AI-facing orchestration and transport for Superior MI Builder."]

mod agent;
mod bundle;
mod wire;

pub use agent::{AgentBuilder, AgentError, SimulationResult, StateSeed};
pub use bundle::{
    ArtifactPayload, BuilderBundle, BuilderWorkspace, WorkspaceError, BUILDER_BUNDLE_SCHEMA,
};
pub use wire::{
    execute_request, BuilderCommand, BuilderRequestDocument, BuilderResponse,
    BuilderResponseDocument, BuilderWireError, PipelineStageSpec, StateSeedSpec, WireCatalogEntry,
    WireCatalogKind, WireDiagnostic, WireInstanceOutputs, WireStateCell, WireToolsmithReason,
    WireTraceEvent, BUILDER_REQUEST_SCHEMA, BUILDER_RESPONSE_SCHEMA,
};
