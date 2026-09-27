use std::fs;
use std::process::Command;

use smi_cli::{
    execute_request, AgentError, ArtifactPayload, BuilderBundle, BuilderCommand,
    BuilderRequestDocument, BuilderResponse, BuilderWireError, PipelineStageSpec, StateSeedSpec,
    WireCatalogEntry, WireCatalogKind, WireToolsmithReason,
};
use smi_ir::{
    ArtifactBinding, ArtifactRef, CapabilityId, CapabilityRef, CoreBlock, CoreInput, CoreModule,
    CoreOperation, CoreOutput, CoreRegion, CoreValueId, FieldName, InstanceId, ModuleId,
    ModuleManifest, PortDescriptor, RuntimeValue, SemanticVersion, Sha256Digest, StateDescriptor,
    StateId, StateOwnershipDescriptor, StateSlot, SystemGraph, SystemId, ValueType,
};

const VERSION: SemanticVersion = SemanticVersion::new(1, 0, 0);

fn field(value: &str) -> FieldName {
    FieldName::new(value).expect("valid field")
}

fn instance(value: &str) -> InstanceId {
    InstanceId::new(value).expect("valid instance")
}

fn artifact_payload(bytes: Vec<u8>) -> (ArtifactBinding, ArtifactPayload) {
    let reference = ArtifactRef::new(Sha256Digest::of_bytes(&bytes), bytes.len() as u64);
    (
        ArtifactBinding::new(field("reference_core"), reference.clone()),
        ArtifactPayload::new(reference, bytes),
    )
}

fn pipeline_bundle() -> (BuilderBundle, smi_ir::ModuleKey, smi_ir::ModuleKey) {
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
    .expect("source core");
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
    .expect("append core");

    let source_bytes = source_core.to_canonical_bytes().expect("source bytes");
    let append_bytes = append_core.to_canonical_bytes().expect("append bytes");
    let (source_artifact, source_payload) = artifact_payload(source_bytes);
    let (append_artifact, append_payload) = artifact_payload(append_bytes);

    let source = ModuleManifest::new(
        ModuleId::new("example.source").expect("module id"),
        VERSION,
        vec![source_artifact],
        Vec::new(),
        vec![PortDescriptor::new(field("text"), ValueType::Text).expect("output")],
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
    )
    .expect("source manifest");
    let append = ModuleManifest::new(
        ModuleId::new("example.append").expect("module id"),
        VERSION,
        vec![append_artifact],
        vec![PortDescriptor::new(field("input"), ValueType::Text).expect("input")],
        vec![PortDescriptor::new(field("text"), ValueType::Text).expect("output")],
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
    )
    .expect("append manifest");
    let source_key = source.key().expect("source key");
    let append_key = append.key().expect("append key");
    let graph = SystemGraph::empty(SystemId::new("example.agent_surface").expect("system id"));

    (
        BuilderBundle::new(
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            vec![append, source],
            graph,
            vec![append_payload, source_payload],
        ),
        source_key,
        append_key,
    )
}

