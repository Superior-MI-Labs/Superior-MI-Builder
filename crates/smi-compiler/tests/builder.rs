use smi_compiler::{
    capability_availability, inspect_candidate, propose_delta, query_catalog, BuildRequest,
    BuilderError, CapabilityAvailability, CatalogKind, CatalogQuery, LinearDataPipeline,
    PipelineStage, ToolsmithReason,
};
use smi_ir::{
    ArtifactBinding, ArtifactRef, CapabilityDescriptor, CapabilityId, ContractDescriptor,
    ContractId, DefinitionRegistry, FieldName, InstanceId, ModuleId, ModuleKey, ModuleManifest,
    PortDescriptor, SemanticVersion, Sha256Digest, SystemGraph, SystemId, ValueType,
};

const VERSION: SemanticVersion = SemanticVersion::new(1, 0, 0);

fn field(value: &str) -> FieldName {
    FieldName::new(value).expect("valid field")
}

fn artifact(label: &str) -> ArtifactBinding {
    let bytes = label.as_bytes();
    ArtifactBinding::new(
        field("implementation"),
        ArtifactRef::new(Sha256Digest::of_bytes(bytes), bytes.len() as u64),
    )
}

fn manifest(
    id: &str,
    inputs: Vec<PortDescriptor>,
    outputs: Vec<PortDescriptor>,
    provides: Vec<smi_ir::CapabilityRef>,
) -> ModuleManifest {
    ModuleManifest::new(
        ModuleId::new(id).expect("module id"),
        VERSION,
        vec![artifact(id)],
        inputs,
        outputs,
        provides,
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

fn module_catalog(registry: &DefinitionRegistry, limit: usize) -> smi_compiler::CatalogResult {
    let query = CatalogQuery::new(CatalogKind::Module, Some("example.".to_owned()), limit)
        .expect("catalog query");
    query_catalog(registry, &query)
}

#[test]
fn catalog_is_canonical_bounded_and_independent_of_registration_order() {
    let alpha = manifest("example.alpha", Vec::new(), Vec::new(), Vec::new());
    let beta = manifest("example.beta", Vec::new(), Vec::new(), Vec::new());

    let mut forward = DefinitionRegistry::new();
    register(&mut forward, alpha.clone());
    register(&mut forward, beta.clone());

    let mut reverse = DefinitionRegistry::new();
    register(&mut reverse, beta);
    register(&mut reverse, alpha);

    assert_eq!(module_catalog(&forward, 8), module_catalog(&reverse, 8));

    let bounded = module_catalog(&forward, 1);
    assert_eq!(bounded.entries().len(), 1);
    assert!(bounded.truncated());
    assert!(bounded.entries()[0]
        .identity()
        .starts_with("example.alpha@"));
}

#[test]
fn catalog_rejects_unbounded_or_ambiguous_requests() {
    assert!(matches!(
        CatalogQuery::new(CatalogKind::Module, None, 0),
        Err(BuilderError::InvalidCatalogLimit { requested: 0, .. })
    ));
    assert!(matches!(
        CatalogQuery::new(
            CatalogKind::Module,
            None,
            smi_compiler::MAX_CATALOG_RESULTS + 1
        ),
        Err(BuilderError::InvalidCatalogLimit { .. })
    ));
    assert_eq!(
        CatalogQuery::new(CatalogKind::Module, Some(String::new()), 1),
        Err(BuilderError::EmptyCatalogPrefix)
    );
}

#[test]
fn capability_boundary_requests_toolsmith_work_instead_of_fabricating_provider_code() {
    let capability = smi_ir::CapabilityRef::new(
        CapabilityId::new("example.translate").expect("capability id"),
        VERSION,
    );
    let registry = DefinitionRegistry::new();
    assert_eq!(
        capability_availability(&registry, &capability),
        CapabilityAvailability::ToolsmithRequired(smi_compiler::ToolsmithRequest::new(
            capability.clone(),
            ToolsmithReason::CapabilityDefinitionMissing,
        ))
    );

    let missing_contract = smi_ir::ContractRef::new(
        ContractId::new("example.missing_contract").expect("contract id"),
        VERSION,
    );
    let mut broken_registry = DefinitionRegistry::new();
    broken_registry
        .register_capability(CapabilityDescriptor::new(
            capability.id().clone(),
            VERSION,
            missing_contract.clone(),
        ))
        .expect("capability registration");
    assert_eq!(
        capability_availability(&broken_registry, &capability),
        CapabilityAvailability::ToolsmithRequired(smi_compiler::ToolsmithRequest::new(
            capability.clone(),
            ToolsmithReason::CapabilityContractMissing {
                contract: missing_contract,
            },
        ))
    );

    let contract = ContractDescriptor::new(
        ContractId::new("example.translate_contract").expect("contract id"),
        VERSION,
        Vec::new(),
        Vec::new(),
    )
    .expect("contract");
    let mut registry = DefinitionRegistry::new();
    let contract_ref = contract.reference();
    registry
        .register_contract(contract)
        .expect("contract registration");
    registry
        .register_capability(CapabilityDescriptor::new(
            capability.id().clone(),
            VERSION,
            contract_ref,
        ))
        .expect("capability registration");

    assert_eq!(
        capability_availability(&registry, &capability),
        CapabilityAvailability::ToolsmithRequired(smi_compiler::ToolsmithRequest::new(
            capability.clone(),
            ToolsmithReason::ProviderModuleMissing,
        ))
    );

    let provider_z = register(
        &mut registry,
        manifest(
            "example.translator_z",
            Vec::new(),
            Vec::new(),
            vec![capability.clone()],
        ),
    );
    let provider_a = register(
        &mut registry,
        manifest(
            "example.translator_a",
            Vec::new(),
            Vec::new(),
            vec![capability.clone()],
        ),
    );
    assert_eq!(
        capability_availability(&registry, &capability),
        CapabilityAvailability::Available {
            capability,
            providers: vec![provider_a, provider_z],
        }
    );
}

#[test]
fn builder_proposal_uses_graphdelta_and_stale_candidates_remain_rejected() {
    let mut registry = DefinitionRegistry::new();
    let source = register(
        &mut registry,
        manifest(
            "example.source",
            Vec::new(),
            vec![PortDescriptor::new(field("text"), ValueType::Text).expect("output")],
            Vec::new(),
        ),
    );
    let sink = register(
        &mut registry,
        manifest(
            "example.sink",
            vec![PortDescriptor::new(field("input"), ValueType::Text).expect("input")],
            Vec::new(),
            Vec::new(),
        ),
    );

    let graph = SystemGraph::empty(SystemId::new("example.builder").expect("system id"));
    let recipe = LinearDataPipeline::new(
        InstanceId::new("agent_pipeline").expect("scope"),
        vec![
            PipelineStage::new(field("source"), source),
            PipelineStage::new(field("sink"), sink),
        ],
    )
    .expect("pipeline");
    let delta = propose_delta(&graph, &registry, &BuildRequest::LinearDataPipeline(recipe))
        .expect("proposal");

    let inspection = inspect_candidate(&graph, &registry, &delta).expect("candidate inspection");
    assert!(inspection.verification().is_valid());
    let committed = inspection.into_graph();

    let stale = inspect_candidate(&committed, &registry, &delta).expect_err("delta must be stale");
    assert!(matches!(
        stale,
        BuilderError::Apply(smi_ir::GraphApplyError::StaleRevision { .. })
    ));
}
