use smi_compiler::{verify_and_resolve, Diagnostic, ResolutionSource};
use smi_ir::{
    ArtifactBinding, ArtifactRef, CapabilityBinding, CapabilityDescriptor, CapabilityId,
    CapabilityRef, CapabilityRequirement, ContractDescriptor, ContractField, ContractId,
    DefinitionRegistry, EffectDescriptor, EffectGrant, EffectId, FieldName, GraphDelta,
    GraphOperation, InputEndpoint, InstanceId, ModuleId, ModuleInstance, ModuleManifest,
    OutputEndpoint, PortDescriptor, Route, RouteId, SemanticVersion, Sha256Digest, StateDescriptor,
    StateId, StateOwnershipDescriptor, StateSlot, SystemGraph, SystemId, ValueType, VersionedRef,
};

fn version() -> SemanticVersion {
    SemanticVersion::new(1, 0, 0)
}

fn text_contract(name: &str) -> ContractDescriptor {
    ContractDescriptor::new(
        ContractId::new(name).expect("contract id"),
        version(),
        vec![ContractField::new(
            FieldName::new("input").expect("field"),
            ValueType::Text,
        )],
        vec![ContractField::new(
            FieldName::new("output").expect("field"),
            ValueType::Text,
        )],
    )
    .expect("valid contract")
}

fn capability(name: &str, contract: &ContractDescriptor) -> CapabilityDescriptor {
    CapabilityDescriptor::new(
        CapabilityId::new(name).expect("capability id"),
        version(),
        contract.reference(),
    )
}

#[allow(clippy::too_many_arguments)]
fn module(
    name: &str,
    input: Option<ValueType>,
    output: Option<ValueType>,
    provides: Vec<CapabilityRef>,
    requires: Vec<CapabilityRequirement>,
    effects: Vec<smi_ir::EffectRef>,
    state_slots: Vec<StateSlot>,
) -> ModuleManifest {
    ModuleManifest::new(
        ModuleId::new(name).expect("module id"),
        version(),
        vec![ArtifactBinding::new(
            FieldName::new("implementation").expect("artifact name"),
            ArtifactRef::new(Sha256Digest::of_bytes(name.as_bytes()), name.len() as u64),
        )],
        input
            .map(|value_type| {
                vec![
                    PortDescriptor::new(FieldName::new("in").expect("input name"), value_type)
                        .expect("input port"),
                ]
            })
            .unwrap_or_default(),
        output
            .map(|value_type| {
                vec![
                    PortDescriptor::new(FieldName::new("out").expect("output name"), value_type)
                        .expect("output port"),
                ]
            })
            .unwrap_or_default(),
        provides,
        requires,
        effects,
        state_slots,
    )
    .expect("valid module")
}

fn register_module(
    registry: &mut DefinitionRegistry,
    manifest: ModuleManifest,
) -> smi_ir::ModuleKey {
    let key = manifest.key().expect("module key");
    registry.register_module(manifest).expect("register module");
    key
}

fn add_instances(
    graph: &SystemGraph,
    registry: &DefinitionRegistry,
    instances: Vec<ModuleInstance>,
) -> SystemGraph {
    GraphDelta::new(
        graph.revision().expect("revision"),
        instances
            .into_iter()
            .map(GraphOperation::AddInstance)
            .collect(),
    )
    .expect("delta")
    .apply(graph, registry)
    .expect("apply instances")
}

fn setup_capability_registry() -> (DefinitionRegistry, CapabilityRef) {
    let mut registry = DefinitionRegistry::new();
    let contract = text_contract("example.echo_contract");
    let capability = capability("example.echo", &contract);
    let capability_ref = capability.reference();
    registry
        .register_contract(contract)
        .expect("register contract");
    registry
        .register_capability(capability)
        .expect("register capability");
    (registry, capability_ref)
}

