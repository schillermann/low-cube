use glam::{DVec3, Vec3};
use crate::{
    AtmosphericNozzle, AttitudeGuidance, BellProfile, BlockMedium, BodyMooring, BodyMotion,
    BrickStructure, CardinalTurn, CellCoord, CentrifugalRing, CoastingHull, CoriolisDeflection,
    CraftBlueprint, CraftIdentity, CraftPose, DeckDynamics, GimbalTrimDrive, GridBody,
    InertialForce, MachineKind, MagBootGrip, ModuleSpan, ModuleSpec, NozzleOutput, PilotOrder,
    PropulsionDrive, RawAtom, ScalableBellArray, ScalableKind, ThrustGravity, VacuumNozzle,
    VehicleAssembly, VehicleAxes, VehiclePart, ZeroGravityField,
};

#[test]
fn test_thrust_gravity_pushes_crew_opposite_to_burn() {
    let field = ThrustGravity::new(ZeroGravityField::new(), Vec3::new(0.0, 9.81, 0.0));
    let a = field.acceleration_at(Vec3::ZERO, Vec3::ZERO);
    assert!((a.y + 9.81).abs() < 1e-5);
}

#[test]
fn test_centrifugal_ring_yields_omega_squared_radius() {
    let omega = Vec3::new(0.0, 0.5, 0.0);
    let field = CentrifugalRing::new(ZeroGravityField::new(), omega, Vec3::ZERO);
    let a = field.acceleration_at(Vec3::new(20.0, 0.0, 0.0), Vec3::ZERO);
    assert!((a.x - 0.25 * 20.0).abs() < 1e-4);
}

#[test]
fn test_coriolis_deflects_moving_crew_sideways() {
    let field = CoriolisDeflection::new(ZeroGravityField::new(), Vec3::new(0.0, 1.0, 0.0));
    let a = field.acceleration_at(Vec3::ZERO, Vec3::new(1.0, 0.0, 0.0));
    assert!((a - Vec3::new(0.0, 0.0, 2.0)).length() < 1e-5);
}

#[test]
fn test_deck_dynamics_without_thrust_or_spin_is_weightless() {
    let dynamics = DeckDynamics::new(Vec3::ZERO, Vec3::ZERO, Vec3::ZERO);
    assert!(dynamics.fictitious_acceleration(Vec3::ONE, Vec3::ONE).length() < 1e-6);
}

#[test]
fn test_mag_boots_latch_in_zero_g_and_release_on_kick() {
    let up = Vec3::Y;
    assert!(MagBootGrip::evaluate(true, up, false, 0.0).latched());
    assert!(!MagBootGrip::evaluate(true, up, true, 0.0).latched());
    assert!(!MagBootGrip::evaluate(true, up, false, 96.0).latched());
    assert!(!MagBootGrip::evaluate(false, up, false, 0.0).latched());
}

fn free_body_from_grid(grid: BrickStructure) -> GridBody {
    let pose = CraftPose::parked(Vec3::ZERO, VehicleAxes::new(Vec3::X, Vec3::Z, Vec3::Y), Vec3::Z);
    GridBody::new(
        grid,
        CraftBlueprint::new(CraftIdentity::unassigned(), Vec::new()),
        BodyMotion::stationary(pose),
        BodyMooring::free_flight(),
    )
}

#[test]
fn test_bell_cross_section_scales_max_thrust_quadratically() {
    let nozzle = VacuumNozzle::new();
    let b1 = nozzle.output(BellProfile::new(ModuleSpan::clamped(1, 1, 2), CellCoord::new(0, 0, 0), 0.0));
    let b2 = nozzle.output(BellProfile::new(ModuleSpan::clamped(2, 2, 2), CellCoord::new(0, 0, 0), 0.0));
    let b4 = nozzle.output(BellProfile::new(ModuleSpan::clamped(4, 4, 2), CellCoord::new(0, 0, 0), 0.0));
    assert!((b2.thrust_n() / b1.thrust_n() - 4.0).abs() < 1e-6);
    assert!((b4.thrust_n() / b2.thrust_n() - 4.0).abs() < 1e-6);
}

