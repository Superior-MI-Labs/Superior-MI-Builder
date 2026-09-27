use smi_ir::{
    DefinitionRegistry, EffectGrant, EffectRef, GraphDelta, GraphOperation, InstanceId,
    ModuleInstance, ModuleKey, SystemGraph,
};

use super::support::{build_delta, ensure_instance_absent, validate_base};
use super::ConstructionError;

/// Construction recipe for one module instance with an explicit complete effect-grant set.
///
/// The caller must name every effect to authorize. The recipe never infers or silently grants
/// authority from the module manifest.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExplicitEffectInstance {
    instance: InstanceId,
    module: ModuleKey,
    effects: Vec<EffectRef>,
}

impl ExplicitEffectInstance {
    /// Creates an explicitly authorized effectful instance recipe.
    ///
    /// Effect order is canonicalized because grants are set-like. Duplicates remain an error rather
    /// than being silently discarded.
    ///
    /// # Errors
    /// Returns [`ConstructionError::EmptyEffectGrantSet`] when no effects are supplied or
    /// [`ConstructionError::DuplicateEffectGrantRequest`] when an effect appears more than once.
    pub fn new(
        instance: InstanceId,
        module: ModuleKey,
        mut effects: Vec<EffectRef>,
    ) -> Result<Self, ConstructionError> {
        if effects.is_empty() {
            return Err(ConstructionError::EmptyEffectGrantSet);
        }
        effects.sort();
        for pair in effects.windows(2) {
            if pair[0] == pair[1] {
                return Err(ConstructionError::DuplicateEffectGrantRequest {
                    effect: pair[0].clone(),
                });
            }
        }
        Ok(Self {
            instance,
            module,
            effects,
        })
    }

    #[must_use]
    pub const fn instance(&self) -> &InstanceId {
        &self.instance
    }

    #[must_use]
    pub const fn module(&self) -> &ModuleKey {
        &self.module
    }

    #[must_use]
    pub fn effects(&self) -> &[EffectRef] {
        &self.effects
    }

    /// Expands one instance plus its explicit effect grants to a [`GraphDelta`].
    ///
    /// # Errors
    /// Returns [`ConstructionError`] when the base graph/module is invalid, the requested grants do
    /// not exactly match the module's declared R1 effect set, the instance collides, or delta
    /// construction fails.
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
        ensure_instance_absent(graph, &self.instance)?;
        if manifest.effects() != self.effects.as_slice() {
            return Err(ConstructionError::EffectGrantSetMismatch {
                declared: manifest.effects().to_vec(),
                requested: self.effects.clone(),
            });
        }

        let mut operations = Vec::with_capacity(1 + self.effects.len());
        operations.push(GraphOperation::AddInstance(ModuleInstance::new(
            self.instance.clone(),
            self.module.clone(),
        )));
        for effect in &self.effects {
            operations.push(GraphOperation::GrantEffect(EffectGrant::new(
                self.instance.clone(),
                effect.clone(),
            )));
        }
        build_delta(graph, operations)
    }
}