#[test]
fn unique_provider_is_inferred_without_policy_choice() {
    let (mut registry, capability) = setup_capability_registry();
    let provider = register_module(
        &mut registry,
        module(
            "example.provider",
            None,
            None,
            vec![capability.clone()],
            Vec::new(),
            Vec::new(),
            Vec::new(),
        ),
    );
    let consumer = register_module(
        &mut registry,
        module(
            "example.consumer",
            None,
            None,
            Vec::new(),
            vec![CapabilityRequirement::new(
                FieldName::new("echo").expect("slot"),
                capability.clone(),
            )],
            Vec::new(),
            Vec::new(),
        ),
    );
    let graph = add_instances(
        &SystemGraph::empty(SystemId::new("example.system").expect("system id")),
        &registry,
        vec![
            ModuleInstance::new(InstanceId::new("consumer").expect("id"), consumer),
            ModuleInstance::new(InstanceId::new("provider").expect("id"), provider),
        ],
    );

    let report = verify_and_resolve(&graph, &registry);
    assert!(report.is_valid());
    let bindings = report.resolution().expect("resolution").bindings();
    assert_eq!(bindings.len(), 1);
    assert_eq!(bindings[0].provider().as_str(), "provider");
    assert_eq!(bindings[0].source(), ResolutionSource::UniqueProvider);
}

#[test]
fn ambiguity_requires_an_explicit_binding() {
    let (mut registry, capability) = setup_capability_registry();
    let provider_a = register_module(
        &mut registry,
        module(
            "example.provider_a",
            None,
            None,
            vec![capability.clone()],
            Vec::new(),
            Vec::new(),
            Vec::new(),
        ),
    );
    let provider_b = register_module(
        &mut registry,
        module(
            "example.provider_b",
            None,
            None,
            vec![capability.clone()],
            Vec::new(),
            Vec::new(),
            Vec::new(),
        ),
    );
    let consumer = register_module(
        &mut registry,
        module(
            "example.consumer",
            None,
            None,
            Vec::new(),
            vec![CapabilityRequirement::new(
                FieldName::new("echo").expect("slot"),
                capability.clone(),
            )],
            Vec::new(),
            Vec::new(),
        ),
    );
    let base = SystemGraph::empty(SystemId::new("example.system").expect("system id"));
    let graph = add_instances(
        &base,
        &registry,
        vec![
            ModuleInstance::new(InstanceId::new("consumer").expect("id"), consumer),
            ModuleInstance::new(InstanceId::new("provider_a").expect("id"), provider_a),
            ModuleInstance::new(InstanceId::new("provider_b").expect("id"), provider_b),
        ],
    );

    let report = verify_and_resolve(&graph, &registry);
    assert!(matches!(
        report.diagnostics(),
        [Diagnostic::AmbiguousCapabilityProvider { candidates, .. }]
            if candidates.iter().map(InstanceId::as_str).collect::<Vec<_>>()
                == vec!["provider_a", "provider_b"]
    ));

    let explicit = GraphDelta::new(
        graph.revision().expect("revision"),
        vec![GraphOperation::BindCapability(CapabilityBinding::new(
            InstanceId::new("consumer").expect("consumer"),
            FieldName::new("echo").expect("slot"),
            InstanceId::new("provider_b").expect("provider"),
        ))],
    )
    .expect("delta")
    .apply(&graph, &registry)
    .expect("bind capability");
    let report = verify_and_resolve(&explicit, &registry);
    assert!(report.is_valid());
    assert_eq!(
        report.resolution().expect("resolution").bindings()[0].source(),
        ResolutionSource::Explicit
    );
    assert_eq!(
        report.resolution().expect("resolution").bindings()[0]
            .provider()
            .as_str(),
        "provider_b"
    );
}

