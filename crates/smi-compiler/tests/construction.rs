use smi_compiler::{
    ConstructionError, ExplicitEffectInstance, IndependentReplicas, LinearDataPipeline,
    PipelineStage,
};
use smi_ir::{
    ArtifactBinding, ArtifactRef, CapabilityDescriptor, CapabilityId, CapabilityRequirement,
    ContractDescriptor, ContractId, DefinitionRegistry, EffectDescriptor, EffectId, FieldName,
    GraphApplyError, GraphDelta, GraphOperation, InstanceId, ModuleId, ModuleInstance, ModuleKey,
    ModuleManifest, PortDescriptor, RouteId, SemanticVersion, Sha256Digest, SystemGraph, SystemId,
    ValueType,
};

const VERSION: SemanticVersion = SemanticVersion::new(1, 0, 0);

fn field(name: &str) -> FieldName {
    FieldName::new(name).expect("valid field")
}

fn instance(name: &str) -> InstanceId {
    InstanceId::new(name).expect("valid instance")
}

fn artifact(tag: &str) -> ArtifactBinding {
    ArtifactBinding::new(
        field("implementation"),
        ArtifactRef::new(Sha256Digest::of_bytes(tag.as_bytes()), tag.len() as u64),
    )
}

fn manifest(
    id: &str,
    inputs: Vec<(&str, ValueType)>,
    outputs: Vec<(&str, ValueType)>,
) -> ModuleManifest {
    ModuleManifest::new(
        ModuleId::new(id).expect("module id"),
        VERSION,
        vec![artifact(id)],
        inputs
            .into_iter()
            .map(|(name, ty)| PortDescriptor::new(field(name), ty).expect("input"))
            .collect(),
        outputs
            .into_iter()
            .map(|(name, ty)| PortDescriptor::new(field(name), ty).expect("output"))
            .collect(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
    )
    .expect("manifest")
}

fn register(registry: &mut DefinitionRegistry, manifest: ModuleManifest) -> ModuleKey {
    let key = manifest.key().expect("module key");
    registry.register_module(manifest).expect("register module");
    key
}

fn pipeline(
    scope: &str,
    source: ModuleKey,
    transform: ModuleKey,
    sink: ModuleKey,
) -> LinearDataPipeline {
    LinearDataPipeline::new(
        instance(scope),
        vec![
            PipelineStage::new(field("source"), source),
            PipelineStage::new(field("transform"), transform),
            PipelineStage::new(field("sink"), sink),
        ],
    )
    .expect("pipeline")
}

#[test]
fn pipeline_expansion_is_canonical_and_registry_order_independent() {
    let source = manifest(
        "example.source",
        Vec::new(),
        vec![("value", ValueType::Text)],
    );
    let transform = manifest(
        "example.transform",
        vec![("input", ValueType::Text)],
        vec![("output", ValueType::Text)],
    );
    let sink = manifest(
        "example.sink",
        vec![("input", ValueType::Text)],
        vec![("seen", ValueType::Bool)],
    );
    let source_key = source.key().expect("source key");
    let transform_key = transform.key().expect("transform key");
    let sink_key = sink.key().expect("sink key");

    let mut first_registry = DefinitionRegistry::new();
    first_registry
        .register_module(source.clone())
        .expect("register source");
    first_registry
        .register_module(transform.clone())
        .expect("register transform");
    first_registry
        .register_module(sink.clone())
        .expect("register sink");

    let mut second_registry = DefinitionRegistry::new();
    second_registry
        .register_module(sink)
        .expect("register sink");
    second_registry
        .register_module(source)
        .expect("register source");
    second_registry
        .register_module(transform)
        .expect("register transform");

    let graph = SystemGraph::empty(SystemId::new("example.pipeline").expect("system id"));
    let pattern = pipeline("flow", source_key, transform_key, sink_key);
    let first = pattern
        .expand(&graph, &first_registry)
        .expect("first expansion");
    let second = pattern
        .expand(&graph, &second_registry)
        .expect("second expansion");

    assert_eq!(
        first.to_canonical_bytes().expect("first bytes"),
        second.to_canonical_bytes().expect("second bytes")
    );
    let expanded = first.apply(&graph, &first_registry).expect("apply pattern");
    assert!(expanded.instance(&instance("flow.stage.source")).is_some());
    assert!(expanded
        .instance(&instance("flow.stage.transform"))
        .is_some());
    assert!(expanded.instance(&instance("flow.stage.sink")).is_some());
    assert_eq!(expanded.routes().len(), 2);
    assert_eq!(
        expanded.routes()[0].id(),
        &RouteId::new("flow.route.source_to_transform").unwrap()
    );
    assert_eq!(
        expanded.routes()[1].id(),
        &RouteId::new("flow.route.transform_to_sink").unwrap()
    );
}

#[test]
fn pipeline_rejects_type_mismatch_before_graph_mutation() {
    let mut registry = DefinitionRegistry::new();
    let source = register(
        &mut registry,
        manifest(
            "example.source",
            Vec::new(),
            vec![("value", ValueType::Text)],
        ),
    );
    let sink = register(
        &mut registry,
        manifest("example.sink", vec![("input", ValueType::I64)], Vec::new()),
    );
    let graph = SystemGraph::empty(SystemId::new("example.type_mismatch").unwrap());
    let pattern = LinearDataPipeline::new(
        instance("flow"),
        vec![
            PipelineStage::new(field("source"), source),
            PipelineStage::new(field("sink"), sink),
        ],
    )
    .unwrap();

    let error = pattern
        .expand(&graph, &registry)
        .expect_err("type mismatch must fail construction");
    assert!(matches!(
        error,
        ConstructionError::PipelineTypeMismatch {
            output: ValueType::Text,
            input: ValueType::I64,
            ..
        }
    ));
    assert!(graph.instances().is_empty());
}

#[test]
fn expansion_remains_bound_to_the_exact_base_revision() {
    let mut registry = DefinitionRegistry::new();
    let source = register(
        &mut registry,
        manifest(
            "example.source",
            Vec::new(),
            vec![("value", ValueType::Text)],
        ),
    );
    let sink = register(
        &mut registry,
        manifest("example.sink", vec![("input", ValueType::Text)], Vec::new()),
    );
    let graph = SystemGraph::empty(SystemId::new("example.stale").unwrap());
    let pattern = LinearDataPipeline::new(
        instance("flow"),
        vec![
            PipelineStage::new(field("source"), source.clone()),
            PipelineStage::new(field("sink"), sink),
        ],
    )
    .unwrap();
    let expansion = pattern.expand(&graph, &registry).expect("expansion");

    let unrelated = GraphDelta::new(
        graph.revision().unwrap(),
        vec![GraphOperation::AddInstance(ModuleInstance::new(
            instance("unrelated"),
            source,
        ))],
    )
    .unwrap()
    .apply(&graph, &registry)
    .expect("mutated graph");

    assert!(matches!(
        expansion.apply(&unrelated, &registry),
        Err(GraphApplyError::StaleRevision { .. })
    ));
}

#[test]
fn generated_name_collisions_and_overflow_are_explicit() {
    let mut registry = DefinitionRegistry::new();
    let source = register(
        &mut registry,
        manifest(
            "example.source",
            Vec::new(),
            vec![("value", ValueType::Text)],
        ),
    );
    let sink = register(
        &mut registry,
        manifest("example.sink", vec![("input", ValueType::Text)], Vec::new()),
    );
    let graph = SystemGraph::empty(SystemId::new("example.collisions").unwrap());
    let occupied = GraphDelta::new(
        graph.revision().unwrap(),
        vec![GraphOperation::AddInstance(ModuleInstance::new(
            instance("flow.stage.source"),
            source.clone(),
        ))],
    )
    .unwrap()
    .apply(&graph, &registry)
    .unwrap();
    let pattern = LinearDataPipeline::new(
        instance("flow"),
        vec![
            PipelineStage::new(field("source"), source.clone()),
            PipelineStage::new(field("sink"), sink.clone()),
        ],
    )
    .unwrap();
    assert!(matches!(
        pattern.expand(&occupied, &registry),
        Err(ConstructionError::InstanceCollision { .. })
    ));

    let long_scope = instance(&"a".repeat(120));
    let overflow = LinearDataPipeline::new(
        long_scope,
        vec![
            PipelineStage::new(field("source"), source),
            PipelineStage::new(field("sink"), sink),
        ],
    )
    .unwrap();
    assert!(matches!(
        overflow.expand(&graph, &registry),
        Err(ConstructionError::GeneratedInstanceId { .. })
    ));
}

#[test]
fn replica_recipe_rejects_zero_and_generates_stable_distinct_instances() {
    let mut registry = DefinitionRegistry::new();
    let module = register(
        &mut registry,
        manifest(
            "example.closed",
            Vec::new(),
            vec![("value", ValueType::I64)],
        ),
    );
    assert!(matches!(
        IndependentReplicas::new(instance("replicas"), module.clone(), 0),
        Err(ConstructionError::ZeroReplicas)
    ));

    let graph = SystemGraph::empty(SystemId::new("example.replicas").unwrap());
    let delta = IndependentReplicas::new(instance("workers"), module, 3)
        .unwrap()
        .expand(&graph, &registry)
        .unwrap();
    let expanded = delta.apply(&graph, &registry).unwrap();
    assert!(expanded
        .instance(&instance("workers.replica.r0000"))
        .is_some());
    assert!(expanded
        .instance(&instance("workers.replica.r0001"))
        .is_some());
    assert!(expanded
        .instance(&instance("workers.replica.r0002"))
        .is_some());
}

#[test]
fn effect_recipe_canonicalizes_request_order_but_requires_the_complete_declared_set() {
    let contract = ContractDescriptor::new(
        ContractId::new("example.effect_contract").unwrap(),
        VERSION,
        Vec::new(),
        Vec::new(),
    )
    .unwrap();
    let contract_ref = contract.reference();
    let first_effect = EffectDescriptor::new(
        EffectId::new("example.effect_a").unwrap(),
        VERSION,
        contract_ref.clone(),
    );
    let second_effect = EffectDescriptor::new(
        EffectId::new("example.effect_b").unwrap(),
        VERSION,
        contract_ref,
    );
    let first_ref = first_effect.reference();
    let second_ref = second_effect.reference();

    let mut registry = DefinitionRegistry::new();
    registry.register_contract(contract).unwrap();
    registry.register_effect(first_effect).unwrap();
    registry.register_effect(second_effect).unwrap();
    let manifest = ModuleManifest::new(
        ModuleId::new("example.effectful").unwrap(),
        VERSION,
        vec![artifact("effectful")],
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
        vec![second_ref.clone(), first_ref.clone()],
        Vec::new(),
    )
    .unwrap();
    let key = register(&mut registry, manifest);
    let graph = SystemGraph::empty(SystemId::new("example.effects").unwrap());

    let first = ExplicitEffectInstance::new(
        instance("effectful"),
        key.clone(),
        vec![second_ref.clone(), first_ref.clone()],
    )
    .unwrap();
    let second = ExplicitEffectInstance::new(
        instance("effectful"),
        key.clone(),
        vec![first_ref.clone(), second_ref.clone()],
    )
    .unwrap();
    assert_eq!(first.effects(), second.effects());
    assert_eq!(
        first
            .expand(&graph, &registry)
            .unwrap()
            .to_canonical_bytes()
            .unwrap(),
        second
            .expand(&graph, &registry)
            .unwrap()
            .to_canonical_bytes()
            .unwrap()
    );

    let incomplete =
        ExplicitEffectInstance::new(instance("effectful"), key, vec![first_ref]).unwrap();
    assert!(matches!(
        incomplete.expand(&graph, &registry),
        Err(ConstructionError::EffectGrantSetMismatch { .. })
    ));
}

#[test]
fn pipeline_rejects_duplicate_labels_and_hidden_capability_or_effect_policy() {
    let plain_source = manifest(
        "example.plain_source",
        Vec::new(),
        vec![("value", ValueType::Text)],
    );
    let plain_sink = manifest(
        "example.plain_sink",
        vec![("input", ValueType::Text)],
        Vec::new(),
    );
    let source_key = plain_source.key().unwrap();
    let sink_key = plain_sink.key().unwrap();
    assert!(matches!(
        LinearDataPipeline::new(
            instance("duplicate"),
            vec![
                PipelineStage::new(field("same"), source_key.clone()),
                PipelineStage::new(field("same"), sink_key.clone()),
            ],
        ),
        Err(ConstructionError::DuplicateStageLabel { .. })
    ));

    let contract = ContractDescriptor::new(
        ContractId::new("example.policy_contract").unwrap(),
        VERSION,
        Vec::new(),
        Vec::new(),
    )
    .unwrap();
    let capability = CapabilityDescriptor::new(
        CapabilityId::new("example.policy_capability").unwrap(),
        VERSION,
        contract.reference(),
    );
    let effect = EffectDescriptor::new(
        EffectId::new("example.policy_effect").unwrap(),
        VERSION,
        contract.reference(),
    );

    let capability_sink = ModuleManifest::new(
        ModuleId::new("example.capability_sink").unwrap(),
        VERSION,
        vec![artifact("capability_sink")],
        vec![PortDescriptor::new(field("input"), ValueType::Text).unwrap()],
        Vec::new(),
        Vec::new(),
        vec![CapabilityRequirement::new(
            field("provider"),
            capability.reference(),
        )],
        Vec::new(),
        Vec::new(),
    )
    .unwrap();
    let effect_source = ModuleManifest::new(
        ModuleId::new("example.effect_source").unwrap(),
        VERSION,
        vec![artifact("effect_source")],
        Vec::new(),
        vec![PortDescriptor::new(field("value"), ValueType::Text).unwrap()],
        Vec::new(),
        Vec::new(),
        vec![effect.reference()],
        Vec::new(),
    )
    .unwrap();

    let mut registry = DefinitionRegistry::new();
    let plain_source_key = register(&mut registry, plain_source);
    let plain_sink_key = register(&mut registry, plain_sink);
    let capability_sink_key = register(&mut registry, capability_sink);
    let effect_source_key = register(&mut registry, effect_source);
    let graph = SystemGraph::empty(SystemId::new("example.policy_rejection").unwrap());

    let capability_pattern = LinearDataPipeline::new(
        instance("capability_flow"),
        vec![
            PipelineStage::new(field("source"), plain_source_key),
            PipelineStage::new(field("sink"), capability_sink_key),
        ],
    )
    .unwrap();
    assert!(matches!(
        capability_pattern.expand(&graph, &registry),
        Err(ConstructionError::PipelineCapabilityRequirements { .. })
    ));

    let effect_pattern = LinearDataPipeline::new(
        instance("effect_flow"),
        vec![
            PipelineStage::new(field("source"), effect_source_key),
            PipelineStage::new(field("sink"), plain_sink_key),
        ],
    )
    .unwrap();
    assert!(matches!(
        effect_pattern.expand(&graph, &registry),
        Err(ConstructionError::PipelineEffects { .. })
    ));
}

#[test]
fn replicas_reject_modules_that_are_not_independent() {
    let mut registry = DefinitionRegistry::new();
    let module = register(
        &mut registry,
        manifest(
            "example.input_worker",
            vec![("input", ValueType::Text)],
            Vec::new(),
        ),
    );
    let graph = SystemGraph::empty(SystemId::new("example.bad_replicas").unwrap());
    let pattern = IndependentReplicas::new(instance("workers"), module, 2).unwrap();
    assert!(matches!(
        pattern.expand(&graph, &registry),
        Err(ConstructionError::ReplicaModuleNotIndependent { inputs: 1, .. })
    ));
}
