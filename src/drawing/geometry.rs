/// Pixel-space tolerance used by renderer-independent hit testing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HitTestOptions {
    tolerance: f64,
}

impl HitTestOptions {
    pub fn new(tolerance: f64) -> Option<Self> {
        (tolerance.is_finite() && tolerance >= 0.0).then_some(Self { tolerance })
    }

    pub const fn tolerance(self) -> f64 {
        self.tolerance
    }
}

/// Returns whether a point is within tolerance of a finite line segment.
/// Inputs are chart-local logical pixels supplied by the frontend.
pub fn hit_test_segment(
    point: (f64, f64),
    start: (f64, f64),
    end: (f64, f64),
    options: HitTestOptions,
) -> bool {
    if !point.0.is_finite()
        || !point.1.is_finite()
        || !start.0.is_finite()
        || !start.1.is_finite()
        || !end.0.is_finite()
        || !end.1.is_finite()
    {
        return false;
    }

    let dx = end.0 - start.0;
    let dy = end.1 - start.1;
    let length_squared = dx.mul_add(dx, dy * dy);
    let t = if length_squared <= f64::EPSILON {
        0.0
    } else {
        (((point.0 - start.0) * dx + (point.1 - start.1) * dy) / length_squared).clamp(0.0, 1.0)
    };
    let nearest_x = start.0 + t * dx;
    let nearest_y = start.1 + t * dy;
    let delta_x = point.0 - nearest_x;
    let delta_y = point.1 - nearest_y;
    let distance_squared = delta_x.mul_add(delta_x, delta_y * delta_y);

    distance_squared <= options.tolerance * options.tolerance
}

/// Returns whether a screen-space point is within tolerance of a handle center.
pub fn hit_test_point(point: (f64, f64), center: (f64, f64), options: HitTestOptions) -> bool {
    if !point.0.is_finite()
        || !point.1.is_finite()
        || !center.0.is_finite()
        || !center.1.is_finite()
    {
        return false;
    }
    let dx = point.0 - center.0;
    let dy = point.1 - center.1;
    dx.mul_add(dx, dy * dy) <= options.tolerance * options.tolerance
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_segment_and_endpoint_hits() {
        let tolerance = HitTestOptions::new(3.0).unwrap();
        assert!(hit_test_segment(
            (5.0, 2.0),
            (0.0, 0.0),
            (10.0, 0.0),
            tolerance
        ));
        assert!(hit_test_segment(
            (12.0, 1.0),
            (0.0, 0.0),
            (10.0, 0.0),
            tolerance
        ));
        assert!(!hit_test_segment(
            (5.0, 4.0),
            (0.0, 0.0),
            (10.0, 0.0),
            tolerance
        ));
    }

    #[test]
    fn handle_hit_testing_uses_pixel_tolerance_and_rejects_non_finite_values() {
        let tolerance = HitTestOptions::new(4.0).unwrap();
        assert!(hit_test_point((3.0, 4.0), (0.0, 0.0), tolerance));
        assert!(!hit_test_point((3.0, 4.01), (0.0, 0.0), tolerance));
        assert!(!hit_test_point((f64::INFINITY, 0.0), (0.0, 0.0), tolerance));
    }

    #[test]
    fn handles_degenerate_segments_and_non_finite_points() {
        let tolerance = HitTestOptions::new(2.0).unwrap();
        assert!(hit_test_segment(
            (1.0, 1.0),
            (0.0, 0.0),
            (0.0, 0.0),
            tolerance
        ));
        assert!(!hit_test_segment(
            (f64::NAN, 0.0),
            (0.0, 0.0),
            (1.0, 1.0),
            tolerance
        ));
        assert!(HitTestOptions::new(-1.0).is_none());
    }
}
