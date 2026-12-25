//! Geometry of the radar chart (FR-08). The template only prints these numbers.

use std::fmt::Write;

use crate::domain::model::STANDARD_TRAITS;

const CENTRE: (f32, f32) = (200.0, 178.0);
/// Distance from the centre at the 100th percentile.
const RADIUS: f32 = 150.0;

pub struct Radar {
    /// The grid at 25, 50, 75 and 100, as `points` attributes.
    pub rings: [String; 4],
    pub axes: [Axis; STANDARD_TRAITS],
    /// The visitor's own shape, as a `points` attribute.
    pub shape: String,
}

pub struct Axis {
    /// End of the spoke.
    pub end: Point,
    pub label: Point,
    /// The visitor's percentile on this axis.
    pub value: Point,
}

pub struct Point {
    pub x: String,
    pub y: String,
}

impl Radar {
    pub fn new(percentiles: [f32; STANDARD_TRAITS]) -> Self {
        Self {
            rings: [25.0, 50.0, 75.0, 100.0].map(|level| polygon([level; STANDARD_TRAITS])),
            axes: std::array::from_fn(|axis| {
                let (x, y) = position(axis, 100.0);
                // Labels sit just outside the outer ring: above it on top, below it elsewhere.
                let above = y < CENTRE.1 - RADIUS / 2.0;
                Axis {
                    end: point((x, y)),
                    label: point((x, if above { y - 14.0 } else { y + 28.0 })),
                    value: point(position(axis, percentiles[axis])),
                }
            }),
            shape: polygon(percentiles),
        }
    }
}

/// The first axis points straight up; the others follow clockwise.
fn position(axis: usize, percentile: f32) -> (f32, f32) {
    let turn = axis as f32 / STANDARD_TRAITS as f32 * std::f32::consts::TAU;
    let distance = percentile.clamp(0.0, 100.0) / 100.0 * RADIUS;
    (
        CENTRE.0 + turn.sin() * distance,
        CENTRE.1 - turn.cos() * distance,
    )
}

fn point((x, y): (f32, f32)) -> Point {
    Point {
        x: format!("{x:.1}"),
        y: format!("{y:.1}"),
    }
}

fn polygon(percentiles: [f32; STANDARD_TRAITS]) -> String {
    let mut points = String::with_capacity(12 * STANDARD_TRAITS);
    for (axis, percentile) in percentiles.into_iter().enumerate() {
        let (x, y) = position(axis, percentile);
        // Writing to a `String` cannot fail.
        let _ = write!(points, "{x:.1},{y:.1} ");
    }
    points
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_axis_points_up_and_the_scale_is_linear() {
        assert_eq!(position(0, 100.0), (200.0, 28.0));
        assert_eq!(position(0, 50.0), (200.0, 103.0));
        for axis in 0..STANDARD_TRAITS {
            assert_eq!(position(axis, 0.0), CENTRE);
        }
    }

    #[test]
    fn there_is_one_point_per_trait() {
        let radar = Radar::new([50.0; STANDARD_TRAITS]);
        assert_eq!(radar.shape.split_whitespace().count(), STANDARD_TRAITS);
        assert_eq!(radar.shape, radar.rings[1]);
        assert_eq!(radar.axes[0].value.y, "103.0");
    }
}