#[test]
fn test_bell_length_increases_vacuum_isp_and_lowers_mass_flow() {
    let turn = CardinalTurn::from_code(0);
    let mut short_grid = BrickStructure::untouched();
    assert!(short_grid.place_module_at(
        CellCoord::new(0, 0, 0),
        ModuleSpec::scalable(ScalableKind::PropulsionBell, ModuleSpan::clamped(2, 2, 2), turn),
    ));
    let mut long_grid = BrickStructure::untouched();
    assert!(long_grid.place_module_at(
        CellCoord::new(0, 0, 0),
        ModuleSpec::scalable(ScalableKind::PropulsionBell, ModuleSpan::clamped(2, 2, 6), turn),
    ));
    let short_w = ScalableBellArray::new(CoastingHull::new(), &short_grid, VacuumNozzle::new()).wrench(1.0);
    let long_w = ScalableBellArray::new(CoastingHull::new(), &long_grid, VacuumNozzle::new()).wrench(1.0);
    assert!((short_w.force_n().y - long_w.force_n().y).abs() < 1e-6);
    assert!(long_w.effective_isp_s() > short_w.effective_isp_s() + 180.0);
    assert!(long_w.mass_flow_kg_s() < short_w.mass_flow_kg_s());
}

#[test]
fn test_atmospheric_nozzle_decorator_penalizes_overexpanded_deep_space_bell() {
    let compact = BellProfile::new(ModuleSpan::clamped(2, 2, 2), CellCoord::new(0, 0, 0), 0.0);
    let deep_space = BellProfile::new(ModuleSpan::clamped(2, 2, 6), CellCoord::new(0, 0, 0), 0.0);
    let vac = VacuumNozzle::new();
    let sea = AtmosphericNozzle::new(vac, 1.0);
    assert!((sea.output(compact).thrust_n() - vac.output(compact).thrust_n()).abs() < 1e-6);
    assert!(sea.output(deep_space).thrust_n() < vac.output(deep_space).thrust_n() * 0.65);
    assert!(sea.output(deep_space).thrust_n() < sea.output(compact).thrust_n());
    assert!(sea.output(deep_space).isp_s() < vac.output(deep_space).isp_s());
}

#[test]
fn test_off_center_bell_generates_exact_o1_steiner_com_torque_and_angular_accel() {
    let turn = CardinalTurn::from_code(0);
    let mut centered = BrickStructure::untouched();
    assert!(centered.place_module_at(
        CellCoord::new(0, 0, 0),
        ModuleSpec::scalable(ScalableKind::PropulsionBell, ModuleSpan::clamped(2, 2, 2), turn),
    ));
    let c_body = free_body_from_grid(centered);
    let c_wrench = c_body.propulsion_wrench(1.0, 0.0);
    assert!(c_wrench.torque_nm().length() < 1e-6);
    assert!(c_wrench.angular_accel(c_body.steiner_mass()).length() < 1e-6);

    let mut offset = BrickStructure::untouched();
    assert!(offset.place_module_at(
        CellCoord::new(0, 0, 0),
        ModuleSpec::scalable(ScalableKind::PropulsionBell, ModuleSpan::clamped(2, 2, 2), turn),
    ));
    for u in 4..8 {
        offset.insert_atom(u, 0, 0.5, RawAtom::full_cube(BlockMedium::GoldOre));
    }
    let o_body = free_body_from_grid(offset);
    let o_wrench = o_body.propulsion_wrench(1.0, 0.0);
    let bell_center = BellProfile::new(ModuleSpan::clamped(2, 2, 2), CellCoord::new(0, 0, 0), 0.0).metric_center();
    let expected_lever = bell_center - o_body.steiner_mass().center_of_mass();
    let expected_torque = expected_lever.cross(DVec3::new(0.0, o_wrench.force_n().y, 0.0));
    assert!((o_wrench.torque_nm() - expected_torque).length() < 1e-5);
    assert!(o_wrench.angular_accel(o_body.steiner_mass()).length() > 0.5);
}

