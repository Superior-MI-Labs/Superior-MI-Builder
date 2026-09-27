use std::collections::BTreeSet;

use smi_ir::{
    DefinitionRegistry, FieldName, GraphDelta, GraphOperation, InputEndpoint, InstanceId,
    ModuleInstance, ModuleKey, OutputEndpoint, Route, SystemGraph,
};

use super::support::{
    build_delta, ensure_instance_absent, ensure_route_absent, generated_instance_id,
    generated_route_id, validate_base,
};
use super::ConstructionError;

/// One named stage in a [`LinearDataPipeline`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PipelineStage {
    label: FieldName,
    module: ModuleKey,
}

impl PipelineStage {
    #[must_use]
    pub const fn new(label: FieldName, module: ModuleKey) -> Self {
        Self { label, module }
    }

    #[must_use]
    pub const fn label(&self) -> &FieldName {
        &self.label
    }

    #[must_use]
    pub const fn module(&self) -> &ModuleKey {
        &self.module
    }
}

/// Canonical construction recipe for a closed linear dataflow chain.
///
/// The first stage has no inputs. Every later stage has exactly one input. Every non-final stage
/// has exactly one output, which is routed to the next stage's sole input. Capability requirements
/// and external effects are deliberately rejected: they need explicit construction semantics rather
/// than hidden policy inside a dataflow pattern.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LinearDataPipeline {
    scope: InstanceId,
    stages: Vec<PipelineStage>,
}

impl LinearDataPipeline {
    /// Creates a pipeline recipe with stable stage labels.
    ///
    /// # Errors
    /// Returns [`ConstructionError::TooFewPipelineStages`] for fewer than two stages or
    /// [`ConstructionError::DuplicateStageLabel`] when labels are not unique.
    pub fn new(scope: InstanceId, stages: Vec<PipelineStage>) -> Result<Self, ConstructionError> {
        if stages.len() < 2 {
            return Err(ConstructionError::TooFewPipelineStages);
        }
        let mut labels = BTreeSet::new();
        for stage in &stages {
            if !labels.insert(stage.label.clone()) {
                return Err(ConstructionError::DuplicateStageLabel {
                    label: stage.label.clone(),
                });
            }
        }
        Ok(Self { scope, stages })
    }

    #[must_use]
    pub const fn scope(&self) -> &InstanceId {
        &self.scope
    }

    #[must_use]
    pub fn stages(&self) -> &[PipelineStage] {
        &self.stages
    }

    /// Expands this pattern to an ordinary version-bound [`GraphDelta`].
    ///
    /// Pattern identity is intentionally absent from the result. Once expanded, System IR contains
    /// only ordinary instances and routes.
    ///
    /// # Errors
    /// Returns [`ConstructionError`] when the base graph is invalid, a module is unavailable, the
    /// pipeline shape/type contract is not satisfied, generated identities collide, or canonical
    /// delta construction fails.
    pub fn expand(
        &self,
        graph: &SystemGraph,
        registry: &DefinitionRegistry,
    ) -> Result<GraphDelta, ConstructionError> {
        validate_base(graph, registry)?;

        let mut instances = Vec::with_capacity(self.stages.len());
        let mut manifests = Vec::with_capacity(self.stages.len());
        for stage in &self.stages {
            let manifest = registry.resolve_module(&stage.module).ok_or_else(|| {
                ConstructionError::UnknownModule {
                    module: stage.module.clone(),
                }
            })?;
            if !manifest.requires().is_empty() {
                return Err(ConstructionError::PipelineCapabilityRequirements {
                    stage: stage.label.clone(),
                    count: manifest.requires().len(),
                });
            }
            if !manifest.effects().is_empty() {
                return Err(ConstructionError::PipelineEffects {
                    stage: stage.label.clone(),
                    count: manifest.effects().len(),
                });
            }
            let instance = generated_instance_id(&self.scope, "stage", stage.label.as_str())?;
            ensure_instance_absent(graph, &instance)?;
            instances.push(instance);
            manifests.push(manifest);
        }

        let first_manifest = manifests[0];
        if !first_manifest.inputs().is_empty() {
            return Err(ConstructionError::PipelineSourceHasInputs {
                stage: self.stages[0].label.clone(),
                count: first_manifest.inputs().len(),
            });
        }

        let mut operations = Vec::with_capacity(self.stages.len() * 2 - 1);
        for (stage, instance) in self.stages.iter().zip(&instances) {
            operations.push(GraphOperation::AddInstance(ModuleInstance::new(
                instance.clone(),
                stage.module.clone(),
            )));
        }

        for index in 0..(self.stages.len() - 1) {
            let source_stage = &self.stages[index];
            let destination_stage = &self.stages[index + 1];
            let source_manifest = manifests[index];
            let destination_manifest = manifests[index + 1];

            if source_manifest.outputs().len() != 1 {
                return Err(ConstructionError::PipelineOutputArity {
                    stage: source_stage.label.clone(),
                    count: source_manifest.outputs().len(),
                });
            }
            if destination_manifest.inputs().len() != 1 {
                return Err(ConstructionError::PipelineInputArity {
                    stage: destination_stage.label.clone(),
                    count: destination_manifest.inputs().len(),
                });
            }

            let output = &source_manifest.outputs()[0];
            let input = &destination_manifest.inputs()[0];
            if output.value_type() != input.value_type() {
                return Err(ConstructionError::PipelineTypeMismatch {
                    from_stage: source_stage.label.clone(),
                    to_stage: destination_stage.label.clone(),
                    output: output.value_type().clone(),
                    input: input.value_type().clone(),
                });
            }

            let route = generated_route_id(
                &self.scope,
                source_stage.label.as_str(),
                destination_stage.label.as_str(),
            )?;
            ensure_route_absent(graph, &route)?;
            operations.push(GraphOperation::AddRoute(Route::new(
                route,
                OutputEndpoint::new(instances[index].clone(), output.name().clone()),
                InputEndpoint::new(instances[index + 1].clone(), input.name().clone()),
            )));
        }

        build_delta(graph, operations)
    }
}
