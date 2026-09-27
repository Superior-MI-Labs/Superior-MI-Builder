use core::fmt;
use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::artifact::Sha256Digest;
use crate::identity::{EffectRef, NameError, QualifiedName};
use crate::module_manifest::ModuleKey;
use crate::registry::DefinitionRegistry;
use crate::system_wire::{decode_document, encode_document, ensure_canonical, SystemWireError};
use crate::types::FieldName;

const GRAPH_DOCUMENT_KIND: &str = "system_graph";
const GRAPH_DOCUMENT_SCHEMA: u16 = 1;
const DELTA_DOCUMENT_KIND: &str = "graph_delta";
const DELTA_DOCUMENT_SCHEMA: u16 = 1;
const MAX_GRAPH_ITEMS: usize = 100_000;
const MAX_DELTA_OPERATIONS: usize = 16_384;

macro_rules! define_graph_id {
    ($name:ident, $doc:literal) => {
        #[doc = $doc]
        #[derive(Clone, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
        #[serde(transparent)]
        pub struct $name(QualifiedName);

        impl $name {
            /// Creates a validated graph-local identifier.
            ///
            /// # Errors
            /// Returns [`NameError`] when the identifier is not canonical.
            pub fn new(value: impl Into<String>) -> Result<Self, NameError> {
                QualifiedName::new(value).map(Self)
            }

            #[must_use]
            pub fn as_str(&self) -> &str {
                self.0.as_str()
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                self.0.fmt(formatter)
            }
        }
    };
}

define_graph_id!(
    SystemId,
    "Stable identity of one composed System IR definition lineage."
);
define_graph_id!(InstanceId, "Graph-local identity of one module instance.");
define_graph_id!(
    RouteId,
    "Graph-local identity of one explicit dataflow route."
);

/// Content-derived immutable revision identity for one canonical `SystemGraph`.
#[derive(Clone, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(transparent)]
pub struct GraphRevision(Sha256Digest);

impl GraphRevision {
    #[must_use]
    pub const fn new(digest: Sha256Digest) -> Self {
        Self(digest)
    }

    #[must_use]
    pub const fn digest(&self) -> &Sha256Digest {
        &self.0
    }
}

impl fmt::Display for GraphRevision {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

/// One exact module implementation placed into a `SystemGraph`.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ModuleInstance {
    id: InstanceId,
    module: ModuleKey,
}

impl ModuleInstance {
    #[must_use]
    pub const fn new(id: InstanceId, module: ModuleKey) -> Self {
        Self { id, module }
    }

    #[must_use]
    pub const fn id(&self) -> &InstanceId {
        &self.id
    }

    #[must_use]
    pub const fn module(&self) -> &ModuleKey {
        &self.module
    }
}

/// Source endpoint of a route. Direction is encoded by the type, not a runtime flag.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct OutputEndpoint {
    instance: InstanceId,
    port: FieldName,
}

impl OutputEndpoint {
    #[must_use]
    pub const fn new(instance: InstanceId, port: FieldName) -> Self {
        Self { instance, port }
    }

    #[must_use]
    pub const fn instance(&self) -> &InstanceId {
        &self.instance
    }

    #[must_use]
    pub const fn port(&self) -> &FieldName {
        &self.port
    }
}

/// Destination endpoint of a route. Direction is encoded by the type, not a runtime flag.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct InputEndpoint {
    instance: InstanceId,
    port: FieldName,
}

impl InputEndpoint {
    #[must_use]
    pub const fn new(instance: InstanceId, port: FieldName) -> Self {
        Self { instance, port }
    }

    #[must_use]
    pub const fn instance(&self) -> &InstanceId {
        &self.instance
    }

    #[must_use]
    pub const fn port(&self) -> &FieldName {
        &self.port
    }
}

/// Explicit directed dataflow connection between two typed module ports.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Route {
    id: RouteId,
    from: OutputEndpoint,
    to: InputEndpoint,
}

impl Route {
    #[must_use]
    pub const fn new(id: RouteId, from: OutputEndpoint, to: InputEndpoint) -> Self {
        Self { id, from, to }
    }

    #[must_use]
    pub const fn id(&self) -> &RouteId {
        &self.id
    }

    #[must_use]
    pub const fn from(&self) -> &OutputEndpoint {
        &self.from
    }

    #[must_use]
    pub const fn to(&self) -> &InputEndpoint {
        &self.to
    }
}

/// Explicit binding from one named capability requirement slot to a provider instance.
///
/// The capability itself is derived from the consumer manifest's named requirement slot. Keeping
/// it out of this object prevents a binding from carrying a second, potentially contradictory copy
/// of the required capability identity.
#[derive(Clone, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CapabilityBinding {
    consumer: InstanceId,
    slot: FieldName,
    provider: InstanceId,
}

