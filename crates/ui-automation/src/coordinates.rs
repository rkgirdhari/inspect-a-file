use serde::{Deserialize, Serialize};

/// Screen coordinates from mouse event
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct ScreenCoordinates {
    pub start_x: f64,
    pub start_y: f64,
    pub end_x: f64,
    pub end_y: f64,
}

impl ScreenCoordinates {
    pub fn new(start_x: f64, start_y: f64, end_x: f64, end_y: f64) -> Self {
        Self {
            start_x: start_x.min(end_x),
            start_y: start_y.min(end_y),
            end_x: start_x.max(end_x),
            end_y: start_y.max(end_y),
        }
    }

    pub fn width(&self) -> f64 {
        self.end_x - self.start_x
    }

    pub fn height(&self) -> f64 {
        self.end_y - self.start_y
    }

    pub fn area(&self) -> f64 {
        self.width() * self.height()
    }

    pub fn center(&self) -> (f64, f64) {
        (
            (self.start_x + self.end_x) / 2.0,
            (self.start_y + self.end_y) / 2.0,
        )
    }

    /// Check if a point is inside the selection rectangle
    pub fn contains(&self, x: f64, y: f64) -> bool {
        x >= self.start_x && x <= self.end_x && y >= self.start_y && y <= self.end_y
    }
}
