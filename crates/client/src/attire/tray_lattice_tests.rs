use glam::Vec3;
use super::limb::LimbFrame;
use super::tray_lattice::TrayLattice;

fn origin(frame: &LimbFrame) -> Vec3 {
    frame.point(0.0, 0.0, 0.0)
}

#[test]
fn test_landscape_lattice_holds_fifteen_slots() {
    assert_eq!(TrayLattice::landscape().capacity(), 15);
}

#[test]
fn test_landscape_lattice_wraps_down_over_three_rows() {
    let lattice = TrayLattice::landscape();
    assert_eq!(lattice.stepped(2, 0, 1), 7);
    assert_eq!(lattice.stepped(12, 0, 1), 2);
}

#[test]
fn test_landscape_lattice_wraps_up_to_bottom_row() {
    assert_eq!(TrayLattice::landscape().stepped(3, 0, -1), 13);
}

#[test]
fn test_landscape_lattice_wraps_sideways_across_all_slots() {
    let lattice = TrayLattice::landscape();
    assert_eq!(lattice.stepped(14, 1, 0), 0);
    assert_eq!(lattice.stepped(0, -1, 0), 14);
}

#[test]
fn test_landscape_lattice_clamps_stale_cursor() {
    assert_eq!(TrayLattice::landscape().stepped(99, 0, 0), 14);
}

#[test]
fn test_landscape_lattice_is_wider_than_tall() {
    let (lattice, tablet) = (TrayLattice::landscape(), LimbFrame::new(Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::Z));
    let width = origin(&lattice.slot_on(&tablet, 4, 0.0)).x - origin(&lattice.slot_on(&tablet, 0, 0.0)).x;
    let height = origin(&lattice.slot_on(&tablet, 0, 0.0)).y - origin(&lattice.slot_on(&tablet, 10, 0.0)).y;
    assert!(width > height * 1.5);
}

#[test]
fn test_landscape_lattice_centres_middle_column() {
    let (lattice, tablet) = (TrayLattice::landscape(), LimbFrame::new(Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::Z));
    assert!(origin(&lattice.slot_on(&tablet, 2, 0.0)).x.abs() < 1e-6);
}