impl CapabilityBinding {
    #[must_use]
    pub const fn new(consumer: InstanceId, slot: FieldName, provider: InstanceId) -> Self {
        Self {
            consumer,
            slot,
            provider,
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
    pub const fn provider(&self) -> &InstanceId {
        &self.provider
    }
}

/// Explicit grant allowing one module instance to request one declared effect contract.
#[derive(Clone, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(deny_unknown_fields)]
pub struct EffectGrant {
    instance: InstanceId,
    effect: EffectRef,
}

impl EffectGrant {
    #[must_use]
    pub const fn new(instance: InstanceId, effect: EffectRef) -> Self {
        Self { instance, effect }
    }

    #[must_use]
    pub const fn instance(&self) -> &InstanceId {
        &self.instance
    }

    #[must_use]
    pub const fn effect(&self) -> &EffectRef {
        &self.effect
    }
}

/// Structural System IR graph. Public APIs expose inspection only; `GraphDelta` is the mutation path.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SystemGraph {
    id: SystemId,
    instances: Vec<ModuleInstance>,
    routes: Vec<Route>,
    capability_bindings: Vec<CapabilityBinding>,
    effect_grants: Vec<EffectGrant>,
}

/// Structural error in a `SystemGraph`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum GraphError {
    TooManyItems,
    NonCanonicalOrder,
    DuplicateInstance {
        instance: String,
    },
    DuplicateRoute {
        route: String,
    },
    DuplicateInputBinding {
        instance: String,
        port: String,
    },
    DuplicateCapabilityBinding {
        consumer: String,
        slot: String,
    },
    DuplicateEffectGrant {
        instance: String,
        effect: String,
    },
    DanglingRouteInstance {
        route: String,
        instance: String,
    },
    DanglingCapabilityBinding {
        consumer: String,
        slot: String,
        instance: String,
    },
    DanglingEffectGrant {
        instance: String,
    },
    UnknownModuleKey {
        instance: String,
        module: String,
    },
    MissingOutputPort {
        instance: String,
        port: String,
    },
    MissingInputPort {
        instance: String,
        port: String,
    },
    MissingRequirementSlot {
        instance: String,
        slot: String,
    },
    UndeclaredEffect {
        instance: String,
        effect: String,
    },
}

impl fmt::Display for GraphError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooManyItems => formatter.write_str("SystemGraph exceeds the R1 item limit"),
            Self::NonCanonicalOrder => {
                formatter.write_str("SystemGraph sequence is not in canonical order")
            }
            Self::DuplicateInstance { instance } => {
                write!(formatter, "duplicate module instance '{instance}'")
            }
            Self::DuplicateRoute { route } => write!(formatter, "duplicate route '{route}'"),
            Self::DuplicateInputBinding { instance, port } => {
                write!(
                    formatter,
                    "input port '{instance}.{port}' has more than one incoming route"
                )
            }
            Self::DuplicateCapabilityBinding { consumer, slot } => {
                write!(formatter, "capability requirement '{consumer}.{slot}' has more than one explicit provider")
            }
            Self::DuplicateEffectGrant { instance, effect } => {
                write!(
                    formatter,
                    "duplicate effect grant '{effect}' for instance '{instance}'"
                )
            }
            Self::DanglingRouteInstance { route, instance } => {
                write!(
                    formatter,
                    "route '{route}' references missing instance '{instance}'"
                )
            }
            Self::DanglingCapabilityBinding {
                consumer,
                slot,
                instance,
            } => {
                write!(
                    formatter,
                    "capability binding '{consumer}.{slot}' references missing instance '{instance}'"
                )
            }
            Self::DanglingEffectGrant { instance } => {
                write!(
                    formatter,
                    "effect grant references missing instance '{instance}'"
                )
            }
            Self::UnknownModuleKey { instance, module } => {
                write!(
                    formatter,
                    "instance '{instance}' references unavailable module '{module}'"
                )
            }
            Self::MissingOutputPort { instance, port } => {
                write!(
                    formatter,
                    "instance '{instance}' has no output port '{port}'"
                )
            }
            Self::MissingInputPort { instance, port } => {
                write!(
                    formatter,
                    "instance '{instance}' has no input port '{port}'"
                )
            }
            Self::MissingRequirementSlot { instance, slot } => {
                write!(
                    formatter,
                    "instance '{instance}' has no capability requirement slot '{slot}'"
                )
            }
            Self::UndeclaredEffect { instance, effect } => {
                write!(
                    formatter,
                    "instance '{instance}' does not declare effect '{effect}'"
                )
            }
        }
    }
}

impl std::error::Error for GraphError {}

impl SystemGraph {
    #[must_use]
    pub const fn empty(id: SystemId) -> Self {
        Self {
            id,
            instances: Vec::new(),
            routes: Vec::new(),
            capability_bindings: Vec::new(),
            effect_grants: Vec::new(),
        }
    }

    #[must_use]
    pub const fn id(&self) -> &SystemId {
        &self.id
    }

    #[must_use]
    pub fn instances(&self) -> &[ModuleInstance] {
        &self.instances
    }

    #[must_use]
    pub fn routes(&self) -> &[Route] {
        &self.routes
    }

    #[must_use]
    pub fn capability_bindings(&self) -> &[CapabilityBinding] {
        &self.capability_bindings
    }

    #[must_use]
    pub fn capability_binding(
        &self,
        consumer: &InstanceId,
        slot: &FieldName,
    ) -> Option<&CapabilityBinding> {
        self.capability_bindings
            .iter()
            .find(|binding| binding.consumer() == consumer && binding.slot() == slot)
    }

    #[must_use]
    pub fn effect_grants(&self) -> &[EffectGrant] {
        &self.effect_grants
    }

    #[must_use]
    pub fn instance(&self, id: &InstanceId) -> Option<&ModuleInstance> {
        self.instances
            .binary_search_by(|instance| instance.id.cmp(id))
            .ok()
            .map(|index| &self.instances[index])
    }