#[test]
fn route_types_must_match_exactly_in_r1() {
    let mut registry = DefinitionRegistry::new();
    let source = register_module(
        &mut registry,
        module(
            "example.source",
            None,
            Some(ValueType::Text),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
        ),
    );
    let sink = register_module(
        &mut registry,
        module(
            "example.sink",
            Some(ValueType::Bytes),
            None,
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
        ),
    );
    let base = SystemGraph::empty(SystemId::new("example.system").expect("system"));
    let graph = GraphDelta::new(
        base.revision().expect("revision"),
        vec![
            GraphOperation::AddInstance(ModuleInstance::new(
                InstanceId::new("source").expect("id"),
                source,
            )),
            GraphOperation::AddInstance(ModuleInstance::new(
                InstanceId::new("sink").expect("id"),
                sink,
            )),
            GraphOperation::AddRoute(Route::new(
                RouteId::new("route").expect("route"),
                OutputEndpoint::new(
                    InstanceId::new("source").expect("source"),
                    FieldName::new("out").expect("port"),
                ),
                InputEndpoint::new(
                    InstanceId::new("sink").expect("sink"),
                    FieldName::new("in").expect("port"),
                ),
            )),
        ],
    )
    .expect("delta")
    .apply(&base, &registry)
    .expect("structurally valid graph");

    assert!(matches!(
        verify_and_resolve(&graph, &registry).diagnostics(),
        [Diagnostic::RouteTypeMismatch {
            source: ValueType::Text,
            destination: ValueType::Bytes,
            ..
        }]
    ));
}

#[test]
fn declared_effect_requires_definition_contract_and_grant() {
    let mut registry = DefinitionRegistry::new();
    let contract = text_contract("example.effect_contract");
    let effect = EffectDescriptor::new(
        EffectId::new("example.effect").expect("effect id"),
        version(),
        contract.reference(),
    );
    let effect_ref = effect.reference();
    registry.register_contract(contract).expect("contract");
    registry.register_effect(effect).expect("effect");
    let module = register_module(
        &mut registry,
        module(
            "example.effect_user",
            None,
            None,
            Vec::new(),
            Vec::new(),
            vec![effect_ref.clone()],
            Vec::new(),
        ),
    );
    let base = SystemGraph::empty(SystemId::new("example.system").expect("system"));
    let graph = add_instances(
        &base,
        &registry,
        vec![ModuleInstance::new(
            InstanceId::new("user").expect("id"),
            module,
        )],
    );
    assert!(matches!(
        verify_and_resolve(&graph, &registry).diagnostics(),
        [Diagnostic::MissingEffectGrant { .. }]
    ));

    let granted = GraphDelta::new(
        graph.revision().expect("revision"),
        vec![GraphOperation::GrantEffect(EffectGrant::new(
            InstanceId::new("user").expect("id"),
            effect_ref,
        ))],
    )
    .expect("delta")
    .apply(&graph, &registry)
    .expect("grant");
    assert!(verify_and_resolve(&granted, &registry).is_valid());
}

#[test]
fn missing_state_definition_is_precise() {
    let mut registry = DefinitionRegistry::new();
    let state_ref = VersionedRef::new(StateId::new("example.state").expect("state id"), version());
    let module = register_module(
        &mut registry,
        module(
            "example.stateful",
            None,
            None,
            Vec::new(),
            Vec::new(),
            Vec::new(),
            vec![StateSlot::new(
                FieldName::new("memory").expect("slot"),
                StateOwnershipDescriptor::exclusive(state_ref.clone()),
            )],
        ),
    );
    let graph = add_instances(
        &SystemGraph::empty(SystemId::new("example.system").expect("system")),
        &registry,
        vec![ModuleInstance::new(
            InstanceId::new("stateful").expect("id"),
            module,
        )],
    );
    assert!(matches!(
        verify_and_resolve(&graph, &registry).diagnostics(),
        [Diagnostic::MissingStateDefinition { state, .. }] if state == &state_ref
    ));

    registry
        .register_state(
            StateDescriptor::new(
                StateId::new("example.state").expect("state id"),
                version(),
                ValueType::Text,
            )
            .expect("state definition"),
        )
        .expect("register state");
    assert!(verify_and_resolve(&graph, &registry).is_valid());
}

