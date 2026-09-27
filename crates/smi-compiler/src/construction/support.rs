use smi_ir::{DefinitionRegistry, GraphDelta, GraphOperation, InstanceId, RouteId, SystemGraph};

use super::ConstructionError;

pub(super) fn validate_base(
    graph: &SystemGraph,
    registry: &DefinitionRegistry,
) -> Result<(), ConstructionError> {
    graph
        .validate_against_registry(registry)
        .map_err(ConstructionError::InvalidBaseGraph)
}

pub(super) fn build_delta(
    graph: &SystemGraph,
    operations: Vec<GraphOperation>,
) -> Result<GraphDelta, ConstructionError> {
    let revision = graph.revision().map_err(ConstructionError::Revision)?;
    GraphDelta::new(revision, operations).map_err(ConstructionError::Delta)
}

pub(super) fn generated_instance_id(
    scope: &InstanceId,
    kind: &str,
    leaf: &str,
) -> Result<InstanceId, ConstructionError> {
    let value = format!("{scope}.{kind}.{leaf}");
    InstanceId::new(value.clone())
        .map_err(|error| ConstructionError::GeneratedInstanceId { value, error })
}

pub(super) fn generated_route_id(
    scope: &InstanceId,
    from: &str,
    to: &str,
) -> Result<RouteId, ConstructionError> {
    let value = format!("{scope}.route.{from}_to_{to}");
    RouteId::new(value.clone())
        .map_err(|error| ConstructionError::GeneratedRouteId { value, error })
}

pub(super) fn ensure_instance_absent(
    graph: &SystemGraph,
    instance: &InstanceId,
) -> Result<(), ConstructionError> {
    if graph.instance(instance).is_some() {
        return Err(ConstructionError::InstanceCollision {
            instance: instance.clone(),
        });
    }
    Ok(())
}

pub(super) fn ensure_route_absent(
    graph: &SystemGraph,
    route: &RouteId,
) -> Result<(), ConstructionError> {
    if graph.routes().iter().any(|existing| existing.id() == route) {
        return Err(ConstructionError::RouteCollision {
            route: route.clone(),
        });
    }
    Ok(())
}