    /// Computes the content-derived revision of the canonical graph definition.
    ///
    /// # Errors
    /// Returns [`SystemWireError`] when the graph is invalid or cannot be canonically serialized.
    pub fn revision(&self) -> Result<GraphRevision, SystemWireError> {
        let bytes = self.to_canonical_bytes()?;
        Ok(GraphRevision::new(Sha256Digest::of_bytes(&bytes)))
    }

    /// Encodes the graph into canonical System IR bytes.
    ///
    /// # Errors
    /// Returns [`SystemWireError`] when the graph is invalid or serialization fails.
    pub fn to_canonical_bytes(&self) -> Result<Vec<u8>, SystemWireError> {
        self.validate_local()
            .map_err(|error| SystemWireError::InvalidCanonicalDocument(error.to_string()))?;
        encode_document(GRAPH_DOCUMENT_KIND, GRAPH_DOCUMENT_SCHEMA, self)
    }

    /// Decodes exactly one canonical `SystemGraph` document.
    ///
    /// # Errors
    /// Returns [`SystemWireError`] for invalid, unsupported, non-canonical, or oversized input.
    pub fn from_canonical_bytes(bytes: &[u8]) -> Result<Self, SystemWireError> {
        let value: Self = decode_document(GRAPH_DOCUMENT_KIND, GRAPH_DOCUMENT_SCHEMA, bytes)?;
        value
            .validate_local()
            .map_err(|error| SystemWireError::InvalidCanonicalDocument(error.to_string()))?;
        ensure_canonical(GRAPH_DOCUMENT_KIND, GRAPH_DOCUMENT_SCHEMA, &value, bytes)?;
        Ok(value)
    }

    /// Validates graph-local ordering, uniqueness, and referential structure without consulting a registry.
    ///
    /// # Errors
    /// Returns [`GraphError`] when a local structural invariant is violated.
    pub fn validate_local(&self) -> Result<(), GraphError> {
        if self.instances.len() > MAX_GRAPH_ITEMS
            || self.routes.len() > MAX_GRAPH_ITEMS
            || self.capability_bindings.len() > MAX_GRAPH_ITEMS
            || self.effect_grants.len() > MAX_GRAPH_ITEMS
        {
            return Err(GraphError::TooManyItems);
        }

        validate_instances(&self.instances)?;
        validate_routes(&self.routes)?;
        validate_unique_input_bindings(&self.routes)?;
        validate_capability_bindings(&self.capability_bindings)?;
        validate_effect_grants(&self.effect_grants)?;

        let instances: BTreeSet<InstanceId> = self
            .instances
            .iter()
            .map(|instance| instance.id.clone())
            .collect();
        for route in &self.routes {
            for endpoint in [route.from.instance(), route.to.instance()] {
                if !instances.contains(endpoint) {
                    return Err(GraphError::DanglingRouteInstance {
                        route: route.id.to_string(),
                        instance: endpoint.to_string(),
                    });
                }
            }
        }
        for binding in &self.capability_bindings {
            for instance in [binding.consumer(), binding.provider()] {
                if !instances.contains(instance) {
                    return Err(GraphError::DanglingCapabilityBinding {
                        consumer: binding.consumer.to_string(),
                        slot: binding.slot.to_string(),
                        instance: instance.to_string(),
                    });
                }
            }
        }
        for grant in &self.effect_grants {
            if !instances.contains(grant.instance()) {
                return Err(GraphError::DanglingEffectGrant {
                    instance: grant.instance.to_string(),
                });
            }
        }
        Ok(())
    }

    /// Validates module pins and composition references against the registry.
    ///
    /// Type compatibility, provider capability matching, semantic state-slot validation, and
    /// broader effect/contract verification remain compiler-verifier responsibilities.
    ///
    /// # Errors
    /// Returns [`GraphError`] when exact module content is unavailable or structural endpoint/effect
    /// declarations do not exist in the pinned manifest.
    pub fn validate_against_registry(
        &self,
        registry: &DefinitionRegistry,
    ) -> Result<(), GraphError> {
        self.validate_local()?;
        for instance in &self.instances {
            if registry.resolve_module(instance.module()).is_none() {
                return Err(GraphError::UnknownModuleKey {
                    instance: instance.id.to_string(),
                    module: instance.module.module().to_string(),
                });
            }
        }

        for route in &self.routes {
            let source = self.instance(route.from.instance()).ok_or_else(|| {
                GraphError::DanglingRouteInstance {
                    route: route.id.to_string(),
                    instance: route.from.instance.to_string(),
                }
            })?;
            let source_manifest = registry.resolve_module(source.module()).ok_or_else(|| {
                GraphError::UnknownModuleKey {
                    instance: source.id.to_string(),
                    module: source.module.module().to_string(),
                }
            })?;
            if source_manifest.output(route.from.port()).is_none() {
                return Err(GraphError::MissingOutputPort {
                    instance: source.id.to_string(),
                    port: route.from.port.to_string(),
                });
            }

            let destination = self.instance(route.to.instance()).ok_or_else(|| {
                GraphError::DanglingRouteInstance {
                    route: route.id.to_string(),
                    instance: route.to.instance.to_string(),
                }
            })?;
            let destination_manifest =
                registry
                    .resolve_module(destination.module())
                    .ok_or_else(|| GraphError::UnknownModuleKey {
                        instance: destination.id.to_string(),
                        module: destination.module.module().to_string(),
                    })?;
            if destination_manifest.input(route.to.port()).is_none() {
                return Err(GraphError::MissingInputPort {
                    instance: destination.id.to_string(),
                    port: route.to.port.to_string(),
                });
            }
        }

        for binding in &self.capability_bindings {
            let consumer = self.instance(binding.consumer()).ok_or_else(|| {
                GraphError::DanglingCapabilityBinding {
                    consumer: binding.consumer.to_string(),
                    slot: binding.slot.to_string(),
                    instance: binding.consumer.to_string(),
                }
            })?;
            let manifest = registry.resolve_module(consumer.module()).ok_or_else(|| {
                GraphError::UnknownModuleKey {
                    instance: consumer.id.to_string(),
                    module: consumer.module.module().to_string(),
                }
            })?;
            if manifest.requirement(binding.slot()).is_none() {
                return Err(GraphError::MissingRequirementSlot {
                    instance: consumer.id.to_string(),
                    slot: binding.slot.to_string(),
                });
            }
        }

        for grant in &self.effect_grants {
            let instance =
                self.instance(grant.instance())
                    .ok_or_else(|| GraphError::DanglingEffectGrant {
                        instance: grant.instance.to_string(),
                    })?;
            let manifest = registry.resolve_module(instance.module()).ok_or_else(|| {
                GraphError::UnknownModuleKey {
                    instance: instance.id.to_string(),
                    module: instance.module.module().to_string(),
                }
            })?;
            if !manifest.declares_effect(grant.effect()) {
                return Err(GraphError::UndeclaredEffect {
                    instance: instance.id.to_string(),
                    effect: grant.effect.to_string(),
                });
            }
        }
        Ok(())
    }
}

