use core::fmt;

use smi_ir::GraphApplyError;

use crate::ConstructionError;

/// Failure at the bounded AI Builder compiler surface.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum BuilderError {
    InvalidCatalogLimit { requested: usize, maximum: usize },
    EmptyCatalogPrefix,
    Construction(ConstructionError),
    Apply(GraphApplyError),
}

impl fmt::Display for BuilderError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidCatalogLimit { requested, maximum } => write!(
                formatter,
                "catalog query limit {requested} is invalid; expected 1..={maximum}"
            ),
            Self::EmptyCatalogPrefix => {
                formatter.write_str("catalog prefix must be omitted or non-empty")
            }
            Self::Construction(error) => error.fmt(formatter),
            Self::Apply(error) => error.fmt(formatter),
        }
    }
}

impl std::error::Error for BuilderError {}

impl From<ConstructionError> for BuilderError {
    fn from(value: ConstructionError) -> Self {
        Self::Construction(value)
    }
}

impl From<GraphApplyError> for BuilderError {
    fn from(value: GraphApplyError) -> Self {
        Self::Apply(value)
    }
}
