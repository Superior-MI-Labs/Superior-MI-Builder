use smi_compiler::{
    compile_reference, ExplicitEffectInstance, IndependentReplicas, LinearDataPipeline,
    MemoryArtifactSource, PipelineStage,
};
use smi_ir::{
    ArtifactBinding, ContractDescriptor, ContractField, ContractId, CoreBlock, CoreInput,
    CoreModule, CoreOperation, CoreOutput, CoreRegion, CoreValueId, DefinitionRegistry,
    EffectDescriptor, EffectId, FieldName, InstanceId, ModuleId, ModuleKey, ModuleManifest,
    PortDescriptor, RuntimeValue, SemanticVersion, StateDescriptor, StateId,
    StateOwnershipDescriptor, StateSlot, SystemGraph, SystemId, ValueType,
};
use smi_runtime::{
    CancellationToken, EffectHost, EffectHostError, EffectRequest, ReferenceRuntime, RejectEffects,
    ReplayEffectHost,
};

const VERSION: SemanticVersion = SemanticVersion::new(1, 0, 0);

fn field(name: &str) -> FieldName {
    FieldName::new(name).expect("valid field")
}

fn instance(name: &str) -> InstanceId {
    InstanceId::new(name).expect("valid instance")
}

fn core_artifact(source: &mut MemoryArtifactSource, module: &CoreModule) -> ArtifactBinding {
    let bytes = module.to_canonical_bytes().expect("canonical Core module");
    ArtifactBinding::new(field("reference_core"), source.insert(bytes))
}

fn register_module(registry: &mut DefinitionRegistry, manifest: ModuleManifest) -> ModuleKey {
    let key = manifest.key().expect("module key");
    registry.register_module(manifest).expect("register module");
    key
}

#[test]
fn linear_pipeline_expands_lowers_and_executes_without_pattern_runtime_semantics() {
    let mut artifacts = MemoryArtifactSource::new();
    let source_core = CoreModule::new(
        Vec::new(),
        vec![CoreOutput::new(
            field("text"),
            CoreValueId::new(0),
            ValueType::Text,
        )],
        CoreRegion::single(CoreBlock::new(vec![CoreOperation::Const {
            result: CoreValueId::new(0),
            value_type: ValueType::Text,
            value: RuntimeValue::Text("hello".to_owned()),
        }])),
    )
    .expect("source Core module");
    let append_core = CoreModule::new(
        vec![CoreInput::new(
            field("input"),
            CoreValueId::new(0),
            ValueType::Text,
        )],
        vec![CoreOutput::new(
            field("text"),
            CoreValueId::new(2),
            ValueType::Text,
        )],
        CoreRegion::single(CoreBlock::new(vec![
            CoreOperation::Const {
                result: CoreValueId::new(1),
                value_type: ValueType::Text,
                value: RuntimeValue::Text(" world".to_owned()),
            },
            CoreOperation::ConcatText {
                result: CoreValueId::new(2),
                left: CoreValueId::new(0),
                right: CoreValueId::new(1),
            },
        ])),
    )
    .expect("append Core module");

    let mut registry = DefinitionRegistry::new();
    let source_key = register_module(
        &mut registry,
        ModuleManifest::new(
            ModuleId::new("example.source").unwrap(),
            VERSION,
            vec![core_artifact(&mut artifacts, &source_core)],
            Vec::new(),
            vec![PortDescriptor::new(field("text"), ValueType::Text).unwrap()],
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
        )
        .unwrap(),
    );
    let append_key = register_module(
        &mut registry,
        ModuleManifest::new(
            ModuleId::new("example.append").unwrap(),
            VERSION,
            vec![core_artifact(&mut artifacts, &append_core)],
            vec![PortDescriptor::new(field("input"), ValueType::Text).unwrap()],
            vec![PortDescriptor::new(field("text"), ValueType::Text).unwrap()],
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
        )
        .unwrap(),
    );

    let graph = SystemGraph::empty(SystemId::new("example.constructed_pipeline").unwrap());
    let pattern = LinearDataPipeline::new(
        instance("pipeline"),
        vec![
            PipelineStage::new(field("source"), source_key),
            PipelineStage::new(field("append"), append_key),
        ],
    )
    .unwrap();
    let expansion = pattern.expand(&graph, &registry).expect("expand pipeline");
    let graph = expansion
        .apply(&graph, &registry)
        .expect("apply pipeline expansion");
    assert_eq!(graph.instances().len(), 2);
    assert_eq!(graph.routes().len(), 1);

    let program = compile_reference(&graph, &registry, &artifacts).expect("compile reference");
    let mut runtime = ReferenceRuntime::new();
    let mut host = RejectEffects;
    let result = runtime
        .execute(&program, &mut host, &CancellationToken::new())
        .expect("execute pipeline");
    assert_eq!(
        result
            .instance_outputs(&instance("pipeline.stage.append"))
            .unwrap()
            .get(&field("text")),
        Some(&RuntimeValue::Text("hello world".to_owned()))
    );
}

