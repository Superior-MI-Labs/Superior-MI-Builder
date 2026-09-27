mod wave7_common;

use smi_cli::{
    execute_request, BuilderBundle, BuilderCommand, BuilderRequestDocument, BuilderResponse,
    PipelineStageSpec, StateSeedSpec, WireCatalogKind, WireToolsmithReason,
};
use smi_compiler::compile_reference;
use smi_ir::{CapabilityId, CapabilityRef, GraphDelta, InstanceId, RuntimeValue};
use smi_runtime::{
    CancellationToken, EffectHost, EffectHostError, EffectRequest, ReferenceRuntime, StateCellKey,
};

use wave7_common::{field, qualification_fixture, QualificationFixture, VERSION};

fn instance(value: &str) -> InstanceId {
    InstanceId::new(value).expect("valid instance")
}

fn wire_request(
    bundle: &BuilderBundle,
    request: &BuilderRequestDocument,
) -> Result<smi_cli::BuilderResponseDocument, smi_cli::BuilderWireError> {
    let bytes = serde_json::to_vec(request).expect("encode request");
    let decoded: BuilderRequestDocument = serde_json::from_slice(&bytes).expect("decode request");
    execute_request(bundle, &decoded)
}

fn compose_pipeline(fixture: &QualificationFixture) -> (BuilderBundle, GraphDelta) {
    let catalog = wire_request(
        &fixture.bundle,
        &BuilderRequestDocument::new(BuilderCommand::Catalog {
            kind: WireCatalogKind::Module,
            prefix: Some("r1.".to_owned()),
            limit: 16,
        }),
    )
    .expect("catalog");
    let BuilderResponse::Catalog { entries, truncated } = catalog.response() else {
        panic!("unexpected catalog response: {:?}", catalog.response());
    };
    assert_eq!(entries.len(), 4);
    assert!(!truncated);

    let proposal = wire_request(
        &fixture.bundle,
        &BuilderRequestDocument::new(BuilderCommand::ComposePipeline {
            scope: instance("r1_pipeline"),
            stages: vec![
                PipelineStageSpec::new(field("source"), fixture.source.clone()),
                PipelineStageSpec::new(field("queue"), fixture.queue.clone()),
                PipelineStageSpec::new(field("sink"), fixture.sink.clone()),
            ],
        }),
    )
    .expect("pipeline proposal");
    let BuilderResponse::Proposal { delta } = proposal.response() else {
        panic!("unexpected proposal response: {:?}", proposal.response());
    };
    let delta = delta.clone();

    let verification = wire_request(
        &fixture.bundle,
        &BuilderRequestDocument::new(BuilderCommand::VerifyDelta {
            delta: delta.clone(),
        }),
    )
    .expect("pipeline verification");
    assert!(matches!(
        verification.response(),
        BuilderResponse::Verification {
            valid: true,
            diagnostics,
            ..
        } if diagnostics.is_empty()
    ));

    let applied = wire_request(
        &fixture.bundle,
        &BuilderRequestDocument::new(BuilderCommand::ApplyVerifiedDelta {
            delta: delta.clone(),
        }),
    )
    .expect("pipeline apply");
    let BuilderResponse::Applied { bundle, .. } = applied.response() else {
        panic!("unexpected apply response: {:?}", applied.response());
    };
    (bundle.as_ref().clone(), delta)
}

fn prove_bounded_queue_simulation(fixture: &QualificationFixture, delta: GraphDelta) {
    let seed = RuntimeValue::List(vec![
        RuntimeValue::Text("a".to_owned()),
        RuntimeValue::Text("b".to_owned()),
        RuntimeValue::Text("c".to_owned()),
    ]);
    let simulation = wire_request(
        &fixture.bundle,
        &BuilderRequestDocument::new(BuilderCommand::SimulateDelta {
            delta,
            state_seeds: vec![StateSeedSpec::new(
                instance("r1_pipeline.stage.queue"),
                field("queue"),
                seed,
            )],
        }),
    )
    .expect("safe pipeline simulation");
    let BuilderResponse::Simulation { final_state, .. } = simulation.response() else {
        panic!(
            "unexpected simulation response: {:?}",
            simulation.response()
        );
    };
    let queue = final_state
        .iter()
        .find(|cell| cell.instance() == &instance("r1_pipeline.stage.queue"))
        .expect("queue state");
    assert_eq!(
        queue.value(),
        &RuntimeValue::List(vec![
            RuntimeValue::Text("b".to_owned()),
            RuntimeValue::Text("c".to_owned()),
            RuntimeValue::Text("event".to_owned()),
        ])
    );
}