#[test]
fn dataflow_cycles_are_rejected_until_iteration_is_explicit() {
    let mut registry = DefinitionRegistry::new();
    let a = register_module(
        &mut registry,
        module(
            "example.a",
            Some(ValueType::Text),
            Some(ValueType::Text),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
        ),
    );
    let b = register_module(
        &mut registry,
        module(
            "example.b",
            Some(ValueType::Text),
            Some(ValueType::Text),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
        ),
    );
    let base = SystemGraph::empty(SystemId::new("example.system").expect("system"));
    let graph = GraphDelta::new(
        base.revision().expect("revision"),
        vec![
            GraphOperation::AddInstance(ModuleInstance::new(InstanceId::new("a").expect("id"), a)),
            GraphOperation::AddInstance(ModuleInstance::new(InstanceId::new("b").expect("id"), b)),
            GraphOperation::AddRoute(Route::new(
                RouteId::new("a_to_b").expect("route"),
                OutputEndpoint::new(
                    InstanceId::new("a").expect("id"),
                    FieldName::new("out").expect("port"),
                ),
                InputEndpoint::new(
                    InstanceId::new("b").expect("id"),
                    FieldName::new("in").expect("port"),
                ),
            )),
            GraphOperation::AddRoute(Route::new(
                RouteId::new("b_to_a").expect("route"),
                OutputEndpoint::new(
                    InstanceId::new("b").expect("id"),
                    FieldName::new("out").expect("port"),
                ),
                InputEndpoint::new(
                    InstanceId::new("a").expect("id"),
                    FieldName::new("in").expect("port"),
                ),
            )),
        ],
    )
    .expect("delta")
    .apply(&base, &registry)
    .expect("structurally valid");

    assert!(matches!(
        verify_and_resolve(&graph, &registry).diagnostics(),
        [Diagnostic::DataflowCycle { cycle }]
            if cycle.iter().map(InstanceId::as_str).collect::<Vec<_>>() == vec!["a", "b", "a"]
    ));
}

#[test]
fn explicit_binding_to_non_provider_is_rejected() {
    let (mut registry, capability) = setup_capability_registry();
    let provider = register_module(
        &mut registry,
        module(
            "example.provider",
            None,
            None,
            vec![capability.clone()],
            Vec::new(),
            Vec::new(),
            Vec::new(),
        ),
    );
    let non_provider = register_module(
        &mut registry,
        module(
            "example.non_provider",
            None,
            None,
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
        ),
    );
    let consumer = register_module(
        &mut registry,
        module(
            "example.consumer",
            None,
            None,
            Vec::new(),
            vec![CapabilityRequirement::new(
                FieldName::new("echo").expect("slot"),
                capability.clone(),
            )],
            Vec::new(),
            Vec::new(),
        ),
    );
    let base = SystemGraph::empty(SystemId::new("example.system").expect("system"));
    let graph = add_instances(
        &base,
        &registry,
        vec![
            ModuleInstance::new(InstanceId::new("consumer").expect("id"), consumer),
            ModuleInstance::new(InstanceId::new("non_provider").expect("id"), non_provider),
            ModuleInstance::new(InstanceId::new("provider").expect("id"), provider),
        ],
    );
    let bound = GraphDelta::new(
        graph.revision().expect("revision"),
        vec![GraphOperation::BindCapability(CapabilityBinding::new(
            InstanceId::new("consumer").expect("consumer"),
            FieldName::new("echo").expect("slot"),
            InstanceId::new("non_provider").expect("provider"),
        ))],
    )
    .expect("delta")
    .apply(&graph, &registry)
    .expect("structurally valid binding");

    assert!(matches!(
        verify_and_resolve(&bound, &registry).diagnostics(),
        [Diagnostic::ExplicitProviderDoesNotProvideCapability { provider, .. }]
            if provider.as_str() == "non_provider"
    ));
}

