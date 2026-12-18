use super::{PanePriceScaleRegistryError, PaneRegistryError};
use crate::scale::PriceScaleAutoRangeCoordinatorError;
use crate::{data::DataError, layout::LayoutError};
use thiserror::Error;
/// Errors returned by chart ownership and coordinated data operations.
#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
pub enum ChartError {
    #[error(transparent)]
    Data(#[from] DataError),
    #[error("chart identity space is exhausted")]
    ChartIdExhausted,
    #[error("series identity space is exhausted")]
    SeriesIdExhausted,
    #[error("series handle belongs to a different chart")]
    ForeignSeriesHandle,
    #[error("series handle is no longer present in this chart")]
    UnknownSeries,
    #[error("series ownership has no matching data or index-map source")]
    SeriesPriceScaleSourceMissing,
    #[error("series kind does not accept the selected value kind")]
    SeriesValueKindMismatch,
    #[error("series order must contain every current handle exactly once")]
    InvalidSeriesOrder,
    #[error("a series may appear only once in a batch data replacement")]
    DuplicateSeriesDataReplacement,
    #[error("a series may appear only once in a batch data update")]
    DuplicateSeriesDataUpdate,
    #[error("a series may appear only once in a batch historical update")]
    DuplicateSeriesHistoricalUpdate,
    #[error("chart has been removed")]
    ChartRemoved,
    #[error("chart data change revision space is exhausted")]
    DataRevisionExhausted,
    #[error("chart visibility change revision space is exhausted")]
    VisibilityRevisionExhausted,
    #[error(transparent)]
    Pane(#[from] PaneRegistryError),
    #[error(transparent)]
    Layout(#[from] LayoutError),
    #[error("pane identity space is exhausted")]
    PaneIdExhausted,
    #[error(transparent)]
    PriceScale(#[from] PanePriceScaleRegistryError),
    #[error(transparent)]
    PriceScaleAutoRange(#[from] PriceScaleAutoRangeCoordinatorError),
}
