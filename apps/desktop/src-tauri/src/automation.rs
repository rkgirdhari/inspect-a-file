use fi_core::{SelectionEvent, AnalysisRequest, FileType};
use std::path::PathBuf;

/// Integrates screen coordinates with file path resolution
pub struct ScreenToFilesMapper {
    finder: fi_ui_automation::FileFinder,
}

impl ScreenToFilesMapper {
    pub fn new() -> anyhow::Result<Self> {
        let finder = fi_ui_automation::FileFinder::new()?;
        Ok(Self { finder })
    }

    /// Convert selection event to file paths
    pub fn map_selection_to_paths(&self, event: &SelectionEvent) -> anyhow::Result<Vec<PathBuf>> {
        let coords = fi_ui_automation::ScreenCoordinates::new(
            event.start_x,
            event.start_y,
            event.end_x,
            event.end_y,
        );

        // Find files in the selection region
        let paths = self.finder.find_in_region(&coords)?;

        Ok(paths)
    }

    /// Get files that would be selected at given screen coordinates
    pub fn get_files_at_point(&self, x: f64, y: f64) -> anyhow::Result<Vec<PathBuf>> {
        let small_rect = fi_ui_automation::ScreenCoordinates::new(
            x - 10.0,
            y - 10.0,
            x + 10.0,
            y + 10.0,
        );

        let paths = self.finder.find_in_region(&small_rect)?;
        Ok(paths)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mapper_creation() {
        let mapper = ScreenToFilesMapper::new();
        assert!(mapper.is_ok());
    }
}