fn counter_core_module() -> CoreModule {
    CoreModule::new(
        Vec::new(),
        vec![CoreOutput::new(
            field("count"),
            CoreValueId::new(2),
            ValueType::I64,
        )],
        CoreRegion::single(CoreBlock::new(vec![
            CoreOperation::StateRead {
                result: CoreValueId::new(0),
                slot: field("counter"),
                value_type: ValueType::I64,
            },
            CoreOperation::Const {
                result: CoreValueId::new(1),
                value_type: ValueType::I64,
                value: RuntimeValue::I64(1),
            },
            CoreOperation::AddI64 {
                result: CoreValueId::new(2),
                left: CoreValueId::new(0),
                right: CoreValueId::new(1),
            },
            CoreOperation::StateWrite {
                slot: field("counter"),
                value: CoreValueId::new(2),
            },
        ])),
    )
    .expect("counter Core module")
}

#[test]
fn replica_pattern_reuses_one_module_without_aliasing_instance_state() {
    let mut artifacts = MemoryArtifactSource::new();
    let counter_core = counter_core_module();
    let mut registry = DefinitionRegistry::new();
    let state = StateDescriptor::new(
        StateId::new("example.counter_state").unwrap(),
        VERSION,
        ValueType::I64,
    )
    .unwrap();
    let state_ref = state.reference();
    registry.register_state(state).unwrap();
    let counter_key = register_module(
        &mut registry,
        ModuleManifest::new(
            ModuleId::new("example.counter").unwrap(),
            VERSION,
            vec![core_artifact(&mut artifacts, &counter_core)],
            Vec::new(),
            vec![PortDescriptor::new(field("count"), ValueType::I64).unwrap()],
            Vec::new(),
            Vec::new(),
            Vec::new(),
            vec![StateSlot::new(
                field("counter"),
                StateOwnershipDescriptor::exclusive(state_ref),
            )],
        )
        .unwrap(),
    );

    let graph = SystemGraph::empty(SystemId::new("example.constructed_replicas").unwrap());
    let replicas = IndependentReplicas::new(instance("counters"), counter_key, 2).unwrap();
    let expansion = replicas.expand(&graph, &registry).expect("expand replicas");
    let graph = expansion
        .apply(&graph, &registry)
        .expect("apply replica expansion");
    let program = compile_reference(&graph, &registry, &artifacts).expect("compile counters");
    let first = instance("counters.replica.r0000");
    let second = instance("counters.replica.r0001");
    let mut runtime = ReferenceRuntime::new();
    runtime
        .seed_state(&program, &first, &field("counter"), RuntimeValue::I64(0))
        .unwrap();
    runtime
        .seed_state(&program, &second, &field("counter"), RuntimeValue::I64(10))
        .unwrap();
    let mut host = RejectEffects;
    let first_run = runtime
        .execute(&program, &mut host, &CancellationToken::new())
        .unwrap();
    let second_run = runtime
        .execute(&program, &mut host, &CancellationToken::new())
        .unwrap();

    assert_eq!(
        first_run
            .instance_outputs(&first)
            .unwrap()
            .get(&field("count")),
        Some(&RuntimeValue::I64(1))
    );
    assert_eq!(
        first_run
            .instance_outputs(&second)
            .unwrap()
            .get(&field("count")),
        Some(&RuntimeValue::I64(11))
    );
    assert_eq!(
        second_run
            .instance_outputs(&first)
            .unwrap()
            .get(&field("count")),
        Some(&RuntimeValue::I64(2))
    );
    assert_eq!(
        second_run
            .instance_outputs(&second)
            .unwrap()
            .get(&field("count")),
        Some(&RuntimeValue::I64(12))
    );
}