fn validate_instances(instances: &[ModuleInstance]) -> Result<(), GraphError> {
    for pair in instances.windows(2) {
        match pair[0].id.cmp(&pair[1].id) {
            core::cmp::Ordering::Greater => return Err(GraphError::NonCanonicalOrder),
            core::cmp::Ordering::Equal => {
                return Err(GraphError::DuplicateInstance {
                    instance: pair[0].id.to_string(),
                })
            }
            core::cmp::Ordering::Less => {}
        }
    }
    Ok(())
}

fn validate_routes(routes: &[Route]) -> Result<(), GraphError> {
    for pair in routes.windows(2) {
        match pair[0].id.cmp(&pair[1].id) {
            core::cmp::Ordering::Greater => return Err(GraphError::NonCanonicalOrder),
            core::cmp::Ordering::Equal => {
                return Err(GraphError::DuplicateRoute {
                    route: pair[0].id.to_string(),
                })
            }
            core::cmp::Ordering::Less => {}
        }
    }
    Ok(())
}

fn validate_unique_input_bindings(routes: &[Route]) -> Result<(), GraphError> {
    let mut destinations = BTreeSet::new();
    for route in routes {
        let key = (route.to.instance.clone(), route.to.port.clone());
        if !destinations.insert(key) {
            return Err(GraphError::DuplicateInputBinding {
                instance: route.to.instance.to_string(),
                port: route.to.port.to_string(),
            });
        }
    }
    Ok(())
}

fn validate_capability_bindings(bindings: &[CapabilityBinding]) -> Result<(), GraphError> {
    let mut previous: Option<&CapabilityBinding> = None;
    let mut requirement_slots = BTreeSet::new();
    for binding in bindings {
        if let Some(prior) = previous {
            if prior > binding {
                return Err(GraphError::NonCanonicalOrder);
            }
        }
        previous = Some(binding);
        let key = (binding.consumer.clone(), binding.slot.clone());
        if !requirement_slots.insert(key) {
            return Err(GraphError::DuplicateCapabilityBinding {
                consumer: binding.consumer.to_string(),
                slot: binding.slot.to_string(),
            });
        }
    }
    Ok(())
}

fn validate_effect_grants(grants: &[EffectGrant]) -> Result<(), GraphError> {
    for pair in grants.windows(2) {
        match pair[0].cmp(&pair[1]) {
            core::cmp::Ordering::Greater => return Err(GraphError::NonCanonicalOrder),
            core::cmp::Ordering::Equal => {
                return Err(GraphError::DuplicateEffectGrant {
                    instance: pair[0].instance.to_string(),
                    effect: pair[0].effect.to_string(),
                })
            }
            core::cmp::Ordering::Less => {}
        }
    }
    Ok(())
}

/// One transactional structural mutation against an exact graph revision.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum GraphOperation {
    AddInstance(ModuleInstance),
    RemoveInstance(InstanceId),
    SetModule {
        instance: InstanceId,
        module: ModuleKey,
    },
    AddRoute(Route),
    RemoveRoute(RouteId),
    BindCapability(CapabilityBinding),
    UnbindCapability {
        consumer: InstanceId,
        slot: FieldName,
    },
    GrantEffect(EffectGrant),
    RevokeEffect(EffectGrant),
}

/// Version-bound transaction. Operations execute in listed order on a private clone and commit only
/// when the final graph validates against the registry.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct GraphDelta {
    base_revision: GraphRevision,
    operations: Vec<GraphOperation>,
}

/// Error in the structure of a `GraphDelta` document.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum GraphDeltaError {
    Empty,
    TooManyOperations,
}

impl fmt::Display for GraphDeltaError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => formatter.write_str("GraphDelta must contain at least one operation"),
            Self::TooManyOperations => {
                formatter.write_str("GraphDelta exceeds the R1 operation limit")
            }
        }
    }
}

impl std::error::Error for GraphDeltaError {}

