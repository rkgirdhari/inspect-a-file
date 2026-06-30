use fi_ui_automation::ScreenCoordinates;

#[test]
fn test_coordinates_normal_order() {
    let coords = ScreenCoordinates::new(100.0, 200.0, 300.0, 400.0);
    assert_eq!(coords.start_x, 100.0);
    assert_eq!(coords.start_y, 200.0);
    assert_eq!(coords.end_x, 300.0);
    assert_eq!(coords.end_y, 400.0);
}

#[test]
fn test_coordinates_flipped_order() {
    // Coordinates should be normalized so start < end
    let coords = ScreenCoordinates::new(300.0, 400.0, 100.0, 200.0);
    assert_eq!(coords.start_x, 100.0);
    assert_eq!(coords.start_y, 200.0);
    assert_eq!(coords.end_x, 300.0);
    assert_eq!(coords.end_y, 400.0);
}

#[test]
fn test_coordinates_width_height() {
    let coords = ScreenCoordinates::new(0.0, 0.0, 800.0, 600.0);
    assert_eq!(coords.width(), 800.0);
    assert_eq!(coords.height(), 600.0);
}

#[test]
fn test_coordinates_area() {
    let coords = ScreenCoordinates::new(0.0, 0.0, 100.0, 200.0);
    assert_eq!(coords.area(), 20000.0);
}

#[test]
fn test_coordinates_center() {
    let coords = ScreenCoordinates::new(0.0, 0.0, 100.0, 200.0);
    let (cx, cy) = coords.center();
    assert_eq!(cx, 50.0);
    assert_eq!(cy, 100.0);
}

#[test]
fn test_coordinates_contains_inside() {
    let coords = ScreenCoordinates::new(100.0, 100.0, 300.0, 300.0);
    assert!(coords.contains(150.0, 200.0), "Point inside should be contained");
    assert!(coords.contains(100.0, 100.0), "Corner should be contained (inclusive)");
    assert!(coords.contains(300.0, 300.0), "Far corner should be contained (inclusive)");
}

#[test]
fn test_coordinates_contains_outside() {
    let coords = ScreenCoordinates::new(100.0, 100.0, 300.0, 300.0);
    assert!(!coords.contains(50.0, 200.0), "Point outside left should not be contained");
    assert!(!coords.contains(350.0, 200.0), "Point outside right should not be contained");
    assert!(!coords.contains(200.0, 50.0), "Point above should not be contained");
    assert!(!coords.contains(200.0, 350.0), "Point below should not be contained");
}

#[test]
fn test_coordinates_zero_area() {
    let coords = ScreenCoordinates::new(100.0, 100.0, 100.0, 100.0);
    assert_eq!(coords.width(), 0.0);
    assert_eq!(coords.height(), 0.0);
    assert_eq!(coords.area(), 0.0);
    assert!(coords.contains(100.0, 100.0), "Degenerate point should contain itself");
}
