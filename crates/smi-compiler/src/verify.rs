use std::collections::{BTreeMap, BTreeSet};

use smi_ir::{
    CapabilityRef, DefinitionRegistry, EffectGrant, FieldName, InstanceId, ModuleManifest,
    SystemGraph,
};

use crate::diagnostics::{ContractOwner, Diagnostic};
use crate::resolution::{CapabilityResolution, ResolutionSource, ResolvedCapabilityBinding};

/// Complete deterministic verification result for one graph/registry pair.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VerificationReport {
    diagnostics: Vec<Diagnostic>,
    resolution: Option<CapabilityResolution>,
}

impl VerificationReport {
    #[must_use]
    pub const fn new(
        diagnostics: Vec<Diagnostic>,
        resolution: Option<CapabilityResolution>,
    ) -> Self {
        Self {
            diagnostics,
            resolution,
        }
    }

    #[must_use]
    pub fn is_valid(&self) -> bool {
        self.diagnostics.is_empty() && self.resolution.is_some()
    }

    #[must_use]
    pub fn diagnostics(&self) -> &[Diagnostic] {
        &self.diagnostics
    }

    #[must_use]
    pub const fn resolution(&self) -> Option<&CapabilityResolution> {
        self.resolution.as_ref()
    }
}

/// Verifies one exact `SystemGraph` and deterministically resolves capability requirements.
///
/// R1 type compatibility is exact structural equality. Provider inference is permitted only when
/// exactly one active module instance provides the exact requested capability. Multiple compatible
/// providers are an error unless System IR contains an explicit capability binding.
#[must_use]
pub fn verify_and_resolve(
    graph: &SystemGraph,
    registry: &DefinitionRegistry,
) -> VerificationReport {
    if let Err(error) = graph.validate_against_registry(registry) {
        return VerificationReport::new(
            vec![Diagnostic::StructuralGraph {
                message: error.to_string(),
            }],
            None,
        );
    }

    let mut diagnostics = Vec::new();
    verify_route_types(graph, registry, &mut diagnostics);
    verify_active_definitions(graph, registry, &mut diagnostics);
    verify_effect_authorization(graph, registry, &mut diagnostics);

    let bindings = resolve_capabilities(graph, registry, &mut diagnostics);

    let dataflow_cycle = first_dataflow_cycle(graph);
    let capability_cycle = first_capability_cycle(graph, &bindings);
    if let Some(cycle) = dataflow_cycle.as_ref() {
        diagnostics.push(Diagnostic::DataflowCycle {
            cycle: cycle.clone(),
        });
    }
    if let Some(cycle) = capability_cycle.as_ref() {
        diagnostics.push(Diagnostic::CapabilityCycle {
            cycle: cycle.clone(),
        });
    }
    if dataflow_cycle.is_none() && capability_cycle.is_none() {
        if let Some(cycle) = first_mixed_dependency_cycle(graph, &bindings) {
            diagnostics.push(Diagnostic::MixedDependencyCycle { cycle });
        }
    }

    if !diagnostics.is_empty() {
        return VerificationReport::new(diagnostics, None);
    }

    match graph.revision() {
        Ok(revision) => VerificationReport::new(
            Vec::new(),
            Some(CapabilityResolution::new(revision, bindings)),
        ),
        Err(error) => VerificationReport::new(
            vec![Diagnostic::GraphRevisionUnavailable {
                message: error.to_string(),
            }],
            None,
        ),
    }
}

fn verify_route_types(
    graph: &SystemGraph,
    registry: &DefinitionRegistry,
    diagnostics: &mut Vec<Diagnostic>,
) {
    for route in graph.routes() {
        let Some(source) = graph.instance(route.from().instance()) else {
            continue;
        };
        let Some(destination) = graph.instance(route.to().instance()) else {
            continue;
        };
        let Some(source_manifest) = registry.resolve_module(source.module()) else {
            continue;
        };
        let Some(destination_manifest) = registry.resolve_module(destination.module()) else {
            continue;
        };
        let Some(source_port) = source_manifest.output(route.from().port()) else {
            continue;
        };
        let Some(destination_port) = destination_manifest.input(route.to().port()) else {
            continue;
        };

        if source_port.value_type() != destination_port.value_type() {
            diagnostics.push(Diagnostic::RouteTypeMismatch {
                route: route.id().clone(),
                source: source_port.value_type().clone(),
                destination: destination_port.value_type().clone(),
            });
        }
    }
}