/// Error returned when applying a `GraphDelta` transaction.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum GraphApplyError {
    InvalidDelta(GraphDeltaError),
    Wire(SystemWireError),
    StaleRevision {
        expected: GraphRevision,
        actual: GraphRevision,
    },
    UnknownModuleKey {
        module: String,
    },
    DuplicateInstance {
        instance: String,
    },
    MissingInstance {
        instance: String,
    },
    InstanceInUse {
        instance: String,
    },
    DuplicateRoute {
        route: String,
    },
    MissingRoute {
        route: String,
    },
    DuplicateCapabilityBinding {
        consumer: String,
        slot: String,
    },
    MissingCapabilityBinding {
        consumer: String,
        slot: String,
    },
    DuplicateEffectGrant {
        instance: String,
        effect: String,
    },
    MissingEffectGrant {
        instance: String,
        effect: String,
    },
    InvalidGraph(GraphError),
}

impl fmt::Display for GraphApplyError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidDelta(error) => write!(formatter, "invalid GraphDelta: {error}"),
            Self::Wire(error) => write!(formatter, "cannot identify graph revision: {error}"),
            Self::StaleRevision { expected, actual } => {
                write!(
                    formatter,
                    "GraphDelta targets stale revision {expected}; current revision is {actual}"
                )
            }
            Self::UnknownModuleKey { module } => {
                write!(formatter, "module key '{module}' is not registered")
            }
            Self::DuplicateInstance { instance } => {
                write!(formatter, "instance '{instance}' already exists")
            }
            Self::MissingInstance { instance } => {
                write!(formatter, "instance '{instance}' does not exist")
            }
            Self::InstanceInUse { instance } => {
                write!(
                    formatter,
                    "instance '{instance}' still has routes, capability bindings, or effect grants"
                )
            }
            Self::DuplicateRoute { route } => write!(formatter, "route '{route}' already exists"),
            Self::MissingRoute { route } => write!(formatter, "route '{route}' does not exist"),
            Self::DuplicateCapabilityBinding { consumer, slot } => {
                write!(
                    formatter,
                    "capability requirement '{consumer}.{slot}' already has an explicit provider"
                )
            }
            Self::MissingCapabilityBinding { consumer, slot } => {
                write!(
                    formatter,
                    "capability requirement '{consumer}.{slot}' has no explicit provider binding"
                )
            }
            Self::DuplicateEffectGrant { instance, effect } => {
                write!(
                    formatter,
                    "effect '{effect}' is already granted to '{instance}'"
                )
            }
            Self::MissingEffectGrant { instance, effect } => {
                write!(
                    formatter,
                    "effect '{effect}' is not granted to '{instance}'"
                )
            }
            Self::InvalidGraph(error) => {
                write!(formatter, "GraphDelta produces an invalid graph: {error}")
            }
        }
    }
}

impl std::error::Error for GraphApplyError {}

impl From<SystemWireError> for GraphApplyError {
    fn from(value: SystemWireError) -> Self {
        Self::Wire(value)
    }
}

impl GraphDelta {
    /// Creates a version-bound non-empty graph transaction.
    ///
    /// # Errors
    /// Returns [`GraphDeltaError`] when the transaction is empty or exceeds the R1 operation limit.
    pub fn new(
        base_revision: GraphRevision,
        operations: Vec<GraphOperation>,
    ) -> Result<Self, GraphDeltaError> {
        let value = Self {
            base_revision,
            operations,
        };
        value.validate()?;
        Ok(value)
    }

    #[must_use]
    pub const fn base_revision(&self) -> &GraphRevision {
        &self.base_revision
    }

    #[must_use]
    pub fn operations(&self) -> &[GraphOperation] {
        &self.operations
    }

    /// Encodes the transaction in canonical operation order as authored.
    ///
    /// # Errors
    /// Returns [`SystemWireError`] when the transaction is invalid or serialization fails.
    pub fn to_canonical_bytes(&self) -> Result<Vec<u8>, SystemWireError> {
        self.validate()
            .map_err(|error| SystemWireError::InvalidCanonicalDocument(error.to_string()))?;
        encode_document(DELTA_DOCUMENT_KIND, DELTA_DOCUMENT_SCHEMA, self)
    }

    /// Decodes one canonical `GraphDelta` document.
    ///
    /// # Errors
    /// Returns [`SystemWireError`] for invalid, unsupported, non-canonical, or oversized input.
    pub fn from_canonical_bytes(bytes: &[u8]) -> Result<Self, SystemWireError> {
        let value: Self = decode_document(DELTA_DOCUMENT_KIND, DELTA_DOCUMENT_SCHEMA, bytes)?;
        value
            .validate()
            .map_err(|error| SystemWireError::InvalidCanonicalDocument(error.to_string()))?;
        ensure_canonical(DELTA_DOCUMENT_KIND, DELTA_DOCUMENT_SCHEMA, &value, bytes)?;
        Ok(value)
    }

    /// Atomically applies this transaction to a graph clone and returns the new graph on success.
    ///
    /// The original graph is never mutated. Operations are intentionally sequential: a route must be
    /// removed before its instance can be removed, and an instance must exist before routes can be added.
    ///
    /// # Errors
    /// Returns [`GraphApplyError`] for stale revisions, missing/duplicate objects, unavailable module
    /// pins, or a final graph that fails structural registry validation.
    pub fn apply(
        &self,
        graph: &SystemGraph,
        registry: &DefinitionRegistry,
    ) -> Result<SystemGraph, GraphApplyError> {
        self.validate().map_err(GraphApplyError::InvalidDelta)?;
        let actual_revision = graph.revision()?;
        if self.base_revision != actual_revision {
            return Err(GraphApplyError::StaleRevision {
                expected: self.base_revision.clone(),
                actual: actual_revision,
            });
        }
        graph
            .validate_against_registry(registry)
            .map_err(GraphApplyError::InvalidGraph)?;

        let mut candidate = graph.clone();
        for operation in &self.operations {
            apply_operation(&mut candidate, operation, registry)?;
        }
        candidate
            .validate_against_registry(registry)
            .map_err(GraphApplyError::InvalidGraph)?;
        Ok(candidate)
    }

