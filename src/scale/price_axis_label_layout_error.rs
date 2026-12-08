use thiserror::Error;

use super::PriceScaleError;

/// Errors returned while laying out price-axis labels.
#[derive(Clone, Copy, Debug, Error, Eq, PartialEq)]
pub enum PriceAxisLabelLayoutError {
    #[error("price-axis label heights must be finite, positive, and ordered")]
    InvalidLabelHeight,
    #[error("price-axis label layout produced a non-finite render coordinate")]
    NonFiniteRenderCoordinate,
    #[error(transparent)]
    Scale(#[from] PriceScaleError),
}