#[test]
fn capability_dependency_cycles_are_rejected() {
    let mut registry = DefinitionRegistry::new();
    let contract_a = text_contract("example.contract_a");
    let contract_b = text_contract("example.contract_b");
    let capability_a = capability("example.capability_a", &contract_a);
    let capability_b = capability("example.capability_b", &contract_b);
    let capability_a_ref = capability_a.reference();
    let alternate_capability_ref = capability_b.reference();
    registry.register_contract(contract_a).expect("contract a");
    registry.register_contract(contract_b).expect("contract b");
    registry
        .register_capability(capability_a)
        .expect("capability a");
    registry
        .register_capability(capability_b)
        .expect("capability b");

    let module_a = register_module(
        &mut registry,
        module(
            "example.a",
            None,
            None,
            vec![capability_a_ref.clone()],
            vec![CapabilityRequirement::new(
                FieldName::new("needs_b").expect("slot"),
                alternate_capability_ref.clone(),
            )],
            Vec::new(),
            Vec::new(),
        ),
    );
    let module_b = register_module(
        &mut registry,
        module(
            "example.b",
            None,
            None,
            vec![alternate_capability_ref.clone()],
            vec![CapabilityRequirement::new(
                FieldName::new("needs_a").expect("slot"),
                capability_a_ref,
            )],
            Vec::new(),
            Vec::new(),
        ),
    );
    let graph = add_instances(
        &SystemGraph::empty(SystemId::new("example.system").expect("system")),
        &registry,
        vec![
            ModuleInstance::new(InstanceId::new("a").expect("id"), module_a),
            ModuleInstance::new(InstanceId::new("b").expect("id"), module_b),
        ],
    );

    assert!(matches!(
        verify_and_resolve(&graph, &registry).diagnostics(),
        [Diagnostic::CapabilityCycle { cycle }]
            if cycle.iter().map(InstanceId::as_str).collect::<Vec<_>>() == vec!["a", "b", "a"]
    ));
}

#[test]
fn mixed_dependency_cycles_are_rejected() {
    let (mut registry, capability) = setup_capability_registry();
    let module_a = register_module(
        &mut registry,
        module(
            "example.a",
            None,
            Some(ValueType::Text),
            Vec::new(),
            vec![CapabilityRequirement::new(
                FieldName::new("service").expect("slot"),
                capability.clone(),
            )],
            Vec::new(),
            Vec::new(),
        ),
    );
    let module_b = register_module(
        &mut registry,
        module(
            "example.b",
            Some(ValueType::Text),
            None,
            vec![capability],
            Vec::new(),
            Vec::new(),
            Vec::new(),
        ),
    );
    let base = SystemGraph::empty(SystemId::new("example.system").expect("system"));
    let graph = GraphDelta::new(
        base.revision().expect("revision"),
        vec![
            GraphOperation::AddInstance(ModuleInstance::new(
                InstanceId::new("a").expect("id"),
                module_a,
            )),
            GraphOperation::AddInstance(ModuleInstance::new(
                InstanceId::new("b").expect("id"),
                module_b,
            )),
            GraphOperation::AddRoute(Route::new(
                RouteId::new("a_to_b").expect("route"),
                OutputEndpoint::new(
                    InstanceId::new("a").expect("id"),
                    FieldName::new("out").expect("port"),
                ),
                InputEndpoint::new(
                    InstanceId::new("b").expect("id"),
                    FieldName::new("in").expect("port"),
                ),
            )),
        ],
    )
    .expect("delta")
    .apply(&base, &registry)
    .expect("structural graph");

    assert!(matches!(
        verify_and_resolve(&graph, &registry).diagnostics(),
        [Diagnostic::MixedDependencyCycle { cycle }]
            if cycle.iter().map(InstanceId::as_str).collect::<Vec<_>>() == vec!["a", "b", "a"]
    ));
}