fn verify_active_definitions(
    graph: &SystemGraph,
    registry: &DefinitionRegistry,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let mut checked_capability_contracts = BTreeSet::new();
    let mut checked_effect_contracts = BTreeSet::new();

    for instance in graph.instances() {
        let Some(manifest) = registry.resolve_module(instance.module()) else {
            continue;
        };

        for capability in manifest.provides() {
            match registry.capability(capability) {
                Some(descriptor) => {
                    verify_contract_once(
                        descriptor.contract(),
                        ContractOwner::Capability(capability.clone()),
                        &mut checked_capability_contracts,
                        registry,
                        diagnostics,
                    );
                }
                None => diagnostics.push(Diagnostic::MissingProvidedCapabilityDefinition {
                    instance: instance.id().clone(),
                    capability: capability.clone(),
                }),
            }
        }

        for requirement in manifest.requires() {
            let capability = requirement.capability();
            match registry.capability(capability) {
                Some(descriptor) => {
                    verify_contract_once(
                        descriptor.contract(),
                        ContractOwner::Capability(capability.clone()),
                        &mut checked_capability_contracts,
                        registry,
                        diagnostics,
                    );
                }
                None => diagnostics.push(Diagnostic::MissingRequiredCapabilityDefinition {
                    instance: instance.id().clone(),
                    slot: requirement.slot().clone(),
                    capability: capability.clone(),
                }),
            }
        }

        for effect in manifest.effects() {
            match registry.effect(effect) {
                Some(descriptor) => {
                    verify_contract_once(
                        descriptor.contract(),
                        ContractOwner::Effect(effect.clone()),
                        &mut checked_effect_contracts,
                        registry,
                        diagnostics,
                    );
                }
                None => diagnostics.push(Diagnostic::MissingEffectDefinition {
                    instance: instance.id().clone(),
                    effect: effect.clone(),
                }),
            }
        }

        for state_slot in manifest.state_slots() {
            let state = state_slot.ownership().state();
            if registry.state(state).is_none() {
                diagnostics.push(Diagnostic::MissingStateDefinition {
                    instance: instance.id().clone(),
                    slot: state_slot.name().clone(),
                    state: state.clone(),
                });
            }
        }
    }
}

fn verify_contract_once(
    contract: &smi_ir::ContractRef,
    owner: ContractOwner,
    checked: &mut BTreeSet<smi_ir::ContractRef>,
    registry: &DefinitionRegistry,
    diagnostics: &mut Vec<Diagnostic>,
) {
    if checked.insert(contract.clone()) && registry.contract(contract).is_none() {
        diagnostics.push(Diagnostic::MissingContractDefinition {
            contract: contract.clone(),
            owner,
        });
    }
}

fn verify_effect_authorization(
    graph: &SystemGraph,
    registry: &DefinitionRegistry,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let granted: BTreeSet<(InstanceId, smi_ir::EffectRef)> = graph
        .effect_grants()
        .iter()
        .map(|grant: &EffectGrant| (grant.instance().clone(), grant.effect().clone()))
        .collect();

    for instance in graph.instances() {
        let Some(manifest) = registry.resolve_module(instance.module()) else {
            continue;
        };
        for effect in manifest.effects() {
            if !granted.contains(&(instance.id().clone(), effect.clone())) {
                diagnostics.push(Diagnostic::MissingEffectGrant {
                    instance: instance.id().clone(),
                    effect: effect.clone(),
                });
            }
        }
    }
}

fn resolve_capabilities(
    graph: &SystemGraph,
    registry: &DefinitionRegistry,
    diagnostics: &mut Vec<Diagnostic>,
) -> Vec<ResolvedCapabilityBinding> {
    let mut resolved = Vec::new();
    let explicit_bindings: BTreeMap<(InstanceId, FieldName), InstanceId> = graph
        .capability_bindings()
        .iter()
        .map(|binding| {
            (
                (binding.consumer().clone(), binding.slot().clone()),
                binding.provider().clone(),
            )
        })
        .collect();
    let providers = capability_provider_index(graph, registry);

    for consumer in graph.instances() {
        let Some(consumer_manifest) = registry.resolve_module(consumer.module()) else {
            continue;
        };

        for requirement in consumer_manifest.requires() {
            let capability = requirement.capability();
            if let Some(provider) =
                explicit_bindings.get(&(consumer.id().clone(), requirement.slot().clone()))
            {
                if provider_manifest(graph, registry, provider)
                    .is_some_and(|manifest| manifest.provides_capability(capability))
                {
                    resolved.push(ResolvedCapabilityBinding::new(
                        consumer.id().clone(),
                        requirement.slot().clone(),
                        capability.clone(),
                        provider.clone(),
                        ResolutionSource::Explicit,
                    ));
                } else {
                    diagnostics.push(Diagnostic::ExplicitProviderDoesNotProvideCapability {
                        consumer: consumer.id().clone(),
                        slot: requirement.slot().clone(),
                        provider: provider.clone(),
                        capability: capability.clone(),
                    });
                }
                continue;
            }

            let candidates = providers.get(capability).cloned().unwrap_or_default();
            match candidates.as_slice() {
                [] => diagnostics.push(Diagnostic::MissingCapabilityProvider {
                    consumer: consumer.id().clone(),
                    slot: requirement.slot().clone(),
                    capability: capability.clone(),
                }),
                [provider] => resolved.push(ResolvedCapabilityBinding::new(
                    consumer.id().clone(),
                    requirement.slot().clone(),
                    capability.clone(),
                    provider.clone(),
                    ResolutionSource::UniqueProvider,
                )),
                _ => diagnostics.push(Diagnostic::AmbiguousCapabilityProvider {
                    consumer: consumer.id().clone(),
                    slot: requirement.slot().clone(),
                    capability: capability.clone(),
                    candidates,
                }),
            }
        }
    }

    resolved
}

