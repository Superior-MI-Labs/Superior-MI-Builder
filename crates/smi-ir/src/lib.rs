#![doc = "Foundational semantic and structural IR vocabulary for Superior MI Builder."]

pub mod artifact;
pub mod core_ir;
pub mod descriptors;
pub mod graph;
pub mod identity;
pub mod module_manifest;
pub mod registry;
pub mod system_wire;
pub mod types;
pub mod wire;

pub use artifact::{ArtifactRef, DigestError, Sha256Digest};
pub use core_ir::{
    CoreBlock, CoreEffectResult, CoreInput, CoreInputBinding, CoreInstance, CoreIrError,
    CoreModule, CoreOperation, CoreOutput, CoreProgram, CoreRegion, CoreStateSlot, CoreValueId,
    RuntimeValue,
};
pub use descriptors::{
    CapabilityDescriptor, ContractDescriptor, ContractField, DescriptorError, EffectDescriptor,
    SemanticObject, StateDescriptor, StateOwnershipDescriptor,
};
pub use graph::{
    CapabilityBinding, EffectGrant, GraphApplyError, GraphDelta, GraphDeltaError, GraphError,
    GraphOperation, GraphRevision, InputEndpoint, InstanceId, ModuleInstance, OutputEndpoint,
    Route, RouteId, SystemGraph, SystemId,
};
pub use identity::{
    CapabilityId, CapabilityRef, ContractId, ContractRef, EffectId, EffectRef, ModuleId, ModuleRef,
    NameError, QualifiedName, SemanticVersion, StateId, StateRef, TypeId, TypeRef,
    VersionParseError, VersionedRef,
};
pub use module_manifest::{
    ArtifactBinding, CapabilityRequirement, ModuleKey, ModuleManifest, ModuleManifestError,
    PortDescriptor, StateSlot,
};
pub use registry::{DefinitionRegistry, RegisterOutcome, RegistryError};
pub use system_wire::{SystemWireError, SYSTEM_WIRE_ENVELOPE_VERSION};
pub use types::{FieldName, RecordField, TypeError, ValueType};
pub use wire::{Error as WireError, WIRE_SCHEMA_VERSION};
