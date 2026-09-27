use smi_compiler::{compile_reference, MemoryArtifactSource};
use smi_ir::{
    ArtifactBinding, ContractDescriptor, ContractField, ContractId, CoreBlock, CoreInput,
    CoreModule, CoreOperation, CoreOutput, CoreProgram, CoreRegion, CoreValueId,
    DefinitionRegistry, EffectDescriptor, EffectGrant, EffectId, FieldName, GraphDelta,
    GraphOperation, InputEndpoint, InstanceId, ModuleId, ModuleInstance, ModuleManifest,
    OutputEndpoint, PortDescriptor, Route, RouteId, RuntimeValue, SemanticVersion, StateDescriptor,
    StateId, StateOwnershipDescriptor, StateSlot, SystemGraph, SystemId, ValueType,
};
use smi_runtime::{
    CancellationToken, EffectHost, EffectHostError, EffectRequest, ExecutionResult,
    ReferenceRuntime, RejectEffects, ReplayEffectHost, RuntimeError,
};

const VERSION: SemanticVersion = SemanticVersion::new(1, 0, 0);

fn field(name: &str) -> FieldName {
    FieldName::new(name).expect("valid field name")
}

fn instance(name: &str) -> InstanceId {
    InstanceId::new(name).expect("valid instance id")
}

fn core_artifact(source: &mut MemoryArtifactSource, module: &CoreModule) -> ArtifactBinding {
    let bytes = module.to_canonical_bytes().expect("canonical Core module");
    ArtifactBinding::new(field("reference_core"), source.insert(bytes))
}

fn register_module(
    registry: &mut DefinitionRegistry,
    manifest: ModuleManifest,
) -> smi_ir::ModuleKey {
    let key = manifest.key().expect("module key");
    registry.register_module(manifest).expect("register module");
    key
}

fn apply(
    graph: &SystemGraph,
    registry: &DefinitionRegistry,
    operations: Vec<GraphOperation>,
) -> SystemGraph {
    GraphDelta::new(graph.revision().expect("graph revision"), operations)
        .expect("valid delta")
        .apply(graph, registry)
        .expect("apply graph delta")
}