fn capability_provider_index(
    graph: &SystemGraph,
    registry: &DefinitionRegistry,
) -> BTreeMap<CapabilityRef, Vec<InstanceId>> {
    let mut providers: BTreeMap<CapabilityRef, Vec<InstanceId>> = BTreeMap::new();
    for instance in graph.instances() {
        let Some(manifest) = registry.resolve_module(instance.module()) else {
            continue;
        };
        for capability in manifest.provides() {
            providers
                .entry(capability.clone())
                .or_default()
                .push(instance.id().clone());
        }
    }
    providers
}

fn provider_manifest<'a>(
    graph: &'a SystemGraph,
    registry: &'a DefinitionRegistry,
    provider: &InstanceId,
) -> Option<&'a ModuleManifest> {
    let instance = graph.instance(provider)?;
    registry.resolve_module(instance.module())
}

fn first_dataflow_cycle(graph: &SystemGraph) -> Option<Vec<InstanceId>> {
    let edges = graph.routes().iter().map(|route| {
        (
            route.from().instance().clone(),
            route.to().instance().clone(),
        )
    });
    first_cycle(
        graph.instances().iter().map(|item| item.id().clone()),
        edges,
    )
}

fn first_capability_cycle(
    graph: &SystemGraph,
    bindings: &[ResolvedCapabilityBinding],
) -> Option<Vec<InstanceId>> {
    let edges = bindings
        .iter()
        .map(|binding| (binding.provider().clone(), binding.consumer().clone()));
    first_cycle(
        graph.instances().iter().map(|item| item.id().clone()),
        edges,
    )
}

fn first_mixed_dependency_cycle(
    graph: &SystemGraph,
    bindings: &[ResolvedCapabilityBinding],
) -> Option<Vec<InstanceId>> {
    let route_edges = graph.routes().iter().map(|route| {
        (
            route.from().instance().clone(),
            route.to().instance().clone(),
        )
    });
    let capability_edges = bindings
        .iter()
        .map(|binding| (binding.provider().clone(), binding.consumer().clone()));
    first_cycle(
        graph.instances().iter().map(|item| item.id().clone()),
        route_edges.chain(capability_edges),
    )
}

fn first_cycle<N, E>(nodes: N, edges: E) -> Option<Vec<InstanceId>>
where
    N: IntoIterator<Item = InstanceId>,
    E: IntoIterator<Item = (InstanceId, InstanceId)>,
{
    let mut adjacency: BTreeMap<InstanceId, Vec<InstanceId>> = BTreeMap::new();
    for node in nodes {
        adjacency.entry(node).or_default();
    }
    for (from, to) in edges {
        adjacency.entry(from).or_default().push(to);
    }
    for neighbors in adjacency.values_mut() {
        neighbors.sort();
        neighbors.dedup();
    }

    let mut finished = BTreeSet::new();
    let starts: Vec<InstanceId> = adjacency.keys().cloned().collect();
    for start in starts {
        if finished.contains(&start) {
            continue;
        }
        if let Some(cycle) = cycle_from(&start, &adjacency, &mut finished) {
            return Some(cycle);
        }
    }
    None
}

#[derive(Clone, Debug)]
struct Frame {
    node: InstanceId,
    next_neighbor: usize,
}

fn cycle_from(
    start: &InstanceId,
    adjacency: &BTreeMap<InstanceId, Vec<InstanceId>>,
    finished: &mut BTreeSet<InstanceId>,
) -> Option<Vec<InstanceId>> {
    let mut visiting = BTreeSet::new();
    let mut stack = vec![Frame {
        node: start.clone(),
        next_neighbor: 0,
    }];
    visiting.insert(start.clone());

    while !stack.is_empty() {
        let frame_index = stack.len() - 1;
        let node = stack[frame_index].node.clone();
        let neighbors = adjacency.get(&node).map_or(&[][..], Vec::as_slice);
        if stack[frame_index].next_neighbor >= neighbors.len() {
            stack.pop();
            visiting.remove(&node);
            finished.insert(node);
            continue;
        }

        let neighbor = neighbors[stack[frame_index].next_neighbor].clone();
        stack[frame_index].next_neighbor += 1;

        if visiting.contains(&neighbor) {
            if let Some(start_index) = stack.iter().position(|item| item.node == neighbor) {
                let mut cycle: Vec<InstanceId> = stack[start_index..]
                    .iter()
                    .map(|item| item.node.clone())
                    .collect();
                cycle.push(neighbor);
                return Some(cycle);
            }
        } else if !finished.contains(&neighbor) {
            visiting.insert(neighbor.clone());
            stack.push(Frame {
                node: neighbor,
                next_neighbor: 0,
            });
        }
    }

    None
}
