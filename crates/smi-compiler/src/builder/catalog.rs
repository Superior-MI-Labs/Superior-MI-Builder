use smi_ir::{
    CapabilityDescriptor, CapabilityRef, ContractDescriptor, DefinitionRegistry, EffectDescriptor,
    ModuleKey, ModuleManifest, StateDescriptor,
};

use super::BuilderError;

/// Maximum number of catalog entries returned by one R1 AI-facing query.
pub const MAX_CATALOG_RESULTS: usize = 256;

/// Immutable definition family addressed by one catalog query.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CatalogKind {
    Contract,
    Capability,
    Effect,
    State,
    Module,
}

/// Bounded deterministic registry inspection request.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CatalogQuery {
    kind: CatalogKind,
    prefix: Option<String>,
    limit: usize,
}

impl CatalogQuery {
    /// Creates a bounded catalog query.
    ///
    /// Prefix matching is exact byte-prefix matching over canonical semantic references. It is
    /// intentionally not fuzzy search or semantic ranking; agents can reason about deterministic
    /// results without hidden retrieval policy.
    ///
    /// # Errors
    /// Returns [`BuilderError`] for an empty prefix or a limit outside the R1 bound.
    pub fn new(
        kind: CatalogKind,
        prefix: Option<String>,
        limit: usize,
    ) -> Result<Self, BuilderError> {
        if limit == 0 || limit > MAX_CATALOG_RESULTS {
            return Err(BuilderError::InvalidCatalogLimit {
                requested: limit,
                maximum: MAX_CATALOG_RESULTS,
            });
        }
        if prefix.as_deref() == Some("") {
            return Err(BuilderError::EmptyCatalogPrefix);
        }
        Ok(Self {
            kind,
            prefix,
            limit,
        })
    }

    #[must_use]
    pub const fn kind(&self) -> CatalogKind {
        self.kind
    }

    #[must_use]
    pub fn prefix(&self) -> Option<&str> {
        self.prefix.as_deref()
    }

    #[must_use]
    pub const fn limit(&self) -> usize {
        self.limit
    }
}

/// Exact immutable definition returned by the AI-facing catalog.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CatalogEntry {
    Contract(ContractDescriptor),
    Capability {
        descriptor: CapabilityDescriptor,
        providers: Vec<ModuleKey>,
    },
    Effect(EffectDescriptor),
    State(StateDescriptor),
    Module {
        key: ModuleKey,
        manifest: Box<ModuleManifest>,
    },
}

impl CatalogEntry {
    #[must_use]
    pub fn identity(&self) -> String {
        match self {
            Self::Contract(descriptor) => descriptor.reference().to_string(),
            Self::Capability { descriptor, .. } => descriptor.reference().to_string(),
            Self::Effect(descriptor) => descriptor.reference().to_string(),
            Self::State(descriptor) => descriptor.reference().to_string(),
            Self::Module { key, .. } => key.to_string(),
        }
    }
}

/// One deterministic bounded catalog result.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CatalogResult {
    entries: Vec<CatalogEntry>,
    truncated: bool,
}

impl CatalogResult {
    #[must_use]
    pub const fn new(entries: Vec<CatalogEntry>, truncated: bool) -> Self {
        Self { entries, truncated }
    }

    #[must_use]
    pub fn entries(&self) -> &[CatalogEntry] {
        &self.entries
    }

    #[must_use]
    pub const fn truncated(&self) -> bool {
        self.truncated
    }
}

/// Reason an AI agent must stop composing and request toolsmith work.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ToolsmithReason {
    CapabilityDefinitionMissing,
    CapabilityContractMissing { contract: smi_ir::ContractRef },
    ProviderModuleMissing,
}

/// Explicit non-fabrication result for an unavailable requested capability.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ToolsmithRequest {
    capability: CapabilityRef,
    reason: ToolsmithReason,
}

impl ToolsmithRequest {
    #[must_use]
    pub const fn new(capability: CapabilityRef, reason: ToolsmithReason) -> Self {
        Self { capability, reason }
    }

