use anyhow::Result;

/// Reads screen information for hit testing
pub struct ScreenReader;

impl ScreenReader {
    pub fn new() -> Result<Self> {
        Ok(Self)
    }

    /// Get screen dimensions
    #[cfg(windows)]
    pub fn get_screen_bounds() -> Result<ScreenDimensions> {
        use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN};

        let width = unsafe { GetSystemMetrics(SM_CXSCREEN) };
        let height = unsafe { GetSystemMetrics(SM_CYSCREEN) };

        Ok(ScreenDimensions {
            width: width as f64,
            height: height as f64,
        })
    }

    #[cfg(not(windows))]
    pub fn get_screen_bounds() -> Result<ScreenDimensions> {
        // Fallback for non-Windows
        Ok(ScreenDimensions {
            width: 1920.0,
            height: 1080.0,
        })
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ScreenDimensions {
    pub width: f64,
    pub height: f64,
}
