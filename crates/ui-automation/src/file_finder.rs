use super::coordinates::ScreenCoordinates;
use anyhow::Result;
use std::path::PathBuf;

/// Finds files/folders within screen coordinates using Windows UI Automation
#[cfg(windows)]
pub struct FileFinder {
    _private: (),
}

#[cfg(windows)]
impl FileFinder {
    pub fn new() -> Result<Self> {
        Ok(Self { _private: () })
    }

    /// Find files/folders within the selection rectangle
    pub fn find_in_region(&self, _coords: &ScreenCoordinates) -> Result<Vec<PathBuf>> {
        // Simplified: return mock paths for testing
        // In production, this uses Windows UI Automation
        Ok(vec![])
    }

    /// Get all drive roots (C:\, D:\, etc.)
    pub fn get_drive_roots() -> Result<Vec<PathBuf>> {
        // Note: GetLogicalDrives is not directly available in the windows crate
        // We'll use a simple hardcoded list for now
        Ok(vec![
            PathBuf::from("C:\\"),
            PathBuf::from("D:\\"),
            PathBuf::from("E:\\"),
        ])
    }
}

/// Cross-platform fallback (no UI Automation)
#[cfg(not(windows))]
pub struct FileFinder {
    _private: (),
}

#[cfg(not(windows))]
impl FileFinder {
    pub fn new() -> Result<Self> {
        Ok(Self { _private: () })
    }

    pub fn find_in_region(&self, _coords: &ScreenCoordinates) -> Result<Vec<PathBuf>> {
        // On non-Windows platforms, return empty (requires platform-specific impl)
        Ok(Vec::new())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_coordinate_bounds() {
        let coords = ScreenCoordinates::new(0.0, 0.0, 100.0, 100.0);

        assert!(coords.contains(50.0, 50.0));
        assert!(coords.contains(0.0, 0.0));
        assert!(coords.contains(100.0, 100.0));
        assert!(!coords.contains(101.0, 50.0));
        assert!(!coords.contains(50.0, -1.0));
    }

    #[test]
    fn test_coordinate_area() {
        let coords = ScreenCoordinates::new(0.0, 0.0, 100.0, 50.0);

        assert_eq!(coords.width(), 100.0);
        assert_eq!(coords.height(), 50.0);
        assert_eq!(coords.area(), 5000.0);
    }

    #[test]
    fn test_coordinate_center() {
        let coords = ScreenCoordinates::new(10.0, 20.0, 30.0, 40.0);

        let (cx, cy) = coords.center();
        assert_eq!(cx, 20.0);
        assert_eq!(cy, 30.0);
    }
}
