use core::fmt;

use smi_ir::{
    EffectRef, FieldName, GraphDeltaError, GraphError, InstanceId, ModuleKey, NameError, RouteId,
    SystemWireError, ValueType,
};

/// Failure to expand a concrete construction recipe into canonical System IR operations.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ConstructionError {
    TooFewPipelineStages,
    DuplicateStageLabel {
        label: FieldName,
    },
    ZeroReplicas,
    EmptyEffectGrantSet,
    DuplicateEffectGrantRequest {
        effect: EffectRef,
    },
    InvalidBaseGraph(GraphError),
    Revision(SystemWireError),
    Delta(GraphDeltaError),
    UnknownModule {
        module: ModuleKey,
    },
    GeneratedInstanceId {
        value: String,
        error: NameError,
    },
    GeneratedRouteId {
        value: String,
        error: NameError,
    },
    InstanceCollision {
        instance: InstanceId,
    },
    RouteCollision {
        route: RouteId,
    },
    PipelineSourceHasInputs {
        stage: FieldName,
        count: usize,
    },
    PipelineInputArity {
        stage: FieldName,
        count: usize,
    },
    PipelineOutputArity {
        stage: FieldName,
        count: usize,
    },
    PipelineTypeMismatch {
        from_stage: FieldName,
        to_stage: FieldName,
        output: ValueType,
        input: ValueType,
    },
    PipelineCapabilityRequirements {
        stage: FieldName,
        count: usize,
    },
    PipelineEffects {
        stage: FieldName,
        count: usize,
    },
    ReplicaModuleNotIndependent {
        inputs: usize,
        requirements: usize,
        effects: usize,
    },
    EffectGrantSetMismatch {
        declared: Vec<EffectRef>,
        requested: Vec<EffectRef>,
    },
}

impl fmt::Display for ConstructionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooFewPipelineStages => {
                formatter.write_str("linear data pipeline requires at least two stages")
            }
            Self::DuplicateStageLabel { label } => {
                write!(formatter, "pipeline stage label '{label}' is duplicated")
            }
            Self::ZeroReplicas => formatter.write_str("independent replica count must be non-zero"),
            Self::EmptyEffectGrantSet => {
                formatter.write_str("explicit effect instance requires at least one grant")
            }
            Self::DuplicateEffectGrantRequest { effect } => {
                write!(formatter, "effect grant request '{effect}' is duplicated")
            }
            Self::InvalidBaseGraph(error) => {
                write!(formatter, "base SystemGraph is invalid: {error}")
            }
            Self::Revision(error) => {
                write!(formatter, "cannot identify base graph revision: {error}")
            }
            Self::Delta(error) => write!(formatter, "cannot build GraphDelta: {error}"),
            Self::UnknownModule { module } => {
                write!(
                    formatter,
                    "construction references unavailable module '{module}'"
                )
            }
            Self::GeneratedInstanceId { value, error } => {
                write!(
                    formatter,
                    "generated instance id '{value}' is invalid: {error}"
                )
            }
            Self::GeneratedRouteId { value, error } => {
                write!(
                    formatter,
                    "generated route id '{value}' is invalid: {error}"
                )
            }
            Self::InstanceCollision { instance } => {
                write!(formatter, "generated instance '{instance}' already exists")
            }
            Self::RouteCollision { route } => {
                write!(formatter, "generated route '{route}' already exists")
            }
            Self::PipelineSourceHasInputs { stage, count } => {
                write!(
                    formatter,
                    "pipeline source stage '{stage}' has {count} inputs; expected 0"
                )
            }
            Self::PipelineInputArity { stage, count } => {
                write!(
                    formatter,
                    "pipeline stage '{stage}' has {count} inputs; expected exactly 1"
                )
            }
            Self::PipelineOutputArity { stage, count } => {
                write!(formatter, "pipeline stage '{stage}' has {count} outputs; expected exactly 1 before the final stage")
            }
            Self::PipelineTypeMismatch {
                from_stage,
                to_stage,
                output,
                input,
            } => {
                write!(formatter, "pipeline route '{from_stage}' -> '{to_stage}' has incompatible types {output:?} -> {input:?}")
            }
            Self::PipelineCapabilityRequirements { stage, count } => {
                write!(formatter, "pipeline stage '{stage}' has {count} capability requirements; LinearDataPipeline has no hidden capability-binding policy")
            }
            Self::PipelineEffects { stage, count } => {
                write!(formatter, "pipeline stage '{stage}' declares {count} effects; LinearDataPipeline never grants authority implicitly")
            }
            Self::ReplicaModuleNotIndependent {
                inputs,
                requirements,
                effects,
            } => {
                write!(formatter, "replica module is not independent: inputs={inputs}, requirements={requirements}, effects={effects}")
            }
            Self::EffectGrantSetMismatch {
                declared,
                requested,
            } => {
                write!(formatter, "explicit effect grants do not exactly match declared R1 effects: declared={declared:?}, requested={requested:?}")
            }
        }
    }
}

impl std::error::Error for ConstructionError {}
