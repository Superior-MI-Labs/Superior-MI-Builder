use smi_cli::{
    execute_request, AgentError, ArtifactPayload, BuilderBundle, BuilderCommand,
    BuilderRequestDocument, BuilderWireError, WorkspaceError,
};
use smi_ir::{
    ArtifactBinding, ArtifactRef, ContractDescriptor, ContractField, ContractId, CoreBlock,
    CoreModule, CoreOperation, CoreRegion, CoreValueId, EffectDescriptor, EffectId, FieldName,
    GraphDelta, GraphOperation, InstanceId, ModuleId, ModuleInstance, ModuleManifest, RuntimeValue,
    SemanticVersion, Sha256Digest, SystemGraph, SystemId, ValueType,
};

const VERSION: SemanticVersion = SemanticVersion::new(1, 0, 0);

fn field(value: &str) -> FieldName {
    FieldName::new(value).expect("valid field")
}

fn empty_graph() -> SystemGraph {
    SystemGraph::empty(SystemId::new("example.transport").expect("system id"))
}

#[test]
fn bundle_rejects_duplicate_definitions_and_artifact_identity_mismatch() {
    let contract = ContractDescriptor::new(
        ContractId::new("example.contract").expect("contract id"),
        VERSION,
        Vec::new(),
        Vec::new(),
    )
    .expect("contract");
    let duplicate = BuilderBundle::new(
        vec![contract.clone(), contract],
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
        empty_graph(),
        Vec::new(),
    );
    assert!(matches!(
        duplicate.build_workspace(),
        Err(WorkspaceError::DuplicateDefinition {
            kind: "contract",
            ..
        })
    ));

    let bytes = b"actual artifact".to_vec();
    let wrong = ArtifactRef::new(
        Sha256Digest::of_bytes(b"different artifact"),
        bytes.len() as u64,
    );
    let bad_artifact = BuilderBundle::new(
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
        empty_graph(),
        vec![ArtifactPayload::new(wrong, bytes)],
    );
    assert!(matches!(
        bad_artifact.build_workspace(),
        Err(WorkspaceError::ArtifactIdentityMismatch { .. })
    ));
}

#[test]
fn request_schema_is_rejected_before_command_execution() {
    let bundle = BuilderBundle::new(
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
        empty_graph(),
        Vec::new(),
    );
    let request = BuilderRequestDocument::new(BuilderCommand::Catalog {
        kind: smi_cli::WireCatalogKind::Module,
        prefix: None,
        limit: 1,
    });
    let mut encoded = serde_json::to_value(request).expect("request JSON");
    encoded["schema_version"] = serde_json::json!(99);
    let unsupported: BuilderRequestDocument =
        serde_json::from_value(encoded).expect("transport decoding");
    let error = execute_request(&bundle, &unsupported).expect_err("schema must be rejected");
    assert!(matches!(
        &error,
        BuilderWireError::UnsupportedRequestSchema {
            found: 99,
            supported: 1
        }
    ));
    assert_eq!(error.code(), "B6100");
}

#[test]
fn request_rejects_unknown_command_fields_instead_of_ignoring_agent_typos() {
    let request = serde_json::json!({
        "schema_version": 1,
        "request": {
            "command": "catalog",
            "kind": "module",
            "prefix": null,
            "limit": 1,
            "limti": 2
        }
    });
    let error = serde_json::from_value::<BuilderRequestDocument>(request)
        .expect_err("unknown command fields must be rejected");
    assert!(error.to_string().contains("unknown field"));
}

#[test]
fn bundle_schema_is_rejected_before_reconstructing_authorities() {
    let bundle = BuilderBundle::new(
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
        empty_graph(),
        Vec::new(),
    );
    let mut encoded = serde_json::to_value(bundle).expect("bundle JSON");
    encoded["schema_version"] = serde_json::json!(99);
    let unsupported: BuilderBundle = serde_json::from_value(encoded).expect("transport decoding");
    assert!(matches!(
        unsupported.build_workspace(),
        Err(WorkspaceError::UnsupportedSchema {
            found: 99,
            supported: 1
        })
    ));
}

