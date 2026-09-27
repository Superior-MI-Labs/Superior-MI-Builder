use smi_ir::{
    ArtifactBinding, ArtifactRef, DefinitionRegistry, FieldName, GraphApplyError, GraphDelta,
    GraphOperation, InstanceId, ModuleId, ModuleInstance, ModuleKey, ModuleManifest,
    SemanticVersion, Sha256Digest, SystemGraph, SystemId,
};

const VERSION: SemanticVersion = SemanticVersion::new(1, 0, 0);

fn instance(index: u32) -> InstanceId {
    InstanceId::new(format!("history.i{index:02}")).expect("instance id")
}

fn manifest(name: &str, artifact_bytes: &[u8]) -> ModuleManifest {
    let reference = ArtifactRef::new(
        Sha256Digest::of_bytes(artifact_bytes),
        artifact_bytes.len() as u64,
    );
    ModuleManifest::new(
        ModuleId::new(name).expect("module id"),
        VERSION,
        vec![ArtifactBinding::new(
            FieldName::new("reference_core").expect("artifact name"),
            reference,
        )],
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
    )
    .expect("manifest")
}

fn registries() -> (DefinitionRegistry, DefinitionRegistry, ModuleKey, ModuleKey) {
    let first = manifest("history.module_a", b"module-a");
    let second = manifest("history.module_b", b"module-b");
    let first_key = first.key().expect("first key");
    let second_key = second.key().expect("second key");

    let mut forward = DefinitionRegistry::new();
    forward
        .register_module(first.clone())
        .expect("first module");
    forward
        .register_module(second.clone())
        .expect("second module");

    let mut reverse = DefinitionRegistry::new();
    reverse.register_module(second).expect("second module");
    reverse.register_module(first).expect("first module");
    (forward, reverse, first_key, second_key)
}

fn next_random(state: &mut u64) -> u64 {
    *state = state
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    *state
}

fn operation(random: u64, first: &ModuleKey, second: &ModuleKey) -> GraphOperation {
    let index = u32::try_from((random >> 8) % 16).expect("bounded instance index");
    let id = instance(index);
    match random % 3 {
        0 => GraphOperation::AddInstance(ModuleInstance::new(
            id,
            if random & 1 == 0 {
                first.clone()
            } else {
                second.clone()
            },
        )),
        1 => GraphOperation::RemoveInstance(id),
        _ => GraphOperation::SetModule {
            instance: id,
            module: if random & 1 == 0 {
                second.clone()
            } else {
                first.clone()
            },
        },
    }
}

fn apply_step(
    graph: &SystemGraph,
    registry: &DefinitionRegistry,
    operation: GraphOperation,
) -> Result<SystemGraph, GraphApplyError> {
    let delta = GraphDelta::new(graph.revision().expect("revision"), vec![operation])
        .expect("single-operation delta");
    delta.apply(graph, registry)
}

#[test]
fn seeded_graph_histories_are_atomic_canonical_and_registry_order_independent() {
    let (forward, reverse, first, second) = registries();
    let mut left = SystemGraph::empty(SystemId::new("history.system").expect("system id"));
    let mut right = left.clone();
    let mut random = 0x5eed_cafe_f00d_beefu64;

    for _ in 0..2_000 {
        let planned = operation(next_random(&mut random), &first, &second);
        let left_before = left.clone();
        let right_before = right.clone();
        let left_result = apply_step(&left, &forward, planned.clone());
        let right_result = apply_step(&right, &reverse, planned);
        assert_eq!(left_result.is_ok(), right_result.is_ok());

        match (left_result, right_result) {
            (Ok(next_left), Ok(next_right)) => {
                assert_eq!(next_left, next_right);
                let bytes = next_left.to_canonical_bytes().expect("canonical graph");
                assert_eq!(
                    SystemGraph::from_canonical_bytes(&bytes).expect("round trip"),
                    next_left
                );
                left = next_left;
                right = next_right;
            }
            (Err(left_error), Err(right_error)) => {
                assert_eq!(left_error, right_error);
                assert_eq!(left, left_before);
                assert_eq!(right, right_before);
            }
            _ => unreachable!("success/failure parity checked above"),
        }
        assert_eq!(left.revision().unwrap(), right.revision().unwrap());
    }
}

#[test]
fn stale_random_history_delta_never_rebases_itself() {
    let (registry, _, first, _) = registries();
    let graph = SystemGraph::empty(SystemId::new("history.stale").expect("system id"));
    let stale = GraphDelta::new(
        graph.revision().unwrap(),
        vec![GraphOperation::AddInstance(ModuleInstance::new(
            instance(1),
            first,
        ))],
    )
    .unwrap();
    let advanced = stale.apply(&graph, &registry).expect("first application");
    assert!(matches!(
        stale.apply(&advanced, &registry),
        Err(GraphApplyError::StaleRevision { .. })
    ));
}
