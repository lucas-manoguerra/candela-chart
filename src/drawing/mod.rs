//! Native, renderer-independent chart drawings.
//!
//! Drawing anchors are expressed in chart-domain coordinates (time and raw
//! price), never in pixels. Frontends own pointer routing and persistence
//! adapters; this module owns the reusable drawing model and geometry.
mod editing;\nmod geometry;
mod interaction;
mod model;
mod registry;
mod renderer;
mod state;

pub use editing::{DrawingEditController, DrawingEditDraft, DrawingEditError, DrawingEditUpdate};\npub use geometry::{HitTestOptions, hit_test_point, hit_test_segment};
pub use interaction::{
    DrawingDraft, DrawingInteractionController, DrawingInteractionError, DrawingInteractionUpdate,
};
pub use model::{Drawing, DrawingAnchor, DrawingError, DrawingId, DrawingStyle, DrawingTool};
pub use registry::{DrawingToolDescriptor, DrawingToolRegistry, ToolCategory};
pub use renderer::{DrawingRenderError, DrawingRenderer};
pub use state::{DrawingStateError, DrawingStateManager};
