//! Chart-owned identity, series lifecycle, and coordinated data state.
mod data_change;
mod data_layer;
mod error;
mod ids;
mod model;
mod pane_price_scale_registry;
mod pane_registry;
mod pane_registry_error;
mod price_scale_registry_error;
mod series;

pub use data_change::{
    ChartDataChange, ChartDataChangeKind, ChartDataDomainChange, ChartVisibilityChange,
    DataChangeBatch, LogicalRange, VisibilityChangeBatch,
};
pub use data_layer::ChartDataLayer;
pub use error::ChartError;
pub use ids::{ChartId, SeriesHandle, SeriesId};
pub use model::ChartModel;
pub use pane_price_scale_registry::{
    PanePriceScale, PanePriceScaleRegistry, PriceAxisSide, PriceScaleId,
};
pub use pane_registry::PaneRegistry;
pub use pane_registry_error::PaneRegistryError;
pub use price_scale_registry_error::PanePriceScaleRegistryError;
pub use series::{
    SeriesDataInput, SeriesDataReplacement, SeriesDefinition, SeriesHistoricalUpdate,
    SeriesHistoricalUpdateInput, SeriesKind, SeriesUpdate, SeriesUpdateInput, SeriesValueKind,
};
