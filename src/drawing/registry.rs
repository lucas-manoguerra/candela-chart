use super::DrawingTool;

/// Broad catalog category. Categories are presentation metadata, not behavior.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum ToolCategory {
    Lines,
    Channels,
    Fibonacci,
    Gann,
    Patterns,
    ElliottWaves,
    Cycles,
    Forecast,
    Volume,
    Measurement,
    Brushes,
    Arrows,
    Shapes,
    Text,
}

/// Immutable descriptor used by frontends to build a compact tool catalog.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DrawingToolDescriptor {
    pub tool: DrawingTool,
    pub name: &'static str,
    pub category: ToolCategory,
    pub required_anchors: usize,
    pub supports_vertex_editing: bool,
    pub supports_whole_object_move: bool,
}

/// Central registry for tools implemented by this crate. Only functional
/// tools are listed; visual placeholders are intentionally not advertised.
#[derive(Clone, Copy, Debug, Default)]
pub struct DrawingToolRegistry;

impl DrawingToolRegistry {
    pub const fn new() -> Self {
        Self
    }

    pub fn descriptors(&self) -> &'static [DrawingToolDescriptor] {
        const TOOLS: &[DrawingToolDescriptor] = &[DrawingToolDescriptor {
            tool: DrawingTool::TrendLine,
            name: "Trend line",
            category: ToolCategory::Lines,
            required_anchors: 2,
            supports_vertex_editing: true,
            supports_whole_object_move: true,
        }];
        TOOLS
    }

    pub fn get(&self, tool: DrawingTool) -> Option<&'static DrawingToolDescriptor> {
        self.descriptors()
            .iter()
            .find(|descriptor| descriptor.tool == tool)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_only_advertises_implemented_tools() {
        let registry = DrawingToolRegistry::new();
        let descriptor = registry.get(DrawingTool::TrendLine).unwrap();

        assert_eq!(descriptor.name, "Trend line");
        assert_eq!(descriptor.category, ToolCategory::Lines);
        assert_eq!(descriptor.required_anchors, 2);
        assert_eq!(registry.descriptors().len(), 1);
    }
}
