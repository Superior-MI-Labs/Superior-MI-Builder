use smi_cli::{ArtifactPayload, BuilderBundle};
use smi_ir::{
    ArtifactBinding, ArtifactRef, ContractDescriptor, ContractField, ContractId, CoreBlock,
    CoreInput, CoreModule, CoreOperation, CoreOutput, CoreRegion, CoreValueId, EffectDescriptor,
    EffectId, EffectRef, FieldName, ModuleId, ModuleKey, ModuleManifest, PortDescriptor,
    RuntimeValue, SemanticVersion, Sha256Digest, StateDescriptor, StateId,
    StateOwnershipDescriptor, StateSlot, SystemGraph, SystemId, ValueType,
};

pub const VERSION: SemanticVersion = SemanticVersion::new(1, 0, 0);

pub struct QualificationFixture {
    pub bundle: BuilderBundle,
    pub source: ModuleKey,
    pub queue: ModuleKey,
    pub sink: ModuleKey,
    pub logger: ModuleKey,
    pub log_effect: EffectRef,
}

pub fn field(value: &str) -> FieldName {
    FieldName::new(value).expect("valid field")
}

fn artifact(core: &CoreModule) -> (ArtifactBinding, ArtifactPayload) {
    let bytes = core.to_canonical_bytes().expect("canonical Core module");
    let reference = ArtifactRef::new(Sha256Digest::of_bytes(&bytes), bytes.len() as u64);
    (
        ArtifactBinding::new(field("reference_core"), reference.clone()),
        ArtifactPayload::new(reference, bytes),
    )
}

fn source_module() -> (ModuleManifest, ArtifactPayload) {
    let core = CoreModule::new(
        Vec::new(),
        vec![CoreOutput::new(
            field("event"),
            CoreValueId::new(0),
            ValueType::Text,
        )],
        CoreRegion::single(CoreBlock::new(vec![CoreOperation::Const {
            result: CoreValueId::new(0),
            value_type: ValueType::Text,
            value: RuntimeValue::Text("event".to_owned()),
        }])),
    )
    .expect("source Core module");
    let (artifact, payload) = artifact(&core);
    let manifest = ModuleManifest::new(
        ModuleId::new("r1.event_source").expect("module id"),
        VERSION,
        vec![artifact],
        Vec::new(),
        vec![PortDescriptor::new(field("event"), ValueType::Text).expect("output")],
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
    )
    .expect("source manifest");
    (manifest, payload)
}

fn queue_module(state_ref: smi_ir::StateRef) -> (ModuleManifest, ArtifactPayload) {
    let queue_type = ValueType::List(Box::new(ValueType::Text));
    let core = CoreModule::new(
        vec![CoreInput::new(
            field("event"),
            CoreValueId::new(0),
            ValueType::Text,
        )],
        vec![CoreOutput::new(
            field("event"),
            CoreValueId::new(3),
            ValueType::Text,
        )],
        CoreRegion::single(CoreBlock::new(vec![
            CoreOperation::StateRead {
                result: CoreValueId::new(1),
                slot: field("queue"),
                value_type: queue_type,
            },
            CoreOperation::ListPushBoundedDropOldest {
                result: CoreValueId::new(2),
                list: CoreValueId::new(1),
                item: CoreValueId::new(0),
                capacity: 3,
            },
            CoreOperation::StateWrite {
                slot: field("queue"),
                value: CoreValueId::new(2),
            },
            CoreOperation::Identity {
                result: CoreValueId::new(3),
                input: CoreValueId::new(0),
            },
        ])),
    )
    .expect("queue Core module");
    let (artifact, payload) = artifact(&core);
    let manifest = ModuleManifest::new(
        ModuleId::new("r1.bounded_queue").expect("module id"),
        VERSION,
        vec![artifact],
        vec![PortDescriptor::new(field("event"), ValueType::Text).expect("input")],
        vec![PortDescriptor::new(field("event"), ValueType::Text).expect("output")],
        Vec::new(),
        Vec::new(),
        Vec::new(),
        vec![StateSlot::new(
            field("queue"),
            StateOwnershipDescriptor::exclusive(state_ref),
        )],
    )
    .expect("queue manifest");
    (manifest, payload)
}