fn add_fallback_logger(
    fixture: &QualificationFixture,
    pipeline_bundle: &BuilderBundle,
) -> (BuilderBundle, GraphDelta) {
    let proposal = wire_request(
        pipeline_bundle,
        &BuilderRequestDocument::new(BuilderCommand::ComposeEffect {
            instance: instance("z_fallback_logger"),
            module: fixture.logger.clone(),
            grants: vec![fixture.log_effect.clone()],
        }),
    )
    .expect("logger proposal");
    let BuilderResponse::Proposal { delta } = proposal.response() else {
        panic!("unexpected logger proposal: {:?}", proposal.response());
    };
    let delta = delta.clone();
    let verification = wire_request(
        pipeline_bundle,
        &BuilderRequestDocument::new(BuilderCommand::VerifyDelta {
            delta: delta.clone(),
        }),
    )
    .expect("logger verification");
    assert!(matches!(
        verification.response(),
        BuilderResponse::Verification { valid: true, .. }
    ));

    let error = wire_request(
        pipeline_bundle,
        &BuilderRequestDocument::new(BuilderCommand::SimulateDelta {
            delta: delta.clone(),
            state_seeds: vec![StateSeedSpec::new(
                instance("r1_pipeline.stage.queue"),
                field("queue"),
                RuntimeValue::List(Vec::new()),
            )],
        }),
    )
    .expect_err("AI simulation must reject real effects");
    assert_eq!(error.code(), "B6600");

    let applied = wire_request(
        pipeline_bundle,
        &BuilderRequestDocument::new(BuilderCommand::ApplyVerifiedDelta {
            delta: delta.clone(),
        }),
    )
    .expect("logger apply");
    let BuilderResponse::Applied { bundle, .. } = applied.response() else {
        panic!("unexpected logger apply: {:?}", applied.response());
    };
    (bundle.as_ref().clone(), delta)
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

fn prove_persistent_execution(bundle: &BuilderBundle) {
    let workspace = bundle.build_workspace().expect("workspace");
    let program = compile_reference(
        workspace.graph(),
        workspace.registry(),
        workspace.artifacts(),
    )
    .expect("compile final R1 graph");
    let queue_instance = instance("r1_pipeline.stage.queue");
    let queue_slot = field("queue");
    let mut runtime = ReferenceRuntime::new();
    runtime
        .seed_state(
            &program,
            &queue_instance,
            &queue_slot,
            RuntimeValue::List(Vec::new()),
        )
        .expect("seed queue");
    let mut host = RecordingHost::default();
    for _ in 0..4 {
        runtime
            .execute(&program, &mut host, &CancellationToken::new())
            .expect("execute persistent graph");
    }
    let key = StateCellKey::new(queue_instance, queue_slot);
    assert_eq!(
        runtime.state().get(&key),
        Some(&RuntimeValue::List(vec![
            RuntimeValue::Text("event".to_owned()),
            RuntimeValue::Text("event".to_owned()),
            RuntimeValue::Text("event".to_owned()),
        ]))
    );
    assert_eq!(host.requests.len(), 4);
}

struct FailingHost;

impl EffectHost for FailingHost {
    fn invoke(&mut self, _request: &EffectRequest) -> Result<Vec<RuntimeValue>, EffectHostError> {
        Err(EffectHostError::new("injected host failure"))
    }
}

fn prove_partial_commit_receipt(bundle: &BuilderBundle) {
    let workspace = bundle.build_workspace().expect("workspace");
    let program = compile_reference(
        workspace.graph(),
        workspace.registry(),
        workspace.artifacts(),
    )
    .expect("compile final R1 graph");
    let queue_instance = instance("r1_pipeline.stage.queue");
    let queue_slot = field("queue");
    let mut runtime = ReferenceRuntime::new();
    runtime
        .seed_state(
            &program,
            &queue_instance,
            &queue_slot,
            RuntimeValue::List(Vec::new()),
        )
        .expect("seed queue");
    let failure = runtime
        .execute(&program, &mut FailingHost, &CancellationToken::new())
        .expect_err("injected effect failure must stop execution");
    assert!(matches!(
        failure.error(),
        smi_runtime::RuntimeError::EffectHostFailed { .. }
    ));
    let key = StateCellKey::new(queue_instance, queue_slot);
    assert_eq!(
        runtime.state().get(&key),
        Some(&RuntimeValue::List(vec![RuntimeValue::Text(
            "event".to_owned()
        )]))
    );
    assert!(failure
        .trace()
        .events()
        .iter()
        .any(|event| matches!(event, smi_runtime::TraceEvent::StateWrite { .. })));
}

#[test]
fn clean_room_agent_reaches_the_r1_endpoint_without_fabricating_missing_capability() {
    let fixture = qualification_fixture();
    let (pipeline_bundle, pipeline_delta) = compose_pipeline(&fixture);
    prove_bounded_queue_simulation(&fixture, pipeline_delta);
    let (final_bundle, _) = add_fallback_logger(&fixture, &pipeline_bundle);
    prove_persistent_execution(&final_bundle);
    prove_partial_commit_receipt(&final_bundle);

    let missing = CapabilityRef::new(
        CapabilityId::new("r1.unavailable_primitive").expect("capability id"),
        VERSION,
    );
    let response = wire_request(
        &final_bundle,
        &BuilderRequestDocument::new(BuilderCommand::Capability {
            capability: missing.clone(),
        }),
    )
    .expect("toolsmith response");
    assert!(matches!(
        response.response(),
        BuilderResponse::ToolsmithRequired {
            capability,
            reason: WireToolsmithReason::CapabilityDefinitionMissing,
        } if capability == &missing
    ));
}