#[test]
fn pure_modules_lower_route_and_execute_deterministically() {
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
            ModuleId::new("example.source").expect("module id"),
            VERSION,
            vec![core_artifact(&mut artifacts, &source_core)],
            Vec::new(),
            vec![PortDescriptor::new(field("text"), ValueType::Text).expect("output")],
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
        )
        .expect("source manifest"),
    );
    let append_key = register_module(
        &mut registry,
        ModuleManifest::new(
            ModuleId::new("example.append").expect("module id"),
            VERSION,
            vec![core_artifact(&mut artifacts, &append_core)],
            vec![PortDescriptor::new(field("input"), ValueType::Text).expect("input")],
            vec![PortDescriptor::new(field("text"), ValueType::Text).expect("output")],
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
        )
        .expect("append manifest"),
    );

    let graph = SystemGraph::empty(SystemId::new("example.pure").expect("system id"));
    let source_id = instance("source");
    let append_id = instance("append");
    let graph = apply(
        &graph,
        &registry,
        vec![
            GraphOperation::AddInstance(ModuleInstance::new(source_id.clone(), source_key)),
            GraphOperation::AddInstance(ModuleInstance::new(append_id.clone(), append_key)),
            GraphOperation::AddRoute(Route::new(
                RouteId::new("route.text").expect("route id"),
                OutputEndpoint::new(source_id, field("text")),
                InputEndpoint::new(append_id.clone(), field("input")),
            )),
        ],
    );

    let program = compile_reference(&graph, &registry, &artifacts).expect("compile reference");
    let mut runtime = ReferenceRuntime::new();
    let mut host = RejectEffects;
    let result = runtime
        .execute(&program, &mut host, &CancellationToken::new())
        .expect("execute pure graph");
    assert_eq!(
        result
            .instance_outputs(&append_id)
            .expect("append outputs")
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

fn build_counter_program() -> (CoreProgram, InstanceId, InstanceId) {
    let mut artifacts = MemoryArtifactSource::new();
    let counter_core = counter_core_module();
    let mut registry = DefinitionRegistry::new();
    let state = StateDescriptor::new(
        StateId::new("example.counter_state").expect("state id"),
        VERSION,
        ValueType::I64,
    )
    .expect("state descriptor");
    let state_ref = state.reference();
    registry.register_state(state).expect("register state");
    let counter_key = register_module(
        &mut registry,
        ModuleManifest::new(
            ModuleId::new("example.counter").expect("module id"),
            VERSION,
            vec![core_artifact(&mut artifacts, &counter_core)],
            Vec::new(),
            vec![PortDescriptor::new(field("count"), ValueType::I64).expect("output")],
            Vec::new(),
            Vec::new(),
            Vec::new(),
            vec![StateSlot::new(
                field("counter"),
                StateOwnershipDescriptor::exclusive(state_ref),
            )],
        )
        .expect("counter manifest"),
    );
    let graph = SystemGraph::empty(SystemId::new("example.stateful").expect("system id"));
    let first_counter = instance("counter_a");
    let second_counter = instance("counter_b");
    let graph = apply(
        &graph,
        &registry,
        vec![
            GraphOperation::AddInstance(ModuleInstance::new(
                first_counter.clone(),
                counter_key.clone(),
            )),
            GraphOperation::AddInstance(ModuleInstance::new(second_counter.clone(), counter_key)),
        ],
    );
    let program = compile_reference(&graph, &registry, &artifacts).expect("compile counter");
    (program, first_counter, second_counter)
}

fn assert_counter_value(result: &ExecutionResult, instance: &InstanceId, expected: i64) {
    assert_eq!(
        result
            .instance_outputs(instance)
            .expect("counter output")
            .get(&field("count")),
        Some(&RuntimeValue::I64(expected))
    );
}

#[test]
fn state_is_instance_local_persistent_and_pre_cancel_is_safe() {
    let (program, first_counter, second_counter) = build_counter_program();
    let mut runtime = ReferenceRuntime::new();
    runtime
        .seed_state(
            &program,
            &first_counter,
            &field("counter"),
            RuntimeValue::I64(0),
        )
        .expect("seed first state");
    runtime
        .seed_state(
            &program,
            &second_counter,
            &field("counter"),
            RuntimeValue::I64(10),
        )
        .expect("seed second state");
    let mut host = RejectEffects;
    let first = runtime
        .execute(&program, &mut host, &CancellationToken::new())
        .expect("first counter execution");
    let second = runtime
        .execute(&program, &mut host, &CancellationToken::new())
        .expect("second counter execution");
    assert_counter_value(&first, &first_counter, 1);
    assert_counter_value(&first, &second_counter, 11);
    assert_counter_value(&second, &first_counter, 2);
    assert_counter_value(&second, &second_counter, 12);

    let before_cancel = runtime.snapshot();
    let token = CancellationToken::new();
    token.cancel();
    let failure = runtime
        .execute(&program, &mut host, &token)
        .expect_err("pre-cancelled execution must stop");
    assert_eq!(failure.error(), &RuntimeError::Cancelled);
    assert_eq!(runtime.state(), &before_cancel);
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
fn effect_receipts_replay_to_the_same_trace() {
    let mut registry = DefinitionRegistry::new();
    let effect_contract = ContractDescriptor::new(
        ContractId::new("example.log_contract").expect("contract id"),
        VERSION,
        vec![ContractField::new(field("message"), ValueType::Text)],
        Vec::new(),
    )
    .expect("effect contract");
    let effect_contract_ref = effect_contract.reference();
    registry
        .register_contract(effect_contract)
        .expect("register effect contract");
    let effect_descriptor = EffectDescriptor::new(
        EffectId::new("example.log").expect("effect id"),
        VERSION,
        effect_contract_ref,
    );
    let effect_ref = effect_descriptor.reference();
    registry
        .register_effect(effect_descriptor)
        .expect("register effect");

    let core = CoreModule::new(
        Vec::new(),
        Vec::new(),
        CoreRegion::single(CoreBlock::new(vec![
            CoreOperation::Const {
                result: CoreValueId::new(0),
                value_type: ValueType::Text,
                value: RuntimeValue::Text("record me".to_owned()),
            },
            CoreOperation::EffectCall {
                effect: effect_ref.clone(),
                arguments: vec![CoreValueId::new(0)],
                results: Vec::new(),
            },
        ])),
    )
    .expect("effect Core module");
    let mut artifacts = MemoryArtifactSource::new();
    let module_key = register_module(
        &mut registry,
        ModuleManifest::new(
            ModuleId::new("example.effectful").expect("module id"),
            VERSION,
            vec![core_artifact(&mut artifacts, &core)],
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            vec![effect_ref.clone()],
            Vec::new(),
        )
        .expect("effect manifest"),
    );

    let graph = SystemGraph::empty(SystemId::new("example.effect_program").expect("system id"));
    let effect_instance = instance("effectful");
    let graph = apply(
        &graph,
        &registry,
        vec![
            GraphOperation::AddInstance(ModuleInstance::new(effect_instance.clone(), module_key)),
            GraphOperation::GrantEffect(EffectGrant::new(effect_instance, effect_ref)),
        ],
    );
    let program = compile_reference(&graph, &registry, &artifacts).expect("compile effect program");

    let mut first_runtime = ReferenceRuntime::new();
    let mut recording_host = RecordingHost::default();
    let first = first_runtime
        .execute(&program, &mut recording_host, &CancellationToken::new())
        .expect("first effect execution");
    assert_eq!(recording_host.requests.len(), 1);

    let mut replay_runtime = ReferenceRuntime::new();
    let mut replay_host = ReplayEffectHost::from_trace(first.trace());
    let replay = replay_runtime
        .execute(&program, &mut replay_host, &CancellationToken::new())
        .expect("replay execution");
    assert!(replay_host.is_exhausted());
    assert_eq!(replay.trace(), first.trace());
}