#[test]
fn missing_provider_is_reported_without_registry_auto_instantiation() {
    let (mut registry, capability) = setup_capability_registry();
    let consumer = register_module(
        &mut registry,
        module(
            "example.consumer",
            None,
            None,
            Vec::new(),
            vec![CapabilityRequirement::new(
                FieldName::new("echo").expect("slot"),
                capability,
            )],
            Vec::new(),
            Vec::new(),
        ),
    );
    let graph = add_instances(
        &SystemGraph::empty(SystemId::new("example.system").expect("system")),
        &registry,
        vec![ModuleInstance::new(
            InstanceId::new("consumer").expect("id"),
            consumer,
        )],
    );

    assert!(matches!(
        verify_and_resolve(&graph, &registry).diagnostics(),
        [Diagnostic::MissingCapabilityProvider { consumer, .. }]
            if consumer.as_str() == "consumer"
    ));
}

#[test]
fn missing_capability_definition_is_reported_at_the_active_module() {
    let mut registry = DefinitionRegistry::new();
    let capability = VersionedRef::new(
        CapabilityId::new("example.undefined").expect("capability id"),
        version(),
    );
    let provider = register_module(
        &mut registry,
        module(
            "example.provider",
            None,
            None,
            vec![capability.clone()],
            Vec::new(),
            Vec::new(),
            Vec::new(),
        ),
    );
    let graph = add_instances(
        &SystemGraph::empty(SystemId::new("example.system").expect("system")),
        &registry,
        vec![ModuleInstance::new(
            InstanceId::new("provider").expect("id"),
            provider,
        )],
    );

    assert!(matches!(
        verify_and_resolve(&graph, &registry).diagnostics(),
        [Diagnostic::MissingProvidedCapabilityDefinition { capability: found, .. }]
            if found == &capability
    ));
}

#[test]
fn missing_contract_definition_is_reported_through_its_capability() {
    let mut registry = DefinitionRegistry::new();
    let missing_contract = VersionedRef::new(
        ContractId::new("example.missing_contract").expect("contract id"),
        version(),
    );
    let descriptor = CapabilityDescriptor::new(
        CapabilityId::new("example.capability").expect("capability id"),
        version(),
        missing_contract.clone(),
    );
    let capability_ref = descriptor.reference();
    registry
        .register_capability(descriptor)
        .expect("register capability");
    let provider = register_module(
        &mut registry,
        module(
            "example.provider",
            None,
            None,
            vec![capability_ref],
            Vec::new(),
            Vec::new(),
            Vec::new(),
        ),
    );
    let graph = add_instances(
        &SystemGraph::empty(SystemId::new("example.system").expect("system")),
        &registry,
        vec![ModuleInstance::new(
            InstanceId::new("provider").expect("id"),
            provider,
        )],
    );

    assert!(matches!(
        verify_and_resolve(&graph, &registry).diagnostics(),
        [Diagnostic::MissingContractDefinition { contract, .. }]
            if contract == &missing_contract
    ));
}

#[test]
fn missing_effect_definition_is_reported_even_when_authority_is_granted() {
    let mut registry = DefinitionRegistry::new();
    let effect = VersionedRef::new(
        EffectId::new("example.undefined_effect").expect("effect id"),
        version(),
    );
    let user = register_module(
        &mut registry,
        module(
            "example.effect_user",
            None,
            None,
            Vec::new(),
            Vec::new(),
            vec![effect.clone()],
            Vec::new(),
        ),
    );
    let base = SystemGraph::empty(SystemId::new("example.system").expect("system"));
    let graph = GraphDelta::new(
        base.revision().expect("revision"),
        vec![
            GraphOperation::AddInstance(ModuleInstance::new(
                InstanceId::new("user").expect("id"),
                user,
            )),
            GraphOperation::GrantEffect(EffectGrant::new(
                InstanceId::new("user").expect("id"),
                effect.clone(),
            )),
        ],
    )
    .expect("delta")
    .apply(&base, &registry)
    .expect("structural graph");

    assert!(matches!(
        verify_and_resolve(&graph, &registry).diagnostics(),
        [Diagnostic::MissingEffectDefinition { effect: found, .. }]
            if found == &effect
    ));
}