#[derive(Default)]
struct RecordingHost {
    requests: Vec<EffectRequest>,
}

impl EffectHost for RecordingHost {
    fn invoke(&mut self, request: &EffectRequest) -> Result<Vec<RuntimeValue>, EffectHostError> {
        self.requests.push(request.clone());
        Ok(Vec::new())
    }
}

#[test]
fn effect_pattern_preserves_explicit_authority_and_reference_replay() {
    let mut registry = DefinitionRegistry::new();
    let effect_contract = ContractDescriptor::new(
        ContractId::new("example.log_contract").unwrap(),
        VERSION,
        vec![ContractField::new(field("message"), ValueType::Text)],
        Vec::new(),
    )
    .unwrap();
    let contract_ref = effect_contract.reference();
    registry.register_contract(effect_contract).unwrap();
    let effect =
        EffectDescriptor::new(EffectId::new("example.log").unwrap(), VERSION, contract_ref);
    let effect_ref = effect.reference();
    registry.register_effect(effect).unwrap();

    let core = CoreModule::new(
        Vec::new(),
        Vec::new(),
        CoreRegion::single(CoreBlock::new(vec![
            CoreOperation::Const {
                result: CoreValueId::new(0),
                value_type: ValueType::Text,
                value: RuntimeValue::Text("constructed effect".to_owned()),
            },
            CoreOperation::EffectCall {
                effect: effect_ref.clone(),
                arguments: vec![CoreValueId::new(0)],
                results: Vec::new(),
            },
        ])),
    )
    .unwrap();
    let mut artifacts = MemoryArtifactSource::new();
    let module_key = register_module(
        &mut registry,
        ModuleManifest::new(
            ModuleId::new("example.effectful").unwrap(),
            VERSION,
            vec![core_artifact(&mut artifacts, &core)],
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            vec![effect_ref.clone()],
            Vec::new(),
        )
        .unwrap(),
    );

    let graph = SystemGraph::empty(SystemId::new("example.constructed_effect").unwrap());
    let pattern =
        ExplicitEffectInstance::new(instance("effectful"), module_key, vec![effect_ref]).unwrap();
    let expansion = pattern
        .expand(&graph, &registry)
        .expect("expand effect pattern");
    let graph = expansion
        .apply(&graph, &registry)
        .expect("apply effect expansion");
    assert_eq!(graph.effect_grants().len(), 1);

    let program = compile_reference(&graph, &registry, &artifacts).expect("compile effect");
    let mut runtime = ReferenceRuntime::new();
    let mut recording = RecordingHost::default();
    let first = runtime
        .execute(&program, &mut recording, &CancellationToken::new())
        .unwrap();
    assert_eq!(recording.requests.len(), 1);

    let mut replay_runtime = ReferenceRuntime::new();
    let mut replay = ReplayEffectHost::from_trace(first.trace());
    let second = replay_runtime
        .execute(&program, &mut replay, &CancellationToken::new())
        .unwrap();
    assert!(replay.is_exhausted());
    assert_eq!(second.trace(), first.trace());
}