#[test]
fn test_compact_crane_rocket_escapes_earth_while_heavy_capital_ship_requires_orbit() {
    let turn = CardinalTurn::from_code(0);
    let mut crane_rocket = BrickStructure::untouched();
    assert!(crane_rocket.place_module_at(
        CellCoord::new(0, 0, 0),
        ModuleSpec::scalable(ScalableKind::PropulsionBell, ModuleSpan::clamped(2, 2, 2), turn),
    ));
    assert!(crane_rocket.place_module_at(
        CellCoord::new(0, 0, 2),
        ModuleSpec::scalable(ScalableKind::PropellantTank, ModuleSpan::clamped(2, 2, 3), turn),
    ));
    assert!(crane_rocket.place_module_at(
        CellCoord::new(0, 0, 5),
        ModuleSpec::machine(MachineKind::PilotSeat, turn),
    ));
    assert!(crane_rocket.place_module_at(
        CellCoord::new(0, 0, 8),
        ModuleSpec::machine(MachineKind::PhosphorConsole, turn),
    ));
    let rocket_body = free_body_from_grid(crane_rocket);
    let rocket_w = rocket_body.propulsion_wrench(1.0, 1.0);
    assert!(rocket_w.earth_escape_capable(rocket_body.steiner_mass()));
    assert!(rocket_w.thrust_to_weight(rocket_body.steiner_mass(), 9.81) > 1.5);

    let mut capital = BrickStructure::untouched();
    assert!(capital.place_module_at(
        CellCoord::new(0, 0, 0),
        ModuleSpec::scalable(ScalableKind::PropulsionBell, ModuleSpan::clamped(2, 2, 2), turn),
    ));
    assert!(capital.place_module_at(
        CellCoord::new(0, 0, 2),
        ModuleSpec::scalable(ScalableKind::PropellantTank, ModuleSpan::clamped(4, 4, 6), turn),
    ));
    assert!(capital.place_module_at(
        CellCoord::new(0, 0, 8),
        ModuleSpec::machine(MachineKind::ArcFurnace, turn),
    ));
    assert!(capital.place_module_at(
        CellCoord::new(2, 0, 8),
        ModuleSpec::machine(MachineKind::ElectrolysisPlant, turn),
    ));
    assert!(capital.place_module_at(
        CellCoord::new(0, 2, 8),
        ModuleSpec::machine(MachineKind::AirlockChamber, turn),
    ));
    let cap_body = free_body_from_grid(capital);
    let cap_w = cap_body.propulsion_wrench(1.0, 1.0);
    assert!(!cap_w.earth_escape_capable(cap_body.steiner_mass()));
    assert!(cap_w.thrust_to_weight(cap_body.steiner_mass(), 9.81) < 0.85);
}

#[test]
fn test_gimbal_trim_decorator_absorbs_small_offset_but_yields_to_extreme_lever() {
    let turn = CardinalTurn::from_code(0);
    let mut grid = BrickStructure::untouched();
    assert!(grid.place_module_at(
        CellCoord::new(0, 0, 0),
        ModuleSpec::scalable(ScalableKind::PropulsionBell, ModuleSpan::clamped(2, 2, 2), turn),
    ));
    grid.insert_atom(4, 0, 0.5, RawAtom::full_cube(BlockMedium::TitaniumHull));
    let raw = ScalableBellArray::new(CoastingHull::new(), &grid, VacuumNozzle::new());
    let raw_mag = raw.wrench(1.0).torque_nm().length();
    assert!(raw_mag > 1_000.0);
    let absorbed = GimbalTrimDrive::new(raw, raw_mag + 500.0).wrench(1.0);
    assert!(absorbed.torque_nm().length() < 1e-6);
    let partial = GimbalTrimDrive::new(
        ScalableBellArray::new(CoastingHull::new(), &grid, VacuumNozzle::new()),
        raw_mag * 0.25,
    )
    .wrench(1.0);
    assert!((partial.torque_nm().length() - raw_mag * 0.75).abs() < 1e-3);
}