    fn validate(&self) -> Result<(), GraphDeltaError> {
        if self.operations.is_empty() {
            return Err(GraphDeltaError::Empty);
        }
        if self.operations.len() > MAX_DELTA_OPERATIONS {
            return Err(GraphDeltaError::TooManyOperations);
        }
        Ok(())
    }
}

fn apply_operation(
    graph: &mut SystemGraph,
    operation: &GraphOperation,
    registry: &DefinitionRegistry,
) -> Result<(), GraphApplyError> {
    match operation {
        GraphOperation::AddInstance(instance) => add_instance(graph, instance.clone(), registry),
        GraphOperation::RemoveInstance(instance) => remove_instance(graph, instance),
        GraphOperation::SetModule { instance, module } => {
            set_module(graph, instance, module.clone(), registry)
        }
        GraphOperation::AddRoute(route) => add_route(graph, route.clone()),
        GraphOperation::RemoveRoute(route) => remove_route(graph, route),
        GraphOperation::BindCapability(binding) => bind_capability(graph, binding.clone()),
        GraphOperation::UnbindCapability { consumer, slot } => {
            unbind_capability(graph, consumer, slot)
        }
        GraphOperation::GrantEffect(grant) => grant_effect(graph, grant.clone()),
        GraphOperation::RevokeEffect(grant) => revoke_effect(graph, grant),
    }
}

fn add_instance(
    graph: &mut SystemGraph,
    instance: ModuleInstance,
    registry: &DefinitionRegistry,
) -> Result<(), GraphApplyError> {
    if registry.resolve_module(instance.module()).is_none() {
        return Err(GraphApplyError::UnknownModuleKey {
            module: instance.module().module().to_string(),
        });
    }
    match graph
        .instances
        .binary_search_by(|value| value.id.cmp(instance.id()))
    {
        Ok(_) => Err(GraphApplyError::DuplicateInstance {
            instance: instance.id.to_string(),
        }),
        Err(index) => {
            graph.instances.insert(index, instance);
            Ok(())
        }
    }
}

fn remove_instance(graph: &mut SystemGraph, instance: &InstanceId) -> Result<(), GraphApplyError> {
    let index = graph
        .instances
        .binary_search_by(|value| value.id.cmp(instance))
        .map_err(|_| GraphApplyError::MissingInstance {
            instance: instance.to_string(),
        })?;
    let routed = graph
        .routes
        .iter()
        .any(|route| route.from.instance() == instance || route.to.instance() == instance);
    let capability_bound = graph
        .capability_bindings
        .iter()
        .any(|binding| binding.consumer() == instance || binding.provider() == instance);
    let granted = graph
        .effect_grants
        .iter()
        .any(|grant| grant.instance() == instance);
    if routed || capability_bound || granted {
        return Err(GraphApplyError::InstanceInUse {
            instance: instance.to_string(),
        });
    }
    graph.instances.remove(index);
    Ok(())
}

fn set_module(
    graph: &mut SystemGraph,
    instance: &InstanceId,
    module: ModuleKey,
    registry: &DefinitionRegistry,
) -> Result<(), GraphApplyError> {
    if registry.resolve_module(&module).is_none() {
        return Err(GraphApplyError::UnknownModuleKey {
            module: module.module().to_string(),
        });
    }
    let target = graph
        .instances
        .binary_search_by(|value| value.id.cmp(instance))
        .map_err(|_| GraphApplyError::MissingInstance {
            instance: instance.to_string(),
        })?;
    graph.instances[target].module = module;
    graph
        .validate_against_registry(registry)
        .map_err(GraphApplyError::InvalidGraph)
}

fn add_route(graph: &mut SystemGraph, route: Route) -> Result<(), GraphApplyError> {
    for instance in [route.from.instance(), route.to.instance()] {
        if graph.instance(instance).is_none() {
            return Err(GraphApplyError::MissingInstance {
                instance: instance.to_string(),
            });
        }
    }
    match graph
        .routes
        .binary_search_by(|value| value.id.cmp(route.id()))
    {
        Ok(_) => Err(GraphApplyError::DuplicateRoute {
            route: route.id.to_string(),
        }),
        Err(index) => {
            graph.routes.insert(index, route);
            Ok(())
        }
    }
}

fn remove_route(graph: &mut SystemGraph, route: &RouteId) -> Result<(), GraphApplyError> {
    let index = graph
        .routes
        .binary_search_by(|value| value.id.cmp(route))
        .map_err(|_| GraphApplyError::MissingRoute {
            route: route.to_string(),
        })?;
    graph.routes.remove(index);
    Ok(())
}

