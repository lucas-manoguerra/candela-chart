#![forbid(unsafe_code)]

//! Native financial charting primitives and rendering infrastructure.
//! Chart ownership and coordinated series data are renderer-neutral; rendering,
//! UI integration, and provider connectivity remain separate layers.

pub mod annotations;
pub mod chart;
pub mod data;
pub mod drawing;
pub mod formatting;
pub mod indicators;
pub mod interaction;
pub mod layout;
pub mod render;
pub mod scale;
pub mod time;
pub mod values;