fn effect_bundle() -> (BuilderBundle, smi_ir::ModuleKey, smi_ir::EffectRef) {
    let contract = ContractDescriptor::new(
        ContractId::new("example.log_contract").expect("contract id"),
        VERSION,
        vec![ContractField::new(field("message"), ValueType::Text)],
        Vec::new(),
    )
    .expect("contract");
    let contract_ref = contract.reference();
    let effect = EffectDescriptor::new(
        EffectId::new("example.log").expect("effect id"),
        VERSION,
        contract_ref,
    );
    let effect_ref = effect.reference();
    let core = CoreModule::new(
        Vec::new(),
        Vec::new(),
        CoreRegion::single(CoreBlock::new(vec![
            CoreOperation::Const {
                result: CoreValueId::new(0),
                value_type: ValueType::Text,
                value: RuntimeValue::Text("simulation must not emit".to_owned()),
            },
            CoreOperation::EffectCall {
                effect: effect_ref.clone(),
                arguments: vec![CoreValueId::new(0)],
                results: Vec::new(),
            },
        ])),
    )
    .expect("core module");
    let bytes = core.to_canonical_bytes().expect("core bytes");
    let artifact = ArtifactRef::new(Sha256Digest::of_bytes(&bytes), bytes.len() as u64);
    let manifest = ModuleManifest::new(
        ModuleId::new("example.effectful").expect("module id"),
        VERSION,
        vec![ArtifactBinding::new(
            field("reference_core"),
            artifact.clone(),
        )],
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
        vec![effect_ref.clone()],
        Vec::new(),
    )
    .expect("manifest");
    let module_key = manifest.key().expect("module key");
    let bundle = BuilderBundle::new(
        vec![contract],
        Vec::new(),
        vec![effect],
        Vec::new(),
        vec![manifest],
        empty_graph(),
        vec![ArtifactPayload::new(artifact, bytes)],
    );
    (bundle, module_key, effect_ref)
}

#[test]
fn composition_rejects_semantic_match_with_wrong_manifest_digest() {
    let (bundle, module, effect) = effect_bundle();
    let wrong_key = smi_ir::ModuleKey::new(
        module.module().clone(),
        Sha256Digest::of_bytes(b"not the registered manifest"),
    );
    let error = execute_request(
        &bundle,
        &BuilderRequestDocument::new(BuilderCommand::ComposeEffect {
            instance: InstanceId::new("effectful").expect("instance"),
            module: wrong_key.clone(),
            grants: vec![effect],
        }),
    )
    .expect_err("wrong manifest digest must be rejected");
    assert!(matches!(
        &error,
        BuilderWireError::Agent(AgentError::Builder(
            smi_compiler::BuilderError::Construction(
                smi_compiler::ConstructionError::UnknownModule { module }
            )
        )) if module == &wrong_key
    ));
    assert_eq!(error.code(), "B6200");
}

#[test]
fn apply_verified_delta_refuses_semantically_invalid_candidate() {
    let (bundle, module, _) = effect_bundle();
    let delta = GraphDelta::new(
        bundle.graph().revision().expect("base revision"),
        vec![GraphOperation::AddInstance(ModuleInstance::new(
            InstanceId::new("effectful").expect("instance"),
            module,
        ))],
    )
    .expect("delta");

    let verification = execute_request(
        &bundle,
        &BuilderRequestDocument::new(BuilderCommand::VerifyDelta {
            delta: delta.clone(),
        }),
    )
    .expect("verification response");
    match verification.response() {
        smi_cli::BuilderResponse::Verification {
            valid: false,
            diagnostics,
            ..
        } => {
            assert_eq!(diagnostics.len(), 1);
            assert_eq!(diagnostics[0].code(), "E3221");
            assert!(!diagnostics[0].message().is_empty());
        }
        other => panic!("unexpected verification response: {other:?}"),
    }

    let error = execute_request(
        &bundle,
        &BuilderRequestDocument::new(BuilderCommand::ApplyVerifiedDelta { delta }),
    )
    .expect_err("invalid candidate must not apply");
    assert!(matches!(
        &error,
        BuilderWireError::Agent(AgentError::Verification(_))
    ));
    assert_eq!(error.code(), "B6300");
}

#[test]
fn agent_simulation_rejects_external_effects_even_when_graph_authority_is_valid() {
    let (bundle, module, effect) = effect_bundle();
    let proposal = execute_request(
        &bundle,
        &BuilderRequestDocument::new(BuilderCommand::ComposeEffect {
            instance: InstanceId::new("effectful").expect("instance"),
            module,
            grants: vec![effect],
        }),
    )
    .expect("effect proposal");
    let delta = match proposal.response() {
        smi_cli::BuilderResponse::Proposal { delta } => delta.clone(),
        other => panic!("unexpected proposal response: {other:?}"),
    };

    let error = execute_request(
        &bundle,
        &BuilderRequestDocument::new(BuilderCommand::SimulateDelta {
            delta,
            state_seeds: Vec::new(),
        }),
    )
    .expect_err("simulation must reject external effects");
    assert!(matches!(
        &error,
        BuilderWireError::Agent(AgentError::Execution(_))
    ));
    assert_eq!(error.code(), "B6600");
}