fn bind_capability(
    graph: &mut SystemGraph,
    binding: CapabilityBinding,
) -> Result<(), GraphApplyError> {
    for instance in [binding.consumer(), binding.provider()] {
        if graph.instance(instance).is_none() {
            return Err(GraphApplyError::MissingInstance {
                instance: instance.to_string(),
            });
        }
    }
    if graph.capability_bindings.iter().any(|existing| {
        existing.consumer() == binding.consumer() && existing.slot() == binding.slot()
    }) {
        return Err(GraphApplyError::DuplicateCapabilityBinding {
            consumer: binding.consumer.to_string(),
            slot: binding.slot.to_string(),
        });
    }
    let index = graph
        .capability_bindings
        .binary_search(&binding)
        .unwrap_or_else(core::convert::identity);
    graph.capability_bindings.insert(index, binding);
    Ok(())
}

fn unbind_capability(
    graph: &mut SystemGraph,
    consumer: &InstanceId,
    slot: &FieldName,
) -> Result<(), GraphApplyError> {
    let index = graph
        .capability_bindings
        .iter()
        .position(|binding| binding.consumer() == consumer && binding.slot() == slot)
        .ok_or_else(|| GraphApplyError::MissingCapabilityBinding {
            consumer: consumer.to_string(),
            slot: slot.to_string(),
        })?;
    graph.capability_bindings.remove(index);
    Ok(())
}

fn grant_effect(graph: &mut SystemGraph, grant: EffectGrant) -> Result<(), GraphApplyError> {
    if graph.instance(grant.instance()).is_none() {
        return Err(GraphApplyError::MissingInstance {
            instance: grant.instance.to_string(),
        });
    }
    match graph.effect_grants.binary_search(&grant) {
        Ok(_) => Err(GraphApplyError::DuplicateEffectGrant {
            instance: grant.instance.to_string(),
            effect: grant.effect.to_string(),
        }),
        Err(index) => {
            graph.effect_grants.insert(index, grant);
            Ok(())
        }
    }
}