fn stateful_bundle() -> (BuilderBundle, smi_ir::ModuleKey) {
    let core = CoreModule::new(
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
    .expect("counter core");
    let bytes = core.to_canonical_bytes().expect("counter bytes");
    let (artifact, payload) = artifact_payload(bytes);
    let state = StateDescriptor::new(
        StateId::new("example.counter_state").expect("state id"),
        VERSION,
        ValueType::I64,
    )
    .expect("state descriptor");
    let state_ref = state.reference();
    let manifest = ModuleManifest::new(
        ModuleId::new("example.counter").expect("module id"),
        VERSION,
        vec![artifact],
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
    .expect("counter manifest");
    let key = manifest.key().expect("counter key");
    (
        BuilderBundle::new(
            Vec::new(),
            Vec::new(),
            Vec::new(),
            vec![state],
            vec![manifest],
            SystemGraph::empty(SystemId::new("example.agent_state").expect("system id")),
            vec![payload],
        ),
        key,
    )
}

fn pipeline_request(
    source: smi_ir::ModuleKey,
    append: smi_ir::ModuleKey,
) -> BuilderRequestDocument {
    BuilderRequestDocument::new(BuilderCommand::ComposePipeline {
        scope: instance("agent_pipeline"),
        stages: vec![
            PipelineStageSpec::new(field("source"), source),
            PipelineStageSpec::new(field("append"), append),
        ],
    })
}

#[test]
fn structured_agent_surface_composes_verifies_simulates_and_applies_without_source_editing() {
    let (bundle, source, append) = pipeline_bundle();

    let catalog = execute_request(
        &bundle,
        &BuilderRequestDocument::new(BuilderCommand::Catalog {
            kind: WireCatalogKind::Module,
            prefix: Some("example.".to_owned()),
            limit: 16,
        }),
    )
    .expect("catalog response");
    match catalog.response() {
        BuilderResponse::Catalog { entries, truncated } => {
            assert_eq!(entries.len(), 2);
            assert!(!truncated);
        }
        other => panic!("unexpected catalog response: {other:?}"),
    }

    let replicas = execute_request(
        &bundle,
        &BuilderRequestDocument::new(BuilderCommand::ComposeReplicas {
            scope: instance("agent_replicas"),
            module: source.clone(),
            count: 2,
        }),
    )
    .expect("replica proposal");
    assert!(matches!(
        replicas.response(),
        BuilderResponse::Proposal { .. }
    ));

    let proposal = execute_request(&bundle, &pipeline_request(source, append)).expect("proposal");
    let delta = match proposal.response() {
        BuilderResponse::Proposal { delta } => delta.clone(),
        other => panic!("unexpected proposal response: {other:?}"),
    };

    let verification = execute_request(
        &bundle,
        &BuilderRequestDocument::new(BuilderCommand::VerifyDelta {
            delta: delta.clone(),
        }),
    )
    .expect("verification");
    match verification.response() {
        BuilderResponse::Verification {
            valid, diagnostics, ..
        } => {
            assert!(*valid);
            assert!(diagnostics.is_empty());
        }
        other => panic!("unexpected verification response: {other:?}"),
    }

    let simulation = execute_request(
        &bundle,
        &BuilderRequestDocument::new(BuilderCommand::SimulateDelta {
            delta: delta.clone(),
            state_seeds: Vec::new(),
        }),
    )
    .expect("simulation");
    match simulation.response() {
        BuilderResponse::Simulation { outputs, trace, .. } => {
            let append_output = outputs
                .iter()
                .find(|output| output.instance() == &instance("agent_pipeline.stage.append"))
                .expect("append output");
            assert_eq!(
                append_output.values(),
                &[(field("text"), RuntimeValue::Text("hello world".to_owned()))]
            );
            assert!(!trace.is_empty());
        }
        other => panic!("unexpected simulation response: {other:?}"),
    }

    let applied = execute_request(
        &bundle,
        &BuilderRequestDocument::new(BuilderCommand::ApplyVerifiedDelta { delta }),
    )
    .expect("apply");
    match applied.response() {
        BuilderResponse::Applied { bundle, .. } => {
            assert_eq!(bundle.graph().instances().len(), 2);
            assert_eq!(bundle.graph().routes().len(), 1);
        }
        other => panic!("unexpected apply response: {other:?}"),
    }
}

#[test]
fn agent_state_seeds_preserve_instance_local_state_and_reject_duplicates() {
    let (bundle, module) = stateful_bundle();
    let proposal = execute_request(
        &bundle,
        &BuilderRequestDocument::new(BuilderCommand::ComposeReplicas {
            scope: instance("agent_counters"),
            module,
            count: 2,
        }),
    )
    .expect("counter proposal");
    let delta = match proposal.response() {
        BuilderResponse::Proposal { delta } => delta.clone(),
        other => panic!("unexpected proposal response: {other:?}"),
    };

    let first = instance("agent_counters.replica.r0000");
    let second = instance("agent_counters.replica.r0001");
    let simulation = execute_request(
        &bundle,
        &BuilderRequestDocument::new(BuilderCommand::SimulateDelta {
            delta: delta.clone(),
            state_seeds: vec![
                StateSeedSpec::new(first.clone(), field("counter"), RuntimeValue::I64(0)),
                StateSeedSpec::new(second.clone(), field("counter"), RuntimeValue::I64(10)),
            ],
        }),
    )
    .expect("stateful simulation");
    let BuilderResponse::Simulation {
        outputs,
        final_state,
        ..
    } = simulation.response()
    else {
        panic!(
            "unexpected simulation response: {:?}",
            simulation.response()
        );
    };
    assert_eq!(
        outputs
            .iter()
            .find(|output| output.instance() == &first)
            .and_then(|output| output
                .values()
                .iter()
                .find(|(name, _)| name == &field("count")))
            .map(|(_, value)| value),
        Some(&RuntimeValue::I64(1))
    );
    assert_eq!(
        outputs
            .iter()
            .find(|output| output.instance() == &second)
            .and_then(|output| output
                .values()
                .iter()
                .find(|(name, _)| name == &field("count")))
            .map(|(_, value)| value),
        Some(&RuntimeValue::I64(11))
    );
    assert!(final_state.iter().any(|cell| {
        cell.instance() == &first
            && cell.slot() == &field("counter")
            && cell.value() == &RuntimeValue::I64(1)
    }));
    assert!(final_state.iter().any(|cell| {
        cell.instance() == &second
            && cell.slot() == &field("counter")
            && cell.value() == &RuntimeValue::I64(11)
    }));

    let error = execute_request(
        &bundle,
        &BuilderRequestDocument::new(BuilderCommand::SimulateDelta {
            delta,
            state_seeds: vec![
                StateSeedSpec::new(first.clone(), field("counter"), RuntimeValue::I64(0)),
                StateSeedSpec::new(first, field("counter"), RuntimeValue::I64(1)),
            ],
        }),
    )
    .expect_err("duplicate state seeds must be rejected");
    assert!(matches!(
        error,
        BuilderWireError::Agent(AgentError::DuplicateStateSeed { .. })
    ));
}

#[test]
fn missing_capability_returns_explicit_toolsmith_boundary() {
    let (bundle, _, _) = pipeline_bundle();
    let capability = CapabilityRef::new(
        CapabilityId::new("example.unavailable").expect("capability id"),
        VERSION,
    );
    let response = execute_request(
        &bundle,
        &BuilderRequestDocument::new(BuilderCommand::Capability {
            capability: capability.clone(),
        }),
    )
    .expect("capability response");

    assert_eq!(
        response.response(),
        &BuilderResponse::ToolsmithRequired {
            capability,
            reason: WireToolsmithReason::CapabilityDefinitionMissing,
        }
    );
}

fn catalog_module_key(
    response: &smi_cli::BuilderResponseDocument,
    module_id: &str,
) -> smi_ir::ModuleKey {
    let BuilderResponse::Catalog { entries, .. } = response.response() else {
        panic!("expected catalog response, got {:?}", response.response());
    };
    entries
        .iter()
        .find_map(|entry| match entry {
            WireCatalogEntry::Module { key, .. } if key.module().id().as_str() == module_id => {
                Some(key.clone())
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("catalog is missing module '{module_id}'"))
}

fn run_cli_request(
    root: &std::path::Path,
    bundle: &BuilderBundle,
    request: &BuilderRequestDocument,
) -> smi_cli::BuilderResponseDocument {
    let bundle_path = root.join("bundle.json");
    let request_path = root.join("request.json");
    fs::write(
        &bundle_path,
        serde_json::to_vec(bundle).expect("bundle JSON"),
    )
    .expect("write bundle");
    fs::write(
        &request_path,
        serde_json::to_vec(request).expect("request JSON"),
    )
    .expect("write request");

    let output = Command::new(env!("CARGO_BIN_EXE_smi-cli"))
        .arg("builder")
        .arg(&bundle_path)
        .arg(&request_path)
        .output()
        .expect("run smi-cli");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "stderr: {stderr}");
    serde_json::from_slice(&output.stdout).expect("response JSON")
}

#[test]
fn cli_binary_accepts_json_agent_requests_without_compiling_new_source() {
    let (bundle, _, _) = pipeline_bundle();
    let process_id = std::process::id();
    let root = std::env::temp_dir().join(format!("smi-wave6-{process_id}-agent-protocol"));
    fs::create_dir_all(&root).expect("create temp directory");

    let catalog = run_cli_request(
        &root,
        &bundle,
        &BuilderRequestDocument::new(BuilderCommand::Catalog {
            kind: WireCatalogKind::Module,
            prefix: Some("example.".to_owned()),
            limit: 16,
        }),
    );
    let source = catalog_module_key(&catalog, "example.source");
    let append = catalog_module_key(&catalog, "example.append");

    let proposal = run_cli_request(&root, &bundle, &pipeline_request(source, append));
    let delta = match proposal.response() {
        BuilderResponse::Proposal { delta } => delta.clone(),
        other => panic!("unexpected proposal response: {other:?}"),
    };

    let verification = run_cli_request(
        &root,
        &bundle,
        &BuilderRequestDocument::new(BuilderCommand::VerifyDelta {
            delta: delta.clone(),
        }),
    );
    assert!(matches!(
        verification.response(),
        BuilderResponse::Verification { valid: true, .. }
    ));

    let simulation = run_cli_request(
        &root,
        &bundle,
        &BuilderRequestDocument::new(BuilderCommand::SimulateDelta {
            delta: delta.clone(),
            state_seeds: Vec::new(),
        }),
    );
    match simulation.response() {
        BuilderResponse::Simulation { outputs, .. } => {
            let append_output = outputs
                .iter()
                .find(|output| output.instance() == &instance("agent_pipeline.stage.append"))
                .expect("append output");
            assert_eq!(
                append_output.values(),
                &[(field("text"), RuntimeValue::Text("hello world".to_owned()))]
            );
        }
        other => panic!("unexpected simulation response: {other:?}"),
    }

    let applied = run_cli_request(
        &root,
        &bundle,
        &BuilderRequestDocument::new(BuilderCommand::ApplyVerifiedDelta { delta }),
    );
    match applied.response() {
        BuilderResponse::Applied { bundle, .. } => {
            assert_eq!(bundle.graph().instances().len(), 2);
            assert_eq!(bundle.graph().routes().len(), 1);
        }
        other => panic!("unexpected apply response: {other:?}"),
    }

    fs::remove_dir_all(&root).expect("remove temp directory");
}