#[test]
fn test_scalable_bell_stage_fires_in_vehicle_assembly_impulse_chain() {
    let axes = VehicleAxes::new(Vec3::X, Vec3::Z, Vec3::Y);
    let mut parts = vec![
        VehiclePart::new((0, 0), 1.0, RawAtom::full_cube(BlockMedium::CabinSeat)),
        VehiclePart::new((0, 1), 1.0, RawAtom::full_cube(BlockMedium::FlightConsole)),
    ];
    for w in 0..2 {
        for v in 0..2 {
            for u in 0..2 {
                parts.push(VehiclePart::new(
                    (u, v),
                    (w as f32) * 0.5,
                    RawAtom::full_cube(BlockMedium::PropulsionBell),
                ));
            }
        }
    }
    let ship = VehicleAssembly::new(Vec3::ZERO, axes, Vec3::Z, parts);
    let full = PilotOrder::from_channels(Vec3::Y, Vec3::ZERO, Vec3::ZERO, AttitudeGuidance::Engaged);
    let dv = ship.sample_impulse(&full).velocity_delta(1.0);
    assert!(dv.y > 12.0, "expected scalable 2x2x2 bell to lift off Earth, got dv.y={}", dv.y);

    let mut offset_parts = vec![
        VehiclePart::new((0, 0), 0.5, RawAtom::full_cube(BlockMedium::CabinSeat)),
        VehiclePart::new((0, 1), 0.5, RawAtom::full_cube(BlockMedium::FlightConsole)),
        VehiclePart::new((6, 0), 0.0, RawAtom::full_cube(BlockMedium::PropulsionBell)),
        VehiclePart::new((7, 0), 0.0, RawAtom::full_cube(BlockMedium::PropulsionBell)),
    ];
    offset_parts.push(VehiclePart::new((6, 1), 0.0, RawAtom::full_cube(BlockMedium::PropulsionBell)));
    offset_parts.push(VehiclePart::new((7, 1), 0.0, RawAtom::full_cube(BlockMedium::PropulsionBell)));
    let off_ship = VehicleAssembly::new(Vec3::ZERO, axes, Vec3::Z, offset_parts);
    let manual = PilotOrder::from_channels(Vec3::Y, Vec3::ZERO, Vec3::ZERO, AttitudeGuidance::Manual);
    let (omega, _) = off_ship.sample_impulse(&manual).integrate_attitude(Vec3::ZERO, AttitudeGuidance::Manual, 0.25);
    assert!(omega.length() > 0.1, "expected off-center scalable bell to spin craft, got omega={:?}", omega);
}

#[test]
fn test_grid_body_step_propelled_accelerates_and_spins_from_off_center_bell() {
    let turn = CardinalTurn::from_code(0);
    let mut grid = BrickStructure::untouched();
    assert!(grid.place_module_at(
        CellCoord::new(0, 0, 0),
        ModuleSpec::scalable(ScalableKind::PropulsionBell, ModuleSpan::clamped(2, 2, 2), turn),
    ));
    grid.insert_atom(4, 0, 0.5, RawAtom::full_cube(BlockMedium::GoldOre));
    let mut body = free_body_from_grid(grid);
    body.step_propelled(1.0, 0.0, 0.1, Vec3::ZERO);
    assert!(body.motion().linear_vel().y > 5.0);
    assert!(body.motion().angular_vel().length() > 0.1);
}