fn revoke_effect(graph: &mut SystemGraph, grant: &EffectGrant) -> Result<(), GraphApplyError> {
    let index = graph.effect_grants.binary_search(grant).map_err(|_| {
        GraphApplyError::MissingEffectGrant {
            instance: grant.instance.to_string(),
            effect: grant.effect.to_string(),
        }
    })?;
    graph.effect_grants.remove(index);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{
        EffectGrant, GraphApplyError, GraphDelta, GraphOperation, InputEndpoint, InstanceId,
        ModuleInstance, OutputEndpoint, Route, RouteId, SystemGraph, SystemId,
    };
    use crate::artifact::{ArtifactRef, Sha256Digest};
    use crate::identity::{
        ContractId, EffectId, EffectRef, ModuleId, SemanticVersion, VersionedRef,
    };
    use crate::module_manifest::{ArtifactBinding, ModuleManifest, PortDescriptor};
    use crate::registry::DefinitionRegistry;
    use crate::types::{FieldName, ValueType};

    fn module(
        name: &str,
        input: Option<&str>,
        output: Option<&str>,
        effects: Vec<EffectRef>,
    ) -> ModuleManifest {
        let input_ports = input
            .into_iter()
            .map(|value| {
                PortDescriptor::new(FieldName::new(value).expect("valid field"), ValueType::Text)
                    .expect("valid input")
            })
            .collect();
        let output_ports = output
            .into_iter()
            .map(|value| {
                PortDescriptor::new(FieldName::new(value).expect("valid field"), ValueType::Text)
                    .expect("valid output")
            })
            .collect();
        ModuleManifest::new(
            ModuleId::new(name).expect("valid module id"),
            SemanticVersion::new(1, 0, 0),
            vec![ArtifactBinding::new(
                FieldName::new("implementation").expect("artifact name"),
                ArtifactRef::new(Sha256Digest::of_bytes(name.as_bytes()), name.len() as u64),
            )],
            input_ports,
            output_ports,
            Vec::new(),
            Vec::new(),
            effects,
            Vec::new(),
        )
        .expect("valid manifest")
    }

    fn registered_pair() -> (
        DefinitionRegistry,
        crate::module_manifest::ModuleKey,
        crate::module_manifest::ModuleKey,
    ) {
        let mut registry = DefinitionRegistry::new();
        let source = module("example.source", None, Some("out"), Vec::new());
        let sink = module("example.sink", Some("in"), None, Vec::new());
        let source_key = source.key().expect("source key");
        let sink_key = sink.key().expect("sink key");
        registry.register_module(source).expect("register source");
        registry.register_module(sink).expect("register sink");
        (registry, source_key, sink_key)
    }

    #[test]
    fn delta_builds_deterministic_graph_and_revision() {
        let (registry, source_key, sink_key) = registered_pair();
        let graph = SystemGraph::empty(SystemId::new("example.system").expect("valid system id"));
        let delta = GraphDelta::new(
            graph.revision().expect("revision"),
            vec![
                GraphOperation::AddInstance(ModuleInstance::new(
                    InstanceId::new("source").expect("valid instance"),
                    source_key,
                )),
                GraphOperation::AddInstance(ModuleInstance::new(
                    InstanceId::new("sink").expect("valid instance"),
                    sink_key,
                )),
                GraphOperation::AddRoute(Route::new(
                    RouteId::new("source_to_sink").expect("valid route"),
                    OutputEndpoint::new(
                        InstanceId::new("source").expect("valid instance"),
                        FieldName::new("out").expect("valid port"),
                    ),
                    InputEndpoint::new(
                        InstanceId::new("sink").expect("valid instance"),
                        FieldName::new("in").expect("valid port"),
                    ),
                )),
            ],
        )
        .expect("valid delta");
        let updated = delta.apply(&graph, &registry).expect("apply delta");
        updated
            .validate_against_registry(&registry)
            .expect("valid graph");
        let first = updated.revision().expect("first revision");
        let second = SystemGraph::from_canonical_bytes(
            &updated.to_canonical_bytes().expect("canonical graph"),
        )
        .expect("decode graph")
        .revision()
        .expect("second revision");
        assert_eq!(first, second);
    }

    #[test]
    fn stale_delta_is_rejected_without_mutation() {
        let (registry, source_key, _) = registered_pair();
        let graph = SystemGraph::empty(SystemId::new("example.system").expect("valid system id"));
        let stale = GraphDelta::new(
            graph.revision().expect("base revision"),
            vec![GraphOperation::AddInstance(ModuleInstance::new(
                InstanceId::new("source").expect("valid instance"),
                source_key.clone(),
            ))],
        )
        .expect("valid delta");
        let updated = stale.apply(&graph, &registry).expect("first apply");
        assert!(matches!(
            stale.apply(&updated, &registry),
            Err(GraphApplyError::StaleRevision { .. })
        ));
        assert!(graph.instances().is_empty());
    }

    #[test]
    fn undeclared_effect_grant_is_rejected_at_commit() {
        let (registry, source_key, _) = registered_pair();
        let graph = SystemGraph::empty(SystemId::new("example.system").expect("valid system id"));
        let effect = VersionedRef::new(
            EffectId::new("filesystem.read").expect("valid effect id"),
            SemanticVersion::new(1, 0, 0),
        );
        let delta = GraphDelta::new(
            graph.revision().expect("revision"),
            vec![
                GraphOperation::AddInstance(ModuleInstance::new(
                    InstanceId::new("source").expect("valid instance"),
                    source_key,
                )),
                GraphOperation::GrantEffect(EffectGrant::new(
                    InstanceId::new("source").expect("valid instance"),
                    effect,
                )),
            ],
        )
        .expect("valid delta");
        assert!(matches!(
            delta.apply(&graph, &registry),
            Err(GraphApplyError::InvalidGraph(_))
        ));
        assert!(graph.instances().is_empty());
    }

    #[test]
    fn delta_wire_round_trip_is_canonical() {
        let graph = SystemGraph::empty(SystemId::new("example.system").expect("valid system id"));
        let delta = GraphDelta::new(
            graph.revision().expect("revision"),
            vec![GraphOperation::RemoveRoute(
                RouteId::new("old_route").expect("valid route"),
            )],
        )
        .expect("valid delta");
        let bytes = delta.to_canonical_bytes().expect("encode delta");
        assert_eq!(GraphDelta::from_canonical_bytes(&bytes), Ok(delta));
    }

    #[test]
    fn graph_rejects_same_module_version_with_wrong_manifest_digest() {
        let (registry, source_key, _) = registered_pair();
        let graph = SystemGraph::empty(SystemId::new("example.system").expect("valid system id"));
        let wrong_key = crate::module_manifest::ModuleKey::new(
            source_key.module().clone(),
            Sha256Digest::of_bytes(b"not-the-registered-manifest"),
        );
        let delta = GraphDelta::new(
            graph.revision().expect("revision"),
            vec![GraphOperation::AddInstance(ModuleInstance::new(
                InstanceId::new("source").expect("valid instance"),
                wrong_key,
            ))],
        )
        .expect("valid delta");
        assert!(matches!(
            delta.apply(&graph, &registry),
            Err(GraphApplyError::UnknownModuleKey { .. })
        ));
    }

    #[test]
    fn graph_disallows_ambiguous_multiple_producers_for_one_input() {
        let (registry, source_key, sink_key) = registered_pair();
        let graph = SystemGraph::empty(SystemId::new("example.system").expect("valid system id"));
        let source_a = InstanceId::new("source_a").expect("valid instance");
        let source_b = InstanceId::new("source_b").expect("valid instance");
        let sink = InstanceId::new("sink").expect("valid instance");
        let delta = GraphDelta::new(
            graph.revision().expect("revision"),
            vec![
                GraphOperation::AddInstance(ModuleInstance::new(
                    source_a.clone(),
                    source_key.clone(),
                )),
                GraphOperation::AddInstance(ModuleInstance::new(source_b.clone(), source_key)),
                GraphOperation::AddInstance(ModuleInstance::new(sink.clone(), sink_key)),
                GraphOperation::AddRoute(Route::new(
                    RouteId::new("a_to_sink").expect("route"),
                    OutputEndpoint::new(source_a, FieldName::new("out").expect("port")),
                    InputEndpoint::new(sink.clone(), FieldName::new("in").expect("port")),
                )),
                GraphOperation::AddRoute(Route::new(
                    RouteId::new("b_to_sink").expect("route"),
                    OutputEndpoint::new(source_b, FieldName::new("out").expect("port")),
                    InputEndpoint::new(sink, FieldName::new("in").expect("port")),
                )),
            ],
        )
        .expect("valid delta");
        assert!(matches!(
            delta.apply(&graph, &registry),
            Err(GraphApplyError::InvalidGraph(
                super::GraphError::DuplicateInputBinding { .. }
            ))
        ));
    }

    #[test]
    fn effect_refs_remain_contract_bound_types() {
        let contract = VersionedRef::new(
            ContractId::new("filesystem.read").expect("valid contract id"),
            SemanticVersion::new(1, 0, 0),
        );
        assert_eq!(contract.to_string(), "filesystem.read@1.0.0");
    }
}
