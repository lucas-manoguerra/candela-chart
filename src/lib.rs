#![forbid(unsafe_code)]

//! Native financial charting primitives and rendering infrastructure.
//!
//! The initial public API exposes validated time-series domain primitives.
//! Rendering, UI integration, and provider connectivity remain separate layers.

pub mod annotations;
pub mod data;
pub mod drawing;
pub mod formatting;
pub mod interaction;
pub mod layout;
pub mod render;
pub mod scale;
pub mod time;
pub mod values;

/// Renderer-neutral technical indicator calculations.
pub mod indicators;
