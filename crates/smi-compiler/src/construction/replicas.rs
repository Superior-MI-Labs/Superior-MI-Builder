use smi_ir::{
    DefinitionRegistry, GraphDelta, GraphOperation, InstanceId, ModuleInstance, ModuleKey,
    SystemGraph,
};

use super::support::{build_delta, ensure_instance_absent, generated_instance_id, validate_base};
use super::ConstructionError;

/// Construction recipe for deterministic independent copies of one closed module.
///
/// Replicas may own instance-local state, but they must have no graph inputs, capability
/// requirements, or external effects. This keeps the recipe independent and directly executable by
/// the current reference target without granting authority implicitly.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IndependentReplicas {
    scope: InstanceId,
    module: ModuleKey,
    count: u16,
}

impl IndependentReplicas {
    /// Creates an independent-replica recipe.
    ///
    /// # Errors
    /// Returns [`ConstructionError::ZeroReplicas`] when `count` is zero.
    pub fn new(
        scope: InstanceId,
        module: ModuleKey,
        count: u16,
    ) -> Result<Self, ConstructionError> {
        if count == 0 {
            return Err(ConstructionError::ZeroReplicas);
        }
        Ok(Self {
            scope,
            module,
            count,
        })
    }

    #[must_use]
    pub const fn scope(&self) -> &InstanceId {
        &self.scope
    }

    #[must_use]
    pub const fn module(&self) -> &ModuleKey {
        &self.module
    }

    #[must_use]
    pub const fn count(&self) -> u16 {
        self.count
    }

    /// Expands independent replicas to ordinary `AddInstance` operations.
    ///
    /// # Errors
    /// Returns [`ConstructionError`] when the base graph/module is invalid, the module is not closed
    /// and authority-free for this recipe, generated identities collide, or delta construction
    /// fails.
    pub fn expand(
        &self,
        graph: &SystemGraph,
        registry: &DefinitionRegistry,
    ) -> Result<GraphDelta, ConstructionError> {
        validate_base(graph, registry)?;
        let manifest = registry.resolve_module(&self.module).ok_or_else(|| {
            ConstructionError::UnknownModule {
                module: self.module.clone(),
            }
        })?;
        if !manifest.inputs().is_empty()
            || !manifest.requires().is_empty()
            || !manifest.effects().is_empty()
        {
            return Err(ConstructionError::ReplicaModuleNotIndependent {
                inputs: manifest.inputs().len(),
                requirements: manifest.requires().len(),
                effects: manifest.effects().len(),
            });
        }

        let mut operations = Vec::with_capacity(usize::from(self.count));
        for index in 0..self.count {
            let leaf = format!("r{index:04}");
            let instance = generated_instance_id(&self.scope, "replica", &leaf)?;
            ensure_instance_absent(graph, &instance)?;
            operations.push(GraphOperation::AddInstance(ModuleInstance::new(
                instance,
                self.module.clone(),
            )));
        }
        build_delta(graph, operations)
    }
}
