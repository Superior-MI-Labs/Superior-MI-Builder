use smi_compiler::{compile_reference, CompilationError, LoweringError, MemoryArtifactSource};
use smi_ir::{
    ArtifactBinding, CapabilityDescriptor, CapabilityId, CapabilityRequirement, ContractDescriptor,
    ContractId, CoreBlock, CoreInput, CoreModule, CoreOutput, CoreRegion, CoreValueId,
    DefinitionRegistry, FieldName, GraphDelta, GraphOperation, InstanceId, ModuleId,
    ModuleInstance, ModuleManifest, PortDescriptor, RuntimeValue, SemanticVersion, Sha256Digest,
    SystemGraph, SystemId, ValueType,
};

const VERSION: SemanticVersion = SemanticVersion::new(1, 0, 0);

fn field(name: &str) -> FieldName {
    FieldName::new(name).expect("field")
}

#[test]
fn lowering_rejects_an_unbound_required_input() {
    let core = CoreModule::new(
        vec![CoreInput::new(
            field("input"),
            CoreValueId::new(0),
            ValueType::Text,
        )],
        vec![CoreOutput::new(
            field("output"),
            CoreValueId::new(0),
            ValueType::Text,
        )],
        CoreRegion::single(CoreBlock::new(Vec::new())),
    )
    .expect("Core module");
    let bytes = core.to_canonical_bytes().expect("Core bytes");
    let mut artifacts = MemoryArtifactSource::new();
    let artifact_ref = artifacts.insert(bytes);

    let manifest = ModuleManifest::new(
        ModuleId::new("example.unbound").expect("module id"),
        VERSION,
        vec![ArtifactBinding::new(field("reference_core"), artifact_ref)],
        vec![PortDescriptor::new(field("input"), ValueType::Text).expect("input")],
        vec![PortDescriptor::new(field("output"), ValueType::Text).expect("output")],
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
    )
    .expect("manifest");
    let key = manifest.key().expect("module key");
    let mut registry = DefinitionRegistry::new();
    registry.register_module(manifest).expect("register module");

    let graph = SystemGraph::empty(SystemId::new("example.unbound_graph").expect("system id"));
    let graph = GraphDelta::new(
        graph.revision().expect("revision"),
        vec![GraphOperation::AddInstance(ModuleInstance::new(
            InstanceId::new("consumer").expect("instance id"),
            key,
        ))],
    )
    .expect("delta")
    .apply(&graph, &registry)
    .expect("apply delta");

    assert!(matches!(
        compile_reference(&graph, &registry, &artifacts),
        Err(CompilationError::Lowering(
            LoweringError::UnboundInput { .. }
        ))
    ));
}

#[test]
fn lowering_requires_the_named_reference_core_artifact() {
    let arbitrary = RuntimeValue::Text("not an implementation".to_owned());
    let bytes = format!("{arbitrary:?}").into_bytes();
    let weights_ref = smi_ir::ArtifactRef::new(Sha256Digest::of_bytes(&bytes), bytes.len() as u64);
    let manifest = ModuleManifest::new(
        ModuleId::new("example.no_reference_core").expect("module id"),
        VERSION,
        vec![ArtifactBinding::new(field("weights"), weights_ref)],
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
    )
    .expect("manifest");
    let key = manifest.key().expect("module key");
    let mut registry = DefinitionRegistry::new();
    registry.register_module(manifest).expect("register module");
    let graph = SystemGraph::empty(SystemId::new("example.no_core_graph").expect("system id"));
    let graph = GraphDelta::new(
        graph.revision().expect("revision"),
        vec![GraphOperation::AddInstance(ModuleInstance::new(
            InstanceId::new("module").expect("instance id"),
            key,
        ))],
    )
    .expect("delta")
    .apply(&graph, &registry)
    .expect("apply delta");

    assert!(matches!(
        compile_reference(&graph, &registry, &MemoryArtifactSource::new()),
        Err(CompilationError::Lowering(
            LoweringError::MissingReferenceCoreArtifact { .. }
        ))
    ));
}

struct WrongBytesSource {
    bytes: Vec<u8>,
}

impl smi_compiler::ArtifactSource for WrongBytesSource {
    fn load(
        &self,
        _artifact: &smi_ir::ArtifactRef,
    ) -> Result<Vec<u8>, smi_compiler::ArtifactSourceError> {
        Ok(self.bytes.clone())
    }
}

#[test]
fn lowering_rejects_artifact_content_that_does_not_match_the_pin() {
    let core = CoreModule::new(
        Vec::new(),
        Vec::new(),
        CoreRegion::single(CoreBlock::new(Vec::new())),
    )
    .expect("Core module");
    let expected_bytes = core.to_canonical_bytes().expect("Core bytes");
    let pinned_ref = smi_ir::ArtifactRef::new(
        Sha256Digest::of_bytes(&expected_bytes),
        expected_bytes.len() as u64,
    );
    let manifest = ModuleManifest::new(
        ModuleId::new("example.pinned").expect("module id"),
        VERSION,
        vec![ArtifactBinding::new(field("reference_core"), pinned_ref)],
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
    )
    .expect("manifest");
    let key = manifest.key().expect("module key");
    let mut registry = DefinitionRegistry::new();
    registry.register_module(manifest).expect("register module");
    let graph = SystemGraph::empty(SystemId::new("example.pinned_graph").expect("system id"));
    let graph = GraphDelta::new(
        graph.revision().expect("revision"),
        vec![GraphOperation::AddInstance(ModuleInstance::new(
            InstanceId::new("pinned").expect("instance id"),
            key,
        ))],
    )
    .expect("delta")
    .apply(&graph, &registry)
    .expect("apply delta");

    let mut wrong_bytes = expected_bytes;
    let last = wrong_bytes.last_mut().expect("nonempty canonical document");
    *last = last.wrapping_add(1);
    let source = WrongBytesSource { bytes: wrong_bytes };
    assert!(matches!(
        compile_reference(&graph, &registry, &source),
        Err(CompilationError::Lowering(
            LoweringError::ArtifactDigestMismatch { .. }
        ))
    ));
}

