/// Selects how the vertical crosshair price is aligned with visible series data.
///
/// This is a policy value only. Candidate search and magnet snapping are handled
/// by a separate chart-model interaction layer.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum CrosshairMode {
    /// Keep the pointer-derived price without snapping to series values.
    #[default]
    Normal,
    /// Allow the chart model to snap the price to a nearby visible series value.
    Magnet,
    /// Allow the chart model to snap to OHLC values of visible series.
    MagnetOhlc,
    /// Do not expose an active crosshair position.
    Hidden,
}
