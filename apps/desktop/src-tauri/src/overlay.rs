use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

/// Creates a transparent fullscreen overlay window for drawing the selection box.
pub fn create_overlay(app: &AppHandle) -> tauri::Result<()> {
    let window = WebviewWindowBuilder::new(
        app,
        "overlay",
        WebviewUrl::App("overlay".into()),
    )
    .title("")
    .transparent(true)
    .decorations(false)
    .always_on_top(true)
    .skip_taskbar(true)
    .fullscreen(true)
    .build()?;

    // Let mouse events pass through except where the selection box is
    window.set_ignore_cursor_events(true)?;
    Ok(())
}