fn sink_module() -> (ModuleManifest, ArtifactPayload) {
    let core = CoreModule::new(
        vec![CoreInput::new(
            field("event"),
            CoreValueId::new(0),
            ValueType::Text,
        )],
        vec![CoreOutput::new(
            field("event"),
            CoreValueId::new(1),
            ValueType::Text,
        )],
        CoreRegion::single(CoreBlock::new(vec![CoreOperation::Identity {
            result: CoreValueId::new(1),
            input: CoreValueId::new(0),
        }])),
    )
    .expect("sink Core module");
    let (artifact, payload) = artifact(&core);
    let manifest = ModuleManifest::new(
        ModuleId::new("r1.event_sink").expect("module id"),
        VERSION,
        vec![artifact],
        vec![PortDescriptor::new(field("event"), ValueType::Text).expect("input")],
        vec![PortDescriptor::new(field("event"), ValueType::Text).expect("output")],
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
    )
    .expect("sink manifest");
    (manifest, payload)
}

fn logger_module(effect: &EffectRef) -> (ModuleManifest, ArtifactPayload) {
    let core = CoreModule::new(
        Vec::new(),
        Vec::new(),
        CoreRegion::single(CoreBlock::new(vec![
            CoreOperation::Const {
                result: CoreValueId::new(0),
                value_type: ValueType::Text,
                value: RuntimeValue::Text("fallback logging active".to_owned()),
            },
            CoreOperation::EffectCall {
                effect: effect.clone(),
                arguments: vec![CoreValueId::new(0)],
                results: Vec::new(),
            },
        ])),
    )
    .expect("logger Core module");
    let (artifact, payload) = artifact(&core);
    let manifest = ModuleManifest::new(
        ModuleId::new("r1.fallback_logger").expect("module id"),
        VERSION,
        vec![artifact],
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
        vec![effect.clone()],
        Vec::new(),
    )
    .expect("logger manifest");
    (manifest, payload)
}

pub fn qualification_fixture() -> QualificationFixture {
    let queue_state = StateDescriptor::new(
        StateId::new("r1.queue_state").expect("state id"),
        VERSION,
        ValueType::List(Box::new(ValueType::Text)),
    )
    .expect("queue state");
    let log_contract = ContractDescriptor::new(
        ContractId::new("r1.log_contract").expect("contract id"),
        VERSION,
        vec![ContractField::new(field("message"), ValueType::Text)],
        Vec::new(),
    )
    .expect("log contract");
    let log_effect = EffectDescriptor::new(
        EffectId::new("r1.log").expect("effect id"),
        VERSION,
        log_contract.reference(),
    );
    let log_effect_ref = log_effect.reference();
    let (source, source_payload) = source_module();
    let (queue, queue_payload) = queue_module(queue_state.reference());
    let (sink, sink_payload) = sink_module();
    let (logger, logger_payload) = logger_module(&log_effect_ref);
    let keys = (
        source.key().expect("source key"),
        queue.key().expect("queue key"),
        sink.key().expect("sink key"),
        logger.key().expect("logger key"),
    );
    QualificationFixture {
        bundle: BuilderBundle::new(
            vec![log_contract],
            Vec::new(),
            vec![log_effect],
            vec![queue_state],
            vec![source, queue, sink, logger],
            SystemGraph::empty(SystemId::new("r1.clean_room").expect("system id")),
            vec![source_payload, queue_payload, sink_payload, logger_payload],
        ),
        source: keys.0,
        queue: keys.1,
        sink: keys.2,
        logger: keys.3,
        log_effect: log_effect_ref,
    }
}