    #[must_use]
    pub const fn capability(&self) -> &CapabilityRef {
        &self.capability
    }

    #[must_use]
    pub const fn reason(&self) -> &ToolsmithReason {
        &self.reason
    }
}

/// Catalog-level availability of a requested capability.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CapabilityAvailability {
    Available {
        capability: CapabilityRef,
        providers: Vec<ModuleKey>,
    },
    ToolsmithRequired(ToolsmithRequest),
}

/// Runs one bounded deterministic registry query.
#[must_use]
pub fn query_catalog(registry: &DefinitionRegistry, query: &CatalogQuery) -> CatalogResult {
    let prefix = query.prefix();
    let mut entries = Vec::new();
    let mut truncated = false;

    macro_rules! push_entry {
        ($identity:expr, $entry:expr) => {{
            let identity = $identity;
            if prefix.is_none_or(|value| identity.starts_with(value)) {
                if entries.len() == query.limit() {
                    truncated = true;
                    break;
                }
                entries.push($entry);
            }
        }};
    }

    match query.kind() {
        CatalogKind::Contract => {
            for (_, descriptor) in registry.contracts() {
                push_entry!(
                    descriptor.reference().to_string(),
                    CatalogEntry::Contract(descriptor.clone())
                );
            }
        }
        CatalogKind::Capability => {
            for (_, descriptor) in registry.capabilities() {
                let capability = descriptor.reference();
                push_entry!(
                    capability.to_string(),
                    CatalogEntry::Capability {
                        descriptor: descriptor.clone(),
                        providers: provider_modules(registry, &capability),
                    }
                );
            }
        }
        CatalogKind::Effect => {
            for (_, descriptor) in registry.effects() {
                push_entry!(
                    descriptor.reference().to_string(),
                    CatalogEntry::Effect(descriptor.clone())
                );
            }
        }
        CatalogKind::State => {
            for (_, descriptor) in registry.states() {
                push_entry!(
                    descriptor.reference().to_string(),
                    CatalogEntry::State(descriptor.clone())
                );
            }
        }
        CatalogKind::Module => {
            for (key, manifest) in registry.modules() {
                let identity = key.module().to_string();
                push_entry!(
                    identity,
                    CatalogEntry::Module {
                        key: key.clone(),
                        manifest: Box::new(manifest.clone()),
                    }
                );
            }
        }
    }

    CatalogResult::new(entries, truncated)
}

/// Checks whether a provider implementation is actually present for one exact capability.
///
/// This is the R1 toolsmith boundary. It does not fabricate a module, choose an active provider,
/// or mutate System IR.
#[must_use]
pub fn capability_availability(
    registry: &DefinitionRegistry,
    capability: &CapabilityRef,
) -> CapabilityAvailability {
    let Some(descriptor) = registry.capability(capability) else {
        return CapabilityAvailability::ToolsmithRequired(ToolsmithRequest::new(
            capability.clone(),
            ToolsmithReason::CapabilityDefinitionMissing,
        ));
    };
    if registry.contract(descriptor.contract()).is_none() {
        return CapabilityAvailability::ToolsmithRequired(ToolsmithRequest::new(
            capability.clone(),
            ToolsmithReason::CapabilityContractMissing {
                contract: descriptor.contract().clone(),
            },
        ));
    }

    let providers = provider_modules(registry, capability);
    if providers.is_empty() {
        CapabilityAvailability::ToolsmithRequired(ToolsmithRequest::new(
            capability.clone(),
            ToolsmithReason::ProviderModuleMissing,
        ))
    } else {
        CapabilityAvailability::Available {
            capability: capability.clone(),
            providers,
        }
    }
}

fn provider_modules(registry: &DefinitionRegistry, capability: &CapabilityRef) -> Vec<ModuleKey> {
    let mut providers = registry
        .modules()
        .filter(|(_, manifest)| manifest.provides_capability(capability))
        .map(|(key, _)| key.clone())
        .collect::<Vec<_>>();
    providers.sort();
    providers
}