#[test]
fn lowering_rejects_core_interface_drift_from_manifest() {
    let core = CoreModule::new(
        Vec::new(),
        vec![CoreOutput::new(
            field("value"),
            CoreValueId::new(0),
            ValueType::I64,
        )],
        CoreRegion::single(CoreBlock::new(vec![smi_ir::CoreOperation::Const {
            result: CoreValueId::new(0),
            value_type: ValueType::I64,
            value: RuntimeValue::I64(7),
        }])),
    )
    .expect("Core module");
    let mut artifacts = MemoryArtifactSource::new();
    let implementation_ref = artifacts.insert(core.to_canonical_bytes().expect("Core bytes"));
    let manifest = ModuleManifest::new(
        ModuleId::new("example.interface_drift").expect("module id"),
        VERSION,
        vec![ArtifactBinding::new(
            field("reference_core"),
            implementation_ref,
        )],
        Vec::new(),
        vec![PortDescriptor::new(field("value"), ValueType::Text).expect("output")],
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
    )
    .expect("manifest");
    let key = manifest.key().expect("module key");
    let mut registry = DefinitionRegistry::new();
    registry.register_module(manifest).expect("register module");
    let graph = SystemGraph::empty(SystemId::new("example.interface_graph").expect("system id"));
    let graph = GraphDelta::new(
        graph.revision().expect("revision"),
        vec![GraphOperation::AddInstance(ModuleInstance::new(
            InstanceId::new("drifted").expect("instance id"),
            key,
        ))],
    )
    .expect("delta")
    .apply(&graph, &registry)
    .expect("apply delta");

    assert!(matches!(
        compile_reference(&graph, &registry, &artifacts),
        Err(CompilationError::Lowering(
            LoweringError::InterfaceMismatch { .. }
        ))
    ));
}

#[test]
fn lowering_rejects_capability_requirements_without_runtime_call_semantics() {
    let mut registry = DefinitionRegistry::new();
    let contract = ContractDescriptor::new(
        ContractId::new("example.service_contract").expect("contract id"),
        VERSION,
        Vec::new(),
        Vec::new(),
    )
    .expect("contract");
    let capability = CapabilityDescriptor::new(
        CapabilityId::new("example.service").expect("capability id"),
        VERSION,
        contract.reference(),
    );
    let capability_ref = capability.reference();
    registry
        .register_contract(contract)
        .expect("register contract");
    registry
        .register_capability(capability)
        .expect("register capability");

    let empty_core = CoreModule::new(
        Vec::new(),
        Vec::new(),
        CoreRegion::single(CoreBlock::new(Vec::new())),
    )
    .expect("empty Core module");
    let mut artifacts = MemoryArtifactSource::new();
    let provider_artifact =
        artifacts.insert(empty_core.to_canonical_bytes().expect("provider Core"));
    let consumer_artifact =
        artifacts.insert(empty_core.to_canonical_bytes().expect("consumer Core"));

    let provider_manifest = ModuleManifest::new(
        ModuleId::new("example.service_provider").expect("module id"),
        VERSION,
        vec![ArtifactBinding::new(
            field("reference_core"),
            provider_artifact,
        )],
        Vec::new(),
        Vec::new(),
        vec![capability_ref.clone()],
        Vec::new(),
        Vec::new(),
        Vec::new(),
    )
    .expect("provider manifest");
    let provider_key = provider_manifest.key().expect("provider key");
    registry
        .register_module(provider_manifest)
        .expect("register provider");

    let consumer_manifest = ModuleManifest::new(
        ModuleId::new("example.service_consumer").expect("module id"),
        VERSION,
        vec![ArtifactBinding::new(
            field("reference_core"),
            consumer_artifact,
        )],
        Vec::new(),
        Vec::new(),
        Vec::new(),
        vec![CapabilityRequirement::new(field("service"), capability_ref)],
        Vec::new(),
        Vec::new(),
    )
    .expect("consumer manifest");
    let consumer_key = consumer_manifest.key().expect("consumer key");
    registry
        .register_module(consumer_manifest)
        .expect("register consumer");

    let graph = SystemGraph::empty(SystemId::new("example.capability_graph").expect("system id"));
    let graph = GraphDelta::new(
        graph.revision().expect("revision"),
        vec![
            GraphOperation::AddInstance(ModuleInstance::new(
                InstanceId::new("consumer").expect("consumer id"),
                consumer_key,
            )),
            GraphOperation::AddInstance(ModuleInstance::new(
                InstanceId::new("provider").expect("provider id"),
                provider_key,
            )),
        ],
    )
    .expect("delta")
    .apply(&graph, &registry)
    .expect("apply delta");

    assert!(matches!(
        compile_reference(&graph, &registry, &artifacts),
        Err(CompilationError::Lowering(
            LoweringError::UnsupportedCapabilityRequirement { slot, .. }
        )) if slot.as_str() == "service"
    ));
}
