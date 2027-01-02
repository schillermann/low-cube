# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html)
and [Conventional Commits](https://www.conventionalcommits.org/).

## [Unreleased]

## [0.247.0] - 2027-01-02

### Added
- Added sculpted low-poly `OrbitalEarthShell` (`24×24` primary / `10×10` flank 3D biome relief) in `world::celestial::heliosphere::orbital_earth` with real night-side surface light projection (`CabinLight`, `LaserBeacon`, `ArcFurnace`) and orbital voxel/flora/surface-craft handoff (`voxel_handoff`).
- Added column-indexed `HullGrid` spatial & `WallDisplay` accelerator in `CraftBlueprint` / `HullDigest`, accelerating `local_solid`, `local_floor_y`, `open_hatch_approach`, `probe_with_dynamics`, `HullCapsule::resolve_blueprint`, `PosedHull::medium_at_world`, `touches_world_floor`, and `BlueprintSigns::collect_boards`.
- Added stateless background threads `RadianceLoom` (`engine::radiance_volume::worker`) for non-blocking `32³` radiance BFS with vacuum fast-path and `HullFoundry` / `HullMeshDeck` (`client::session::display::hull_worker`) for async large-station hull remeshing.
- Added CLI-gated `--profile` frame telemetry recorder (`FrameProbe` in `client::session::display::frame_probe`) writing per-second FPS and spike summaries to `reports/frame_profile.log` (documented in `docs/DEVELOPMENT.md`).
- Added 1-block (`<= 0.55 m`) Mag-Boots auto-step-up across `HullCabinWalls::step_up_ledge` and `EvaHullGuard::step_mag_clear` plus authentic *The Expanse* Mag-Boots locking (pressing `Space` while Mag-Boots are locked stays anchored until disarmed with `KeyB`).
- Added 1:1 flyable `SmtcHeavyCapsuleBlueprint` (Variant D commercial compact capsule with twin side pods) and `ShardSkeletalBlueprint` (Variant C Belter skeletal strap-on rocket) to `crates/shipyard`.
- Added 3D turntable faction showcase (`FactionShowcase`, `CraftMiniature` in `client::menu::worlds::faction_stage`) on the `CREATE WORLD` Nostromo tablet displaying each faction's real 1:1 `shipyard` spacecraft, and moved extra world settings (`WORLD NAME`, `WORLD SIZE`, `WORLD SEED`) behind a collapsible `WORLD OPTIONS` toggle (`WorldDraft`, `WorldLayout`, `CreateWorldNostromo`).

## [0.246.0] - 2027-01-02

### Added
- Added four immutable starting factions (`FactionOrigin`: `UTN` United Terran Nations, `MIR` Martian Independent Republic, `SMTC` Schiller Minerals & Transit Corp, and `SHARD`) selectable once during world creation (`CreateWorldNostromo`, `WorldDraft`, `WorldSpec`) and persisted in `world.toml`.
- Added faction homeworld spawn outposts (`FactionOutpost`, `StationSpawn`, `CelestialSystem::heliosphere_for_faction`): pressurized Mars habitat dome (`MirHabitatDomeBlueprint`), Ceres asteroid station (`ShardAsteroidStationBlueprint`), and Mars-Jupiter deep-space transit station (`SmtcTransitStationBlueprint`) with airlocks, `ArcFurnace`, `AssemblyBench`, `CargoPod`, consoles, and propellant tanks.
- Added first-join multiplayer/co-op faction selection on the `JOIN HOST` terminal (`PortalDraft`, `PortalNostromo`, `PortalDial::begin_for_faction`, `FactionPassport`, `KnockFrame`) with authoritative server-side faction locking in `CohortDirectory::admit_knock` and remote outpost mounting in `RemotePlanet::from_cosmos_link`.
- Added welding torch concept art (`welding_torches_variants.jpg`) and integration tests (`faction_spawn_tests`).

## [0.245.0] - 2027-01-01

### Added
- Added two dedicated EVA spacewalk airlock vestibules (`EVA AIRLOCK 01` at the bow in `StationSpine` and `EVA AIRLOCK 02` at the aft hydroponics deck in `AftDepot`) with inner/outer `UnnHatch` doors, `AirlockChamber` walls, exterior `BoardingLadder` grab rails, and status beacons to `UnnOrbitalStationBlueprint`.
- Added stateless `HatchAnchor` projector for resolving side cabin hatch anchors without split inherent `impl` blocks.

### Fixed
- Skipped `BodyMooring::OrbitalAnchor` stations in `OrbitalFleetWorld::constrain_to_surface`, added a `72 m` distance guard in `GridFleet::sample_deck_at`, and made `BoardingGateSurvey::nearest_vacant` zero-allocation while filtering strictly to the 10 cantilevered boarding bridges (`|oy| >= BRIDGE_TIP_Z`).
- Ignored `UnnOrbitalStationBlueprint::identity()` in `tes_world_tests::FootprintProbe` surface crane tower overlap checks.

## [0.244.0] - 2027-01-01

### Added
- Added `UnnOrbitalStationBlueprint` (`UNN LEO-01 ORBITAL STATION`) in `world::celestial::unn_station` with a central pressurized spine (`StationSpine`), 10 cantilevered boarding bridges (`BoardingBridges`), aft resupply depot (`AftDepot`), and deterministic orbital anchor identity (`UNN_LEO_STATION_CODE`).
- Added orbital boarding-gate discovery and docking (`BoardingGate`, `BoardingGateSurvey`, `CraftMooring::GateDocked`, `CockpitMounts`) across `world`, `sanctuary` (`HostedPlanet`, `RemotePlanet`, `SimKernel`), and `client` flight/HUD (`CraneDockHud`, `AvionicsPanel`) with integration tests (`boarding_bridge_tests`, `avionics_panel_tests`).

## [0.243.0] - 2027-01-01

### Changed
- Redesigned `EarthCapsuleBlueprint` (`EARTH STARTER`) into a compact 12-layer (~6.0 m) Expanse-style UNN starter rocket (`StarterDriveBay`, `StarterCabin`, `StarterArmoredNose`) with matte `Charcoal` thermal skirt and blunt armored nose cap, `CeramicWhite` pressurized hull, `AlloySlate` structural chamfers, `HullBlue` UNN identification band, and `UnnHatch`, and updated `worlds/tes_world` to mount the redesigned starter rocket.

### Fixed
- Preserved blueprint `SurfaceCoat` livery during automated shipyard crane layer-by-layer welding (`ShipyardCraneOps::weld_next_layer` transitions `Frame -> Intact` without stripping coat to `SurfaceCoat::Bare`, while manual `WeldTorch` battle-damage repair via `RawAtom::welded` retains bare patch metal).

## [0.242.1] - 2027-01-01

### Added
- Added `HeldRelic::right_hand_weapon` contract routing future handheld weapons alongside tools and placeable blocks/machines into the right hand (`fits_hand`, `handheld_tool`, `BeltItemConfirm`).

### Changed
- Restricted `AirlockAvatar` door/hatch actuation strictly to right-click with a free right hand (`EmptyPalm`), preventing occupied right hands or left-hand clicks from toggling airlocks.

### Fixed
- Automatically stow the Expanse `HandTerminal` from the right hand after placing a structural/machine `Frame` when only one unit is in the satchel (e.g. a single crafted `ArcFurnace`), preserving feedstock until `WeldTorch` completes welding.

## [0.242.0] - 2027-01-01

### Added
- Added `UnnOrbitalPodBlueprint` (`UNN ORBITAL POD`), an ultra-compact 9-layer (~4.5 m) Earth-native `AlloyHull` UNN orbital shuttle with a direct `CarbonSilicate` cabin floor, dual corner RCS rings, `UnnHatch` cockpit, and blunt station-docking collar with forward nose camera, registered in `BundledBlueprints` and deployed on a 5th crane tower near spawn in `tes_world`.
- Added the Expanse glass `HandTerminal` palm mesh for blueprint and machine placement in the active EVA hand.

### Changed
- Routed placeable blocks and machines into the right work hand (`equip_placeable_block`, `fabricate_into_satchel`) while reserving the left hand for offhand defense gear.

## [0.241.1] - 2026-12-31

### Added
- Added `scripts/test-changed.sh` with automatic `cargo-nextest` failure-only detection (falling back to `cargo test -q`), git-based changed/untracked file detection, transitive workspace reverse-dependency resolution via `cargo metadata --no-deps`, global config fallback (`Cargo.toml`, `Cargo.lock`, `.cargo/config.toml`, `rust-toolchain.toml`), `--all`/`--dry-run` modes, and 1-line skip on non-Rust changes.

### Changed
- Documented the compact iterative (`./scripts/test-changed.sh`) and pre-completion (`./scripts/test-changed.sh --all`, `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`) test workflow in `AGENTS.md`.

## [0.241.0] - 2026-12-30

### Added
- Replaced the mobile `HoloSlate` `DRIVE` tab with a central read-only `SHOPS` workshop blueprint index (`SlateCategory::WorkshopIndex`, `FabricationStation`, `FabricationOrder`) listing `ArcFurnace`, `AssemblyBench`, and `SuitFoundry` recipes with station tags (`[F]`/`[B]`/`[S]`), requirement badges (`REQ: ARC FURNACE` / `REQ: ASSEMBLY BENCH` / `REQ: SUIT FOUNDRY`), and 8-row scrolling via `SlateFocus`.
- Added `WeldTorch` directly to the handheld `HoloSlate` `EVA` tab so players can fabricate their core Expanse welding tool in the field for physical `Frame` assembly.
- Reorganized `AssemblyBench` Machine Shop into 4 balanced divisions (`DRIVES`, `AIRLOCKS`, `AVIONICS`, `TOOLS`) and moved all propulsion drives (`AircraftEngine`, `PropulsionBell`, `PropellantTank`, `ThermalFin`) out of pocket crafting into `DRIVES_SHOP`.
- Added implementation roadmap and checklist in `EXPANSE_FABRICATION_PLAN.md`.

### Changed
- Refactored `BlueprintEntry`, `ShopRecipe`, `ShopSelection`, and `ShopRect` for strict Tell-Don't-Ask encapsulation (removing raw getters, boolean-flag constructors, circular imports, and `-er` test helpers).

## [0.240.0] - 2026-12-30

### Added
- Upgraded multi-block placement previews in `SiteCanvas::emit_alignment_only` to an austere Expanse 12-edge amber/red construction-laser wireframe cage with a ground perimeter and `FRONT` directional chevron.
- Added EVA helmet-visor telemetry (`FrameVisorCue`) in `WeldDeck` displaying unwelded frame instructions and live welding progress (`WELDING <STATION> // xx%`) with an amber progress bar.
- Mounted a physical glowing amber construction status LED onto unwelded `SpanFrameMesh` machine skeletons.

### Fixed
- Replaced the floating, viewer-rotating `StationConsoleStage` billboard (and its inverted backface normal) with a fixed front-bulkhead console (`StationFrontMount`) mounted flush on finished `ArcFurnace`, `ChromaSynth`, and `AssemblyBench` housings.
- Filtered unwelded `HullIntegrity::Frame` modules out of `MediumSiteScan::collect` and centered reported sites on the true multi-cell footprint so unwelded skeletons never display active station consoles.
- Cleared obsolete `server.toml` starter inventory override so fresh worlds fall back to `EvaKitSatchel` with `WeldTorch` included.

## [0.239.0] - 2026-12-30

### Added
- Automatically switch cockpit optics to the downward belly landing camera (`OpticMount::RocketBelly`) via `HelmOptics::select_mount` when engaging rocket `RetroFlip` (`KeyR` or cockpit `WheelClick`).
- Added `RetroFlipOutcome` (`Engaged`, `Cancelled`, `Rejected`) and guarded `HelmTrim::toggle_retro` with `engine_live()` so cancelling a flip, standing on the pad, or coasting with engines offline leaves the active camera unchanged.

## [0.238.0] - 2026-12-30

### Added
- Added craftable Expanse `WeldTorch` upgrade modules: UNN `ArcCapacitor` Mk.II (code `70`, recipe `58`, `1.6x` assembly speed & `1.35x` cooling) and MCRN `PlasmaManifold` Mk.III (code `71`, recipe `59`, `2.5x` assembly speed & `1.8x` cooling) in `RelicCatalog`, `RecipeLedger`, `HeldRelic`, `TorchGrade`, and `AssemblyBench::TOOLS_SHOP`, with backward-compatible sparse `SatchelManifest` sync and 3D module sculptures.
- Added zero-traffic local `ToolThermal` heat management (`crates/client/src/tool_belt/thermal.rs`) with grade-scaled cooling and `FeedstockNotice::Overheated` visor alerts in `WeldDeck`.
- Added root-level implementation roadmap and checklist in `EXPANSE_TOOL_PLAN.md`.

### Changed
- Restricted `BlockMedium::hand_placed()` to raw materials (`TurfEarth`, `Sand`, `QuarriedStone`, `RawTimber`, `CrustRock`) so refined `PlanedPlanks` place an open `Frame` first and are fastened mechanically by `WeldTorch` (`BlockMedium::timber_framed()`).

## [0.237.1] - 2026-12-30

### Fixed
- Positioned the crane operator `ControlDesk::terminal_screen` completely in front of the monitor housing prism (`DESK_FWD.1 - 0.096` to `DESK_FWD.1 - 0.094`, below the top accent strip) so all three joystick telemetry columns (`HOIST`, `REACH`, `SLEW`) are no longer occluded by the housing.
- Derived `hoist_on_right` geometrically from `lat_axis.dot(right_axis) > 0.0` so the three joystick columns align vertically over their physical sticks on every planet face, with unit test coverage (`terminal_screen_sits_in_front_of_housing_and_aligns_columns_over_sticks`).

## [0.237.0] - 2026-12-30

### Added
- Rebuilt the cantilever crane pedestal into three distinct layers: a stationary grid-aligned `5 × 5` (`2.5 m × 2.5 m`) steel base plate with lower slewing-axis bearing (`LaunchPlinth`), a recessed octagonal slewing ring (`RigFrame::emit_octagonal_drum`), and a rotating walkable turntable floor deck (`TurntableDeck`) turning with the tower, desk, ladder, and boom.
- Added smooth avatar carry on actively slewing cranes via `TurntableSpin::carry`, `CraneDockQueryOrder::TurntableSpin`, and `AvatarSight::swivel_around` so operators standing on the rotating crane floor or boom rotate seamlessly in position and view direction (`slewing_crane_turntable_rotates_standing_avatar_with_tower`).
- Added `5 × 5` flat unobstructed crane pad validation (`CraneFootprint::clear_at`) and dynamic 3D grass-blade suppression under parked vehicles (`SurfaceFleetView::covers_ground_at`, `ReliefElevation::suppresses_meadow_blades_at`) without scarring soil beneath vehicles.

### Changed
- Promoted `covers_ground_at` into the `MoldedStructure` contract (`GridBody`, `SanctuaryStructure`, `RigRegistry`, `RiggedStructure`) so stationary multi-cell structures automatically suppress meadow grass across their footprint (`test_crane_base_plate_suppresses_grass_across_plinth_footprint`).

## [0.236.1] - 2026-12-30

### Fixed
- Prevented empty cantilever cranes from constructing a new spacecraft blueprint over columns already occupied by an undocked parked rocket or neighboring crane/vessel (`BlueprintHoist::mount_into`, `CraftCluster::overlaps_columns`, `FlangeRelease::mount_blueprint`, `BlueprintCommission`), preserving crane arm state on rejection and adding regression coverage (`crane_rejects_blueprint_while_undocked_rocket_occupies_pad`).
- Split `tes_world_spawns_with_unn_rockets_on_separate_towers_when_present` into `crates/client/src/blueprint/tes_world_tests.rs` with `FootprintProbe` verification for zero stale parked fleet duplicates and non-overlapping rocket footprints.

## [0.236.0] - 2026-12-30

### Changed
- Opened all four sides of the cantilever crane tower (`HollowTower`) and both sides of the walkable boarding boom (`WalkableBoom`) with continuous X-braced diagonal struts and corner knee braces via composable `WallPlane`, `LatticeStack`, and `PortalKnees` parts (`crates/world/src/relief/cantilever_rig/mesh/lattice.rs`), removing all solid tower and boom side wall panels.
- Widened the rear ground-level crane entrance in `RigWalkway::in_rear_door` to the full clear span between corner posts (`TOWER_INNER`) and added geometric open-side strut coverage (`crane_tower_and_boom_are_open_on_all_sides_with_diagonal_struts`).

## [0.235.0] - 2026-12-30

### Added
- Replaced the solid cantilever crane mast and boom with a walkable hollow gantry tower (`HollowTower`), climbable interior ladder (`InteriorLadder` exposed as `BlockMedium::BoardingLadder`), upper landing deck with ladder well, and walkable hollow boarding boom (`WalkableBoom`) with a full-door docking shroud (`DockingFlange`) encompassing the entire `1.50 m × 2.45 m` spacecraft door (`RigWalkway`).
- Relocated the crane operator `ControlDesk` inside the ground-floor tower chamber facing `+fwd` (toward the crane arm and rocket, rotating with slew) under an open observation bay, and added end-to-end avatar walk/climb/boarding coverage (`hollow_crane_walks_inside_climbs_interior_ladder_and_walks_boom_to_rocket_door`).

### Changed
- Reverted the `+1` block airlock door height extension (`CockpitHatchMesh`, `HatchAperture`, `faction.rs`) back to `1.50 m × 2.45 m` and reverted the `+1` block hull height extension across all 4 built-in shipyard blueprints (`McrnDartBlueprint`, `UnnVanguardBlueprint`, `UnnAscentPodBlueprint`, `EarthCapsuleBlueprint`) and their `worlds/tes_world/chronicle.wal` instances.
- Docked the crane boom directly onto the rocket doorway threshold (`DockProbe`) so players walk straight from the hollow crane arm through the rocket door.

## [0.234.0] - 2026-12-30

### Added
- Extended the airlock door frame (`CockpitHatchMesh`, `HatchAperture`, `DockingCollar`, `FactionLintel`) by `+1` block height above the door (`2.50 m` door leaf reaching directly to the `0.45 m` structural docking lintel, total `2.95 m`) with a centered 1-block (`0.50 m × 0.50 m`) crane/bridge docking collar.
- Added 4 craftable *The Expanse* faction airlock door types sharing `BlockMedium::boarding_access()`: **MCRN Hatch** (`CockpitHatch`, octagonal mag-clamp collar), **UNN Hatch** (`UnnHatch`, ceramic-white dual-jaw umbilical port), **Belter Hatch** (`BelterHatch`, Tycho hard-point bayonet with hazard stripes), and **Commercial Hatch** (`CommercialHatch`, heavy arrestor plate & forged catch hooks), complete with `AssemblyBench` recipes, `HeldRelic` entries, and dossiers.
- Enforced crane arm docking exclusively at the door-lintel docking collar (`DockProbe`, `BlueprintHoist::mount_into`, `CraftBlueprint::crane_dockable`, `CraneDockQuery`, `VehiclePilot::crane_dock_status`), auto-aligning the airlock collar toward the crane mast and raising `MAX_HOIST_STEPS` to `20`.

### Changed
- Extended all 4 built-in spacecraft blueprints (`McrnDartBlueprint`, `UnnVanguardBlueprint`, `UnnAscentPodBlueprint`, `EarthCapsuleBlueprint`) by `+1` block height above their doorway, equipped them with faction-matched doors (`CockpitHatch`, `UnnHatch`, `CommercialHatch`), and synced all 4 crane-mounted copies in `worlds/tes_world/chronicle.wal` while pruning stale parked fleet entries.

### Fixed
- Eliminated `±0.25 m` world-grid quantization drift on off-grid parked rockets (`SettledCell::of_world`, `FleetSurfaceOps`, `DomainAlteration`, `aimed_cell`) so door opener panels, hull coating, welding, and damage project exact continuous 3D hit points directly into `CraftPose`, covered by `off_grid_parked_rocket_door_opener_toggles_cleanly`.

## [0.233.1] - 2026-12-30

### Fixed
- Required cantilever cranes to point their boom toward a parked rocket (`±45°` sector, resting/not slewing) before docking via the crane desk Mag-Lock button or Rocket-Cam `[K]` shortcut, encapsulating mast position and dock-envelope checks directly on `RigArm` (`mast_world`, `dock_distance`) and removing automatic boom snapping (`FlangeHoist::mount_blueprint_clamped`, `CraneDockQuery::nearest_parked`, `CraneClampDock`, `ShipyardCraneOps`).
- Parked an `McrnDartBlueprint` Mars rocket at `(-6.75, 65.00, -6.25)` (`5.5 m` off-axis from the empty crane) in `worlds/tes_world/chronicle.wal` for direct alignment & docking testing, covered by `crane_must_point_toward_rocket_before_docking`.

## [0.233.0] - 2026-12-29

### Changed
- Replaced the sci-fi Multi-Tool (`RigWrench`, `ToolMode::Construct`, `MULTI-TOOL HOLO PRINT`, `ToolHologram`, `MultiToolAvatar`) with grounded *The Expanse* standalone industrial belt tools in `crates/client/src/tool_belt/` (`ToolBeltAvatar`, `CoreDrill`, `CoatGun`, `WeldTorch`) and `DrillBit` (`RegolithBit`, `CarbideBore`, `PlasmaCutter`), removing all legacy token and config-key aliases (`ControlAction::BeltTool` / `belt_tool`, `ControlAction::BitCycle` / `bit_cycle`).
- Added standalone `CoatGunChassis` (`crates/client/src/attire/relic/tools/coat_gun.rs`) with `CoatSprayProjection`, industrial amber `CoreDrill` target brackets with spark debris (`ExtractionParticles`), and `DRILL BIT` visor HUD readout (`crates/client/src/menu/suit_status/`).
- Focused the Glass Slate (`crates/client/src/holo_slate/`) into a pure Hand Terminal that fabricates items directly into the satchel and equips placeable blocks/machines into a free left hand for physical placement and `WeldTorch` frame assembly.
- Implemented deadlock-free 3-tier *The Expanse* mining & refining progression: `SatchelManifest::starter_kit()` equips `CoreDrill` + `WeldTorch` on the belt, `RegolithBit` mines soil, timber, `QuarriedStone`, `CopperOre`, and `IronOre`, `CarbideBore` doubles speed on stone/ore and cuts `CrustRock`/`AlloyHull`, and `PlasmaCutter` slices `GoldOre` and `TitaniumHull`.
- Encapsulated `ToolActionImpulse` (`DrillImpulse`) and `BeltTriggers` (`ActiveBeltTriggers`) into `<= 3`-layer Pure-OOP domain envelopes with `BitNotice` naming.

## [0.232.1] - 2026-12-28

### Fixed
- Removed legacy free vehicle-part handouts on `CantileverRig` / `CantileverCrane` pickup from both server `SatchelManifest::credit_medium` (`crates/world/src/survivor/mod.rs`) and client `SatchelIntake::excavated_block` (`crates/client/src/attire/pouch/intake.rs`), enforcing strict resource accounting without exception.
- Fixed `CraftCluster` sector snapshot round-tripping via `ClusterSnapshot` (`crates/world/src/relief/craft_cluster/snapshot.rs`) and `ModuleSpec::chronicle_stamp` (`crates/voxel_prism/src/brick/module_spec.rs`) so crane-mounted multi-cell `ModuleAnchor` components preserve exact cell counts and `CraftIdentity` across WAL save/reload.
- Fixed multiplayer guest crane undocking in `WardedPlanet::enact_crane_mooring` (`crates/sanctuary/src/warded_planet.rs`) to register the undocked blueprint and claim the guest's helm on `CraneDockOrder::UndockAtMast`, restoring DeepSpace multi-crew visibility and `FusionDriveStar` sky signals.
- Fixed reloading a session saved inside a crane-clamped spacecraft helm (`VehiclePilot::helmed_identity`, `ShipyardCraneOps::board_clamped_by_id`, `ChronicledPlanet::board_craft_by_id`, `FleetReplay::claim_vehicle_helm`) so pilots resume directly inside the cockpit and Nose Cam without detaching or duplicating the craft.
- Refactored `TerracedRelief` crane dock dispatch (`crates/world/src/relief/crane_dock.rs`) and `ShipyardCraneOps` (`crates/world/src/relief/cantilever_rig/registry/shipyard_ops.rs`) into cohesive collaborator structs without split inherent `impl` blocks.
- Updated stale unit tests (`fleet_wal_persistence`, `multi_crew`, `sky_signals`, `passport_identity`, `survivor_persistence`, `landing_tests`, `expanse_hull_tests`, `hard_scifi_sandbox_tests`, `hand_policy_tests`, `physics_tests`, `stage_cues_tests`) for crane clamping, Expanse smelting recipes, and current MCRN Dart hatch coordinates.

## [0.232.0] - 2026-12-28

### Added
- Added interactive `ArcFurnaceOverlay` (`crates/client/src/menu/arc_furnace/`) with live atmospheric vs. vacuum chamber telemetry (`1.00 ATM` locks `#103 TitaniumBillet`, `0.00 ATM` unlocks space titanium), crucible arc glow (`CrucibleArcPulse`), and smelting acoustics (`ArcSmeltBurst` in `crates/acoustics/src/arc_smelt.rs`).
- Added backward-compatible 2-bit `HullIntegrity` (`Intact`, `Frame`, `Damaged`) packed into bits `6..=7` of `RawAtom::stamp()[1]` and `ModuleSpec::wire_bytes()[4]` (`crates/voxel_prism/src/integrity.rs`), `HullFrameMesh` / `SpanFrameMesh` / `DamagedHullTarget` open girder & scorched hull geometry (`crates/world/src/block/hull_frame.rs`), and WAL/P2P replication via `WorldFact::FrameWelded` (tag `23`) & `WorldFact::HullDamaged` (tag `24`) with cheat-proof `WardedPlanet` accounting.
- Added standalone *The Expanse* handheld electric arc welder (`HeldRelic::WeldTorch`, `WeldTorchChassis` in `crates/client/src/attire/relic/tools/weld_torch.rs`, `WeldDeck` in `crates/client/src/multi_tool/weld_action.rs`) with two-hand building flow (natural blocks held physically in palm with austere amber alignment lines and 1-click mechanical placement; structural & `2×2×3` machine blocks placed as reversible `Frame` skeletons and welded with hot orange-white arc seams, Fail-Fast feedstock alerts, and `MaterialSettle` / `WeldArcCrackle` / `MagClampClonk` / `CartridgeVentHiss` acoustics).
- Added unified spacecraft hull damage (`HullBreachState`, `HullStress` in `crates/world/src/relief/vehicle_assembly/damage.rs`, `HullFlightStress` in `crates/client/src/drive/reentry_step.rs`) degrading outer plating on hard landings and unshielded atmospheric reentry while preserving `MoldArchetype` & `WedgeHeading`, surfacing `HULL BREACH` / `HULL DMG` on the cockpit `LaunchTriptych` / `LaunchMonitor`, and enabling zero-G EVA `MagBoots` + `WeldTorch` bare-metal (`SurfaceCoat::Bare`) hull patching.
- Added stationary `AssemblyBenchOverlay` (`MACHINE SHOP // FAB-01`, `crates/client/src/menu/assembly_bench/`) fabricating precision propulsion, avionics, `WeldTorch`, and Multi-Tool attachments from smelted feedstock (`AlloyHull`, `TitaniumBillet`, `TitaniumHull`, `CarbonSilicate`).
- Added strict resource-enforced shipyard crane construction (`ShipyardStock` checking player satchel + nearby `CargoPod` bays without exception, `RigBuildMode::AutoWeld` / `HangSkeleton`, automated bottom-to-top `CraneWeldSweep`, and `ShipyardCraneOps` in `crates/world/src/relief/cantilever_rig/registry/shipyard_ops.rs`), coupled `ChromaSynth` whole-hull livery spraying (`DockedLiveryBay`, `LiverySweep` with exact base-cartridge `ml` deduction), and diegetic `DigitalCanvas` front consoles (`StationConsoleStage`) on `ArcFurnace`, `ChromaSynth`, and `AssemblyBench`.
- Added compact `EarthCapsuleBlueprint` starter rocket (`crates/shipyard/src/unn_fleet/earth_capsule.rs`) and full offline unit, headless EVA, and P2P multiplayer verification suites (`weld_tests`, `eva_repair_tests`, `assembly_bench`, `arc_furnace`, `shipyard_tests`, `station_console`, `hull_welding`).

### Changed
- Focused the Glass Slate (`crates/client/src/holo_slate/catalog.rs`) on handheld field construction by moving smelting recipes to `ArcFurnace` and precision propulsion, avionics, and tools to `AssemblyBench` (removing the `MODS` tab).
- Refined `ChromaSynth` (`HULL COAT UNIT // CS-05`) to matte industrial sight-glass bands with crisp gantry LEDs, smelted `AlloyHull + CopperOre` build cost, and gold-free `HazardYellow` / basalt `Charcoal` pigment chemistry.
- Split oversized modules (`grid_body/molded.rs`, `brick_arena/structure_molded.rs`, `overhang_molds/revision.rs`, `orbital_fleet/earthworks.rs`, `vehicle_assembly/part/render.rs`, `voxel_prism/src/brick/atom_state.rs`) to keep all modified source files strictly within `<= 300` lines.

### Fixed
- Fixed `RelicCatalog::guest_permitted` (`crates/world/src/survivor/catalog/mod.rs`) blocking `CrashCouch` (code `12`) from being credited or stored inside `CargoPod` manifests.
- Fixed `SatchelIntake::from_manifest` (`crates/client/src/attire/pouch/intake.rs`) to preserve the equipped right-hand tool (`WeldTorch` / `RigWrench`) and left-hand stowed block across session restores.

## [0.231.0] - 2026-12-27

### Added
- Added the Expanse-inspired `2×2×3` (`1.0 m × 1.0 m × 1.5 m`) multi-block `ChromaSynth` (`CHEMO-SYNTHESIZER`) pigment machine (`BlockMedium::ChromaSynth`, `MachineKind::ChromaSynth`, `HeldRelic::ChromaSynth`, `SpanChromaSynth` / `ChromaSynthMesh` in `crates/world/src/block/chroma_synth.rs`, and GPU-instanced archetype in `crates/engine/src/instanced_module/archetypes.rs`) featuring 5 armored primary pigment cartridges with recessed glowing sight-glass slits, rigid titanium feed pipes, Zero-G handrails, pressurized canister dock, and angled cyan console.
- Added the `ChromaSynthOverlay` 3D crystal-glass tablet (`crates/client/src/menu/chroma_synth/`) synthesizing the 5 primary pigment cartridges (`SIGNAL RED`, `HAZARD YELLOW`, `COBALT BLUE`, `CERAMIC WHITE`, `MATTE BLACK`; `+32 ml` per batch) directly into the survivor's inventory.
- Added live self-mixing in the Multi-Tool `COAT NOZZLE` via `CoatBlend` / `SurfaceCoat::blend` (`crates/voxel_prism/src/coat.rs`) and `PigmentSatchel` (`crates/client/src/multi_tool/coat_action.rs`): primary coats consume `2 ml`, while all 10 pairwise secondary blends (`SAFETY ORANGE`, `OXIDE GREEN`, `ALLOY GREY`, `DEEP VIOLET`, `ICE CYAN`, `MIDNIGHT NAVY`, `MARS CRIMSON`, `CORAL ROSE`, `OLIVE DRAB`, `SAND CREAM`) mix automatically at equal total cost (`1 ml + 1 ml`) directly from owned primary vials, including MMB pipette support.
- Added full `B × T × H` multi-block span clearance validation (`MountDomain::Obstructed`, `PlannedMount::obstructed`, and `ReliefDomain::module_obstructed` in `crates/world/src/relief/face/blueprints.rs`) tinting obstructed placement previews crimson and failing fast on commit.
- Added unit tests covering `ChromaSynth` 3D mesh & overlay synthesis, Glass Slate pigment migration, multi-block ground hologram & obstruction rejection, and `COAT NOZZLE` live primary mixing in `crates/world/src/block/chroma_synth.rs`, `crates/client/src/menu/chroma_synth/tests.rs`, and `crates/client/src/multi_tool/coat_nozzle_tests.rs`.

### Fixed
- Fixed missing 3D ground placement holograms for multi-block machines by emitting `ModuleSculpture` alongside `SpanHologram` inside `SiteCanvas` (`crates/world/src/relief/planned_mount/hologram.rs`) and scaling `RisingBuildProjection` / `RisePlane` (`crates/client/src/multi_tool/build_projection.rs`) to `PlannedMount::build_height()`.
- Fixed confirming a machine or block blueprint from the Glass Slate while `PigmentNozzle` was mounted by switching cleanly through `ToolNozzle::for_construct()` (`crates/client/src/attire/relic/nozzle.rs`, `crates/client/src/multi_tool/satchel_confirm.rs`) into Construct mode.

### Changed
- Moved all pigment crafting out of the Glass Slate (`SlateCategory::Pigments` / `COATS` tab removed) into the placed `ChromaSynth` bench, listed under `MACHINES`, and split `planned_mount.rs` into `planned_mount/mod.rs` + `planned_mount/hologram.rs` with strictly private fields and `VialSelection` / `RisePlane` value objects.

## [0.230.0] - 2026-12-27

### Added
- Added a south-facing `Charcoal` `RampWedge` belly camera fairing at `(0, 3, 1)` directly above the UNN belly `RocketCamera` in `ChemicalSkirt` (`crates/shipyard/src/unn_fleet/ring.rs`) so both `UnnAscentPodBlueprint` and `UnnVanguardBlueprint` mount their belly optic flush to the hull without floating.
- Added shared `HullCell` (`crates/shipyard/src/hull_cell.rs`) and `ChemicalSkirt` (`crates/shipyard/src/unn_fleet/ring.rs`) domain objects eliminating duplicated stamp-packing and redundant skirt wrappers across `unn_fleet` and `mcrn_dart`.
- Added atomic unit tests verifying neutral light-alloy bare cameras, `SurfaceCoat` pigment application with preserved glowing optics, UNN belly fairing geometry & camera coats, and `McrnDartBlueprint` charcoal camera coats in `crates/world/src/block/space_parts/rocket_camera/tests.rs`, `crates/world/src/block/coat_tests.rs`, `crates/shipyard/src/unn_fleet/mod.rs`, and `crates/shipyard/src/mcrn_dart/mod.rs`.

### Changed
- Standardized unpainted (`SurfaceCoat::Bare`) `RocketCamera` housings (`StealthApexPod` and `DomePod` in `crates/world/src/block/space_parts/rocket_camera/`) to neutral light-grey brushed metal (`ALLOY_BODY` / `ALLOY_TRIM` / `BEZEL_SLATE`) so Multi-Tool `SurfaceCoat` pigments apply accurately across all coats without introducing a new camera block.
- Matched compiled-in blueprint camera coats to each spacecraft's hull livery (`Charcoal` belly cameras on UNN and MCRN rockets, `CeramicWhite` nose camera on `UnnAscentPodBlueprint`, `Charcoal` nose cameras on `UnnVanguardBlueprint` and `McrnDartBlueprint`).

## [0.229.0] - 2026-12-27

### Added
- Added directional spotlight cone support directly in `PointLightEntry` (`crates/engine/src/lighting/mod.rs`, `cluster.rs`), `SceneUniformBlock` (`crates/engine/src/wgpu_backend/uniforms.rs` via Tell-Don't-Ask `PointLightCluster::pack_uniforms`), `evaluate_point_lights` (`crates/engine/src/wgsl/radiance_optics.wgsl`), and `OccludedLightField` (`crates/engine/src/radiance_volume/decorators.rs` with directional cone attenuation and cone-aware rebake fingerprinting) without adding extra GPU shadow passes.
- Added rotating dual-zone shipyard crane boom floodlights (`BoomFloodlights` in `crates/world/src/relief/cantilever_rig/mesh/boom.rs`, `BeamOptics` & `CraneBeam` in `crates/world/src/display_board/terminal.rs`): a cool-white twin gantry floodlight bar above `SlewJoint` and a warm engine-bay uplight on the `TwinKneeBrace` collar that sweep with crane slew and hoist, feeding directly into `RadiantLights::offer_steady` via `PhysicalFigureStage`.
- Added unit and integration regression tests verifying directional spotlight cone cutoff, `RadianceVolume` forward-only lighting and slew rebaking, occluded/out-of-reach crane desk rejection, and inert idle Mag-Lock clicks in `crates/engine/src/lighting/cluster.rs`, `crates/world/src/relief/cantilever_rig/mesh/tests.rs`, `crates/client/src/session/display/stage_cues_tests.rs`, and `crates/client/src/crane_dock_tests.rs`.

### Fixed
- Unified crane desk reach (`MAX_DESK_REACH = 2.6 m` in `crates/world/src/relief/cantilever_rig/mesh/desk.rs`) and single-pass nearest-unobstructed line-of-sight resolution (`SightLine` / `DeskSightLine` checking terrain, placed blocks, parked fleet, and docked crane spacecraft hulls in `crates/world/src/relief/overhang_molds/crane_dock.rs` and `crates/world/src/relief/cantilever_rig/registry/dock_query.rs`) so the eye-level crane terminal highlight, joystick clicks, mouse wheel, and Mag-Lock button share one consistent reach and visibility contract.
- Fixed clicking an idle `MagLockNoTarget` crane desk button in `FreePalmStrike::strike` (`crates/client/src/earthworks/palm_strike.rs`) so it no longer falls through and accidentally hoists the crane mast.

### Changed
- Replaced `Option<RigJoystick>` on crane terminals with declarative `DeskFocus` / `DeskReadout`, split `crates/engine/src/lighting.rs` into `lighting/mod.rs` + `lighting/cluster.rs` and `crates/client/src/earthworks/palm_strike.rs` out of `reach.rs`, and deleted dead `hit_joystick` wrappers.

## [0.228.0] - 2026-12-27

### Added
- Added a reusable Pure-OOP 3D digital display architecture in `crates/client/src/session/display/digital_screen.rs` (`DigitalCanvas`, `ScreenLayer`, `ObsidianWell`, `GlowingBezel<L>` decorator, flat `ScreenLayers`, `AutoTextLayer`, `WallDisplayFace`, and `VesselDisplayTap`) rendering distance-culled, auto-scaled multi-line TrueType MTSDF text directly onto world-space screens without deep generic decorator towers.
- Added an eye-level diegetic shipyard crane terminal (`ControlDesk::terminal_screen`, `CraneTerminal`, `CraneMetrics`, `ClampReadout`, and `CraneTerminalFace` in `crates/client/src/session/display/crane_terminal.rs`) mounted cleanly above the three crane joysticks in front of the lattice mast, displaying live hoist/reach/slew telemetry, active joystick column highlighting, and live Mag-Lock clamp readiness.
- Added a placeable, editable `WallDisplay` digital signage block (`BlockMedium::WallDisplay`, `HeldRelic::WallDisplay`, `WallDisplayMesh`, `DisplayTone`, `SignInscription`, `SignAnchor`, `WallDisplayBoard`, and `WallDisplayOverlay` in `crates/client/src/menu/wall_display/`) mountable on planetary terrain and spacecraft hulls, preserved inside `CraftBlueprint` binary serialization, and persisted/replicated across WAL & P2P multiplayer via `WorldFact::SignInscribed` (tag `22`).
- Added unit and integration tests covering `CraneTerminalFace`, `WallDisplayFace`, `WallDisplayOverlay`, `CraftBlueprint` sign persistence, and `WorldFact::SignInscribed` roundtrips in `crates/client/src/menu/wall_display/tests.rs`, `crates/client/src/session/display/stage_cues_tests.rs`, and `crates/client/src/crane_dock_tests.rs`.

### Changed
- Replaced the floating 2D helmet-visor crane callout HUD (`DeskControlHud`, `DeskAimReadout`, `crates/client/src/menu/desk_cue/`, `CalloutWash`, and `WorldEarthworks::aimed_rig_anchor`) with the diegetic eye-level crane display and removed all resulting dead code.
- Extended `PresenceAttire` hand code wire packing (`pack_harness_high_hands` / `unpack_hands_full`) and `RELIC_SLOT_COUNT` (`65`) cleanly to 7-bit item codes without changing multiplayer packet size.

## [0.227.0] - 2026-12-27

### Added
- Added a unified Pure-OOP 2D helmet-visor HUD box architecture in `crates/client/src/menu/visor_box/` (`VisorBox`, `VisorAperture`, `VisorSpan`, `CornerStyle`, `VisorRow`, `RowBand`, `RowInk`, `RowRule`, open `VisorSkin` trait with `AvionicsPhosphor`, `FrostedGlass`, and `CalloutWash`, plus the named `VisorContent` trait) so all 2D visor panels share outward-expanding, smoothly brightening four-corner bracket animations and translucent glass framing without duplication.
- Added 3D world-anchored crane desk callout targeting (`ControlDesk::control_anchor`, `RigGeometry::hit_joystick_anchor`, `WorldEarthworks::aimed_rig_anchor`, and translated-planet offset shifting in `CraneDockQueryReply::shifted`) so `DeskControlHud` glues lock-on brackets, a 45° diagonal leader line, a growing translucent dark wash, and directional `AxisEmblem` glyphs directly onto the aimed joystick cap or Mag-Lock button.
- Added sticky visor latching with release-cone retraction (`DeskAimReadout::Absent | Latched | Retracting` in `crates/client/src/menu/desk_cue/mod.rs`) so the callout stays anchored to the physical joystick as the crosshair moves away, switches immediately onto any newly aimed control, and smoothly shrinks back down once outside the visor release radius.
- Added the in-game HUD design comparison sheet `crane_console_hud_variants.png` at the repository root and unit/integration regression tests in `crates/client/src/menu/visor_box/tests.rs`, `crates/client/src/menu/desk_cue/tests.rs`, and `crates/client/src/crane_dock_tests.rs`.

### Changed
- Refactored `BootFrameOverlay` (`crates/client/src/menu/orrery_hud/panel_frame.rs`), `SuitStatusPanel` (`crates/client/src/menu/suit_status/mod.rs`), and `CalloutMotion` (`crates/client/src/menu/desk_cue/motion.rs`) onto the unified `VisorBox` / `VisorSkin` / `VisorContent` / `VisorRow` contracts, removing duplicated corner/glass logic, closures, and `#[allow(clippy::too_many_arguments)]`.

## [0.226.0] - 2026-12-26

### Added
- Added manual crane-clamping launch interlock (`CraftMooring::CraneClamped` in `crates/world/src/relief/vehicle_assembly/mod.rs` and `HelmedCraft::toggle_engine` in `crates/client/src/drive/helmed.rs`): boarding a crane-mounted spacecraft keeps it clamped to the crane and blocks engine ignition (`[X]`) with an amber `CRANE CLAMPED // [K] UNDOCK FIRST` standby prompt (`EngineBootOverlay`) until manually undocked.
- Added the Rocket-Cam bottom-left crane dock/undock shortcut (`ControlAction::CraneDock`, default `K`, rendered by `CraneDockHud` in `crates/client/src/menu/orrery_hud/crane_dock_hud.rs`) enforcing a realistic `8.5 m` planar / `6.5 m` vertical capture envelope (`MAX_CRANE_DOCK_RADIUS`, `MAX_CRANE_DOCK_ALTITUDE`) and low-speed docking check (`<= 2.0 m/s`).
- Added a physical illuminated Mag-Lock dock/undock push-button (`RigJoystick::MagLock`) on the front-center lip of the crane `ControlDesk` (`crates/world/src/relief/cantilever_rig/mesh/desk.rs`), backed by `CraneClampDock` (`crates/world/src/relief/cantilever_rig/registry/docking.rs`) and full WAL chronicle persistence (`WorldFact::RigUndocked` tag `20`, `WorldFact::CraftDockedOnRig` tag `21`, `ChronicledPlanet::record_crane_mooring`, and `FleetHistoryFold` superseding prior `HelmReleased` entries without duplication on cold reboot).
- Added the EVA helmet visor readout (`DeskControlHud` / `DeskAimReadout` in `crates/client/src/menu/desk_cue.rs` backed by `CraneDockQuery::aimed_control`) labeling each aimed crane desk joystick (`HOIST`, `REACH`, `SLEW`) and Mag-Lock button state (`DOCK BUTTON`, `UNDOCK BUTTON`, or `NO CRAFT WITHIN 8.5M`).
- Added `CockpitSeatPerch` (`crates/world/src/relief/craft_cluster/helm.rs`) so clicking the cockpit flatscreen while standing inside a crane-mounted rocket routes cleanly onto `CrashCouch`, plus the reusable Pure-OOP test collaborator `CockpitBoardingTrial` (`crates/client/src/avatar/boarding_trial.rs`) and end-to-end regression suites (`crates/client/src/crane_dock_tests.rs`, `crates/sanctuary/src/tests/crane_dock_wal.rs`).

### Changed
- Consolidated crane docking/query forwarding across `WorldEarthworks` (`crates/world/src/contracts.rs`) onto two focused message ports (`query_crane_mooring` / `enact_crane_mooring` via `CraneDockQueryOrder`, `CraneDockOrder`, `CraneDockResult`) to eliminate 6-method delegation cascades across planetary and sanctuary wrappers.
- Split crowded hotspot modules (`crates/client/src/drive/egress.rs`, `crates/client/src/avatar/embodied/motion.rs`, `crates/world/src/chronicle/decode.rs`, `crates/sanctuary/src/chronicled_dock.rs`) to preserve comfortable line-budget headroom (`<= 300` lines) across all modified files.

## [0.225.1] - 2026-12-26

### Fixed
- Sealed the `UnnVanguardBlueprint` Layer 7 cockpit deck perimeter (`crates/shipyard/src/unn_fleet/vanguard.rs`, `UnnHullRing::push_walls` in `ring.rs`) with solid `MoldArchetype::FullCube` blocks instead of thin `HullPlate` skins so boarding through the open `CockpitHatch` doorway or walking along cockpit walls can no longer drop the avatar into the sealed lower hull belly.

### Added
- Added Pure-OOP deck-integrity regression suites (`crates/shipyard/tests/doorway_threshold.rs` and `crates/client/src/unn_boarding_tests.rs`) covering crane-mounted and parked cockpit floor support across `UNN VANGUARD`, `UNN ASCENT POD`, and `MCRN DART`, plus full-physics ladder climbing and doorway walkthroughs.

## [0.225.0] - 2026-12-26

### Added
- Added Earth- and Belt-native smooth aerospace skin plating `BlockMedium::AlloyHull` (code `48`) / `HeldRelic::AlloyHull` (reclaiming vacant 6-bit wire slot `34`), crafted terrestrially via Recipe `#51` (`2 IronOre + 1 CopperOre -> 4 AlloyHull`) without lunar vacuum smelting.
- Added Pure-OOP coplanar panel-seam cladding `AlloyPanelCladding` / `PanelSeamFacet` (`crates/world/src/block/alloy_panel.rs`) emitting crisp inset aerospace panels and non-overlapping border seams with zero honeycomb bloat or orbital z-fighting.
- Introduced the polymorphic `HullCladding` trait and `TitaniumCladding` (`crates/world/src/block/aerospace_hull.rs`) with fail-fast dispatch across `TitaniumHull`, `AlloyHull`, and `CarbonSilicate` (`HexShieldCladding`), eliminating procedural branching and static tone getters.

### Changed
- Switched `UnnHullRing::coated` (`crates/shipyard/src/unn_fleet/ring.rs`) to `BlockMedium::AlloyHull` so `UnnVanguardBlueprint` and `UnnAscentPodBlueprint` render smooth white/cobalt/charcoal faceted panels matching the UNN reference sheet while keeping hexagonal `CarbonSilicate` strictly on their `3×3` belly heatshield bulkheads.
- Removed the retired `PilotSeat` code `34` stub from `SatchelManifest::ROCKET_PARTS` (`crates/world/src/survivor/mod.rs`) and expanded `HeldRelic::TRAY_ORDER` to cover all 63 active non-empty items.

## [0.224.0] - 2026-12-26

### Added
- Added a hull-width chemical De Laval main rocket bell (`HullWidthNozzle`, `NozzleCollar`, `NozzleAssembly`, `ChemicalPlume`) to `RocketNozzleMesh` (`crates/world/src/block/space_parts/nozzle.rs`) selectable via `MoldArchetype::HullPlate`, paired with `WIDE_NOZZLE_THRUST` (`650.0`) in `RigidImpulse::with_bell_burn` and `PartPropulsion::bell_burn`.
- Extracted foundational voxel/quad/brick/module primitives (`Quad`, `MeshTarget`, `HologramProjection`, `SurfaceFrame`, `GridCell`, `WedgeHeading`, `CornerHeading`, `CardinalTurn`, `MoldArchetype`, `SurfaceCoat`, `CoatedMeshTarget`, `TurfSod`, `HatchForm`, `HatchPose`, `BlockMedium`, `MiningEdge`, `NaturalCrown`, `ReliefCorner`, `Brick8`, `BrickArena`, `RawAtom`, `ModuleSpec`, `SpaceModule`) into `crates/voxel_prism`, completely decoupling `crates/engine` from `crates/world`.
- Extracted compiled-in spacecraft blueprints (`McrnDartBlueprint`, `UnnVanguardBlueprint`, `UnnAscentPodBlueprint`) and their blueprint integration test suites (`craft_systems`, `crane_and_hatch`, `orbital_bugs`, `signal`) into the Pure-OOP leaf crate `crates/shipyard`, reducing incremental blueprint test rebuilds to ~0.22 s without invalidating `world`, `engine`, or `sanctuary`.

### Changed
- Updated `UnnVanguardBlueprint` and `UnnAscentPodBlueprint` (`crates/shipyard/src/unn_fleet/ring.rs`) from 9-bell chemical clusters to a single centered hull-width chemical main bell at `(0, 0, 0)` matching the Mars `McrnDartBlueprint` propulsion silhouette while preserving Earth liftoff (`TWR > 1.25`) without `FusionTorch` or `TitaniumHull`.
- Updated `worlds/tes_world/chronicle.wal` so both UNN rockets mount the updated single-engine blueprints and relocated both UNN cranes onto flat, completely tree-free meadows near spawn (`UNN VANGUARD` at `(-1.25, -6.25)`, `UNN ASCENT POD` at `(-8.25, 5.25)`), verified via tree-canopy clearance assertions in `crates/client/src/blueprint/bundled_tests.rs`.
- Split `AttitudeGuidance`/`CockpitAxes` (`crates/world/src/relief/vehicle_assembly/impulse/axes.rs`) and `MoldMiniature` (`crates/world/src/block/mold/miniature.rs`) to keep all modified source modules under 300 lines, and updated `AGENTS.md` with the 7-crate workspace layout.

### Fixed
- Updated crane-mounted airlock signal tests in `crates/shipyard/tests/signal.rs` to target the live `VesselSink` mounted hatch pose rather than a pre-`0.222.0` mast-aligned coordinate.

## [0.223.0] - 2026-12-25

### Added
- Added two Earth-launchable Tier-1 UNN chemical spacecraft blueprints inspired by *The Expanse* (`crates/world/src/relief/craft_entity/blueprint/unn_fleet/`), built without vacuum `TitaniumHull` or `FusionTorch` using lightweight coated `CarbonSilicate` composite hulls, 9-bell `RocketNozzle` clusters (`TWR >= 1.59`, `>= 24 t` Earth cargo margin), 8 corner RCS pods, diagonal `LandingLeg`s, `ArmoredViewport` bridge visors, `RocketCamera`s, and walkable `3×3` cockpits:
  - `UnnVanguardBlueprint` (`UNN VANGUARD`, Variant D — ~9.5 m armored UNN lander in Ceramic White, UN Cobalt Blue, Alloy Slate, and Charcoal nose cap).
  - `UnnAscentPodBlueprint` (`UNN ASCENT POD`, Variant A — ~10.8 m cylindrical-octagonal UNN orbital pod with pinched Charcoal interstage waist and cobalt stripe).
- Bundled `UNN VANGUARD` and `UNN ASCENT POD` alongside `MCRN DART` in `BundledBlueprints` (`crates/client/src/blueprint/bundled.rs`, splitting tests into `bundled_tests.rs`).
- Added the UNN Earth rocket concept comparison sheet (`unn_earth_rocket_variants.jpg`) and mounted both UNN rockets on separate crane towers near spawn in `worlds/tes_world`.

## [0.222.1] - 2026-12-25

### Fixed
- Fixed ghost crane slew animations on world load and prevented consecutive saved `WorldFact::RigAdjusted` commands from being rejected by the console slew lock during cold-boot WAL replay (`FleetReplayWorld`), off-world body materialization (`BodyVault::checkout`), and multiplayer catch-up batches (`LinkSync::absorb_envelope`) by introducing `WorldEarthworks::settle_rigs` (`CraneHeading::settle`).

## [0.222.0] - 2026-12-25

### Added
- Redesigned the cantilever crane into a 3×-wide Space-Age shipyard lattice docking crane (`Gittermast-Werft`) with a walkable `4×4`-block (`2.0 m × 2.0 m`) bolted `LaunchPlinth`, stationary open-frame `LatticeMast` + `HoistCarriage`, 360° rotatable `SlewJoint` (`Drehgelenk`) at the boom interface, twin diagonal knee braces, and a claw-free flush `DockingFlange` with glowing cyan docking seal (`crates/world/src/relief/cantilever_rig/mesh/`).
- Added a stationary 3-joystick `ControlDesk` bolted to the plinth with animated, spring-returning 3D levers (`DeskLevers`, `RigJoystick::{Hoist, Reach, Slew}`) for raising/lowering, extending/retracting, and smoothly slewing the boom + mounted rocket in `±90°` snapping increments (`1.2 s` smooth animation with console lock and amber locked display).
- Added `DockProbe` (`crates/world/src/relief/craft_cluster/dock_probe.rs`) and `CraneHeading` (`crates/world/src/relief/cantilever_rig/heading.rs`) to enforce a minimum 2-block clearance (`RigArm::MIN_CLEARANCE_STEP = 3`) between the entire rocket and the vertical mast, auto-retracting the boom when attaching blocks on the crane side or translating the rocket outward and extending the boom when clearance is undercut.

### Fixed
- Fixed blueprint mounting (`BlueprintHoist::mount_into`) so vertical rockets like `McrnDartBlueprint` dock the crane arm flush against a solid upper fuselage wall across lower delta wings (`MAX_HOIST_STEPS = 16`).
- Fixed rocket slew rotation handedness (`RigArm::slew_pose` using `frame.tangent().cross(frame.bitangent())`) and made logical quarter-turn commitment atomic with visual lag interpolation (`CraneHeading::commit_slew`) so snapshots and WAL replays stay synchronized with the docked rocket mid-slew.

### Changed
- Refactored `cantilever_rig` to Pure-OOP (`RigPart` trait across all crane sub-assemblies, `CellAnchorPad`/`LaunchPlinth` split, `LeverAxis::{ForeAft, Lateral}` replacing boolean flags, private `rigs` encapsulation in `registry/mod.rs` + `registry/molded.rs`, Tell-Don't-Ask `RigArm`/`RigMotion` methods, and sub-300-line modules).

## [0.221.0] - 2026-12-25

### Changed
- Rebound `ControlAction::ToolMode` (`tool_mode`) from `Q` to middle-mouse click (`MMB` / `WheelClick`) so `Q` stays free on foot for the future off-hand shield (`RollLeft` in spaceflight unchanged).
- Made directional mechanical blocks (`FlightConsole`, `SteeringWheel`, `BoardingLadder`, `CrashCouch`, `PedalCluster`, `AircraftEngine`, `FusionTorch`, `ArmoredViewport`, `CabinLight`, `CabinPanel`, `CargoPod`, `CabinCabinet`, `SuitFoundry`) rotate in 90-degree steps directly via mouse-wheel scrolling (`BlockMold::next_form`/`prev_form`, `BeltSatchel::map_mold`), with `ControlAction::MoldForm` rebound to `R`.
- Unified `COAT NOZZLE` (`PigmentNozzle`) mouse-wheel controls so scrolling cycles owned pigments while `MMB` pipettes the aimed block's coat (`Apply`/`Strip`) or toggles `Apply <-> Strip` when aiming into air.
- Required holstering the Multi-Tool (`E`, empty hands) and clicking directly on a placed `FieldCamera` tripod to start its 6-second self-timer (`TripodShutterClick`), removing the global `MMB` tripod shutter trigger while keeping one-click Multi-Tool excavation pickup.
- Enabled direct Multi-Tool world printing of `FieldCamera` from the Glass Slate (`BlueprintEntry::world_printable`) with immediate tripod sync (`HoloSlateAvatar::try_holo_print`).

### Removed
- Removed handheld `FieldCamera` carrying and selfie camera orbit mode (`CameraMount::Handheld` replaced by `CameraMount::HullLens`, removed `SightMode::from_camera_turn`, `SightMode::view_matrix`, `BodyPose::camera_orbit_frame`, `BodyPose::held_camera_elevation`, `LimbFrame::palm_cradle`, `BlockMold::palm_camera_yaw`, and palm camera rendering).

## [0.220.9] - 2026-12-25

### Fixed
- Fixed `MY WORLDS` keyboard confirmation so pressing `Enter` while `CONFIRM DELETE?` is armed confirms world deletion instead of launching the selected world (`RosterFocus::enter_choice`, `WorldStudio::handle_roster_key`).
- Added `Delete` key arm/confirm support, in-place `Escape` disarming while `CONFIRM DELETE?` is active, page-aligned post-delete focus clamping, and dimmed `05 PLAY WORLD` hero focus while deletion is armed.
- Fixed silent loss of proximity-chat world sync when `SuitFoundry` and `CargoPod` sat ahead of `ProximityChat` in the modal stack.

### Changed
- Segregated the 25-method `SessionModal` trait into 6 focused sub-traits (`<= 5` methods each: `ModalFrame`, `ModalPointer`, `ModalKeyboard`, `ModalGameplay`, `ModalPortalLink`, `ModalStage`) in `crates/client/src/menu/contracts.rs`.
- Replaced the 4-layer nested gameplay-modal decorator chain with a Pure-OOP `OverlayDeck` composite (`crates/client/src/menu/overlay_deck.rs`) over narrow `WorldOverlay` sub-traits (`crates/client/src/menu/overlay_contracts.rs`), eliminating `origin: M` forwarding across `SuitFoundryOverlay`, `CargoPodOverlay`, `ProximityChatOverlay`, and `SolarChartOverlay`.
- Unified `sync_world_chart` and `sync_portal_chat` into a single polymorphic `sync_world` message, replaced `Cell<ActionBindings>` in `SolarChartOverlay` with `&mut self` binding sync, replaced `occludes_scene()` queries with Tell-Don't-Ask `draw_active`/`draw_passive` backdrop delegation, and replaced static helper functions in `ProximityChatOverlay` with `ChatBanner`.

## [0.220.8] - 2026-12-24

### Added
- Added declarative `ClearHorizon` (`crates/client/src/eva_hull/horizon.rs`, `2` private fields) over `&dyn VesselPhysics` for collision-cleared airlock auto-alignment and pressurized-collar EVA attitude rotation.

### Changed
- Decoupled `AvatarSight` (`crates/client/src/avatar/sight.rs`, reduced from `280` to `210` lines) completely from `crate::eva_hull`, `crate::eva_jetpack`, and `world::PlanetaryWorld`.
- Narrowed `EvaHullGuard` (`crates/client/src/eva_hull/mod.rs`) from `&dyn PlanetaryWorld` to `&dyn VesselPhysics`.

## [0.220.7] - 2026-12-24

### Added
- Added unified, behavior-oriented `MagBootLock` (`crates/client/src/eva_hull/mag_boots.rs`) encapsulating `0 g` magnetic boot toggle, `1 g` magnetic capture (`9.81 m/s²`, `1.45 m` reach), cabin/exterior locked walking, `MagBootClack` audio triggers, and `SuitBootsState` telemetry without exposing matchable variants.

### Changed
- Removed duplicate `world::MagBootGrip` (`crates/world/src/grid_body/forces.rs`) and `ZeroGFlight::MagBootLatch` (`crates/client/src/zero_g_flight.rs`), migrating `MagBootDeck`, `ShipDeckFrame`, `ZeroGFlight`, and `AvatarBody` onto the single shared `MagBootLock` across airlock transitions.
- Unified exterior EVA mag-boot engagement (`EvaContact::MagSurface`) to use the same smooth `1 g` magnetic capture and bounded standoff settling instead of single-frame teleport snaps.
- Removed redundant `DeckFooting::mag_latched`, `CockpitBerth::deck_mag_latched`, `AvatarBody::mag_boots_latched`, and `SuitBootsState::from_rig`/`from_flags`.

## [0.220.6] - 2026-12-24

### Changed
- Segregated `VesselPhysics` (`deck_floor_y`, `resolve_craft_capsule_local`, deck dynamics, docking, EVA hull collision) from `VesselDeck` (seating, vessel presentation, blueprint/mount planning) across `world`, `sanctuary`, and `client`.
- Refactored `HullDeckFloor`, `HullCabinWalls`, and `ShipDeckFrame::advance` to depend solely on `&dyn VesselPhysics` using direct ship-local `deck_floor_y` and `resolve_craft_capsule_local` queries with zero `local <-> world` round-trips per tick.
- Removed the obsolete world-space `constrain_on_craft` / `constrain_craft_by_id` forwarding chain across `world`, `sanctuary`, and `client` (`PassengerBerth` now queries `deck_floor_y` directly).

## [0.220.5] - 2026-12-24

### Changed
- Removed `VehicleAxes` (`crates/world/src/relief/vehicle_assembly/axes.rs`) and replaced 9-float basis vectors in `CraftPose` with a single unit `orientation: Quat` (`CraftPose::WIRE_BYTES = 48` bytes instead of `68`, `DrivenCraft::WIRE_BYTES = 60` instead of `80`), making axis shear mathematically impossible and eliminating all Gram-Schmidt orthonormalization workarounds.
- Simplified `CraftPose::world_point_at` and `CraftPose::local_point_of` to direct `origin + orientation * local` / `orientation.inverse() * (world - origin)` quaternion transforms without constructing intermediate `SurfaceFrame` shifts, and added `SurfaceFrame::orientation()`.

## [0.220.4] - 2026-12-24

### Added
- Added `SIMPLIFICATION_CLEANUP_PLAN.md` laying out a 5-phase KISS + Pure OOP cleanup roadmap without legacy compatibility shims.
- Added regression tests for skewed `CraftPose` decoding orthonormalization (`test_decoded_skewed_craft_pose_orthonormalizes_world_local_round_trip`) and zero-drift `1 g` mag-boot capture on tilted moving ships (`crates/client/src/avatar/deck/mag_boot_tests.rs`).

### Changed
- Removed redundant `VesselDeck::craft_local_solid`, `VesselDeck::resolve_deck_pose`, and `MagBootGrip::evaluate` shims across `world`, `sanctuary`, and `client` so all callers use `resolve_deck_dynamics` and `MagBootGrip::evaluate_with_clearance`.
- Eliminated split inherent `impl` blocks in `crates/world/src/relief/craft_entity/blueprint/digest.rs` and `crates/world/src/relief/vehicle_assembly/part/dock.rs` (`PartFootprint`).
- Strengthened `MagBootGrip::Capturing` (`1.45 m` reach, `<= 1.2 m/s` upward drift tolerance, `9.81 m/s²` pull with tangential damping in `MagBootDeck`) and added deck touchdown `MagBootClack::engage()` feedback.

### Fixed
- Fixed continuous sideways sliding on tilted spacecraft floors while `BOOTS LOCKED` by orthonormalizing `VehicleAxes` on decode (`VehicleAxes::orthonormalized`), restricting `HullDeckFloor` to vertical `y` adjustment, and preserving `next_local` without redundant `world <-> local` round-trips in `ShipDeckFrame::advance`.

## [0.220.3] - 2026-12-24

### Added
- Added unified ship-local continuous capsule-vs-AABB spacecraft collision (`SolidBox` and `HullCapsule` in `crates/world/src/relief/craft_entity/capsule.rs`, `HatchAperture::visit_solid_boxes`, `VehiclePart::visit_solid_boxes`, and `VesselDeck::resolve_hull_capsule`) with shared substepped sliding (`CapsuleSweep` in `crates/client/src/eva_hull/mod.rs`) used identically by EVA flight and cabin walls.
- Added local-`CellCoord` Expanse airlock hatch actuation (`ActuatedHatch` and `ActiveHatches` in `crates/world/src/brick_arena/hatch_motion.rs`) owned directly by `BrickStructure` and stepped via `step_surface` across orbital ships, parked fleet vessels, crane-mounted rockets, and planetary buildings with zero terrain rebuilds for vessels.
- Added polymorphic `MagBootGrip::Capturing` (`crates/world/src/grid_body/forces.rs`) handled inside the `MagBootDeck` `DeckMotion` decorator (`crates/client/src/avatar/deck/kinematics.rs`) for short-range (`0.09..=0.85 m`) downward magnetic deck capture in `0 g` cockpits.
- Added regression tests covering embedded bulkhead escape, collar-roll hull guard, gaze-preserving airlock auto-alignment, `0 g` cockpit mag-boot capture, and fast-moving + rapidly spinning orbital hatch actuation with mid-motion reversal (`crates/world/src/brick_arena/hatch_motion.rs`, `crates/client/src/eva_boarding_tests.rs`, `crates/client/src/avatar/deck/confinement_tests.rs`).

### Changed
- Removed client-side `AirlockDrive` / `HatchMotion` world-space trackers (`crates/world/src/signal/hatch_motion.rs`) and simplified `AirlockAvatar` (`crates/client/src/avatar/airlock_avatar.rs`) to a 1-field Tell-Don't-Ask decorator dispatching `SignalCommand::Toggle`.
- Split `crates/client/src/eva_hull.rs` into `crates/client/src/eva_hull/{mod.rs,survey.rs}` and extracted `ApertureSculpture` (`crates/world/src/block/boarding_parts/aperture_mesh.rs`) to eliminate field getters and keep every modified source file within the 300-line OOP budget.
- Replaced discrete 54-point EVA probes and `OverlapEscape` heuristics with continuous capsule depenetration, and kept world gaze fixed on the doorway during airlock auto-alignment (`AvatarSight::reorient_airlock_clear` and `ViewOrientation::orient_angles`).

### Fixed
- Fixed astronauts getting trapped inside tilted spacecraft bulkheads by unifying EVA and `HullCabinWalls` collision around continuous capsule-vs-AABB resolution, extracting overlapping deep-space checkpoints cleanly on load (`CheckpointLanding::land`), and guarding `Alt+A/D` collar roll against swinging into walls.
- Fixed Expanse airlock hatches stalling around 2/3 open (`stage 6`) on drifting or spinning orbital spacecraft by storing and stepping hatch progress in ship-local `CellCoord` inside `BrickStructure`.
- Fixed armed Mag-Boots (`B`) leaving hovering astronauts stranded in `0 g` cockpits and fixed exterior `MagLatched` rigid carry on moving spacecraft (`ZeroGFlight::step_vacuum`).

## [0.220.2] - 2026-12-24

### Added
- Added atomic EVA rocket-boarding regression tests (`crates/client/src/eva_boarding_tests.rs`) covering full `1.00 m` open `CockpitHatch` doorway clearance, `74°`-tilted deep-space MCRN Dart boarding, and oblique hull/ladder approaches without wall clipping.
- Added collision-guarded open-airlock horizon alignment (`HatchAperture::in_approach_corridor`, `VesselDeck::open_hatch_up_near`, `AvatarSight::reorient_airlock_clear`, and `AvatarSight::align_motion_horizon`) so astronauts approaching an open hatch on a tilted spacecraft align upright without swinging their helmet or boots into solid hull walls.

### Changed
- Kept 6-way cold-gas jetpack thrust active relative to `surface_vel` inside exterior handhold reach in `ZeroGFlight::step_vacuum` (`crates/client/src/zero_g_flight.rs`) and moved `EvaTrajectory` to `crates/client/src/eva_jetpack/mod.rs` to stay within the 300-line OOP file budget.
- Excluded exterior `BoardingLadder` and airlock doorway threshold cells from triggering `DeckFrame::probe_with_dynamics` (`crates/world/src/relief/craft_entity/deck.rs`) so EVA jetpack control remains active until the astronaut clears the hatch into the cabin.

### Fixed
- Fixed astronauts sliding into tilted spacecraft walls when boarding through an open hatch in deep space by aligning `EvaHullGuard` (`crates/client/src/eva_hull.rs`) and `HullCabinWalls` (`crates/client/src/avatar/deck/cabin_walls.rs`) to the true boot-to-crown body span (`-0.94 m..+0.92 m`) with monotonic hit reduction, matching `EvaHullSurvey::probe_boot_latch` sole offsets to `-0.98 m`.
- Fixed open `CockpitHatch` collision narrowing the visual `1.00 m` doorway to a single `0.50 m` cell by evaluating continuous aperture geometry in `HatchAperture::solid_at` and `PlacedHatch::solid_at` (`crates/world/src/block/boarding_parts/`).
- Fixed planetary `BoardingLadder` climbing (`RungGrip::resolve` in `crates/client/src/avatar/ladder.rs`) grabbing astronauts in weightless vacuum and sliding them uncollided into adjacent hull walls.

## [0.220.1] - 2026-12-24

### Added
- Added continuous EVA cold-gas backpack streaming (`NitrogenPlume`, `SuitNozzleStream`, `JetpackDemand`, `SuitVentTrack` in `crates/acoustics/src/jetpack_vent.rs` and `TapeSample::jetpack_loop` in `crates/acoustics/src/tape.rs`) wired into `SoundDeck` and `SoundOutbox` with boost manifold pressure scaling and dead-man lease fade-out.
- Added atomic acoustic unit tests verifying broadband non-tonal `NitrogenPlume` output, `ColdGasPuff` burst/valve/shutoff timbres, and continuous jetpack boost/fade behavior (`crates/acoustics/src/jetpack_vent.rs`, `crates/acoustics/src/eva_gear.rs`).

### Changed
- Extracted `HullTracks` in `crates/acoustics/src/deck.rs`, moved `ShowerTrack` to `crates/acoustics/src/rain_patter/demand.rs`, and split `crates/client/src/eva_jetpack.rs` into `crates/client/src/eva_jetpack/{mod.rs,tests.rs}` to uphold the 4-field and 300-line OOP budgets.
- Updated `EvaPilotCue` and `ZeroGFlight` (`crates/client/src/eva_jetpack/mod.rs`, `crates/client/src/zero_g_flight.rs`) to emit organic cadence-varied valve-open bursts on thrust start, stream continuous nitrogen thrust while maneuvering, and trigger NASA `rcs_shutoff` valve-close thumps upon release, hull latching, or landing.

### Fixed
- Fixed `ColdGasPuff` (`crates/acoustics/src/eva_gear.rs`) sounding like a repeating electronic beep by removing the `680–1232 Hz` sine chirp, `320 Hz` sine pop, and periodic LCG `6 kHz` hash artifact in favor of embedded NASA `rcs_burst` / `rcs_shutoff` recordings layered with band-shaped compressed-nitrogen hiss.

## [0.220.0] - 2026-12-24

### Added
- Added craftable `TORSO`-slot High-G Compression Vest (`G_VEST_CODE = 63`, `RELIC_SLOT_COUNT = 64`, `SurfaceFind::GCompressionVest`, `SuitFoundry` recipe `50`) with sculpted non-generic 3D chest/rib armor (`CompressionVestSculpture` in `crates/client/src/attire/suit_rig_gear.rs`), raising seated and standing high-G blackout thresholds by `+3.5 G`, deck pinning from `4.5 G` to `6.5 G`, and deck jumping from `2.0 G` to `3.0 G` (`HighGBurden`, `DeckPosture`, `CockpitSeating`).
- Added concrete EVA gear audio waves (`MagBootClack` engage/release and `ColdGasPuff` nitrogen burst in `crates/acoustics/src/eva_gear.rs`), luminous twin cold-gas exhaust cones (`JetpackPlumeSculpture`), and backwards-compatible multiplayer wire replication (`RigOverlays` in `bytes[1]`) so remote companions see worn Mag-Boots, High-G Vest, Jetpack, and active thruster plumes.
- Added concrete, non-generic 6-way Galilean cold-gas MMU controller (`EvaJetpackDrive`) and pressurized-collar attitude controller (`EvaCollarAttitude`) in `crates/client/src/eva_jetpack.rs`: full 3D gaze-directed `W/S`, lateral `A/D`, smooth `Space`/`LShift` vertical thrust, `LCtrl` overdrive boost, idle MMU relative velocity stabilization, `±65°` free head-look deadzone with capped smooth collar follow-through past `±65°`, and `LAlt + A/D` roll.
- Added atomic unit tests verifying `MagBootClack` / `ColdGasPuff` RIFF waves, High-G vest deck agility, multiplayer `SuitRig` + plume wire round-trips, Galilean ship-relative jetpack thrust, collar pitch deadzone/follow-through, and unified `LAlt + A/D` roll in both EVA and spacecraft (`crates/client/src/eva_jetpack.rs`, `crates/client/src/drive/rcs_guidance_tests.rs`).

### Changed
- Unified roll controls to `LAlt + A/D` across both free `0 g` EVA and rocket cockpits (`crates/client/src/controls/mod.rs`, `crates/client/src/order.rs`, `crates/client/src/menu/controls_slate.rs`), keeping `Q`/`E` conflict-free for Multi-Tool actions in EVA while preserving `A`/`D` lateral RCS strafe when `LAlt` is not held.
- Updated `SuitTelemetry` and `SuitStatusPanel` (`crates/client/src/menu/suit_status/`) to reflect `EVA // G-RIG`, `EVA // JET`, and `EVA // FULL` rig states.

### Fixed
- Fixed pressing `Space` with an equipped Jetpack in `0 g` blasting the astronaut uncontrollably away from spacecraft due to unscaled per-tick `JETPACK_ASCEND_BURST`, missing downward vertical thrust, flat horizontal `WASD` projection, and an absolute world-speed clamp that stripped inherited moving-ship velocity (`EvaTrajectory::anchor` & `DeckStep::Disembarked::ship_vel`).

## [0.219.0] - 2026-12-24

### Added
- Added persistent EVA suit equipment (`SuitSlot`, `SuitRig`) in `crates/world/src/survivor/rig.rs` and `crates/world/src/survivor/codec.rs` with backwards-compatible sparse binary encoding (`0x80` rig bit) and human-readable `rig = "..."` roster persistence in `SurvivorRecord`.
- Added the craftable `SuitFoundry` fabricator (`BlockMedium::SuitFoundry` = `47`, `HeldRelic::SuitFoundry` = `60`, Holo-Slate recipe `47`, `SuitFoundryMesh` in `crates/world/src/block/suit_foundry.rs`) and its Expanse glass modal (`SuitFoundryModal`, `FoundryRecipe`, `SuitFoundryPanel` in `crates/client/src/menu/suit_foundry/`) to craft `MagBoots` (`code = 61`, recipe `48`) and `EvaJetpack` (`code = 62`, recipe `49`) directly into the player's inventory.
- Added the two-tab Inventory Tablet (`CARGO MANIFEST` | `EVA SUIT`, toggled via `Tab` inside the open inventory and closed via `Esc`) featuring `SuitRigSlab`, `TabletAvatarTarget`, and `SuitRigOps` (`crates/client/src/attire/suit_rig_slab.rs`) with a live rotatable 3D avatar preview showing equipped gear in real time.
- Added sculpted 3D `MagLockBoots` (`crates/client/src/attire/footwear.rs`) and `JetpackHarness` (`crates/client/src/attire/accoutrement.rs`) geometry rendered on both the inventory preview avatar and the live 3D character.
- Added atomic unit and end-to-end tests covering `SuitFoundryMesh`, sparse `SuitRig` codec round-trips, `SuitFoundry` crafting into inventory, `Tab` tab switching (`KeyR` disabled), 3D avatar gear geometry, `KeyB` Mag-Boots gating, and `0 g` Cold-Gas Jetpack propulsion (`crates/client/src/menu/suit_foundry/tests.rs`).

### Changed
- Gated `KeyB` magnetic boot arming on equipped `MagBoots` (`crates/client/src/avatar/embodied/optics.rs`, `crates/client/src/avatar/body/mod.rs`) and gated `0 g` thruster flight (`crates/client/src/zero_g_flight.rs`) and mid-air surface jump boost (`crates/client/src/flight.rs`) on equipped `EvaJetpack`, with live visor badges in `SuitStatusPanel` (`crates/client/src/menu/suit_status/`).
- Updated open-inventory keyboard navigation so `Tab` toggles between `CARGO MANIFEST` and `EVA SUIT` while `Esc` closes the inventory tablet cleanly, and added `SurfaceFind::MagBoots` / `SurfaceFind::EvaJetpack` wire codes in `crates/world/src/tree/timber_yield.rs`.
- Extracted `HeldRelic` code tables into `crates/client/src/attire/relic/codes.rs` and `SatchelManifestSlab` into `crates/client/src/attire/tray_manifest.rs` to stay within the 300-line file budget.

## [0.218.0] - 2026-12-24

### Added
- Added `BlockMedium::CabinCabinet` (`code = 46`), `HeldRelic::CabinCabinet` (`code = 59`, Holo-Slate recipe `46`), and closed `0.86 m × 1.98 m` recessed MCRN Expanse wall locker geometry (`CabinCabinetMesh`, `CabinetChassis`, `CabinetDoors`, `CabinetTelemetry`) in `crates/world/src/block/cockpit_bulkhead/cabinet.rs`.
- Mounted a 4-layer recessed `CabinCabinet` flush into the North cockpit bulkhead (`oy = +2`, `layers 10..=13`) of `McrnDartBlueprint` (`crates/world/src/relief/craft_entity/blueprint/mcrn_dart/sections.rs`) and upgraded the commissioned MCRN Darts in `worlds/world_2/chronicle.wal`.
- Added polymorphic `StorageKind` (`CargoPod` = `8` slots vs. `CabinCabinet` = `4` slots) and vessel-portable `CargoAnchor::Vessel(CraftIdentity, ...)` resolution in `crates/client/src/menu/cargo_pod/bay.rs` so items stowed inside a spacecraft cabinet travel with the ship across spaceflight and persist cleanly in `cargo.toml`.
- Added atomic unit and integration tests covering `CabinCabinetMesh` bounds and proxy slices, `4`-slot vs. `8`-slot capacity enforcement in `CargoExchange`, vessel-portable `CargoAnchor` persistence, and MCRN Dart North-bulkhead cabinet transfers across spaceflight (`crates/client/src/menu/cargo_pod/tests.rs`).

### Changed
- Updated `CargoPodModal`, `CargoPodPanel`, and `CargoExchange` (`crates/client/src/menu/cargo_pod/`) to open both `CargoPod` and `CabinCabinet` containers, render explicit slot capacities (`X/4 SLOTS` vs. `X/8 SLOTS`) with open-slot wells, and enforce per-container slot limits on deposits and bulk stowing.
- Extracted `BlockMedium` code mappings into `crates/world/src/block/timber_grain/codes.rs`, cabin/stowage/pigment dossiers into `crates/client/src/attire/relic/lexicon/cabin_dossiers.rs`, and cargo tablet glass layers into `crates/client/src/menu/cargo_pod/slabs.rs` to maintain the 300-line file budget.

## [0.217.1] - 2026-12-24

### Added
- Added immutable `HoverLatch` in `crates/client/src/menu/escape_menu/hover_latch.rs` to anchor the initial OS cursor report at startup and re-anchor across menu phase transitions and keyboard stepping, preventing stationary cursors or sub-deadzone jitter from hijacking keyboard focus while keeping direct clicks active.
- Added atomic menu focus regression tests in `crates/client/src/menu/tests/title_menu_tests.rs` verifying immediate `Enter` launch on `01 CONTINUE` after initial OS `CursorMoved` events on empty space or `06 QUIT`, immediate direct clicking, hover preservation when leaving a button, and jitter immunity during `W`/`S` navigation.

### Changed
- Refactored `CommandDeck` in `crates/client/src/menu/command_deck.rs` into an immutable, null-free `Copy` focus object (`row: usize`) returning typed `DeckStep<T>`, eliminating `DeckCursor::Unfocused`, `ensure_focused`, and `track_choice` across `PauseDeck`, `SettingsDeck`, and `PortalFocus`.

### Fixed
- Fixed pressing `Enter` on the startup Title Menu failing to launch `01 CONTINUE` when the window's initial `CursorMoved` event landed outside a button and cleared `CommandDeck` focus to `Unfocused`.

## [0.217.0] - 2026-12-24

### Added
- Added persistent bottom-right `SuitStatusPanel`, `SuitTelemetry`, `SuitBootsState`, and `VisorBoot` in `crates/client/src/menu/suit_status/` styled in the quiet frosted blue-cyan tablet palette, listing all live EVA toggles (`MAG BOOTS`, `HELM LAMP`, `NOZZLE`) with dynamic key badges and a nose-cam-style expanding corner-bracket startup animation triggered on world entry, respawn, and helm release.
- Added rebindable `ControlAction::EnginePower` (`engine_power`, seeded to `KeyX`) and compact `ActionBindings::badge_for` tokens (`MMB` / `MWU` / `MWD`) across `crates/client/src/controls/bindings.rs`, `ControlStudio`, `CockpitConsole::handle_trigger`, `EngineBootOverlay`, and `AvionicsShortcuts`.
- Added dynamic key badges (`[T] FLIGHT COMP`, `[X] ENGINE`, `[G] GEAR`, `[MMB] OPTIC`) beside every row of `AvionicsPanelOverlay` and added `LANDING GEAR` plus dynamic `ENGINE ON/OFF` to `SlateContext::Spacecraft` on `ControlsTablet`.
- Added atomic unit tests covering parked `GearFold` channel round-tripping (`crates/world/src/block/landing_leg/tests.rs`), orbital landing-gear persistence across helm release and re-boarding (`crates/client/src/drive/rocket/ignition.rs`), `EnginePower` / `LandingGear` rebinding (`crates/client/src/avatar/berth/console_tests.rs`), and `SuitStatusPanel` startup sweep and live toggle states (`crates/client/src/menu/suit_status/mod.rs`).

### Changed
- Replaced the ad-hoc bottom-center Mag-Boots visor text in `CockpitConsole::emit_hud` with the unified bottom-right `SuitStatusPanel` anchored above `[H]elp`, and split `HelmOptics` (`crates/client/src/avatar/helm_optics/`) and `GearFold` (`crates/world/src/block/landing_leg/fold.rs`) into cohesive submodules.
- Updated `ControlsTablet::emit_rows` in `crates/client/src/menu/controls_tablet.rs` to compute dynamic 2-column row counts (`rows.len().div_ceil(2).max(5)`) so 11–12 shortcut rows fit without column overlap.

### Fixed
- Fixed stowed spacecraft landing gear unexpectedly redeploying when standing up from the pilot seat in space, saving/reloading a world, or re-boarding an orbital craft by encoding parked `GearFold` into negative `CraftPose::steer_turn` (`GearFold::parked_steer_channel`), preserving it through `HelmedCraft::release_wheel`, `OrbitalFleetWorld::park_vehicle`, and `CraftPose::interpolated` without activating RCS jets (`PilotOrder::from_pose_motion`) or falsely sealing open `CockpitHatch` doors, and restoring `GearHydraulic` in `RocketDrive::boarded_with_momentum`.

## [0.216.0] - 2026-12-24

### Added
- Added realistic jetpack-free `0 g` EVA locomotion in `crates/client/src/eva_hull.rs` and `crates/client/src/zero_g_flight.rs` (`EvaHullSurvey`, `EvaContact`, `HandholdStride`, `MagBootLatch`): astronauts drifting in open space beyond arm's reach experience pure Newtonian ballistic drift without phantom WASD/Space propulsion, while hull proximity enables 3D gaze-aligned hand-over-hand crawling (`Handhold`) and crisp `Space` push-off.
- Added `ControlAction::MagBoots` bound to `KeyB` (`MAG BOOTS`) toggling magnetic boots across both ship-local `0 g` decks (`ShipDeckFrame`) and exterior spacecraft hulls (`EvaContact::MagLatched` with smooth normal alignment and `Space` kick-off), paired with a diegetic visor status badge (`[B] MAG BOOTS: ARMED` / `LOCKED`) in `CockpitConsole::emit_hud`.
- Added `VesselDeck::hull_velocity_at` and `OrbitalFleetSurvey::hull_velocity_at` (`crates/world`, delegated across `OrbitalFleetWorld`, `HostedPlanet`, `RemotePlanet`, and `LoopbackPlanet`) so exterior EVA handholds and Mag-Boots match moving and rotating spacecraft velocities without slip.
- Added atomic unit tests in `crates/client/src/eva_zero_g_tests.rs` covering free-space ballistic drift, disabled weightless crouching, exterior hull handholds and `Space` push-off, `KeyB` Mag-Boots deck/exterior locking, moving-ship velocity matching, and visor badge rendering.

### Changed
- Disabled crouching in weightless space (`!landable` / `0 g`) across `PedestrianStride::advance` and `DeckPosture::advance` (`crates/client/src/avatar/body/stride.rs`), keeping EVA astronauts upright while preserving terrestrial crouching.
- Updated `SlateContext::Pedestrian` in `crates/client/src/menu/controls_slate.rs` to show `SIT / BOOTS` (`F / B`).

### Removed
- Removed the defunct deployable `ControlAction::BoardingLadder` keybinding and unused `toggle_boarding_ladder` flight-trim methods across `crates/client/src/drive/`, `avatar/berth/console.rs`, and `earthworks/mod.rs` while keeping static climbable `BoardingLadder` rungs (`RungMotion`) intact.

## [0.215.1] - 2026-12-24

### Changed
- Renamed the `08` return button in the `MY WORLDS` roster (`WorldRosterNostromo::emit` in `crates/client/src/menu/worlds/nostromo.rs`) from `MAIN MENU` to `BACK` for consistency with `CREATE WORLD` and the other tablet submenus.

## [0.215.0] - 2026-12-23

### Added
- Added polymorphic `ScissorMask` (`Unrestricted`, `Bounded`) and `FramePass::restrict_scissor` in `crates/engine` (`lib.rs`, `camera_relative.rs`, `wgpu_backend/{scratch,camera_span,targets,canvas,stage_submit}.rs`) along with `DisplayFrame::scissor_from_ndc`, `ScissoredPass`, `TabletStage::render_clipped`, and `PauseDeck::inner_scissor` to clip swiping 3D tablet pages, SDF glyphs, and diagonal `<<` chevrons pixel-exactly to the inner glass bezel.
- Added composable non-generic `GlassSlab` dossier decorators (`DossierFrameSlab`, `DossierRowsSlab`, `DossierCodeSlab`, `DossierBriefSlab`), `SplitDeckColumn`, and `MissionBrief` in `crates/client/src/menu/terminal_dossier.rs` powering live right-column MU-TH-UR status dossiers and focus readouts across Main Menu (`MainMenuDossierSlab`), Settings, Multiplayer Hub, and Flight Blackbox.

### Changed
- Unified every tablet-hosted menu and submenu (`EscapePause`, `WorldRoster`, `WorldCreation`, `SettingsHub`, `MultiplayerHub`, `PortalJoin`, `FlightBlackBox`) onto one rigid Nostromo hand-terminal silhouette (`SlabContour::menu_terminal()`, `0.340 × 0.228 m`) with identical title ribbon, scanline, and footer geometry and a uniform two-column split-deck layout on compact pages.

### Fixed
- Fixed departing button overlap, reverse drift, and final-frame pop-out when swiping from wide submenus (`WorldRoster`, `PortalJoin`) back to the Main Menu by replacing morphed-width `rx * 2.15` slide travel in `TabletSlide` with a constant non-overlapping `from_rx + target_rx + 0.04 m` clearance span and disabling vertex-squashing on diagonal chevrons and whole-glyph center culling in `ClippedTabletTarget`.

## [0.214.0] - 2026-12-23

### Added
- Added polymorphic `MenuPosture` (`FreshArrival`, `ReturningTitle`, `InhabitedPause`) in `crates/client/src/menu/pause_panel.rs` and `Habitation` in `crates/client/src/menu/escape_menu/pause_deck.rs` so cold startup opens on the vertical Nostromo Main Menu (`EscapeMenu::startup_title`) with context-sensitive actions (`01 NEW WORLD` + `02 JOIN CO-OP` when empty; `01 CONTINUE <world badge>` + `02 WORLDS` + `03 JOIN CO-OP` when saved worlds exist; `01 RESUME` + `03 MULTIPLAYER` when paused in-world).
- Added `last_played_epoch` tracking in `WorldSpec` / `DiskWorldVault` (`crates/client/src/world_vault/`) and `PersistedWorldSink::enter_existing`, sorting the world roster by recency so `01 CONTINUE` and the new `--continue` CLI switch (`PortalConfig::ContinueRecent`) immediately enter the most recently played world.
- Added polymorphic `RosterFocus` with `DeleteGate` (`crates/client/src/menu/worlds/focus.rs`) enforcing two-step delete confirmation (`DELETE WORLD` -> `CONFIRM DELETE?`) that automatically disarms on row, page, or menu changes.
- Added polymorphic `ColdLaunch` strategies (`TitleLaunch`, `ContinuedLaunch`, `DirectPortalLaunch`) in `crates/client/src/launch.rs` and `MountedRealm::pan_backdrop` (`crates/client/src/session/mounted_realm.rs`) to gently pan across a living forested title planet while keeping paused in-world cameras stationary.

### Changed
- Segregated `WorldPanel` (`crates/client/src/menu/worlds/contract.rs`) into cohesive `<= 5`-method sub-traits (`WorldCatalog`, `WorldSessionLink`, `WorldControls`, `WorldStageView`), moved `CREATE WORLD` pointer/key dispatch into `WorldDraft`, and generalized `NostromoButton` badges to width-fitted `&str` labels.

## [0.213.0] - 2026-12-23

### Added
- Added reusable Pure-OOP `CommandDeck` (`crates/client/src/menu/command_deck.rs`) and `KeypadDigit` (`crates/client/src/menu/nostromo_button.rs`) unifying `W`/`S`, arrow-key, `Enter`, mouse-hover, and top-row/numpad digit shortcuts (`1`–`9`) across numbered Nostromo tablet menus (`PauseDeck`, `SettingsDeck`, `PortalFocus`, and `WorldStudio`).
- Enabled full `W`/`S`, arrow-key, and `Enter` navigation in the Settings (`01`–`05`), Flight Log (`01`–`03`), Multiplayer Hub (`01`–`04`), NAT Waiting (`01`–`03`), and My Worlds (`01`–`08`) tablet submenus, routing `&dyn PlatformSurface` through `SessionModal::handle_key` so fullscreen, UI scale, and cursor capture work seamlessly via keyboard.
- Added `SessionModal::accepts_text` gating in `crates/client/src/session/mod.rs` so pressing a digit shortcut that opens a text-entry form (`CREATE WORLD`, `JOIN CO-OP`) never leaks that digit into the newly focused input box.

### Changed
- Removed decorative numeric prefixes from buttons on text-input forms (`CREATE WORLD`, `JOIN CO-OP`) so every displayed button number (`01`–`08`) across the UI corresponds to a live keyboard shortcut, and extended `CargoPodModal` shortcuts to accept `Numpad1`–`Numpad3`.

### Fixed
- Eliminated unused-import compiler warnings in `crates/client/src/holo_slate/mod.rs` by scoping test-only re-exports (`SmokyWellSlab`, `FooterBandSlab`, `HeaderBandSlab`) under `#[cfg(test)]`.
- Guarded `StudioPanels::transition_phase` against self-transitions (`from == to`) so in-page `W`/`S` navigation preserves focus cleanly across submenu renders and viewport resizes.

## [0.212.1] - 2026-12-23

### Changed
- Flattened sequential draw-layer and assembly generic decorator towers into zero-nesting Pure-OOP Composites (`TabletLayers`, `StrutParts`, `PlinthStack`, `HullStages`, `HatchParts`, `SlabLayers`, `ShipGlyphLayers`, `ChartLayers`, `ArcLayers`, `HeadParts`, `OverlayLayers`) across `crates/world` (`cockpit_bulkhead`, `landing_leg`, `spawn_plinth`, `mcrn_dart`, `boarding_parts`) and `crates/client` (`holo_slate`, `cargo_pod`, `controls_tablet`, `attire/tray`, `attire/crown`, `orrery_hud`, `solar_chart`, `avatar/helm_optics`), removing dummy origin shells (`BlankShipCanvas`, `BlankChartLayer`, `NullStrut`, `CrownedPlinth`).
- Replaced the 7-layer spacecraft propulsion decorator tower in `crates/world/src/relief/vehicle_assembly/impulse/` with 7 explicit non-generic `ImpulsePass` objects (`HullBallastPass`, `CargoBallastPass`, `ConsoleGyroPass`, `MainBellPass`, `ScalableBellPass`, `FusionTorchPass`, `VernierAttitudePass`) driven sequentially by `CraftPropulsion` over a single shared `HullDriveContext`.
- Concealed remaining cohesive multi-layer stacks behind named 1-field Domain Envelopes (`PalmBed`, `SuctionBed`, `SuctionChute` in `crates/acoustics`; `ScenePhotometry` in `crates/engine`; `SanctuarySoil`, `SurfaceTerrainPerch` in `crates/world`; `CosmosChatMedium` in `crates/sanctuary`; `SanctuarySpawn`, `SolarSkyProjection`, `CabinSeatAllowance`, `SkyStratum`, `InertialBootDeck`, `StratumBeam`, `FirstPersonCoreArm`, `NozzleTriggers`, `ToolActionImpulse`, `FreeHandGuards`, `BandedGlassSlab` in `crates/client`), privatized nested-generic primary constructors (`ServerGpuChoice`, `ServerDisplay`, `HoloSatchelConfirm`), and flattened `SessionLaunch` modal wiring onto `Box<dyn SessionModal>`.
- Tightened Pure-OOP encapsulation in `MultiToolAvatar` (strictly private `origin` field), deduplicated `ActionBindings` across `ToolTrigger`, and separated `LaunchCosmos::new` + `SessionLaunch::with_cosmos` as clean primary constructors.

## [0.212.0] - 2026-12-23

### Added
- Upgraded the embedded Rajdhani SemiBold glyph atlas (`crates/engine/src/glyph_atlas/`) from single-channel `R8Unorm` SDF to pure-Rust Multi-Channel + True Signed Distance Field (**MTSDF**, `1024×512 Rgba8Unorm`, preserving the `2 MB` VRAM footprint) via `GlyphContour` corner/fillet coloring, `MsdfField` orthogonality-tie-broken pseudo-distances, winding-sign consistency, and opposing-channel bilinear clash healing, plus 4-channel `SdfMipChain` upload in `ShadowLutPair`.
- Added `SlabInk::fitted` and `SlabInk::width_of` in `crates/client/src/holo_slate/handheld.rs` for unified width-aware typography fitting and exact segment layout measurement without duplicated helpers.

### Fixed
- Eliminated small-glyph blur in `crates/engine/src/wgsl/free_quad.wgsl` by sampling mip 0 (`lod = clamp(log2(max(duv * 4.0, 1.0)), 0.0, 1.5)`) for all readable glyphs (`>= 4 px`), evaluating 3-channel `sdf_median(r, g, b)` with Nyquist-calibrated 4-tap RGSS anti-aliasing (`0.18 / SDF_SPREAD`), and compositing daylight halos from the true-SDF alpha channel using exact Porter-Duff Source-Over (`fill_a + halo_a * (1.0 - fill_a)`) so antialiased edges never darken.
- Lifted small Main Menu and submenu chrome typography (`MU-TH-UR` header pill, `SYS.LINK` title ribbon, `01`–`06` button numbering, `LIVE` badge, `[W/S] NAV // [ENTER] SELECT` footer, and `[ESC] BACK` submenu footer) from `SlabInk::meta` to crisp `SlabInk::row` (`0.00180 m`) / `SlabInk::body` while keeping the 3D `LiftedTabletFrame` animation and compact bezel bounds intact.

## [0.211.1] - 2026-12-23

### Fixed
- Removed the 3D wrist yaw recoil (`TabletSlide::yaw_recoil` / `SWIPE_YAW_RAD`) from `MainMenuTablet::lifted_frame` and `PauseDeck::emit_tablet` so opening or leaving menu submenus keeps the physical 3D tablet plane completely stationary while page content swipes inside the bezel.
- Kept the Settings submenu (`ModalPhase::SettingsHub`) at the exact Main Menu silhouette (`SlabContour::vertical_terminal()`) and aligned `SettingsPanel` button rows to the same `±0.124 m` column width as `PausePanel` so entering Settings no longer resizes the tablet.

## [0.211.0] - 2026-12-23

### Changed
- Restyled the Main Menu and all tablet-hosted submenus (`MainMenuTablet`, `NostromoGlassSlab`, `CrystalPlate::nostromo`, `NostromoButton`, `NostromoField`, `MainMenuHeaderSlab`, `MainMenuRibbonSlab`, `MainMenuDeckSlab`, `SubmenuRibbonSlab`, `SettingsPanel`, `BlackBoxPanel`, `PortalNostromo`, `WorldRosterNostromo`, `CreateWorldNostromo`) from phosphor green to a milky frosted blue glass tablet (`FROSTED_GLASS_GLOW = -8.35`, pale frost-blue plate, ice-white glass bevel) paired with bright cyan-slate opaque command buttons (`COBALT`, `ICE_BLUE`, `MUTED_BLUE`), dark cyan header/ribbon/footer glass capsules, and preserved amber/hazard-red semantic accents.

### Fixed
- Anchored the local save directory ignore rule in `.gitignore` to `/worlds/` so `crates/client/src/menu/worlds/nostromo.rs` is tracked and included in builds.

## [0.210.0] - 2026-12-22

### Added
- Added unified 3D hand-tablet physical reading-distance scaling (`DisplayFrame::dialog_zoom`, `DisplayFrame::dialog_canvas`, `DisplayFrame::studio_canvas`, `ReadingTabletFrame::reading_distance` / `handheld_for` / `centered_for`, and `TabletStage::human_eye`) so all 3D tablets (`MainMenuTablet`, `CargoPodPanel`, `ControlsTablet`, `SatchelTray`, `SlateProjection`, `FolioPlaque`) sit in front of the 65° human-eye lens at constant physical screen height across 720p windowed, 1080p/1440p/4K fullscreen, HiDPI, ultrawide, and `UI SCALE` settings.
- Added on-tablet horizontal swipe navigation (`TabletSlide`, `ClippedTabletTarget`, `SubmenuRibbonSlab` in `crates/client/src/menu/escape_menu/`) sliding submenus (`Settings`, `Flight Log`, `Multiplayer`, `Portal Join`, `My Worlds`, `Create World`) smoothly to the left across the Nostromo glass bezel with reverse right-swipe on `BACK`/`ESC`, subtle 3D yaw recoil, and smooth glass contour width morphing.
- Added shared 1979 Nostromo MU-TH-UR UI widgets (`NostromoButton`, `NostromoField`, `PortalNostromo`, `WorldRosterNostromo`, `CreateWorldNostromo`, `SettingsPanel::emit_nostromo`, `BlackBoxPanel::emit_nostromo`) and extracted `RealmPanels` (`crates/client/src/menu/escape_menu/realm.rs`) to keep all menu modules within 300 lines.

### Changed
- Unified `MainMenuTablet` and `CargoPodModal` onto the depth-tested `TabletStage` (`SplitStageTarget` opaque + translucent glass pass) with smooth `LiftedTabletFrame` lift-up animation and live per-frame `DisplayFrame` delivery through `SessionModal::draw_layer` and `AvatarOptics::emit_inspection_stage`.
- Decoupled viewport-edge chrome (`VersionStamp`, `BeaconHud`, `ShortcutDockHud`, `ProximityChatModal`) onto real viewport-corner anchoring scaled by `DisplayFrame::dialog_canvas()` so edge overlays stay pinned cleanly on fullscreen and ultrawide monitors.
- Updated Nostromo button code numbering (`01`, `02`, …) across the Main Menu and all tablet submenus to phosphor green (`PHOSPHOR`), keeping hazard/danger buttons (`QUIT`, `DELETE WORLD`, `CLEAR`, `CANCEL CONNECTION`) in hazard red (`HAZARD_RED`).

## [0.209.0] - 2026-12-22

### Added
- Added `NostromoGlassSlab` (`crates/client/src/holo_slate/handheld.rs`) and `CrystalPlate::nostromo` / `CrystalPlate::tinted` (`crates/client/src/holo_slate/slab.rs`) rendering a dark smoked 1979 Alien / USCSS Nostromo CRT phosphor-black glass tablet housing with phosphor-green beveled walls and edges.
- Added `ChevronCutout` (`crates/client/src/menu/pause_slab.rs`) rendering a crisp white vector `<<` focus marker matched to the uppercase height and stroke width of each button label.

### Changed
- Restyled `MainMenuTablet`, `MainMenuHeaderSlab`, `MainMenuRibbonSlab`, `MainMenuDeckSlab`, and `CommandButton` (`pause_slab.rs`, `pause_tablet.rs`) in a Ridley Scott *Alien* (1979) MU-TH-UR 6000 CRT phosphor-green, amber, and hazard-red industrial terminal palette with `MU-TH-UR // 2037` header, numbered command rows (`01`–`06`), subtle CRT scanlines without an enclosing button-group box, and a two-tone footer rendering `NAV`, `//`, and `SELECT` in pure white alongside phosphor-green key hints.

## [0.208.0] - 2026-12-22

### Added
- Added keyboard navigation for the Main Pause Menu (`PauseDeck` in `crates/client/src/menu/escape_menu/pause_deck.rs`, `PauseSelection::step_up` / `step_down`) supporting `W`/`S` and `ArrowUp`/`ArrowDown` vertical cycling with wrap-around, `Enter` activation, seamless pointer-hover focus synchronization, and `LobbyGateModal` startup guard protection (`SessionModal::reopen_pause`).
- Added `SlabContour::vertical_terminal` (`crates/client/src/holo_slate/slab.rs`) providing a compact vertical Expanse hand-terminal silhouette (`0.316 m × 0.444 m`) for single-column stacked menus.

### Changed
- Redesigned `MainMenuTablet` and `PausePanel` (`pause_panel.rs`, `pause_slab.rs`, `pause_tablet.rs`) from a wide landscape split-deck into a laterally compact vertical tablet with all 6 command buttons (`RESUME >`, `WORLDS`, `MULTIPLAYER`, `CHARACTER`, `SETTINGS`, `QUIT`) stacked in one centered column.
- Converted all Main Menu button faces, resting accent strips, and hover rims to 100% opaque unshaded UI quads (`MenuSlabPane::solid` / `emit_solid`) while preserving the surrounding translucent crystal-glass terminal shell.
- Replaced the 6-layer generic `MainMenuTablet` decorator stack with flat sequential `GlassSlab` stages (`MainMenuRibbonSlab`, `MainMenuDeckSlab`, `MainMenuButtonsSlab`) and a `<= 3`-layer shell envelope.

## [0.207.0] - 2026-12-21

### Added
- Added immutable `HighGBurden` (`crates/client/src/avatar/deck/g_load.rs`) scaling ship-deck walking stride progressively downward above `1.0 G` until pinned flat at `>= 4.5 G`, weakening jump impulse above `1.0 G` to zero at `>= 2.0 G`, and forcing high-G crouch compression at `>= 2.5 G` in `AvatarBody::step_ship_deck`.
- Added `OrbitalFleetSurvey`, `OrbitalFleetMason`, and `HullSurvey` (`crates/world/src/grid_body/orbital_ops.rs` & `hull_edit.rs`) exposing continuous ray targeting, `CockpitHatch` / `LaserBeacon` actuation, hull coating, `CraftRig` hologram previews, and solid-hull volume queries on flying and deep-space `GridBody` craft.
- Added `OrbitalTouchdown` (`crates/world/src/grid_body/touchdown.rs`) applying atmospheric/gas drag and solid-crust touchdown arrest to unpiloted free-flying `GridBody` ships so abandoned craft never fall through planets.
- Added `EvaHullGuard` (`crates/client/src/zero_g_flight.rs`) blocking exterior vacuum EVA penetration through sealed spacecraft hulls while allowing clean entry through open hatches.
- Added `SPACE_ARCHITECTURE_ROADMAP.md` documenting the remaining space/spacecraft architectural checklist and 5-stage Pure-OOP target roadmap.

### Changed
- Enabled true weightless `0 g` cockpit floating when engines are cut (`MagBootGrip::Disengaged` default in `ShipDeckFrame::advance`) with controlled `Space` ascent and `Shift` descent (`LocomotionOrder::vertical_thrust`, `BallisticFloat`).
- Wired `WorldEarthworks::park_body_state` and `WorldFact::GridBodyState` across `ChronicledPlanet`, `FleetLedger`, `FleetReplayWorld`, `SettledFactStream`, `WardedPlanet`, and `RemoteLink` so moving/burning orbital ships persist their 6-DOF `linear_vel`, `angular_vel`, and `proper_accel` across WAL reboots and multiplayer sync.

### Fixed
- Fixed deep-space cockpit horizon thrashing (`EmbodiedAvatar::step_motion`, `AvatarBody::active_deck_up`), bulkhead plates erroneously mounting as passenger seats (`VehiclePart::passenger_seat_slot`), `0.04 m` horizontal layer-seam wall gaps (`VehiclePart::solid_at`), diagonal/fast-step wall clipping (`HullCabinWalls`), and ceiling-to-roof deck teleporting (`HullDeckFloor`).
- Fixed vacuum EVA walking on invisible planetary floors (`ZeroGFlight`, `PedestrianStride`, `HelmedCraft::orbital_at`) and added `wheel_ground_lift` alignment to `HullSurvey` / `HullMason` to eliminate the `0.88 m` vertical build/harvest offset on spacecraft with landing gear.
- Fixed `OrbitalFleetWorld::reconcile_cosmic_frame` dropping `vel_shift` across `CosmicFrame` transitions and added Gram-Schmidt re-orthogonalization to `VehicleAxes::rotated` to prevent long-term axis shear drift.

## [0.206.0] - 2026-12-21

### Added
- Replaced the opaque Main Pause Menu card with a 3D animated Expanse Split-Deck crystal-glass handheld tablet (`MainMenuTablet`, `MainMenuHeaderSlab`, `MainMenuRibbonSlab`, `MainMenuTelemetrySlab`, `MainMenuButtonsSlab`, `EscapeOverlay`) featuring rectangular translucent touch buttons, an upper dark obsidian command ribbon with integrated `RESUME >`, a lower-right cobalt telemetry card housing `QUIT`, smooth upward `TabletPresentation` lift animation, and 1:1 `AspectCanvas`-aligned perspective projection across 4:3, 16:9, and ultrawide viewports.
- Added the unified `CubeLogoSlab` `GlassSlab` decorator (`crates/client/src/holo_slate/cube_logo.rs`) stamping the 120°-symmetric isometric wireframe Low-Cube emblem (6 outer edges, 3 Y-spokes, 3 symmetrically detached inner L-chevrons) in frosted silver-ice etched-glass tint in the top-right corner of all 5 handheld tablets (Main Menu, Inventory, Crafting, Controls/Help, and Cargo Pod).
- Added the pure isometric wireframe cube vector game logo (`docs/images/logo.svg`) and embedded it at the top of `README.md`.

### Changed
- Unified top-right tablet emblems on `CubeLogoSlab`, removing the legacy circular `InventoryEmblemSlab` and `EmblemSlab` decorators and adjusting Crafting tab spacing and Cargo Pod header alignment for clean logo clearance.
- Added `ScreenBounds::transfer` and updated `PausePanel` to derive its 6 button hitboxes directly from the Split-Deck tablet plane geometry as a single source of truth.

## [0.205.0] - 2026-12-19

### Added
- Upgraded the Solar System Hologram Map (`[M]`) to an interactive true 3D perspective orbit chart (`ChartCamera`, `BeaconPulse`, `ChartPen`) composed via a 6-layer `ChartLayer` decorator chain (`ChartLegendLayer<RocketBeaconLayer<TrajectoriesLayer<CelestialBodiesLayer<EclipticGridLayer<ChartFrameLayer>>>>>`) in `crates/client/src/menu/solar_chart/`.
- Added a blinking `2.2 Hz` 3D rocket beacon (`RocketBeaconLayer`) with an expanding pulsing sonar ring, 3D nose-aligned directional chevron, instantaneous velocity vector tick, vertical 3D ecliptic altitude drop-stems along bodies and trajectories, directional trajectory chevrons, and a bottom-left live color legend.
- Added 3D map orbit controls: mouse drag for 3D azimuth/elevation orbit, `WASD`/Arrow keys to pan across the ecliptic plane, `Space`/`Ctrl` for vertical focus pan, `Q`/`E` to yaw-rotate, `C` to recenter on the ship, and `R` to reset the 3D angle.
- Added the `HudLegendSlab` `GlassSlab` decorator (`crates/client/src/menu/controls_tablet.rs` & `controls_slate.rs`) rendering a color-coded spacecraft Nose-Cam HUD vector legend (`AIM: COURSE LEAD`, `BRAKE: RETRO STOP`, `(O) VEL: PROGRADE`, `(X) RETRO: BACK DRIFT`) on the `[H]` Controls glass tablet.

### Changed
- Clarified Nose-Cam flight-director vector labels and color separation across `ProgradeDriftOverlay` (`VEL … M/S` green vs. `RETRO … M/S` orange), `BurnMagnetOverlay` (`AIM COURSE` gold vs. `BRAKE BURN` orange-red), and `CourseAlignmentOverlay` (`STEER TO AIM … DEG` / `FLIP TO BRAKE … DEG`) using polymorphic `BurnVector::field_caption` and `BurnVector::alignment_callout` without string inspection.
- Encapsulated all `ActiveChart` fields strictly privately and replaced duplicated `Spacecraft` shortcut rows on the `[H]` Controls tablet with a clean overlap-free 10-row layout.

## [0.204.0] - 2026-12-19

### Added
- Added persistent borderless Fullscreen mode (`F11`, `Alt+Enter`, `ESC -> SETTINGS -> DISPLAY`, CLI `--fullscreen` / `--windowed`) and user-configurable `UI SCALE` (`100%` / `125%` / `150%`) persisted in `display.toml` via the Pure-OOP `DisplayChoice` decorator chain (`ArgumentDisplay<FileDisplay<WindowedChoice>>`), `DisplayProfile`, and `DisplayDeck` (`crates/client/src/surface/`).
- Added immutable `DisplayFrame` (`width_px`, `height_px`, `scale_factor`, `ui_scale`, `reconciled_aspect`) enforcing a legible `12 dp` HUD cap-height floor on `720p` and HiDPI viewports while preserving DPI & scale across resizes, paired with `AspectCanvas` keeping 16:9 menus unstretched and click-aligned on `3440 × 1440` ultrawide and narrow `4:3` windows.
- Added Pure-OOP typography and atlas decorators: `CachedAtlas<A>` (`OnceLock`-backed `GlyphMetricTable` in `KerningAtlas<CachedAtlas<TrueTypeSdfAtlas>>`, eliminating per-frame `Face::parse`), `SdfMipChain` (`5`-level mipmapped `glyph_sdf_atlas_2048x1024`), `TextInk`, `FittedInk<I>`, `PivotScaleTarget<'a>`, and `HaloInkTarget::hud`.
- Expanded the `128`-slot TrueType SDF glyph atlas with 33 extended Latin-1 and technical HUD glyphs (`ä`, `ö`, `ü`, `ß`, `Ä`, `Ö`, `Ü`, `°`, `•`, `×`, `±`, `—`, `–`, `…`, `€`, `§`, `µ`, etc.) and raised `SDF_SPREAD` to `0.12` with isotropic `duv` and gamma-compensated coverage in `crates/engine/src/wgsl/free_quad.wgsl`.
- Documented the complete root-cause display, typography, swapchain, focus, and UI layout audit in `DISPLAY_UI_AUDIT.md`.

### Changed
- Encapsulated `wgpu` swapchain reconciliation inside `SwapChainState` (`SurfaceGrant::Suspended | Ready`, strictly private fields, I/O-free `WgpuPlatformSurface::new` constructor) and replaced raw modifier tuples in `StageOverlay` with `ModifierKeys`.
- Switched spacecraft nose/belly HUD captions (`HudPen`, `AvionicsPanelOverlay`, `MasterCautionOverlay`, `FlipBurnOverlay`, `ViewfinderHud`, `CompassRingOverlay`, `TargetTagOverlay`, `PropulsionArcsOverlay`, `WireframeShipCard`, `EngineBootOverlay`) to 1:1 `PixelStamp::metric` + `FittedInk` + `HaloInkTarget::hud` with collision-free vertical bands and clamped narrow-window box scaling.

### Fixed
- Fixed `Quad::map_vertices` (`crates/world/src/quad.rs`) and `SquareScreenTarget` (`crates/client/src/photo_plate/exposure.rs`) so tilted Polaroid photos and Flight-Log sheets preserve SDF `glow` and use real viewport aspect, and switched `PhotoPlate::sample_mosaic` to a centered 4:3 crop.
- Fixed `ControlLayout` (`crates/client/src/menu/settings/mod.rs`) with `ColumnSlots` (balanced `3 × 9` grid) so all 27 keybindings remain cleanly inside the panel frame without overflowing.
- Fixed swapchain/depth-attachment desync on `Resized` / `ScaleFactorChanged` / minimized (`0 × 0`) / `Outdated` frames and cleared held triggers, `ModifierKeys`, hand actions, and cursor grab on `WindowEvent::Focused(false)`.
- Fixed ultrawide horizontal stretching on crosshair (`ScreenPoint::emit_crosshair_for_aspect`), High-G/cardiac tunnel vision (`HighGStrain::emit_tunnel_vision_for_aspect`, `VitalStrain::emit_vignette_for_aspect`), and bottom-right `[H]elp` dock (`ShortcutDockHud::emit_for_aspect`).

## [0.203.2] - 2026-12-18

### Changed
- Centralized `MIN_CRAFT_MASS`, `MAX_THRUST_ACCEL`, `MAX_FUSION_ACCEL`, and `MAX_KEEL_FUSION_ACCEL` in `crates/world/src/relief/vehicle_assembly/impulse/mod.rs` and re-exported them to `readiness.rs`, removing duplicated propulsion constants.

## [0.203.1] - 2026-12-18

### Fixed
- Opened Epstein acoustic gain (`0.66 -> 0.88`) and pitch-rate (`1.04 -> 1.16`) headroom above `100%` throttle in `HullDriveDemand::apply_to` (`crates/acoustics/src/deck.rs`) so `101..150%` overdrive burns sound audibly distinct from nominal thrust without clipping.
- Blocked opening the satchel inventory (`ControlAction::Satchel`) in `EmbodiedAvatar::dispatch_trigger` (`crates/client/src/avatar/embodied/optics.rs`) while connected to an exterior rocket camera (`hull_camera_lens().is_some()`), allowing inventory access only after disconnecting from the camera feed.

## [0.203.0] - 2026-12-18

### Added
- Added accelerating pre-blackout cardiac heartbeat warning cues (`HighGStrain::warning_beat`, `AvatarPosture::strain_warning_beat`, `AvatarBearing::thump_strain_pulse`) triggered once cumulative G-burden reaches `>= 0.50` during seated or standing-deck high-G exposure, warning pilots before irreversible G-LOC collapse.

## [0.202.6] - 2026-12-18

### Fixed
- Propagated live ship proper acceleration to seated passengers (`PassengerBerth::proper_g_load` & `VehiclePilot::proper_g_load`) and standing ship-deck crew (`DeckStep::Aboard` & `AvatarBody::step_ship_deck`), raised `DeckFrame::thrust_from_pose` ceiling to `162.0 m/s²`, and preserved lingering high-G strain on dismount via `AvatarPosture::stand_up_recovering`.

## [0.202.5] - 2026-12-18

### Fixed
- Expanded `PilotOrder::pose_motion` and `from_pose_motion` vertical throttle bounds from `[-1.0, 1.0]` to `[-1.0, 1.6]` (`crates/world/src/relief/vehicle_assembly/impulse/order.rs`) so `101..150%` Epstein overdrive burns propagate losslessly through `CraftPose` to exterior plumes and multiplayer craft sync.

## [0.202.4] - 2026-12-18

### Fixed
- Derived live rocket `proper_g` in `RocketDrive::advance` (`crates/client/src/drive/rocket/mod.rs`) from the actual non-gravitational velocity delta after `NozzleThrustStep` tapering, `AtmosphericEntryStep` aerobraking, and `TouchdownStep` impacts, capturing real reentry and crash G-loads while eliminating ghost G-loads at `MAX_FUSION_SPEED`.

## [0.202.3] - 2026-12-18

### Fixed
- Placed `FusionTorchStage` before `VernierAttitudeStage` in `CraftBlueprint::sample_loaded_impulse` (`crates/world/src/relief/craft_entity/blueprint/mod.rs`) so vertical RCS horns properly suppress during active Epstein burns, matching `rcs_demands` and eliminating phantom upward RCS thrust.

## [0.202.2] - 2026-12-18

### Fixed
- Coupled automatic `CrashCouch` Juice infusion in `ReactorOverdrive::advanced` (`crates/client/src/drive/rocket/overdrive.rs`, `controls.rs` & `mod.rs`) to live `proper_g > COUCH_BASE_G` (`8.5 G`) as well as overdrive overload, resolving the paradox where `100%` nominal `11.0 G` burns lacked Juice while `110%` overdrive engaged it.

## [0.202.1] - 2026-12-18

### Fixed
- Wired `AvatarSight::advance_lens` into `EmbodiedAvatar::step_motion` during vehicle driving and removed the idle-FOV tug-of-war in `crates/client/src/avatar/sight.rs` so high-G FOV narrowing actively engages during rocket flight and relaxes cleanly after thrust cutoff.
- Added a dead-man engine cutoff (`CraftDrive::cutoff_engine`, `RocketDrive::cutoff_engine`, `HelmTrim::cutoff_engine`, `SpaceKinematics::with_zero_proper_g`) invoked on `EmbodiedAvatar::advance_blackout` and `park_craft` so abandoned rockets coast ballistically at `0 G` after pilot G-LOC death instead of accelerating indefinitely.

## [0.202.0] - 2026-12-18

### Added
- Added cumulative lethal high-G physiological strain (`HighGStrain::burden` & `collapsed()`) in `crates/client/src/posture/high_g.rs` and `posture/mod.rs` with nonlinear overload dosing above `onset_g`, sub-threshold recovery, escalating crimson tunnel vision, and automatic `AvatarPosture::perish()` G-LOC collapse triggering cardiac blackout in `MortalMotor` (`crates/client/src/avatar/mortal_motor.rs`, parking the helmed craft via `AvatarCondition::park_craft` before Earth respawn).
- Added `HIGH_G_BURN_PLAN.md` tracking the Expanse high-G propulsion, physiological stress, and cockpit HUD implementation checklist.

### Fixed
- Scaled hull-width `HalfSlab` Epstein `FusionTorch` thrust (`WIDE_FUSION_TORCH_THRUST = 5_600.0` in `crates/world/src/relief/vehicle_assembly/impulse/mod.rs` & `part/propulsion.rs`) while keeping compact 1-cell `FullCube` torches at `360.0`, enabling the `MCRN DART` to reach `11.0 G` at `100%` nominal throttle and `16.5 G` at `150%` overdrive instead of stalling at `1.6 G`.
- Separated crosshair emission from physiological vignettes (`VitalStrain::emit_crosshair_at`/`emit_vignette`, `AvatarPosture::emit_crosshair_at`/`emit_vital_overlay`) and emitted `emit_vital_overlay` as the outermost layer in `CockpitConsole::emit_hud` (`crates/client/src/avatar/berth/console.rs` & `helm_optics.rs`), ensuring high-G tunnel vision and cardiac blackout render above all rocket HUD and shortcut overlays.

## [0.201.2] - 2026-12-18

### Fixed
- Scaled the rocket thrust arc across `0..150%` during `OverdrivePhase::Overdrive` via `OverdrivePhase::ceiling_fraction` and the `NominalTickLayer` `ArcLayer` decorator (`crates/client/src/drive/rocket/overdrive.rs` & `crates/client/src/menu/orrery_hud/propulsion_arcs.rs`) so pushing thrust from `100%` to `150%` visibly grows the arc past the `100%` safety tick.
- Tuned overdrive thermal buildup (`25 s` bare at `150%`, `+25%` cooling per `ThermalFin` up to `75 s` with 8 fins) and concealed 4 internal `ThermalFin` cooling modules inside the hollow drive belly of `McrnDartBlueprint` (`crates/world/src/relief/craft_entity/blueprint/mcrn_dart/sections.rs`, ~`50 s` overdrive out of the box).
- Derived seated cockpit facing in `DedicatedSeatPerch` (`crates/world/src/relief/craft_entity/perch.rs`) directly from the `CrashCouch`/`CrewBerth` block's `WedgeHeading` instead of `CraftPose::heading()`, ensuring pilots always face the cockpit monitor regardless of parked craft heading.

## [0.201.1] - 2026-12-18

### Fixed
- Refactored Epstein overdrive throttle handling around immutable `ThrustDemand` and the `AdjustableThrottle` interface (`crates/client/src/drive/rocket/throttle.rs` & `overdrive.rs`) so pressing `O` unlocks the reactor throttle ceiling (`100% -> 150%`) without jumping current thrust, smoothly clamps back to `<= 100%` on disengage, and drives core heating strictly proportional to actual overload above `100%` (cooling instead of overheating when armed at or below nominal thrust).
- Eliminated HUD double-scaling and `1.0` clamping on `FusionTorch` jets by feeding `PilotOrder::fusion_throttle` into `ExhaustJet` with lossless `0..=255%` (`1%`) quantization (`crates/world/src/relief/craft_entity/blueprint/wire_primitives.rs` & `part/propulsion.rs`), removing `OverdrivePhase::throttle_scale` from `PropulsionArcsOverlay` (`crates/client/src/menu/orrery_hud/propulsion_arcs.rs`), and aligning `RigidImpulse::overdrive_fusion_velocity_delta` to `1.50×`.

## [0.201.0] - 2026-12-18

### Added
- Added *The Expanse*-style Epstein Drive Overdrive toggled via `O` (`ControlAction::DriveOverdrive`) composed via the `OverdriveThrottle<ThrottleLever>` `DriveThrottle` decorator (`crates/client/src/drive/rocket/overdrive.rs` & `throttle.rs`) with polymorphic `ReactorRegime` (`Nominal`, `Overdrive`, `Scram(cooldown)`), `1.50×` magnetic-nozzle throttle (`PilotOrder::fusion_throttle`) and `1.45×` high-G acceleration envelope (`RigidImpulse::overdrive_fusion_velocity_delta`, `PropulsionEnvelope` in `crates/client/src/drive/space_step.rs`).
- Added reactor core thermal buildup with `ThermalFin` radiator cooling scaling (`VehicleAssembly::thermal_fin_count`), automatic `4 s` Emergency SCRAM cutoff on overheat, and automatic `CrashCouch` "Juice" infusion raising pilot G-onset live from `8.5 G` to `13.5 G`.
- Added the `ThermalArcLayer<L>` `ArcLayer` decorator in `PropulsionArcsOverlay` (`crates/client/src/menu/orrery_hud/propulsion_arcs.rs`) projecting reactor core heat, `OVR` / `150%` / `SCRAM` states, and `JUICE` G-limit shifts directly onto the existing left/right rocket-camera compass arcs with zero added HUD clutter in nominal flight.

## [0.200.0] - 2026-12-18

### Added
- Extracted the reusable `BootFrameOverlay<O>` `OpticOverlay` decorator and zero-allocation `FadedQuadTarget` (`crates/client/src/menu/orrery_hud/panel_frame.rs`) so both the bottom-left rocket schematic (`HullSchematicHud` / `WireframeShipCard`) and bottom-right `AvionicsPanelOverlay` animate expanding 4-corner brackets and smooth inner fade-in in lockstep during `EngineIgnition::Booting`.
- Added concentric dual-track `THRUST` (left, inner brake-demand track) and `G-LOAD` (right, inner biological G-reserve track) HUD arcs flanking the central compass ring via `PropulsionArcsOverlay` (`crates/client/src/menu/orrery_hud/propulsion_arcs.rs`) composed from `ArcLayer` decorators (`ArcCaptions(ThresholdTickArc(InnerTrackArc(SegmentedArc(ArcRail))))` in `crates/client/src/menu/orrery_hud/curved_arc.rs`).
- Added diegetic `TargetRangeTagOverlay` (distance + radial `CLS` closing rate directly beneath 3D target-lock brackets in Nose Cam) and `BellyAltitudeTagOverlay` (altitude + sink rate beneath the Belly-Cam touchdown marker) in `crates/client/src/menu/orrery_hud/target_tag.rs`.

### Changed
- Redesigned active rocket bell nozzles and exhaust plumes (`crates/client/src/menu/orrery_hud/wire_stage.rs` & `wire_ship.rs`) into monochromatic 129° HUD phosphor-green vector cones with crisp rim edges, Mach/graduation ribs, and a white-hot phosphor throat core.
- Removed the obsolete straight vertical `BoresightTape` range bar (`spine.rs`, `standoff.rs`, `scale_decorators.rs`, `RangeTapeOverlay`) and detached side thrust/G-load bars so the center HUD stays clean and geometrically unified around the compass ring.

## [0.199.1] - 2026-12-18

### Fixed
- Persisted explicit `SurvivorLocus` and polymorphic `SurvivorStance` (`Pedestrian` / `Helmed { craft, optic_channel }`) with Tell-Don't-Ask `StancePort` dispatch (`crates/world/src/survivor/stance.rs`), replacing blind raycast helm guessing in `HelmReboardLanding` with deterministic `board_craft_by_id` re-boarding that restores the exact MCRN Dart cockpit seat and active Nose/Belly optic channel across reloads.
- Separated live tick `note()` updates from binding shutdown `seal()` checkpoints across `SurvivorStore`, `HostSurvivor`, `LoopbackPlanet`, `SanctuaryHost`, and `SessionStage` (`seal_world_presence`), eliminating the `SurvivorDraft::Settled` bug that silently dropped final checkpoints on quit or world transitions.
- Extracted the `ThrottledSurvivors` decorator (`crates/sanctuary/src/survivor_ledger/throttled.rs`) comparing live movement against the last persisted disk watermark rather than frame-overwritten RAM, and added automatic startup WAL compaction to `DiskVaultSurvivors::replay_and_open` (`crates/sanctuary/src/survivor_ledger/vault.rs`).
- Removed duplicate parking in `SimKernel::park_registered_craft` (`crates/sanctuary/src/sim_kernel/mod.rs`).

## [0.199.0] - 2026-12-18

### Added
- Synthesized 1980s/90s retro-PC power-on (rocker switch clack, fan/HDD spindle spin-up, floppy stepper seek chatter, RAM relay clicks, BIOS POST beep) and power-down acoustic waveforms in `RetroPcBoot` (`crates/acoustics/src/retro_boot.rs`).
- Added polymorphic `EngineIgnition` (`Offline`, `Booting(elapsed)`, `Online`) in `crates/client/src/drive/rocket/ignition.rs` toggled via `X`, gating all main and RCS nozzles — including cam-view `MouseStick` deflection — while the engine is offline or booting.
- Added frameless center OS boot-log scrolling and the isometric **Low Cube** vector logo on POST completion (`EngineBootOverlay` in `crates/client/src/menu/orrery_hud/engine_boot.rs`), paired with smooth HUD fade-in (`VectorTraceTarget` in `crates/client/src/menu/orrery_hud/vector_trace.rs`).
- Added the bottom-right `AvionicsPanelOverlay` (`crates/client/src/menu/orrery_hud/avionics_panel.rs`) displaying flush-left labels and flush-right values (`FLIGHT COMP`, `ENGINE`, `GEAR`, `OPTIC`) with 4 corner brackets expanding outward from the box center on engine startup.
- Added the `HullDetailLayer` `ShipGlyph` decorator (`crates/client/src/menu/orrery_hud/hull_detail.rs`) enriching the bottom-left rocket schematic with a pointed nosecone fairing, pitot mast, twin viewport slits, longitudinal stringers, interstage truss bracing, and swept tail fins, plus cooling rings on engine bells and cardinal vents on RCS pods (`wire_stage.rs`).
- Added the fighter-style `BoresightReticleOverlay` (`crates/client/src/menu/orrery_hud/boresight_reticle.rs`) and `PixelStamp::emit_left` / `emit_right` NDC alignment helpers (`crates/client/src/menu/glyph.rs`).

### Changed
- Unified the entire spacecraft flight HUD (rocket schematic, `THRUST`/`G-LOAD`/`SPEED` gauges with graduation ticks, `AVIONICS` panel, `CompassRingOverlay`, `ProgradeDriftOverlay`, `BoresightReticleOverlay`, `MouseStickOverlay`, `ViewfinderHud` camera strip, and `TargetLockOverlay`/`FlipBurnOverlay`) onto the monochromatic 129° Head-Up Display phosphor-green `PhosphorTone` palette.
- Removed the prominent top-center `FLIGHT COMPUTER` banner and floating zoom badge from `ViewfinderHud` / `HelmOptics` in favor of the bottom-right `AVIONICS` status frame.

## [0.198.0] - 2026-12-17

### Added
- Implemented the Nose-Cam propulsion telemetry HUD as composable `ShipGlyph` decorators (`SpeedReadoutLayer(GLoadBarLayer(ThrustBarLayer(...)))` with `GaugeWell` in `crates/client/src/menu/orrery_hud/thrust_telemetry.rs`), replacing the legacy `STEER` arrow and decorative attitude rings with a `THRUST` bar (`0-100%` / `MAX` cap + brake target tick), live biological `G-LOAD` bar with seat-tolerance threshold (`4.0 G` / `8.5 G` in `CrashCouch`), and stationary `SPEED` readout.
- Added the polymorphic `BrakePhase` braking assistant (`crates/client/src/drive/brake_phase.rs`), `BrakeCueOverlay` (`crates/client/src/menu/orrery_hud/brake_cue.rs`), and `BrakeLineScale` (`crates/client/src/menu/orrery_hud/scale_decorators.rs`) projecting physical stopping-distance lines and self-explanatory traffic-light braking cues (`BRAKE IN ...`, `TURN TO BRAKE`, `BRAKE NOW` / `BRAKING OK`, `TOO FAST - MAX BRAKE`) onto the Nose-Cam HUD.
- Added virtual mouse-joystick spacecraft steering via `MouseStick`, the `MouseFlightControls` `KeyboardControls` decorator (`crates/client/src/controls/mouse_stick.rs`), and `MouseStickOverlay` (`crates/client/src/menu/orrery_hud/mouse_stick.rs`), paired with continuous `W`/`S` throttle-lever control (`ThrottleLever` in `crates/client/src/drive/rocket/throttle.rs`) and instant `X`-key cutoff (`0%`).
- Implemented Pure-OOP `WorldLanding` decorators (`HelmReboardLanding(ManifestLanding(CheckpointLanding(SpawnPlinthLanding)))` in `crates/client/src/avatar/landing.rs`) restoring a survivor's saved `CosmicFrame`, 3D space/surface checkpoint, and parked `FlightConsole` seat across local world reloads and multiplayer reconnects.

### Changed
- Removed free camera gimbal pan/tilt (`ConeLook`) from spacecraft hull cameras so Nose, Belly, and Flank optics stay boresight-locked while mouse movement steers the craft with a `0.14` deadzone and smooth quadratic curve to eliminate RCS thruster flicker.
- Removed `Space` from rocket main thrust so `W`/`S`/`X` form the single unambiguous throttle control.
- Updated `BurnMagnetOverlay` and `CourseAlignmentOverlay` to traffic-light non-jargon guidance (`ON TARGET`, `AIM`, `TURN ... DEG`, `BRAKE`).

## [0.197.0] - 2026-12-17

### Changed
- Replaced the framed, camera-rotating 3D bottom-left wireframe box on rocket cameras with a frameless, static upright 2D MCRN holographic ship schematic (`crates/client/src/menu/orrery_hud/holo_hull.rs`, `wire_ship.rs`, `wire_stage.rs`, `hull_channels.rs`), featuring a two-tone translucent ice-blue hull profile, vertical centerline spine, and front/back equatorial attitude ellipse.
- Refactored the ship schematic renderer into a Pure-OOP `ShipGlyph` decorator chain (`SteerVectorLayer(ExhaustPlumesLayer(FrontAttitudeArc(ThrusterStationsLayer(HoloHullLayer(AttitudeSpine)))))`), removing `view_proj` rotation coupling, boolean mode flags, and static helper methods.
- Scaled down RCS vernier plumes, main drive cones, and pod diamonds in `SchematicStage` so active steering jets read as crisp, proportional gas puffs instead of oversized flares.

## [0.196.6] - 2026-12-17

### Fixed
- Eliminated sequential bright/dark sky-cubemap face flashing when panning the rocket Nose View Camera by decoupling offscreen monitor rendering from sky-LUT baking: split `LutSkyFirmament` into the stateless read-only `VaultBackdrop` core and the `BakedSkyFirmament<S>` `SkyFirmament` decorator (`crates/client/src/firmament/lut_sky.rs`), added `GraphicPipeline::render_monitor` (`crates/engine/src/lib.rs`, `crates/client/src/diurnal_pipeline/mod.rs`) wired into `PreviewAtlas` (`crates/client/src/preview_strip.rs`), and removed `for_pass_camera` from `VaultEphemeris` and `AtmosphericShell`.
- Encapsulated cubemap cache invalidation in `SkySignature` implementing `CubemapKey` (`crates/client/src/firmament/lut_sky.rs`), hashing quantized altitude, `PlateauZenith` orientation, optics, and 3D `sun_dir` so camera switches, rocket ascents, and cube-edge crossings rebake all 6 sky faces atomically, while failing fast on mutex poisoning.
- Added the `TroposphereEnvelope<C>` `AirCatalog` decorator and `NearestEnvelope<C>` (`ShellHorizon`) collaborator (`crates/client/src/rayleigh_shell/catalog.rs`, `planets.rs`), ensuring Earth's optical Rayleigh shell encloses its `CloudStratum` Cirrus ceiling so small-world (`size = 1`) launchpad rockets and clouds remain inside the blue daytime atmosphere instead of poking into vacuum.

## [0.196.5] - 2026-12-17

### Fixed
- Enabled mouse-click seating directly onto `CrashCouch` (and `CrewBerth`) seats in rocket cockpits (such as World 2's MCRN Dart) without requiring the `F` (`Sit`) key.
- Replaced the legacy `ExplicitSeatAllowance` (which checked `VehicleAssembly::crash_couch_equipped()` on an empty-parts perched assembly and only fell back to `BlockMedium::CrewBerth`) with the Pure-OOP `MediumSeat` decorator chain (`DedicatedMediumSeat(DedicatedMediumSeat(NoMediumSeat, CrewBerth), CrashCouch)`) bridged by `AimedSeatAllowance` (`crates/client/src/avatar/berth/seat_allowance.rs`), removing the unused `VehicleAssembly` coupling from `SeatAllowance::admits` and short-circuiting `CockpitSeating::perch` before calling `world.board_vehicle(..., false)`.

## [0.196.4] - 2026-12-17

### Performance
- Precomputed bottom-footprint sole indices (`sole_indices`) per `(ox, oy)` column in `HullDigest` (`crates/world/src/relief/craft_entity/blueprint/digest.rs`) so `PosedHull::visit_soles` probes only ground-contact columns instead of all ~360 parts on vertical rockets.
- Introduced the polymorphic `PadContact` enum and `ContactStep` contract (`crates/client/src/drive/space_step.rs`), allowing `PadStictionStep` (`2` fields) and `HelmChart::sync_flight` to reuse `TouchdownStep`'s crust contact and grounded `TouchdownTrace::grounded` state without redundant 120 Hz terrain/ephemeris scans.
- Evaluated `pre_flight.resolve(dt)` once per tick (via `impl SpaceStep for SpaceState`) and passed the pre-sampled `RigidImpulse` directly to `NozzleThrustStep` and `GyroStep`, cutting 120 Hz rocket physics CPU overhead and restoring smooth camera mouse panning toward the ground.

## [0.196.3] - 2026-12-17

### Fixed
- Eliminated lateral drift on rockets standing off-center on Earth (and cubic planet faces/corners) by replacing the spherical crust-band gravity branch in `SolarEphemeris::gravity_accel_at` with the Pure-OOP `BodyPull` contract (`SphericalPull` leaf + `CubicCrustPull<P>` decorator in `crates/world/src/celestial/body_pull.rs`), applying `BeveledGravity` face-normal acceleration inside the Chebyshev crust band and blending smoothly into radial `GM / r²` orbital gravity.
- Added the `PadStictionStep<S>` `SpaceStep` decorator and `PadGrip` Coulomb friction law (`crates/client/src/drive/pad_stiction.rs`) wrapping `TouchdownStep` in `RocketDrive`, locking standing rockets to exact `0` velocity and anchored horizontal coordinates against residual lunar/tidal pull while preserving swift hydraulic skid braking and clean liftoff.

### Removed
- Removed the legacy `32.0 m` hard-cutoff offworld gravity override from `OffworldGravity::apply_pull` (`crates/world/src/celestial/heliosphere/gravity.rs`) and the ad-hoc viscous tangential damping from `TouchdownStep` (`crates/client/src/drive/space_step.rs`).

## [0.196.2] - 2026-12-17

### Fixed
- Omitted the Slot-0 3D Intercom helmet bust and frame in exterior camera view on spacecraft equipped with a 3D cockpit flatscreen (such as the MCRN Dart with 2 exterior cameras in World 2), aligning live preview tiles and HUD frames strictly to the exterior camera channels.

### Refactored
- Replaced the getter-based `CameraFeed` DTO and duplicated `cockpit_screen_feed().is_some()` branches across `CockpitConsole`, `HelmOptics`, `ViewfinderHud`, and `PreviewAtlas` with the Pure-OOP `StripDeck` contract (`CameraStrip` + `IntercomStrip<S>` decorator + stack-allocated `BoundStrip` in `crates/client/src/menu/viewfinder/strip.rs`), `FlipBurnOverlay<O>` / `ChannelStripOverlay<O, D>` `OpticOverlay` decorators (`crates/client/src/menu/orrery_hud/overlays.rs`), and the polymorphic `IntercomPortrait` enum replacing nested `Option<Option<(f32, f32)>>`.

## [0.196.1] - 2026-12-16

### Fixed
- Replaced the implicit `v_glow >= 0.55` hologram-flicker heuristic in `crates/engine/src/wgsl/free_quad.wgsl` with an explicit opt-in `HologramProjection<T>` `MeshTarget` decorator (`crates/world/src/quad.rs`) carried via the previously unused `FreeQuad::color_pad[3]` (`@interpolate(flat) holo`) GPU slot (`0` extra VRAM), stopping physical glowing yellow/blue blocks (`GoldOre`, `SpawnStone`, `OriginStone`, `VehicleBlueprint`, `CabinLight`, MCRN cockpit tablets, `AircraftEngine`, `CantileverRig`, `VaultGeometry`) and 3D `CloudVeil` fog from flickering like holograms.
- Prevented `QuadBatch` (`crates/engine/src/quad_batch.rs`) from packing holographic quads into static `PackedQuad`s, excluded holograms from `LuminanceHarvestTarget` while routing them exclusively to `HoloAuraTarget` (`crates/engine/src/lighting.rs`), and enforced `@interpolate(flat)` on both `glow` and `holo` in `FlatGlowWgsl` via `FlatLocationMember` (`crates/engine/src/wgsl/mod.rs`).

### Removed
- Removed the legacy opt-out solid-glass workarounds (`crates/engine/src/solid_glass.rs`, `crates/client/src/holo_slate/solid_glass.rs`, `SteadyInkTarget`, `SteadyPaneTarget`, `SteadyRadianceTarget`, `SOLID_RADIANCE`, `SOLID_GLASS_SHIFT`, `SOLID_INK_MARK`) now that physical surfaces are steady by default.

## [0.196.0] - 2026-12-16

### Changed
- Replaced additive `VitrifiedBasalt` block-stacking during `FusionTorch` liftoff with the Pure-OOP `SurfaceScorch` decorator chain (`BlastFootprint(RefractoryPadGuard(InPlaceVitrification))`) in `crates/client/src/drive/rocket/vitrification.rs`: unshielded natural ground now vitrifies flush in-place without extruding vertical towers into the air, while refractory launchpads (`CarbonSilicate`, `TitaniumHull`, `VitrifiedBasalt`, `OriginStone`, rigs, and beacons) completely withstand plasma exhaust.
- Replaced boolean-flag tuples and 3D `(x, y, z)` scorch ring deduplication in `FlightResidue` (`crates/client/src/drive/rocket/residue.rs`) with the polymorphic `PendingSite` state enum and planar column tracking.

## [0.195.0] - 2026-12-16

### Added
- Added 3D ship-local hull confinement via the `HullCabinWalls<M: DeckMotion>` decorator (`crates/client/src/avatar/deck/cabin_walls.rs`) and `HullVolume` / `VesselDeck::craft_local_solid` (`crates/world/src/relief/craft_entity/deck.rs`, `vehicle_assembly/part/mod.rs`, `grid_body/fleet.rs`), blocking crew from walking or floating through spacecraft bulkheads, ceilings, and sealed `CockpitHatch` doors while permitting EVA through open hatches.
- Added Newtonian frame-handoff velocity inheritance (`DeckStep::Disembarked` → `GravitationalFlight::inherit_velocity` → `ZeroGFlight` `EvaTrajectory::FreeFall`) so astronauts exiting a moving spacecraft inherit `ship_vel + ω × r + R * local_vel` and coast alongside their ship under natural gravity (`crates/client/src/avatar/deck/mod.rs`, `flight.rs`, `zero_g_flight.rs`).
- Added `GForceHarness` (`> 2.0 G` proper acceleration restraint) on helm release and passenger unstrapping (`WheelRelease::Harnessed`), keeping pilots safely strapped into the moving crash couch during high-G launch/torch burns (`crates/client/src/drive/mod.rs`, `helmed.rs`, `passenger.rs`, `pilot.rs`).

### Fixed
- Reordered `SessionStage` fixed ticks to parent-before-child (`world.step_surface` before `avatar.step_motion`) and synchronized `AvatarBody::visual_position` while aboard a moving deck to eliminate high-speed camera lag behind spacecraft (`crates/client/src/session/stage.rs`, `avatar/body/mod.rs`).
- Targeted cockpit seat elevation (`seat_floor_offset() + 0.8`) in `GridFleet::board_orbital` so pilots standing inside tall multi-deck rockets such as the MCRN Dart can retake the helm in flight (`crates/world/src/grid_body/fleet.rs`).

## [0.194.0] - 2026-12-16

### Changed
- Reworked primary world interaction and sitting controls (Option A): mouse clicks with an empty hand (`EmptyPalm`) now perform primary world interactions (`CargoPodModal::interact_hand`, `AirlockAvatar::act_hand`, foraging, instant pickups, crane lowering, seated cockpit controls, and boarding explicit `CrashCouch`/`CrewBerth`/passenger seats), while occupied hands strictly operate their held tool or block (`crates/client/src/multi_tool/impulse.rs`, `stance.rs`, `avatar/airlock_avatar.rs`, `menu/cargo_pod/mod.rs`, `earthworks/reach.rs`, `session/stage.rs`, `session/overlay.rs`).
- Moved universal sitting/perching onto `ControlAction::Sit` (`F` key, `"SIT"` in `controls_slate.rs`), replacing legacy click-to-perch machinery with Pure-OOP decorators: `ExplicitSeatAllowance<AnySurfaceSeat>` (`crates/client/src/avatar/berth/seat_allowance.rs`), `FreePalmStrike<OccupiedPalmStrike>` (`crates/client/src/earthworks/reach.rs`), and `FreeHandInteractImpulse` (`crates/client/src/multi_tool/impulse.rs`).

## [0.193.1] - 2026-12-15

### Fixed
- Enabled clockwise mechanical block rotation (`MoldForm` / wheel click) directly on Multi-Tool hologram selections via `SatchelTransfer::turnable_for` / `turn_mold` (`crates/client/src/attire/pouch/transfer.rs`, `pouch/mod.rs`, `earthworks/mod.rs`).
- Added the `TripodSyncedMount<M: MarkerMount>` decorator (`crates/client/src/multi_tool/marker_mount.rs`, `avatar.rs`) and `SatchelPort::sync_placed_tripod` so `FieldCamera` tripods placed via Multi-Tool Construct mode immediately activate self-timer and tripod-lens photography.

### Changed
- Removed remaining legacy offhand-block selection baggage (`OffhandBlockSelection`, `SightCapture::offhand_block_for_tool`), renamed `ControlAction::SatchelLeft` / `SatchelRight` to `ControlAction::ToolMode` / `ControlAction::MultiTool` (keeping `controls.toml` keys backward-compatible), extracted `PresenceProbe` into `crates/client/src/black_box/probe.rs`, and replaced `ambidextrous_tests.rs` with `hand_policy_tests.rs`.

## [0.193.0] - 2026-12-15

### Changed
- Unified inventory selection (both `Enter` and mouse clicks) through the Pure-OOP `SatchelConfirmation` decorator chain (`ConstructStanceConfirm(RightToolDraw(OffhandDefenseConfirm(TrayEnterSelection | TrayClickSelection)))`) and `SatchelConfirmImpulse` (`crates/client/src/multi_tool/satchel_confirm.rs`, `trigger.rs`, `impulse.rs`, `avatar.rs`), automatically drawing the right-hand Multi-Tool, switching to Construct mode, and projecting the selected item as a hologram atop the Multi-Tool.
- Removed legacy ambidextrous/offhand tool baggage (`ToolHand`, left-hand `SuitRadio`/`FieldCamera` equipping): the right hand exclusively holds the Multi-Tool (`HeldRelic::right_hand_tool`), the left hand is reserved strictly for future defensive gear (`HeldRelic::offhand_defense`), `FieldCamera` is constructible via the Multi-Tool, and loading legacy saves automatically stows non-defensive left-hand items cleanly back into the satchel (`crates/client/src/attire/relic/mod.rs`, `pouch/intake.rs`, `pouch/transfer.rs`, `multi_tool/stance.rs`, `crates/world/src/survivor/mod.rs`).

## [0.192.0] - 2026-12-15

### Added
- Added Expanse-inspired `3×2×2` (`1.5 m × 1.0 m × 1.0 m`) multi-block `CargoPod` (`BlockMedium::CargoPod`, `MachineKind::CargoPod`, `HeldRelic::CargoPod`, recipe `45`: `4× Earth → 1× CargoPod`) composed via `CrateSculpture` decorators (`MagLockTransponder(ZeroGWebbing(SteelCinchBand(RibbedShell)))`) on `CrateFrame` (`crates/world/src/block/cargo_pod/mod.rs`, `frame.rs`, `crates/world/src/brick_arena/module.rs`, `module_mesh.rs`, `crates/engine/src/instanced_module/archetypes.rs`).
- Added persistent `CargoLedger` / `MemoryCargoLedger` / generic `DiskCargoLedger<L>` decorator (`worlds/cargo.toml`) and `CargoPodModal<M>` `SessionModal` decorator (`crates/client/src/menu/cargo_pod/mod.rs`, `ledger.rs`, `transfer.rs`, `panel.rs`) rendering dual-column satchel ↔ pod transfers on the unified Expanse handheld crystal glass tablet via composable `GlassSlab` decorators (`CargoActionBarSlab(CargoColumnSlab(CargoColumnSlab(CargoHeaderSlab(FooterBandSlab(HeaderBandSlab(SmokyWellSlab(HandheldGlassSlab)))))))`) with `[F]` open/close, WASD + Enter + `[1]` Stow Cargo / `[2]` Stow All / `[3]` Take All, and pointer click support.

## [0.191.1] - 2026-12-15

### Fixed
- Placed `pub use self::rocket::LaunchCaution;` above `#[cfg(test)]` in `crates/client/src/drive/mod.rs` so non-test binary builds resolve `LaunchCaution` cleanly with zero unused-import warnings.

## [0.191.0] - 2026-12-15

### Added
- Added Pure-OOP 3-monitor cockpit launch-readiness triptych (`LaunchReadiness`, `LaunchTriptych`, `BulkheadPane`, `PerchedTriptych` in `crates/world/src/relief/craft_entity/blueprint/readiness.rs` & `vehicle_assembly/mod.rs`) rendered via composable `PaneDisplay` decorators (`StatusTile(BezelFrame(ObsidianPane))`, `TwrTile`, `PayloadTile`) on `MonitorCanvas` (`crates/client/src/session/display/launch_monitor.rs`), displaying oversized high-contrast GO/NO-GO status, live TWR bar with `1.0` threshold, and actionable cargo drop tonnage across all three lower bulkhead monitors.
- Added timed `CautionLatch` / `LaunchCaution` (`crates/client/src/drive/rocket/caution.rs`) and `MasterCautionOverlay<O>` `OpticOverlay` decorator (`crates/client/src/menu/orrery_hud/caution.rs`, wired in `crates/client/src/avatar/helm_optics.rs`) projecting a high-contrast `MASTER CAUTION // OVERWEIGHT` or `LOW THRUST` HUD banner whenever vertical thrust fails to overcome local gravity in both cockpit and nose-camera views.

## [0.190.2] - 2026-12-15

### Fixed
- Unified player death respawn at Earth spawn inside `MortalMotor` via polymorphic `BlackoutStep` and `SpawnLocus` decorators (`SurfaceGrounded(AssignedSpawn(SanctuaryPlinth(SurfaceCrown)))`), preventing offworld double-revival in the wrong cosmic frame, handling single-tick blackout completion, and catching lethal contact immediately after pedestrian, deck, or spacecraft motion (`crates/client/src/avatar/mortal_motor.rs`, `spawn_locus.rs`, `condition.rs`, `embodied/mod.rs`, `body.rs`, `span.rs`).

### Changed
- Replaced procedural spawn branching and dead `BodySpan::respawned_on` / `BodySpan::spawned_on` / `AvatarBody::land` helpers with composable `SpawnLocus` decorators (`SurfaceCrown`, `SanctuaryPlinth`, `AssignedSpawn`, `SurfaceGrounded`, `RestoredSurvivor`) and added atomic mortality/spawn unit tests (`crates/client/src/avatar/mortal_tests.rs`).

## [0.190.1] - 2026-12-15

### Changed
- Refactored MCRN cockpit tablet rendering into fine-grained, zero-shared-constant `TabletDisplay` widget decorators (`SubsystemMatrix`, `SensorPlot`, `ReactorBars`, `HullBusStrip`, `AttitudeGimbal`, `ThrusterTable`, `DriveBurnGauge`, `PropellantBars`, `RadarScope`, `TelemetryColumn`), encapsulated emissive styling in `GlowInk` (`GlowInk::drive_accent`, `paint_quad`), and delegated lateral bulkhead projection to `WedgeHeading::lateral_index` (`crates/world/src/block/cockpit_bulkhead/tablet.rs`, `overlays.rs`, `fixtures.rs`, `crates/world/src/block/wedge.rs`).

## [0.190.0] - 2026-12-15

### Added
- Added Pure-OOP `TabletDisplay` decorator stack (`ObsidianGlass`, `HeaderStrip`, `SystemsOverlay`, `AttitudeOverlay`, `RadarOverlay`) and `MountedTablet<P, D>` (`crates/world/src/block/cockpit_bulkhead/tablet.rs`, `overlays.rs`) mounting three ergonomically tilted MCRN combat-blue tactical data tablets underneath the `McrnDartBlueprint` cockpit monitor.

### Changed
- Made the 3×2 `CockpitScreen` flatscreen (`crates/engine/src/wgsl/cockpit_screen.wgsl`, `crates/world/src/relief/craft_entity/blueprint/screen.rs`) display only the full-frame nose camera view with updated aspect ratio, removing the embedded lower tactical strip.
- Replaced the three bulkhead control panels beneath the monitor (`WallConsoleMesh` and port/starboard `CabinPanelMesh` via polymorphic `BulkheadSide` in `crates/world/src/block/cockpit_bulkhead/fixtures.rs`) with the three distinct MCRN blue-light data tablets (port systems matrix, center hull attitude & live Epstein burn gauge, starboard radar graticule).

## [0.189.2] - 2026-12-15

### Fixed
- Fixed closed `CockpitHatch` doors on parked `McrnDartBlueprint` spacecraft letting eye-height sight rays pass into the cockpit (`VehiclePart::hit_medium_at`, `PosedHull::medium_at_world`, `PosedGridBody::present_near`) and prevented rejected doorway/hull perches from falling through onto terrain underneath the ship.

### Changed
- Composed surface perching in `OverhangMolds::board_vehicle` and `CraftCluster::perch_at` as a pure `SurfacePerch` decorator chain (`FleetInterceptPerch(OpticSurfacePerch(DoorwayGuardedSurfacePerch(MoldedPerch)))` with Tell-Don't-Ask `FleetSight::perch_or_else`), removing legacy `CraftCluster::perch_seat`, `VehiclePart::hatch_hit_top_at`, and `BlueprintSite::perch_along`.

## [0.189.1] - 2026-12-15

### Changed
- Encapsulated placed hatch aperture geometry, passability, cell footprint, and panel hit detection in a single `PlacedHatch` object (`crates/world/src/block/boarding_parts/placed.rs`) plus `RawAtom::passable_doorway` and `HatchPose::step_toggle`, removing duplicated `PartHatchHit` and scattered `HatchPose` / `HatchAperture` decoding across `brick_arena`, `timber_grain`, and `vehicle_assembly`.
- Unified duplicated crane-mounted (`ClusterHelm`) and parked (`PosedHull`) helm sight-ray targeting behind the `HelmDeck` contract, `DoorwayGuardedDeck` decorator, and `HelmProbe` evaluator (`crates/world/src/relief/helm_probe.rs`).

## [0.189.0] - 2026-12-15

### Added
- Added `HatchForm::FloorPocket` and `HatchPose` (`crates/world/src/block/boarding_parts/form.rs`), selectable as a `CockpitHatch` block form via `BlockMold::next_form` / `prev_form`, with Pure-OOP `HatchAssembly` decorators `FloorPocketSlot`, `FloorPocketLeaf`, and `SealBeacon` (`crates/world/src/block/boarding_parts/assembly.rs`, `aperture.rs`, `mod.rs`): retracts the rigid full-size pressure leaf straight inward (`0.14 m`) and sinks it smoothly into the floor deck slot with zero hull protrusion (leaving codes `18..=25` free for future wider bi-parting doors).
- Added the `DoorwayGuardedPerch<P: HullPerch>` decorator (`crates/world/src/relief/craft_entity/perch.rs`, `spatial.rs`) refusing seat perches when striking a `boarding_access()` bulkhead doorway.

### Changed
- Updated `McrnDartBlueprint` (`crates/world/src/relief/craft_entity/blueprint/mcrn_dart/sections.rs`) to mount `HatchForm::FloorPocket` on its aft cockpit bulkhead.
- Restricted `CockpitHatch` actuation strictly to its exterior and interior control-panel jamb (`HatchAperture::panel_cell`, `HatchAnchorScan::panel_anchor_at_layer`, `BrickStructure::apply_signal_at`) so clicking the door leaf itself or the passive opposite jamb no longer cycles the hatch.

### Fixed
- Removed legacy `CockpitHatch` helm-targeting shortcuts and occluded cockpit flatscreen ray checks by first-hit distance (`PosedHull::targets_helm`, `CraftHelm::targets_helm`, `OverhangMolds::board_vehicle`) so clicking a closed hatch door never teleports the player into the cockpit.
- Projected world-space signal coordinates into local hull cells (`SettledCell::of`) and synced blueprints on `SurfaceSettled` parked spacecraft (`FleetSurfaceOps::apply_signal_at`, `GridBody::apply_signal_at`) so parked rocket airlock panels actuate reliably.

## [0.188.0] - 2026-12-15

### Added
- Added 2-stage telescoping hydraulic struts for `LandingLeg` (`crates/world/src/block/landing_leg/kinematics.rs`, `mod.rs`) composed via the Pure-OOP `TelescopingPiston<B: StrutPrism>` decorator over `StrutRod` and the `BareSteelTarget` `MeshTarget` decorator: thicker matte-black (`CHARCOAL`) paintable upper cylinder barrels (`0.084 m` main, `0.040 m` twin lateral struts) with thinner bare-steel lower pistons (`0.050 m` / `0.024 m`) immune to `SurfaceCoat` that retract completely inside the upper barrels during ascent.
- Added Tell-Don't-Ask `Quad::as_uncoated` and `Quad::tinted` (`crates/world/src/quad.rs`) encapsulating bare-metal paint immunity and emissive/translucent plume preservation directly inside `QuadShading`.

### Fixed
- Enabled `SurfaceCoat` painting on `FusionTorch`, `LandingLeg`, and `RocketNozzle` blocks both in flight (`VehiclePart::emit_space_kinematic`, `crates/world/src/relief/vehicle_assembly/part/mod.rs`) and on surface-settled parked spacecraft via `SettledCell` local-frame projection and blueprint syncing (`crates/world/src/grid_body/fleet_surface.rs`, `mod.rs`), while keeping glowing magnetic coils and translucent exhaust plumes (`glow.abs() > 0.08`) untinted.

## [0.187.0] - 2026-12-14

### Added
- Added V2 stealth-faceted `RocketCamera` profile (`StealthApexPod`) matching the `MCRN DART` matte-Charcoal hull and Safety-Orange trim with a uniform `0.25 m` half-block height and flush `0.50 m × 0.50 m` base across `NoseCone`, `BellyPod`, and `SideFairing` mounts (`crates/world/src/block/space_parts/rocket_camera/`), composed via the Pure-OOP `TallyLampPod<P: SensorPod>` decorator over `DomePod` and `StealthApexPod`.
- Extended `BlockMold` / `MoldArchetype::next_pod_axis` (`crates/world/src/block/mold/`) to cycle all 6 `RocketCamera` forms (3× V1 dome + 3× V2 stealth) while preserving V1/V2 selection on automatic underside inversion.

### Changed
- Removed synthetic ventral belly camera fabrication (`BlueprintOptics::push_views`, `crates/world/src/relief/craft_entity/blueprint/optics.rs`) so spacecraft exterior camera channels strictly match physically mounted `RocketCamera` blocks 1:1 and spacecraft without a `RocketCamera` cannot switch into camera views.
- Updated `McrnDartBlueprint` (`crates/world/src/relief/craft_entity/blueprint/mcrn_dart/sections.rs`) with full-width (`0.50 m`) forward keel fin blocks at `(0, 3)` (layers `1..=5`), relocated the landing `BellyPod` V2 `RocketCamera` underneath the keel fin at `(0, 3, layer 0)` clear of the `1.08 m` Epstein drive bell, sealed the `(0, 1, layer 1)` thermal bulkhead, and seated the nose V2 `RocketCamera` directly on `(0, 0, layer 20)`.

## [0.186.3] - 2026-12-13

### Changed
- Refactored remaining `-er`/`-or` agent type names across the workspace to declarative Elegant Objects nouns: `OccludedEmitterField` → `OccludedLightField` (`crates/engine/src/radiance_volume/`), `KernelOwner` / `OwnerDraft` → `HostSurvivor` / `SurvivorDraft` (`crates/sanctuary/src/sim_kernel/ledger.rs`), `DirectiveCollector` → `PendingDirective` (`crates/client/src/menu/escape_menu/panels.rs`), and `SceneActors` / `ActorStreams` → `SceneFigures` / `FigureStreams` (`crates/client/src/session/display/scene_actors.rs`).
- Replaced `-er`/`-or` and `Mock`/`Stub` test-double struct names across `world`, `sanctuary`, and `client` with declarative Fake Objects and domain nouns (`QuadTally`, `QuadLog`, `VertLog`, `GlowQuadLog`, `EmeraldTally`, `VignetteTally`, `HoloQuadTally`, `GlowTally`, `PoseTrace`, `MeshTrace`, `BellProbe`, `GuidanceHudProbe`, `FakeDepository`, `FakeLocomotionTarget`, `GroundedFloor`, `FakeTrial`, `FakeSurface`), leaving zero naming violations across all 1,898 workspace types.

## [0.186.2] - 2026-12-13

### Changed
- Replaced the per-frame `O(N³)` CSG `HullContour` crease extraction (`contour.rs`, `hull_solid.rs`, `hull_facet.rs`) with zero-allocation `O(N)` `HullSilhouette` (`crates/world/src/relief/craft_entity/blueprint/silhouette.rs`) and decoupled propulsion acoustics (`HelmTrim::advance_burn`) onto `VehicleAssembly::sample_thruster_jets` (`HullWireframe::sample_jets`), eliminating Nose-Camera frame stalls on the ~360-part `MCRN DART`.
- Relocated the `MCRN DART` nose `RocketCamera` (`crates/world/src/relief/craft_entity/blueprint/mcrn_dart/sections.rs`) from buried layer 17 onto the visible rocket apex at `(0, 0, layer 21)`.

### Fixed
- Fixed `HelmedCraft::release_wheel` (`crates/client/src/drive/helmed.rs`) sampling terrain height *before* `park_vehicle` so exiting the helm on enclosed spacecraft keeps the pilot seated on the cockpit `CrashCouch` instead of climbing through the hull roof onto the nose tip.
- Added the `ClearanceHullPerch(DedicatedSeatPerch(NearestHullPerch))` Pure-OOP `HullPerch` decorator chain (`crates/world/src/relief/craft_entity/perch.rs`) rejecting wall blocks without headroom and routing standing flatscreen/console clicks directly onto the cockpit `CrashCouch` (`PosedHull::perch_at`).

## [0.186.1] - 2026-12-13

### Fixed
- Restored seating on off-grid parked spacecraft (`CrashCouch`) via continuous local-frame `FleetSight::perch_along` (`crates/world/src/grid_body/sight.rs`), eliminating the `settled_bodies()` getter on `ReliefElevation` in favor of Tell-Don't-Ask `strike_sight` / `solid_at_world` and unifying `ReliefDomain` (`crates/world/src/relief/face/blueprints.rs`) interactions (`board_vehicle`, `coat_surface`, `aimed_surface_coat`, `capture_blueprint`, `surface_yields_to`) through `aimed_cell` without procedural fleet branching.

## [0.186.0] - 2026-12-13

### Added
- Added a landscape `1.45 m × 0.92 m` 3D cockpit flatscreen (`CockpitScreen` / `BlueprintScreen` in `crates/world/src/relief/craft_entity/blueprint/screen.rs`, `CockpitScreenTarget` `480 × 270` in `crates/engine/src/wgpu_backend/monitor_target.rs`, `MonitorPipelines` in `crates/engine/src/wgpu_backend/monitor_pipelines.rs`, and `cockpit_screen.wgsl` with Reverse-Z depth occlusion and Expanse-style MCRN combat-blue multi-panel framing) mounted at seated eye height across the cockpit front wall, always visible inside the cockpit (standing or seated via `VesselStage` and `PerchedOptic`) and switching straight into the exterior `RocketNose` camera on click while skipping the cockpit slot when cycling exterior cameras (`HelmOptics::cycle_cameras_only`).
- Added Pure-OOP `SightBody` continuous local-space raycasting (`PosedGridBody`, `FlatscreenBody<B>`, `NearestSight<A, B>`, `FleetSight`, and `CrustSight` in `crates/world/src/grid_body/sight.rs`) so off-grid parked `GridBody` spacecraft resolve ladders, hatches, and cockpit flatscreens directly in their own local frame without snapping to the `0.5 m` planetary voxel grid.

### Changed
- Shifted `CabinLightMesh` (`crates/world/src/block/cockpit_bulkhead/fixtures.rs`) to twin recessed MCRN combat-blue horizontal LED slats (`(0.08, 0.62, 1.00)`) while preserving red-orange Epstein burn alerts.
- Paced `CockpitScreenTarget` offscreen updates to `30 Hz` in `PreviewAtlas::draw_cockpit_screen` while rendering the cached flatscreen at full frame rate (`0 %` cost outside the cockpit or in exterior cameras).

### Fixed
- Fixed off-grid parked `MCRN DART` `BoardingLadder` climbing (`test_parked_mcrn_dart_ladder_climbs_from_ground_level`) by replacing snapped planetary-grid fleet raycasts with `NearestSight(CrustSight, FleetSight)` and deleting dead `PosedHull::hit_ceiling_at`.

## [0.185.1] - 2026-12-13

### Fixed
- Fixed landing-leg A-frame `TrussBraces` (`crates/world/src/block/landing_leg/`) terminating loosely outside the lower inner corner of `StrutHousing`; introduced the `ClevisYoke<S>` `StrutAssembly` decorator beneath `StrutHousing`, moved brace emission into Tell-Don't-Ask `StrutKinematics::emit_truss_braces` deeply embedded inside the lower housing clevis, and added an atomic enclosure test (`truss_braces_upper_crown_embeds_inside_clevis_yoke_and_strut_housing`).

## [0.185.0] - 2026-12-13

### Changed
- Refactored `McrnDartBlueprint` (`crates/world/src/relief/craft_entity/blueprint/mcrn_dart/`) into a Pure-OOP `HullSection` decorator chain (`StealthNose(TacticalCockpit(PinchedWaist(DriveStage(PropulsionSkirt))))`) restoring the slender `r = 2` (`2.50 m` wide, `~4.3:1`) MCRN Martian Tactical Ascent Dart silhouette with a compact `3 × 3` walkable cockpit, sideways `CrashCouch` (`WedgeHeading::East`) facing the flush East `WallConsole` band, closed matte-black stealth front (removing the glowing exterior visor), beveled `45°` booster shoulder, pinched `r = 1` hourglass waist, hull-width Epstein main drive bell, and unobstructed `45°` corner RCS rings on Layers `5` and `14`.
- Balanced `PartPropulsion::part_mass` (`crates/world/src/relief/vehicle_assembly/part/propulsion.rs`) so flush `HullPlate` cockpit bulkheads (`FlightConsole`, `CabinPanel`, `CabinLight`) match `TITANIUM_KEEL_MASS`, keeping lateral CoM centered (`com.x == 0`) with zero yaw/roll cross-coupling during pure pitch burns.
- Tuned `FlushCornerPod` and `BellFinish::expanse_steam` (`crates/world/src/block/space_parts/attitude_nozzle.rs`) to blend seamlessly into the matte-black `Charcoal` stealth hull while sharpening thruster port bezel contrast.

### Fixed
- Fixed `CoatedMeshTarget::push_quad` (`crates/world/src/block/coat.rs`) skipping all shaped `TitaniumHull` blocks (`HullPlate`, `FinPlate`, `FinWedge`, `SteepWedge`, `RampWedge`, `VerticalChamfer`) because `AerospacePlating::emit_shaped` emitted `glow = 0.03` above the `0.01` emissive threshold; raised `EMISSIVE_ACCENT_THRESHOLD` to `0.08` so matte-black `Charcoal` and `SafetyOrange` coats render faithfully while preserving glowing monitors and LEDs.

## [0.184.1] - 2026-12-13

### Added
- Added Pure-OOP `FleetReplayWorld` (`WorldEarthworks` decorator in `crates/sanctuary/src/fleet_replay.rs`) uniting `PlanetaryWorld` and `FleetLedger` during cold-boot WAL replay so `CraftCommissioned` and `HelmReleased` reconstruct parked spacecraft into the world fleet instead of hitting silent no-op defaults.
- Added transactional `FactStream` trait, `DirectFactStream`, `SettledFactStream<F>` decorator, `HelmFactLease`, `FleetHistoryFold`, and Tell-Don't-Ask `FoldedChronicle` (`crates/sanctuary/src/settled_stream.rs`) buffering uncommitted `HelmClaimed` leases in memory until `HelmReleased` commits to disk.
- Added atomic fleet WAL persistence tests (`crates/sanctuary/src/tests/fleet_wal_persistence.rs`) verifying orphaned `HelmClaimed` recovery, crash-safe uncommitted claims, and committed crane-takeoff-to-park reboots without duplication.

### Fixed
- Fixed spacecraft vanishing from cranes (including `McrnDartBlueprint` in `world_2`) when an orphaned `HelmClaimed` WAL frame replayed without a subsequent `HelmReleased`, automatically purging orphaned claims on cold boot while preserving live multiplayer `HelmClaimed` broadcasts.
- Fixed clean session shutdown (`SessionStage::drop` via `AvatarPresence::park_helmed_craft`) to release and park any actively helmed vehicle before committing the final survivor checkpoint.
- Restored fail-fast assertion in `world_2_spawns_with_mcrn_dart_hanging_on_crane_when_present` (`crates/client/src/blueprint/bundled.rs`).

## [0.184.0] - 2026-12-12

### Added
- Added sculpted Expanse-inspired gimbaled high-G `BlockMedium::CrashCouch` (`CrashCouchMesh`, `HeldRelic::CrashCouch`) via the Pure-OOP `CouchPart` decorator chain `ArmrestPods(GelCushions(ArmoredShell(GimbalPedestal)))` in `crates/world/src/block/crash_couch/`, reclining live from `14°` boarding posture to `64°` eyeballs-in posture under Epstein thrust and tintable via `SurfaceCoat`.
- Added flush `0.125 m` Expanse MCRN cockpit bulkhead fixtures (`WallConsoleMesh`, `CabinLightMesh`, `CabinPanelMesh`, `BlockMedium::CabinLight`, `BlockMedium::CabinPanel`) composing the `BulkheadFixture` decorator chain over `ArmorBulkhead` (`crates/world/src/block/cockpit_bulkhead/`), including live Epstein-burn crimson-amber cabin lighting.
- Added `CockpitPerchImpulse` (`HandImpulse` decorator in `crates/client/src/multi_tool/impulse.rs`) routing empty-hand clicks aimed at seats and cockpit helms through `MultiToolAvatar` without relaxing `EmptyHandGuardImpulse` against accidental pickup/mining.
- Added high-G crash-couch acceleration tolerance (`8.5 G` onset vs. `4.0 G` on plain blocks via `VehiclePilot::high_g_onset` and `HighGStrain::sustain_with_onset`) and a deterministic full-stack playtest guard (`full_stack_avatar_perches_on_mcrn_dart_crash_couch_and_engages_wall_console_camera`).
- Added Expanse rocket crash-couch design comparison sheet `expanse_rocket_seat_variants.jpg`.

### Changed
- Scaled `McrnDartBlueprint` proportionally to a full `r = 3` (`3.50 m`) lower booster and spacious `5 × 5` (`2.50 m × 2.50 m`) walkable MCRN cockpit with a horizontal 5-wide eye-level bridge console band, 4 recessed `CabinLight` strips, 4 diagonal `45°` landing legs, symmetric `45°` corner RCS rings, and dual switchable Nose + Belly `RocketCamera` optics within the `512`-part blueprint budget.
- Refactored `ArmoredViewportMesh` (`crates/world/src/block/martian_parts.rs`) into a flush `0.125 m` `VisorBulkhead(ArmorBulkhead)` decorator eliminating the protruding interior cockpit beam, extended `CrashCouch` ray interception to full `1.25 m` backrest height, and extended `ClusterHelm::targets_helm` reach to `2.16 m`.

### Fixed
- Fixed GPU startup panic in `ModuleArchetypeGpu::upload` (`crates/engine/src/wgpu_backend/frame_belt.rs`) when skipping removed `SpaceModule` code `5`.

## [0.183.0] - 2026-12-12

### Added
- Added universal sitting on any solid surface — placed blocks, vehicles/spacecraft, and natural planetary terrain — via the Pure-OOP `SurfacePerch` decorator chain `MoldedPerch(ClearancePerch(TerrainPerch))`, `HelmOrientedPerch`, and `PerchSite` (`crates/world/src/relief/perch.rs`).

### Changed
- Allowed vehicles and spacecraft (`ClusterHelm::drivable`, `CraftCluster`, `PosedHull`, `VehiclePart`) to be piloted and ridden by passengers from any block without requiring dedicated seat blocks, while keeping passenger boarding prioritized over static terrain sitting in `CockpitBerth::perch`.
- Restricted empty-hand short clicks to trigger sitting (`HeldRelic::blocks_perch` blocks sitting for placeable blocks, Multi-Tool, and handheld tools; long empty-hand holds cancel pending perch) and extended `FaceContact::seat_intact` to support `0.25 m` half-slab blocks.

### Removed
- Removed dedicated seat blocks `BlockMedium::CabinSeat`, `CabinSeatMesh`, `BlockMedium::PilotSeat`, `MachineKind::PilotSeat`, `HeldRelic::CabinSeat`, `HeldRelic::PilotSeat`, their crafting recipes, `seat_backrest_cell`, and `cabin_seat` from `server.toml` while preserving existing item/medium wire codes.

## [0.182.0] - 2026-12-12

### Added
- Added 45° diagonal `LandingLeg` mounting (`StrutMount::Diagonal` on `MoldArchetype::VerticalChamfer`) and smooth hydraulic in-flight gear folding (`GearFold` 7-step bit-exact channel packing in `CraftPose::steer_turn` bits `21..=23`) via the 4-layer Pure-OOP `StrutAssembly` decorator chain `LandingFootpad(TrussBraces(TelescopicPiston(StrutHousing)))` in `crates/world/src/block/landing_leg/`.
- Added `GearHydraulic` smooth retraction/deployment transitions (`~0.69 s` cycle on `G` / `ControlAction::LandingGear`) inside `HelmTrim` (`crates/client/src/drive/rocket/controls.rs`).
- Added `BlockMedium::LandingLeg` form cycling (`MoldArchetype::next_strut_mount`) toggling between cardinal (`FullCube`) and 45° diagonal (`VerticalChamfer`) mounts.

### Changed
- Upgraded `McrnDartBlueprint` (`crates/world/src/relief/craft_entity/blueprint/mcrn_dart.rs`) to mount its 4 landing legs in a symmetric 45° X-stance at the outer hull corners `(-2, -2)`, `(2, -2)`, `(2, 2)`, and `(-2, 2)` using `MoldArchetype::VerticalChamfer`.

## [0.181.1] - 2026-12-11

### Changed
- Resculpted 45° `FlushCornerPod` attitude thrusters (`crates/world/src/block/space_parts/attitude_nozzle.rs` & `rcs_manifold.rs`) into Expanse-style flush dark gunmetal recessed thruster ports embedded in stealth charcoal `VerticalChamfer` armor with crisp white-cyan cold-gas steam jets, eliminating protruding brass bells on corner mounts.
- Introduced the immutable `BellFinish` value object (`vernier_brass` vs. `expanse_steam`) composed into `NozzleCluster` (`NozzleCluster::recessed_ports`) so side pods and flush corner ports share one zero-duplication `RcsSculpture` origin.

## [0.181.0] - 2026-12-11

### Added
- Added flush 45° corner attitude thrusters (`RcsMount::Corner` on `MoldArchetype::VerticalChamfer`) via the composable `RcsSculpture` decorator chain (`SideFlangePod<NozzleCluster>` and `FlushCornerPod<NozzleCluster>`) in `crates/world/src/block/space_parts/attitude_nozzle.rs` and `rcs_manifold.rs`, keeping all four cardinal hull faces unobstructed for ladders, airlocks, viewports, and fins on both stepped and smooth-walled rockets.
- Added `CornerHeading::outward_diagonal`, `RcsMount::local_basis`, and Tell-Don't-Ask `RcsHorn::hollow_bell` plus `HullSolid` structural integration for flush 45° corner RCS blocks.

### Changed
- Upgraded `McrnDartBlueprint` (`crates/world/src/relief/craft_entity/blueprint/mcrn_dart.rs`) from recessed mid-ship side pods and an asymmetric rear roof pod to two symmetric 4-corner 45° flush RCS rings (Layer 2 lower booster + Layer 14 upper cockpit, 8 corner pods total), restoring continuous beveled shoulders and keeping the rear boarding ladder completely clear.
- Extended `RocketNozzle` form cycling (`MoldArchetype::next_nozzle_axis` / `prev_nozzle_axis`) across `FullCube` (main bell), `HalfSlab` (side flank RCS), and `VerticalChamfer` (45° flush corner RCS).

## [0.180.0] - 2026-12-11

### Added
- Added six aerospace stealth and fin `MoldArchetype` forms (`SteepLowerWedge`, `SteepUpperWedge`, `SteepCornerWedge`, `FinPlate`, `FinWedge`, `InvertedFinWedge`) via Pure-OOP `SteepWedge` / `SteepTier`, `SteepCornerWedge`, and `FinPlate` / `FinWedge` / `FinSweep` (`crates/world/src/block/steep_wedge.rs` & `fin_plate.rs`).
- Added polymorphic `TorchAssembly` (`CompactTorch`, `HullWidthTorch`) composed with the `PlumeVeil<T>` decorator and `MagneticCoil` (`crates/world/src/block/space_parts/fusion_torch.rs`), rendering a 16-segment `2.16 m` hull-width Expanse Epstein single main drive bell for `HalfSlab` `FusionTorch` mounts.
- Added a global `26 MoldArchetypes × 6 ClimateZones` Fail-Fast local-normal invariance test in `crates/world/src/block/coat_tests.rs`.

### Changed
- Scaled `McrnDartBlueprint` (`crates/world/src/relief/craft_entity/blueprint/mcrn_dart.rs`) to full Expanse scale (`23` layers, `12.38 m` total height, `355` parts) featuring a single hull-width Epstein main drive bell, thin `0.11 m` swept delta fins and upper canards with triangular wingtips, an hourglass waist with shoulder RCS pods, a walkable `2.50 m` cockpit with recessed airlock, and an elongated `2:1` stealth nose cone.
- Upgraded `LandingLegMesh` (`crates/world/src/block/martian_parts.rs`) to tall armored fairing pods with `0.88 m` ground clearance (`LANDING_LEG_DROP`), wide splayed telescopic hydraulic legs, and twin A-frame stabilizer struts.
- Unified all six `ClimateZone` surface frames (`crates/world/src/topology/climate_zone.rs` & `mod.rs`) to the single canonical handedness invariant `tangent × normal == bitangent` across all 6 faces, eliminating cross-product normal inversions on equatorial faces.

## [0.179.1] - 2026-12-11

### Changed
- Recessed the `CockpitHatch` bulkhead frame inward by `0.08 m` inside `HatchAperture::around` (`crates/world/src/block/boarding_parts/aperture.rs`) so the closed Expanse plug door leaf sits `0.01 m` inset within the frame, the exterior EVA control panel and T-handle remain protected inside the hull recess, and the retracted leaf clears the bulkhead back cleanly before sliding.
- Added the `RecessedBay<H>` `HatchAssembly` decorator (`crates/world/src/block/boarding_parts/assembly.rs`) framing the recessed bulkhead with a hull-flush armored threshold sill, overhead lintel hood, and thin side cheek liners.
- Decomposed `crates/world/src/block/boarding_parts.rs` into focused Pure-OOP submodules (`mod.rs`, `aperture.rs`, `assembly.rs`, `ladder.rs`, `tests.rs`), replacing static utility functions (`progress_from_code`, `ease`, and `Self::emit_*` panel helpers) with `CockpitHatchMesh::from_code`, `HermiteCurve`, and instance methods.

## [0.179.0] - 2026-12-11

### Added
- Split the `CockpitHatch` jamb panel into dedicated polymorphic interior (`InteriorAirlockPanel` `AL-01 // INT-SYS`) and exterior (`ExteriorAirlockPanel` `EXT-04 // EVA-RATED` / `ARES-EXT`) 3D fixtures (`crates/world/src/block/airlock_panel/mod.rs`, `interior.rs` & `exterior.rs`).
- Interior panel features a copper-trimmed brushed titanium bezel, recessed CRT monitor with reactive dual cabin/chamber pressure bars and status LEDs, emerald/amber hatch indicator pills, three backlit tactile push buttons, a guarded red override switch with hazard stripes, and a copper-collared rotary toggle.
- Exterior panel features an armored titanium casing with twin EVA grab rails in copper clamp brackets, a 6-segment LED bar, a recessed vacuum/pressure LCD, twin chunky cyan and amber EVA push buttons, and a projecting copper manual-override T-handle flanked by hazard stripes.
- Removed the `interior: bool` flag from `JambFixture` via explicit exterior/interior fixture dispatch in `HatchAperture::mount_jamb_fixtures` (`crates/world/src/block/boarding_parts.rs`).

## [0.178.0] - 2026-12-11

### Added
- Added Expanse-inspired MCRN airlock control panels mounted inside the widened `0.25 m` left and right frame jambs on both interior and exterior faces via the `JambPanels<H>` decorator, `JambFixture` trait, `AirlockPanel`, `JambStatusStrip`, and `AirlockState` (`crates/world/src/block/airlock_panel.rs` & `boarding_parts.rs`).
- Added direct interior/exterior airlock jamb raycast interception and actuation across crane-mounted, settled, and terrain airlocks (`HatchAperture::ray_layer_top`, `HatchAnchorScan`, `PartHatchHit`, `AirlockDrive`, and `AirlockAvatar`), allowing players to cycle open and closed airlocks directly with `F` or Right-Click.

### Removed
- Removed the external `SignalButton` block, item, crafting recipe, and wireless radio-channel pairing/X-ray system (`signal_button.rs`, `channel.rs`, `node.rs`, `relay.rs`, `visuals.rs`, `SignalAvatar`, `ControlAction::SignalLink`, and `emit_signal_xray`), replacing it with self-contained airlock jamb panels on `McrnDartBlueprint`.

## [0.177.4] - 2026-12-11

### Changed
- Added `HomeworldGravity<OffworldGravity>` `GravityField` decorator (`crates/world/src/celestial/heliosphere/gravity.rs`) and empty-fleet fast-path in `OrbitalFleetWorld::constrain_to_surface` so Earth-local queries bypass the 12-body Kepler solver (`144×` faster `constrain_to_surface`, `80×` faster `step_motion` in `--release`).
- Added `MemoizedSurface` decorator in `NaturalStrata::surface_height_at` (`crates/world/src/relief/natural_strata.rs`) to serve O(1) memoized grid lookups for compact planetary worlds (`<= 258` half-span) while preserving lazy continental worlds, cutting `SceneRadiance::sync` (`5.9×`) and `MeadowRing` (`5.3×`) spikes.
- Added immutable `SectorWindow` in `SectorForest::constrain_near` (`crates/world/src/tree/sector_forest.rs`) bounding trunk collision checks to sectors within `TRUNK_COLLISION_RADIUS` (`0.65 m`) instead of all 9 neighbors.

## [0.177.3] - 2026-12-11

### Changed
- Redesigned `CockpitHatchMesh` (`crates/world/src/block/boarding_parts.rs`) around an immutable `HatchAperture` value object with `SealedHatchLeaf` / `PlugPocketLeaf` decorators framing a 2-block (`1.00 m`) clear doorway and wider `0.25 m` left/right armored jambs inside the `1.50 m × 2.45 m` bulkhead bay.
- Slowed Expanse plug-pocket `HatchMotion` (`crates/world/src/signal/hatch_motion.rs`) to `0.22 s` per stage (`1.76 s` total open/close cycle).
- Refactored ladder climbing into a Pure-OOP `PedestrianMotion` interface with `RungMotion<FlightMotion>` decorator (`crates/client/src/avatar/ladder.rs` & `body.rs`), eliminating the procedural `Option` bypass, grounding vertical flight velocity on rungs, and adding top-rung ledge mantling to prevent doorway jitter.
- Unified settled and in-flight spacecraft deck collision via the `PosedDeck` decorator (`crates/world/src/grid_body/fleet_surface.rs`) and `VehiclePart::constrain_support_at` (`crates/world/src/relief/vehicle_assembly/part/mod.rs` & `spatial.rs`), delegating directly to `AtomSurface::constrain_support` so open hatches and headroom behave identically across crane-mounted and landed craft.

## [0.177.2] - 2026-12-11

### Changed
- Added immutable `HullDigest` (`crates/world/src/relief/craft_entity/blueprint/digest.rs`) to `CraftBlueprint` so `hull_fingerprint()`, `wheel_ground_lift()`, and `spacefaring()` run in `O(1)` (`const fn`) instead of scanning all parts every frame.
- Replaced heap-allocated `VecDeque` in `SkyColumnField::bake_sky` and inline queue arrays in `OccludedEmitterField::bake_emitters` with a shared stack-allocated `VoxelRingQueue` (`crates/engine/src/radiance_volume/ring_queue.rs`) for 100% zero-heap-allocation radiance baking.
- Removed remaining `BrickStructure::clone()` calls in `FlangeMason::remove_layer` and `FlangeMason::adjust`, and deleted now-unused `CraftCluster::occupies_claw`.

## [0.177.1] - 2026-12-11

### Changed
- Eliminated per-frame `BrickStructure` cloning in `FlangeSurvey::resolve_craft_attach` via zero-allocation column queries (`any_in_column` / `visit_column`) and split `FlangeMason` into `crates/world/src/grid_body/flange_mason.rs`.
- Accelerated `SurfaceFleetView` (`present_at`, `top_steps_at`, `constrain_support`, `hit_top_at`, `medium_at`, `layer_occupied_at`) and `GridFleet::blocks_placement_at` with `O(1)` local-space `BrickStructure` column gating instead of linear `Vec<VehiclePart>` scans.
- Added `CraftPose::stationary`, `CraftBlueprint::emit_stationary_hull`, and `HullSignature` GPU caching in `VesselStage` so parked and crane-mounted spacecraft stream zero CPU quads per frame while preserving full GPU slot reclamation via `replace_mesh`.
- Upgraded `RadianceVolume` (`ColumnScan::capture` and `OccludedEmitterField::bake_emitters`) to zero-allocation in-place 3D scrolling (including vertical `dh != 0` terrain steps) and stack-allocated BFS queues, decoupled ephemeral `HoloAuraStage` lights from steady radiance rebakes via `RadiantLights` in `SceneActors` (`crates/client/src/session/display/scene_actors.rs`), and bounded `ShadedScenePass::stream_meadow_slice` with immutable `FrameAllowance`.
- Added an `O(1)` `world.opaque_at` proximity gate to `LadderClimb::ladder_in_direction` to avoid unnecessary 5.0 m raymarches while walking in open air around spacecraft.

## [0.177.0] - 2026-12-11

### Added
- Block-mounted wireless `BlockMedium::SignalButton` / `HeldRelic::SignalButton` (`code 43` / slot `56`, recipe `45` in Holo-Slate `EVA`) with `SignalButtonMesh` (`Wall`, `Floor`, `Ceiling` mounts and glowing status LED) and `SignalAvatar` decorator (`crates/client/src/avatar/signal_avatar.rs`).
- Wireless radio-channel signal network (`crates/world/src/signal/`) with `RadioChannel` (`CH-01..CH-08`), `SignalRelay` (`1:N` button-to-target links, `KeyV` `SignalLink` pairing, `KeyF` / right-click `SignalSwitch` toggling, and automatic adjacent `CockpitHatch` discovery), and polymorphic `SignalProjection` telemetry (`ChannelBadge`, through-walls `XrayBeacon` rendered via `BlendPassMode::OverlayHud`, and expanding `RadioWave` ping pulses).
- Switchable `LaserBeaconMesh` (`lit` vs standby mode) and `AtomSignal` / `SignalCommand` (`Toggle`, `Switch`, `HatchStage`) world dispatch across terrain, `GridFleet`, and `RigRegistry`.
- Pure-OOP `VesselRoster` contract with `FleetVessels` and `RiggedVessels<R>` decorator (`crates/world/src/relief/vessel_roster.rs`), `AlteredDomain` (`Terrain` vs `Vessel`), and `CraftBlueprint::hull_fingerprint` GPU cache invalidation in `VesselStage` so crane-mounted spacecraft render independently of terrain patches with zero terrain rebuilds.

### Changed
- Redesigned `CockpitHatchMesh` (`crates/world/src/block/boarding_parts.rs`) into an upright walk-through `1.50 m × 2.45 m` Expanse-style 2-phase `PlugPocketLeaf` pressure door (retracting inward out of the gasket before sliding `1.38 m` sideways into the bulkhead pocket via 8-stage `HatchMotion`).
- Redesigned `McrnDartBlueprint` (`crates/world/src/relief/craft_entity/blueprint/mcrn_dart.rs`) to match the MCRN Martian Tactical Ascent Dart (`Charcoal`, `AlloySlate`, `SafetyOrange` livery, `5×5` × `15`-layer hull, `2.50 m`-tall walkable cockpit around the central seat, flush `3×5` rear hatch bay with exterior `SignalButton`, and stacked static 1-block exterior ladder) and refreshed `EvaKitSatchel` with ready-to-place `SignalButton`, `CockpitHatch`, `BoardingLadder`, and `LaserBeacon` items.
- Converted `BoardingLadder` into a static, non-folding `0.50 m` per-block ladder segment (`BoardingLadderMesh`), fixed `LadderClimb` to enforce physical arm's reach (`<= 0.72 m`), ground-floor stop (preventing floor penetration), 360° free-look rung hold, and zero-raycast idle ground fast-path.

### Removed
- Removed legacy `FlangeSurvey::emit_mast_and_craft` terrain-baked crane craft rendering in favor of `FlangeSurvey::emit_mast` + `RiggedVessels` (`VesselSink`) presentation.

## [0.176.0] - 2026-12-11

### Added
- Expanded `SurfaceCoat` (`crates/world/src/block/coat.rs`) to 8 craftable spacecraft pigment finishes (`Charcoal`, `CeramicWhite`, `SignalRed`, `SafetyOrange`, `HazardYellow`, `HullBlue`, `VerdigrisGreen`, `AlloySlate`) with 8 stacked pigment canister items (`HeldRelic::BlackPigment..GreyPigment`, codes `48..=55`), 3D `PigmentCanister` (`ToolSculpt`) inventory models, and crafting recipes (`37..=44`, 16 charges each) under a dedicated `COATS` Holo-Slate tab (`SlateCategory::Pigments`).
- Middle-mouse-button pipette (`WheelClick` → `WorldEarthworks::aimed_surface_coat` / `MoldedStructure::surface_coat_at` / `ToolDeck::try_pipette`) to sample any aimed block's paint coat or switch to strip mode on unpainted blocks.
- Dedicated `ControlAction::NozzleCycle` (`N`) keybinding and `NozzleCycleTrigger` decorator cycling exclusively through owned Multi-Tool barrel attachments (`ToolNozzle::next_owned`).
- Interlocking 3D hexagonal TPS ceramic tile cladding for `BlockMedium::CarbonSilicate` heatshield blocks via `HexShieldCladding` / `HexTileOverlay<SilicaSeamSurface>` / `HexFacetTarget` decorators (`crates/world/src/block/hex_shield.rs`) across both full cubes and shaped aerospace facets.

### Changed
- Locked `COAT NOZZLE` (`ToolNozzle::PigmentNozzle`) strictly to painting/stripping via `CoatAction`, `CoatWheelTrigger`, and `CoatNozzleImpulse` decorators: `Q` toggles between applying and stripping paint, mouse wheel cycles owned pigment canisters, and applying paint consumes 1 canister charge per painted block while stripping remains free.

## [0.175.0] - 2026-12-11

### Added
- `SurfaceCoat` (`Bare` / `Charcoal` matte-black pigment finish) and `CoatedMeshTarget` decorator (`crates/world/src/block/coat.rs`) packed into the upper 6 bits of `RawAtom`'s heading stamp byte (`0` extra wire/snapshot bytes), enabling painting and paint-stripping on all solid world, crane, parked, and flying spacecraft blocks via `WorldEarthworks::coat_surface` and `WorldFact::SurfaceCoated`.
- Multi-Tool `PigmentNozzle` (`COAT NOZZLE`, slot `43`, recipe `32` in Holo-Slate `MODS`) with sculpted twin-canister fan-spray barrel (`NozzleModule::emit_pigment_nozzle`), mouse-wheel coat toggling (`Charcoal` ↔ `Bare`), and live holo-glass color indicator (`CoatEmblem` / `ToolHologram::coat_placard`) projecting a framed matte-black swatch or red strip-coat slash atop the Multi-Tool emitter deck.
- Equipped `PigmentNozzle` on the player's Multi-Tool in `worlds/world_2/chronicle.wal.survivors` (`mario`) and prioritized `PigmentNozzle` in `ToolNozzle::highest_owned` on load.

### Changed
- Switched `McrnDartBlueprint` (`crates/world/src/relief/craft_entity/blueprint/mcrn_dart.rs`) and `ArmoredViewport` / `CockpitHatch` crafting recipes to `BlockMedium::TitaniumHull`.

### Removed
- Removed legacy stealth `BlockMedium::MartianArmor` / `HeldRelic::MartianArmor` (including `emit_martian_armor_cube`, lexicon entries, and recipes) and deleted the stale `blueprints/mcrn_dart.toml` file so `BundledBlueprints` is the single source of truth.

## [0.174.1] - 2026-12-10

### Fixed
- Prioritized toggleable block state stepping (`CockpitHatch`, `BoardingLadder`, `FieldCamera`) ahead of crane arm hoisting in `OverhangMolds::adjust_rig` (`crates/world/src/relief/overhang_molds/mod.rs`) so pressing `B` while aiming at a spacecraft's `CockpitHatch` swings the hatch open instead of raising the crane boom.
- Guarded `ControlAction::BoardingLadder` (`B`) in `Earthworks::try_adjust_rig` (`crates/client/src/earthworks/mod.rs`) with `BlockMedium::boarding_access` so pressing `B` never moves a cantilever crane inadvertently.

## [0.174.0] - 2026-12-10

### Added
- Four new aerospace `MoldArchetype` hull shapes (`InvertedWedge`, `InvertedRidge`, `VerticalChamfer`, `HullPlate` in `crates/world/src/block/`) coated by `AerospacePlating` with `flat_base_envelope()` polymorphism so faceted stealth undersides and thin cockpit walls emit watertight geometry without floating floor caps.
- Five new Expanse-inspired MCRN rocket `BlockMedium` / `HeldRelic` components (`MartianArmor`, `ArmoredViewport`, `LandingLeg`, `CockpitHatch`, `BoardingLadder`) with crafting recipes (`32..=36`), inventory dossiers, and Pure-OOP decorator chains (`DeployedStrut` / `StowedStrut` over `StrutHousing`, `SealedHatchLeaf` / `SwungHatchLeaf` over `HatchFrame`, `ExtendedRungs` over `LadderCassette`).
- Retractable landing gear (`ControlAction::LandingGear` on `G`, bit 21 in `CraftPose`) and button-deployable `2.0 m` telescoping `BoardingLadder` + human-sized `0.88 m × 1.50 m` swinging `CockpitHatch` (`ControlAction::BoardingLadder` on `B`, `LadderClimb` pedestrian climbing via `W`/`Space`, and direct cockpit boarding via `CockpitHatch`).
- Built-in `McrnDartBlueprint` (`MCRN DART`, Version B one-man orbital ascent rocket with flush nose-cone camera, dual bells, 4-way RCS, 4 retractable landing legs, 1.5 m swinging hatch, and telescoping ladder) shipped via the `BundledBlueprints` `BlueprintArchive` decorator (`crates/client/src/blueprint/bundled.rs`), `blueprints/mcrn_dart.toml`, and mounted on a crane near spawn in `worlds/world_2/chronicle.wal`.
- Concept art sheet `expanse_one_man_rocket_variants.jpg` illustrating four *The Expanse*-inspired one-man orbital ascent rocket variants.

## [0.173.3] - 2026-12-10

### Fixed
- Doubled the Rajdhani TrueType SDF glyph atlas resolution to `128×128` per glyph (`2048×1024`, `SDF_SPREAD = 0.06`) in `crates/engine/src/glyph_atlas/mod.rs` and replaced noisy single-sample `fwidth(sd)` anti-aliasing in `crates/engine/src/wgsl/free_quad.wgsl` with 4-tap Rotated-Grid Supersampling (RGSS) and exact analytical UV-derivative AA (`dpdx(raw_uv)` / `dpdy(raw_uv)`) at the true `0.50` contour threshold, eliminating blurred strokes and rounded glyph corners.
- Introduced the Pure-OOP `TabletInk` interface, halo-free `SlabInk` leaf, and `DaylightInk<I: TabletInk>` decorator (`crates/client/src/holo_slate/handheld.rs`) so dark obsidian panels render crisp halo-free ink while clear-glass chrome keeps daylight halo contrast without method duplication.
- Enlarged inventory tablet dossier descriptions by +33% via `SlabInk::dossier` (`0.00220 m`), deepened and expanded `ObsidianWellPlaque` (`enclose` Tell-Don't-Ask bounds, `0.82` obsidian opacity, solid-glass cap `0.85`), increased `WHAT`/`ROLE` line spacing, and added `test_inventory_dossier_glyphs_fit_inside_obsidian_well_for_every_relic`.

## [0.173.2] - 2026-12-10

### Added
- Unified Pure-OOP handheld tablet decorators `SlabInk`, `HandheldGlassSlab`, and `PresentedSlab` (`crates/client/src/holo_slate/handheld.rs`) enforcing identical eye-level reading distance (`ReadingTabletFrame::handheld` at `0.44 m`), identical Expanse glass slab contour (`SlabContour::handheld` at `0.620 m × 0.390 m`), steady solid-glass rendering, and consistent daylight-halo SDF typography (`heading`, `row`, `body`, `meta`, `brief`) across all handheld tablets.

### Changed
- Unified Inventory (`SatchelTray` + `SatchelManifestSlab`), Crafting (`SlateProjection` + `SlateContentSlab`), and Controls (`ControlsTablet` + `ControlsChromeSlab`) tablets onto `PresentedSlab` and `HandheldGlassSlab`, eliminating duplicated solid-glass target, lift-frame, and beveled-slab boilerplate.
- Encapsulated pitch-proportional slot scaling inside `TrayLattice::slot_on` (`crates/client/src/attire/tray_lattice.rs`) and resized `ObsidianWellPlaque`, `SlotBurden::emit_headline`, `RelicDossier::emit_inventory_dossier`, and `InventoryFooterSlab` to match the unified `0.620 m × 0.390 m` handheld slab at `0.44 m` reading distance.

## [0.173.1] - 2026-12-10

### Changed
- Removed the outer frame around the Excavate-mode pickaxe hologram on the EVA Multi-Tool (`crates/client/src/attire/relic/tools/placard.rs` & `hologram.rs`) and lowered the emblem elevation from `0.172` to `0.156` closer to the emitter prongs.
- Changed `SwayingPlacard::emit_glyph` (`crates/client/src/attire/relic/tools/placard.rs`) to turn gently back and forth around its vertical axis (`yawed`) without upward rolling or vertical bobbing.
- Updated `crates/client/src/multi_tool/placard_tests.rs` and `crates/client/src/multi_tool/holo_deck_tests.rs` to verify frameless pickaxe quad counts and purely horizontal back-and-forth rotation.

## [0.173.0] - 2026-12-10

### Added
- 2D swaying stylized pickaxe warning sign projected atop the EVA Multi-Tool emitter deck in Excavate mode via the Pure-OOP `DeckGlyph` decorator chain `DeckProngBeam(DoubleSidedGlyph(SwayingPlacard(CautionDiamond(PickaxeEmblem))))` (`crates/client/src/attire/relic/tools/placard.rs` & `hologram.rs`) in industrial caution amber (`ToolHologram::EXCAVATE_AMBER`), clearly distinct from spinning 3D Construct item holograms.
- Atomic unit tests in `crates/client/src/multi_tool/placard_tests.rs` verifying amber placard emission, holster suppression, gentle pendulum sway, and flat 2D geometry.

### Changed
- Updated `StanceDeckStage` (`crates/client/src/multi_tool/deck_hologram.rs`) and `HoloSlateAvatar::emit_tool_hologram` (`crates/client/src/holo_slate/avatar.rs`) to project `ToolHologram::excavate_placard` in Excavate mode while keeping `HandsFree` dark and preventing Construct blueprints from duplicating or overriding the excavation sign.

## [0.172.0] - 2026-12-09

### Added
- Single-source-of-truth component specification dossier `RelicDossier` (`crates/client/src/attire/relic/lexicon/dossier.rs`) providing Expanse classification (`CLASS // ...`), nature (`WHAT`), and operational role (`ROLE`) for all 43 `HeldRelic` items, tools, nozzles, hull blocks, machines, and drives.
- Composable Expanse hand-terminal `GlassSlab` chrome decorators `InventoryHeaderSlab`, `InventoryEmblemSlab`, and `InventoryFooterSlab` backed by `GlassTile` (`crates/client/src/attire/inventory_slab.rs`) with status pips, translucent blue manifest pill, octagonal emblem, and bottom control strip.
- Composable `SlotPlaque` dossier decorator chain `DossierPlaque(TelemetryPlaque(ObsidianWellPlaque))` (`crates/client/src/attire/compartment.rs`) and Tell-Don't-Ask `SlotBurden::emit_headline` (`crates/client/src/attire/burden/slot.rs`) rendering an Expanse obsidian dossier viewport on the Inventory tablet.
- Atomic unit tests in `crates/client/src/attire/tests/dossier.rs` verifying ASCII/viewport-budget compliance for all 43 relics, the `DossierPlaque` and `InventoryFooterSlab` decorator chains, and crafting-slate brief emission.

### Changed
- Upgraded `SatchelTray` (`crates/client/src/attire/tray.rs`) and `TrayLattice::landscape` (`crates/client/src/attire/tray_lattice.rs`) to display the Expanse glass header, obsidian component dossier viewport, and bottom control bar without slot overlap.
- Updated `SlateProjection::emit_preview` (`crates/client/src/holo_slate/glass.rs`) to display each blueprint's `RelicDossier` nature and role beneath its 3D hologram preview.

## [0.171.1] - 2026-12-09

### Changed
- Formatted the bottom-right help HUD prompt in `ShortcutDockHud` (`crates/client/src/menu/shortcut_dock.rs`) as `[H]elp` (with flush two-tone `[H]` / `elp` emission via `PixelStamp::emit_bottom_right_pair` in `crates/client/src/menu/glyph.rs`, falling back to `[<KEY>] Help` when rebound).

## [0.171.0] - 2026-12-09

### Added
- Handheld 3D Expanse glass Controls tablet (`ControlsTablet`) in `crates/client/src/menu/controls_tablet.rs` composed from a Pure-OOP `GlassSlab` decorator chain (`DeckConsoleSlab(ConsoleViewportSlab(EmblemSlab(StatusHeaderSlab(EdgeDiodeSlab(BeveledEdgeSlab(CrystalPlate))))))`) in `crates/client/src/menu/controls_slab.rs` with amber-orange action labels, cyan keybinding pills, quick-access bar, and telemetry card.
- Left-aligned, right-aligned, and dual-ink bottom-right SDF text emission (`emit_left_on_frame`, `emit_right_on_frame`, `emit_bottom_right_pair`) on `PixelStamp` in `crates/client/src/menu/glyph.rs`.
- Atomic unit tests in `crates/client/src/menu/tests/controls_tablet_tests.rs` verifying steady solid-glass rendering, two-phase right-hand stow and tablet lift animation on `H`, reverse stow on close, and flicker-free switching across Help, Crafting Slate, and Inventory tablets.

### Changed
- Reduced `ShortcutDockHud` (`crates/client/src/menu/shortcut_dock.rs`) to display only the `HELP` shortcut anchored in the bottom-right corner using the same `PixelStamp::caption` baseline and shadow offset as `VersionStamp`.
- Upgraded `ControlsSlate` (`crates/client/src/menu/controls_slate.rs`) to drive the existing two-phase `TabletPresentation` arm-stow and tablet-lift animation through `CockpitConsole`, `GearStage`, `EmbodiedAvatar`, and `HoloSlateAvatar`.

## [0.170.1] - 2026-12-09

### Added
- Fail-fast `WgslProgram` decorator `FlatGlowWgsl` (`crates/engine/src/wgsl/mod.rs`) verifying via `wgpu::naga` AST inspection that `free_quad.wgsl` passes its per-quad `glow` discriminant with `@interpolate(flat)` and composing it into `StagePipelines::assembled` (`crates/engine/src/wgpu_backend/pipelines.rs`).
- Fail-fast `MeshTarget` decorator `BladeBandTarget` (`crates/world/src/mesh_target/mod.rs`) enforcing that grass-blade quads stay strictly clear of the `2.0` shader band threshold.
- Atomic unit tests in `crates/engine/src/wgsl/tests.rs` and `crates/world/src/mesh_target_tests.rs` covering Naga IR flat-glow verification, decoy-comment rejection, extreme meadow seeds, and `BladeBandTarget` boundary enforcement.

### Fixed
- Eliminated hologram flickering on standing grass-tuft quads by splitting `uv` and `@interpolate(flat) glow: f32` in `crates/engine/src/wgsl/free_quad.wgsl` (preventing 1-ULP perspective interpolation drift from `2.0` down to `1.9999999` into `holo_flicker`), aligning the grass-blade threshold with `1.98`, and offsetting `MeadowCrown` blade seeds (`>= 2.11`) with overflow-safe unsigned hashing in `crates/world/src/mesh_target/crown.rs`.

## [0.170.0] - 2026-12-09

### Added
- Pure-OOP `ToolTrigger` decorator chain (`ModalBypassTrigger`, `SatchelHoloTrigger`, `ToolStanceTrigger`, `OriginTrigger`) in `crates/client/src/multi_tool/trigger.rs` blocking legacy `Q`/`E` hand-equip keys while the inventory is open and switching the drawn Multi-Tool into `Construct` mode on `Enter`.
- Pure-OOP `SatchelSelection` decorator chain (`OffhandBlockSelection`, `SelectedRelicSelection`, `ConstructBlockSelection`) in `crates/client/src/attire/pouch/transfer.rs` resolving any selected inventory item for Multi-Tool hologram projection while keeping world block placement restricted to constructable blocks.
- Atomic unit test `test_inventory_enter_projects_selected_item_as_multi_tool_hologram_without_hand_slots` in `crates/client/src/multi_tool/holo_deck_tests.rs`.

### Changed
- Replaced the obsolete `"Q: LEFT HAND  E: RIGHT HAND"` inventory legend hint in `LegendCompartment` (`crates/client/src/attire/compartment.rs`) with `"ENTER: MULTI-TOOL HOLOGRAM"`.
- Unified `RelicFigure::emit_gun_hologram` and `RelicFigure::emit_showcase` (`crates/client/src/attire/relic/mesh.rs`) through shared miniature emission and widened `ToolHologram::emit_atop_gun` (`crates/client/src/attire/relic/tools/hologram.rs`) so every selected inventory item (blocks, ores, billets, tools, camera) projects as a 3D hologram atop the Multi-Tool.
- Confirming an inventory selection with `Enter` now closes the inventory tablet (`Earthworks::handle_trigger`) and disarms any previously armed Glass-Slate blueprint (`SlateConsole::disarmed` in `HoloSlateAvatar::dispatch_trigger`).

## [0.169.0] - 2026-12-09

### Added
- Two-phase tablet presentation state `TabletPresentation` (`crates/client/src/attire/pose/tablet.rs`) with `TabletFrame` / `ReadingTabletFrame` / `LiftedTabletFrame` decorators lifting both the Inventory (`SatchelTray`) and Crafting (`SlateProjection`) glass tablets smoothly from below into eye-level reading position.
- Pure-OOP `ArmPosture` decorators `RightHandStowArm`, `TabletHoldingArm`, and `ExternalTabletArm` (`crates/client/src/attire/pose/tablet_arm.rs`) composed into `SightMode::arm_joints`: Phase 1 lowers the right hand and stows its held item out of view, and Phase 2 raises the empty right EVA hand to hold the glass tablet rim (reversing smoothly on close).
- `TrayState` (`crates/client/src/attire/tray_state.rs`), `SlateLift` (`crates/client/src/holo_slate/lift.rs`), and `SatchelPort::present_tablet` synchronizing right-hand stow/hold animation across both Inventory (`Tab`) and Crafting (`KeyC`) tablets without ghost flashes when switching directly between them.
- Atomic unit tests in `crates/client/src/attire/tests/tablet_lift.rs` verifying right-hand stow, tablet lift arc, stowed tool omission, reverse closing transition, and direct Inventory-to-Crafting handoff.

## [0.168.1] - 2026-12-09

### Added
- Pure-OOP `MeshTarget` decorator `DarkDeckTarget` and stance collaborator `StanceDeckStage` (`crates/client/src/multi_tool/deck_hologram.rs`) gating Multi-Tool top-deck holograms strictly to `Construct` mode via `ToolStance::dispatch_with`.
- `ToolHologram::DECK_GLOW` (`crates/client/src/attire/relic/tools/hologram.rs`), `HeldRelic::construct_block` (`crates/client/src/attire/relic/mod.rs`), and `SatchelTray::cleared_closed` (`crates/client/src/attire/tray.rs`).
- Atomic unit tests in `crates/client/src/multi_tool/holo_deck_tests.rs` covering `DarkDeckTarget`, Excavate-mode hologram suppression, and persistent block mold selection across consecutive builds.

### Fixed
- Multi-Tool top-deck block hologram now appears strictly in `Construct` (build) mode and stays dark in `Excavate` and `HandsFree` modes, even when a Glass-Slate blueprint is armed or blocks are stowed in the satchel.
- Building a molded block with the Multi-Tool now preserves the player's selected `BlockMold` form and tray focus across `SatchelIntake::apply_manifest` (`crates/client/src/attire/pouch/intake.rs`) and ambidextrous `BeltSatchel::map_mold` (`crates/client/src/attire/pouch/mod.rs`) instead of resetting to the basic cube form.

## [0.168.0] - 2026-12-09

### Added
- Solid-glass `MeshTarget` decorator chain `SteadyInkTarget(SteadyPaneTarget(SteadyRadianceTarget(origin)))` (`crates/client/src/holo_slate/solid_glass.rs`), each decorator re-encoding exactly one glow band (SDF typography, translucent panes, radiant diodes) into steady shader bands, plus engine constants `HOLO_GLASS_FLOOR`, `SOLID_GLASS_SHIFT`, `SOLID_RADIANCE` & `SOLID_INK_MARK` (`crates/engine/src/solid_glass.rs`).
- `TrayLattice` (`crates/client/src/attire/tray_lattice.rs`) encapsulating the landscape `5 × 3` inventory slot topology, WASD wrap-around stepping (`stepped`), and slot placement (`slot_on`).
- Blanket `impl MeshTarget for &mut T` (`crates/world/src/lib.rs`) so owned `MeshTarget` decorators can wrap borrowed `&mut dyn MeshTarget` targets.
- Atomic unit tests in `crates/client/src/holo_slate/solid_glass_tests.rs` and `crates/client/src/attire/tray_lattice_tests.rs`.

### Changed
- Inventory (`SatchelTray`) and crafting (`SlateProjection`) tablets now render as steady physical solid glass: `free_quad.wgsl` skips `holo_flicker` for the steady glass band (`-15.5 < glow < -11.5`), marked SDF glyphs (`normal.y > 0.5`), and steady radiance (`1.2 ≤ glow < 1.3`), while real holograms keep flickering.
- Turned the waist inventory glass tablet (`SatchelTray` in `crates/client/src/attire/tray.rs`) into a landscape layout: a `5 × 3` slot grid (was `3 × 5`) on a wide `0.54 m × 0.43 m` Expanse slab placed `0.70 m` in front of the eye, with held EVA tools still fully visible beside the slab.

## [0.167.0] - 2026-12-08

### Added
- GPU-side Star Wars hologram flicker (`holo_flicker` in `crates/engine/src/wgsl/radiance_optics.wgsl` & `free_quad.wgsl`, driven by `holo_clock` in `SceneUniformBlock`): all 3D holograms (build previews, Multi-Tool holo-deck, excavate beams, Glass-Slate tablets & 3D labels) now exhibit scanlines, upward projector refresh sweeps, organic shimmer, and brief transmission glitches with zero CPU/draw-call overhead while keeping 2D orthographic HUD overlays steady.
- Pure-OOP `HoloAuraTarget` (`crates/engine/src/lighting.rs`) and `HoloAuraStage` / `CosmicCueStage` (`crates/client/src/session/display/stage_cues.rs`, replacing legacy `DiegeticCueStage`): 3D holograms now cast a soft, locally bounded aura light (`radius <= 3.2 m`, `intensity <= 0.42`) onto nearby surfaces in darkness while distant cosmic cues remain strictly unlit.
- Pure-OOP `ClippedPolygon` & `HorizontalSliceBand` (`crates/client/src/multi_tool/build_projection.rs`): Construct-mode block holograms now reveal continuously layer-by-layer starting from `0%` height up to full block height without vertical squashing or gaps.

### Fixed
- Preserved the active satchel tray block selection across `apply_manifest` (`SatchelTray::selecting_relic`, `SatchelIntake::apply_manifest`, `SatchelPort::selected_satchel_block`) so digging or selecting `ExcavatedEarth` (or any block) allows building consecutive blocks without jumping to another item such as `CarWheel`, and kept the Multi-Tool top hologram synchronized with the selected block.
- Removed dead code `SilentMount` (`crates/client/src/multi_tool/marker_mount.rs`) and unused `BeltSatchel::from_survivor_manifest` for a clean, zero-warning workspace build.

## [0.166.0] - 2026-12-08

### Added
- Automatic Multi-Tool holo-deck projection for excavated satchel blocks (`MultiToolAvatar::emit_satchel_hologram`, `HoloSlateAvatar::emit_tool_hologram`, `ToolHologram::at_spin`): mined terrain blocks such as `ExcavatedEarth` now immediately project as rotating 3D holograms atop the Multi-Tool emitter deck in sync with `SatchelBlockChoice` while yielding cleanly to armed Holo-Slate blueprints or off-hand blocks.
- Pure-OOP `PoseSource` decorator chain (`AttireScaledPose(VehicleShapedPose(HorizonPose))` in `crates/client/src/avatar/embodied/pose_chain.rs`) and `GearStage` (`crates/client/src/avatar/gear/projection.rs`) applying `CrewPhysique` scaling once at `EmbodiedAvatar::pose_at`.
- Added atomic unit tests in `crates/client/src/multi_tool/holo_deck_tests.rs` verifying excavated dirt holo-block projection, blueprint precedence, and custom-physique alignment of both the top hologram beams and nozzle muzzle tip.

### Fixed
- Anchored `ToolHologram::emit_atop_gun` projection filaments directly to `RotaryChassis::HOLO_PRONG_TIP` and `RotaryChassis::HOLO_DECK_Z_OFFSET`, and fixed `EvaAttire::emit_tool_hologram` / `EvaAttire::tool_muzzle` to use physique-scaled poses so the top hologram and beam muzzle never drift away from the Multi-Tool on customized `CrewPhysique` builds.

## [0.165.0] - 2026-12-08

### Added
- Counter-rotating Multi-Tool bayonet nozzle animation (`LimbFrame::rolled`, `NozzleBayonet`, `ToolSculpture`, `BeamStream::spin_delta`, `SatchelPort::turn_nozzle`): the mounted attachment spins in the positive direction while excavating and in the opposite direction while constructing.
- Bottom-to-top holographic block materialization (`PlannedMount::floor_plane`, `RisingBuildProjection`, `RisingFloorTarget`, `BeamStream::Constructing`, `PlannedSeed`): holding the Multi-Tool in Construct mode grows the holo block smoothly from its floor plane to full height (`0.40 s`), then commits the real block in its place while releasing early cancels without deducting materials.
- Added atomic unit tests in `crates/client/src/multi_tool/build_spin_tests.rs` verifying opposite nozzle rotation directions, 3D nozzle mesh rotation, monotonic bottom-to-top holo growth, block commitment at full height, and early release cancellation.

## [0.164.1] - 2026-12-08

### Changed
- Rendered rotating 3D item previews on the crafting tablet (`crates/client/src/holo_slate/glass.rs`) in their real material colors and increased tablet typography scale (`0.0020–0.0024`) for crisp legibility.

### Fixed
- Tightened `SDF_BOX_EM_SPAN` (`1.45 -> 1.05`) and SDF spread (`0.14 -> 0.12`) in `crates/engine/src/glyph_atlas/mod.rs`, clamped `fwidth(sd)` anti-aliasing (`clamp(fwidth(sd) * 0.72, 0.015, 0.11)`) with `0.47` fill edge in `crates/engine/src/wgsl/free_quad.wgsl`, and calibrated `PixelStamp` (`ADVANCE_SCALE = 6.2`, `GLYPH_HEIGHT_SCALE = 7.4`) so small Rajdhani SDF glyphs remain crisp instead of blurring or being swallowed by the dark halo.

### Removed
- Removed the obsolete `HangingSack` (`crates/client/src/attire/sack.rs`), its dead `SatchelBurden::swell` / `pigment` helpers, and `HoloTintTarget` from the Expanse glass tablets.

## [0.164.0] - 2026-12-08

### Added
- Embedded the open-source geometric Expanse-style typeface `Rajdhani-SemiBold.ttf` (SIL OFL 1.1) in `crates/engine/assets/` and added `TrueTypeSdfAtlas` + `GlyphContour` (`crates/engine/src/glyph_atlas/`) using `ttf-parser` to bake exact closed-contour Bézier Signed-Distance-Fields (`1024×512` `R8Unorm`, full ASCII uppercase/lowercase/digits/punctuation) with native TrueType kerning and `KerningAtlas<A>` tracking decorator.

### Changed
- Tightened the daylight-contrast SDF halo in `crates/engine/src/wgsl/free_quad.wgsl` (`0.36` contour rim) and calibrated `PixelStamp` (`crates/client/src/menu/glyph.rs`) to Rajdhani's exact `em` proportions and outer-pad bottom-right anchoring.

### Removed
- Removed the legacy hand-coded polyline `VectorSdfAtlas` and `crates/engine/src/glyph_atlas/strokes.rs` cleanly with zero remaining fallback paths.

## [0.163.0] - 2026-12-08

### Added
- Added Pure-OOP `GlyphAtlas` contract, `VectorSdfAtlas`, `KerningAtlas<A>` decorator, and `StrokeGlyph`/`StrokeCatalog` in `crates/engine/src/glyph_atlas/` baking a `1024×512` (`64×64` per glyph, `512 KB` VRAM) analytical Signed-Distance-Field typography atlas with proportional advances and optical kerning pairs (`CA`, `AV`, `TA`, `GA`).
- Bound `t_font_sdf` / `s_font_sdf` in `@group(0)` (`crates/engine/src/wgpu_backend/` & `radiance_optics.wgsl`) and added analytical `fwidth(sd)` anti-aliased SDF glyph + dark daylight-contrast halo rendering in `crates/engine/src/wgsl/free_quad.wgsl`.
- Added `HaloInkTarget` (`MeshTarget` decorator in `crates/client/src/menu/glyph.rs`) and `HeaderBandSlab<S>` / `FooterBandSlab<S>` (`GlassSlab` decorators in `crates/client/src/holo_slate/slab_bands.rs`).

### Changed
- Replaced the legacy 5×7 quad-per-pixel bitmap in `PixelStamp` (`crates/client/src/menu/glyph.rs`) cleanly with 1-quad-per-character proportional kerned SDF typography across the entire client (zero legacy font baggage).
- Converted the waist inventory (`SatchelTray` & `CompartmentBackplate`/`TalliedCompartment`/`LegendCompartment` in `crates/client/src/attire/tray.rs` & `compartment.rs`) into a frameless Expanse clear-glass tablet composing `HeaderBandSlab(EdgeDiodeSlab(BeveledEdgeSlab(CrystalPlate)))` with smoky-glass slot tiles and haloed SDF typography.

## [0.162.0] - 2026-12-08

### Added
- Added Pure-OOP `GlassSlab` trait and composable Expanse hand-terminal decorators (`SlabContour`, `CrystalPlate`, `BeveledEdgeSlab<S>`, `EdgeDiodeSlab<S>`, and `SmokyWellSlab<S>` in `crates/client/src/holo_slate/slab.rs`) rendering a stepped frameless clear-glass crafting tablet with 3D beveled thickness walls, Fresnel rim sheen, luminous edge status diodes, and smoky charcoal readability wells.
- Added Pure-OOP `MeshTarget` decorators `LuminousInkTarget` (`crates/client/src/holo_slate/glass.rs`) for sun-independent self-luminous UI ink and `SplitStageTarget` (`crates/client/src/menu/inspection_modal.rs`) routing translucent glass quads separately from depth-writing opaque glyphs and 3D holograms.
- Added atomic unit tests in `crates/client/src/holo_slate/slab_tests.rs` covering the clear-glass plate, decorator stack, luminous ink, glowing hologram miniature, and dual-pass stage splitting.

### Changed
- Upgraded `InspectionModal::draw_layer` (`crates/client/src/menu/inspection_modal.rs`) to render depth-writing UI/hologram geometry in `OpaqueDepth` followed by alpha-blended Expanse glass in `TranslucentPlume` (restoring `OpaqueDepth` afterward).
- Upgraded `HoloTintTarget` and `SlateProjection` (`crates/client/src/holo_slate/glass.rs`) to emit glowing 3D miniatures (`glow = 0.68`), self-luminous typography (`glow = 1.0`), and translucent cyan focus pills over the frameless clear-glass slab.

## [0.161.0] - 2026-12-08

### Added
- Added `BlockMedium::ore` predicate in `crates/world/src/block/timber_grain/mod.rs` and composed `TintedProjection::crimson_warning` over `PyramidBeamProjection(FaceGlowProjection)` in `crates/client/src/multi_tool/avatar.rs` so ore blocks that exceed the mounted Multi-Tool nozzle's hardness display a crimson warning hologram instead of vanishing.
- Added polymorphic `NozzleNotice`, immutable `ToolDeck`, and the `OreWarningImpulse<I>` `HandImpulse` decorator (`crates/client/src/multi_tool/nozzle_notice.rs` & `impulse.rs`) rendering a 5-second HUD banner with actionable craft/mount guidance (`PRESS [C] -> MODS -> ...`) whenever the player attempts to mine an ore without the required attachment.
- Added atomic unit tests in `crates/client/src/multi_tool/ore_notice_tests.rs`, `crates/client/src/holo_slate/tests.rs`, and `crates/client/src/menu/tests/chat_tests.rs`.

### Changed
- Restricted Glass Slate (`C`) recipe confirmation in `crates/client/src/holo_slate/state.rs` and `avatar.rs` strictly to `Enter` / `NumpadEnter` (ignoring `E`, `Q`, and mouse clicks) and updated the Glass Slate footer prompt to `ENTER: CONFIRM`.

### Fixed
- Guarded `ProximityChatModal::toggle_gameplay_trigger` (`crates/client/src/menu/chat_modal.rs`) with `avatar.satchel_open() || avatar.typing_text()` so pressing `Enter` inside the Glass Slate or satchel no longer opens the proximity chat input.

## [0.160.1] - 2026-12-08

### Fixed
- Replaced static procedural WAL helpers on `VaultStream` with Pure-OOP `VaultTape` objects and decorators (`Lz4VaultTape`, `CleanHeaderTape<T>`, `FactTape<T>`, and polymorphic `VaultJournal` in `crates/sanctuary/src/vault_stream.rs`).
- Enforced fail-fast `LCWAL03\n` header verification in `Lz4VaultTape::open_stream` and composed `CleanHeaderTape` into both `DiskVaultChronicle::replay_and_open` and `DiskVaultSurvivors::replay_and_open`, preventing legacy `LCWAL02\n` chronicle files from being silently appended with unreadable `LCWAL03` frames and losing dug holes across restarts.
- Added atomic unit tests in `crates/sanctuary/src/tests/vault_tape.rs` verifying fail-fast header rejection, `CleanHeaderTape` reset behavior, and dug-hole persistence across `LoopbackPlanet::open` restarts.

## [0.160.0] - 2026-12-08

### Added
- Added material-focused EVA excavation acoustic decorators `StratumGrain<W>` and `StratumTimbre` (`Loam`, `Stone`, `Timber`, `Alloy` in `crates/acoustics/src/vacuum_suction/stratum_grain.rs`) plus `IntakeClunk<W>` (`crates/acoustics/src/vacuum_suction/mod.rs`) for realistic downward pneumatic chute-thump block cleaves.
- Added `CadencedWave::suction_beam_for` and `CadencedWave::suction_gulp_for` (`crates/acoustics/src/dig_decorators/mod.rs`) with per-material stereo WAV cache slots and clean `crumb_scale` isolation so stone, timber, and alloy excavations do not inherit soil-crumble bleed.
- Added `MediumTimbre` in `crates/client/src/earthworks/beam.rs` routing `BlockMedium` targets in `ResonantBeam::advance_tick` to their corresponding `StratumTimbre`.

### Changed
- Re-voiced `VacuumTurbine::eva_impeller` (`112 Hz`, `0.30 s`) and `AirflowVortex` (6-tap low-pass hose hush with `7.5 Hz` pressure breath) into a subtle, warm EVA suction undertone beneath the foreground material texture.

### Removed
- Removed the synthetic `IonicWhine` sine-vibrato and upward-chirp `SuctionGulp` decorators from `crates/acoustics/src/vacuum_suction/mod.rs`.

## [0.159.0] - 2026-12-08

### Added
- Added Variant-D ("ROTARY-04") bullpup EVA Multi-Tool chassis and snap-on hexagonal bayonet nozzle modules via Pure-OOP `ToolSculpt` decorator composition (`NozzleBayonet<RotaryChassis>` in `crates/client/src/attire/relic/tools/rotary_chassis.rs` and `nozzle_module.rs`) with distinct flat-shaded geometry for `RegolithNozzle` (cyan), `CarbideBore` (amber), and `PlasmaCutter` (violet).
- Added Pure-OOP futuristic vacuum-excavation acoustic decorator chain (`VacuumTurbine`, `AirflowVortex<W>`, `IonicWhine<W>`, and `SuctionGulp<W>` in `crates/acoustics/src/vacuum_suction/mod.rs`), composed through `CadencedWave::suction_beam` and `CadencedWave::suction_gulp` (`CrumbledWave<InflectedWave<...>>`) for brushless impeller hum, vortex airflow, ionic whine, and pneumatic block-cleave intake sweeps.
- Added Multi-Tool concept sheets ([multi_tool_variants.jpg](multi_tool_variants.jpg) and [multi_tool_d_attachments.jpg](multi_tool_d_attachments.jpg)).

### Changed
- Updated `ResonantBeam` (`crates/client/src/earthworks/beam.rs`) to emit `CadencedWave::suction_beam` on warming crack-stage transitions and `CadencedWave::suction_gulp` on block cleave, replacing the legacy metallic `RigStrike` excavation pulse.
- Calibrated `ToolNozzle::tip_reach` and `ToolSculpture::muzzle_tip` to align excavation beam origins with the Variant-D front bayonet collar (`gz + 0.146`) across all three nozzle tiers.
- Extracted `DigWaveTrace` into `crates/acoustics/src/dig_decorators/trace.rs` to keep every source file strictly under 300 lines.

## [0.158.0] - 2026-12-06

### Added
- Added Pure-OOP `ArmPosture` decorator chain (`SatchelFramedArm(FirstPersonToolArm(RunningEmptyArm(ExternalArm)))` in `crates/client/src/attire/pose/posture.rs`) and `ArmKinematics::first_person_run` so empty hands stay down when standing/walking and gently bob up and down with the vertical hand edge (`Handkante`) pointing upward exclusively while running.
- Added Pure-OOP `EmptyHandGuardImpulse` (`HandImpulse` decorator in `crates/client/src/multi_tool/impulse.rs`) so clicking an empty hand (left mouse button for empty left hand, right mouse button for empty right hand) is a strict no-op, while each mouse button activates only the handheld tool in its corresponding hand.
- Added Pure-OOP `TintedProjection<P>` (`HoloProjection` decorator in `crates/client/src/multi_tool/build_projection.rs`) unifying Construct-mode 3D block holograms and gun-top `ToolHologram` projections to the exact `HOLO_CYAN` hue of the Excavate-mode targeting marker.

### Changed
- Restricted hand-held relics strictly to handheld tools (`HeldRelic::handheld_tool`: `RigWrench`, `SuitRadio`, `FieldCamera`), routing all mined blocks, felled timber, foraged items, and satchel-selected items straight into `BeltSatchel` storage while allowing satchel-selected blocks to feed Multi-Tool Construct mode directly.

### Removed
- Removed `MartialStyle::PalmCradle` and all empty-palm raising gestures across `attire` (`martial.rs`, `temper.rs`, `hands.rs`, `sight.rs`, `pose/arms.rs`, `pose/mod.rs`).

## [0.157.1] - 2026-12-05

### Fixed
- Anchored all block placement (`MultiToolAvatar`, `HoloSlateAvatar`, and `BeltSatchel`) strictly to the active 3D `PlannedMount` marker rather than re-casting an independent crosshair ray, introducing `MountBearing` on `PlannedMount` (`crates/world/src/relief/planned_mount.rs`) with Tell-Don't-Ask `mount_into` and `transfer_mold`.
- Added Pure-OOP `MarkerMount` decorator chain (`BlueprintFirstMount(SatchelDeductedMount(PlannedBlockMount))` and `SilentMount` Null Object in `crates/client/src/multi_tool/marker_mount.rs`) injected polymorphically into `ToolHandImpulse` so Construct-mode clicks commit the exact previewed marker medium, mold, and coordinates (and refuse placement when no marker is visible).
- Aligned `SightCapture::aim_ray` (`crates/client/src/holo_slate/sight.rs`) with `BodyPose::eye_origin` via `SurfaceSightRay::brow_origin` so Multi-Tool, Glass Slate, and embodied placement markers share the exact same camera eye origin.

## [0.157.0] - 2026-12-05

### Added
- Added Pure-OOP `HandImpulse` decorator chain (`ModalGuardImpulse(ToolHandImpulse(OriginImpulse))` in `crates/client/src/multi_tool/impulse.rs`) routing Multi-Tool `Excavate` and `Construct` impulses strictly on the hand gripping the Multi-Tool (`Left` or `Right`) while leaving the opposite hand untouched for offhand items, world interactions, or future shields.
- Added immutable `ToolHand`, `ToolPosture`, and `GripManifest` domain objects in `crates/client/src/multi_tool/stance.rs` so holstering/drawing (`E`) preserves the opposite hand's held item and restores the Multi-Tool to its remembered hand.
- Added `SatchelPort::print_armed_blueprint` across `Avatar`, `HoloSlateAvatar`, `MultiToolAvatar`, and `BlackBoxAvatar` so armed Glass Slate blueprints print cleanly from either hand in `Construct` mode without overloading mouse-button sides.

### Changed
- Removed forced right-hand snapping (`MultiToolAvatar::ensure_right_hand`) and left-click redirection in `HoloSlateAvatar::act_hand` so the EVA Multi-Tool operates symmetrically in either the left or right hand.
- Updated pedestrian `ShortcutDockHud` badges in `crates/client/src/menu/shortcut_dock.rs` from `LMB DIG / RMB BUILD` to live `MODE` (`Q`) and `TOOL` (`E`) keybindings.

## [0.156.1] - 2026-12-05

### Fixed
- Derived `MultiToolAvatar` stance (`ToolStance::observed`) directly from `origin.tool_muzzle()` and remembered `ToolMode` instead of caching a parallel `ToolStance` field, preventing stale `Equipped` state and phantom holo-pyramid projections when landing on saved worlds with holstered/empty hands or changing held items in `origin`.
- Removed the fabricated eye-offset muzzle fallback in `MultiToolAvatar::project_excavate` (Fail Fast via `SilentProjection` when no Multi-Tool is gripped) and ensured `MultiToolAvatar::land_on_world` aligns left-held tools to the right hand and resets active extraction beams.

## [0.156.0] - 2026-12-05

### Added
- Added `BrightenedProjection<P>` (`HoloProjection` decorator) and `RadiantBandTarget` (`MeshTarget` decorator) in `crates/client/src/multi_tool/projection.rs` to brighten and pulse the translucent holo-pyramid during active Multi-Tool extraction via Pure-OOP decorator composition.

### Changed
- Restored live 3D block cratering animation during excavation (`FacetedReliefFace::loosen`, `CubePlanet::loosen_surface`, and `TurfScars::regrow_step`) by refreshing the affected local `4 m × 4 m` sector on dig-stage transitions and crack lease expiration.
- Slowed base un-upgraded EVA Multi-Tool excavation (`EVA_SOFT_TICKS` in `crates/client/src/earthworks/beam.rs`) from `36` ticks (`0.30 s`) to `144` ticks (`1.20 s` on soft soil, `216` ticks on stone/ore, `288` ticks on crust/gold/basalt/hull) so each of the 3 crater stages reads clearly.

### Removed
- Removed the overlaid block-face fracture cross (`CrackOverlay`, `emit_dig_cracks`, and `visit_active_cracks` across `world`, `sanctuary`, and `client`) superseded by the Multi-Tool holo-beam and live 3D cratering.
- Removed the redundant cylindrical mining beam (`ActiveBeamProjection`) in `crates/client/src/multi_tool/projection.rs` in favor of brightening `PyramidBeamProjection` through `BrightenedProjection`.

## [0.155.0] - 2026-12-05

### Added
- Added `PyramidBeamProjection` (`HoloProjection` decorator) in `crates/client/src/multi_tool/projection.rs` projecting a 4-sided translucent cyan holo-pyramid (`BlendPassMode::TranslucentPlume`) directly from the exact Multi-Tool nozzle tip to the four corners of the targeted block face while aiming and excavating.
- Added `ToolNozzle::tip_reach`, `ToolSculpture::muzzle_tip`, `HeldPalms::tool_muzzle`, `GearBelt::tool_muzzle`, and `AvatarPresence::tool_muzzle` to resolve the exact world-space emitter tip of the gripped Multi-Tool across first-person, third-person, and all 3 nozzle attachments.
- Added `AimedFace::surface_clearance` in `crates/world/src/relief/aimed_face.rs` to supply material-aware 3D relief clearance (`0.056 m` for `TurfEarth`, `0.036 m` for `CrustRock`/ores, `0.018 m` for flat/wood blocks).

### Changed
- Thickened `FaceGlowProjection` into a flush-anchored 3D holo-collar (`BASE_LIFT = 0.004 m` up to `surface_clearance()`) with outer/inner walls and a translucent cyan face pane so the block highlight never floats above flat blocks and never clips beneath 3D `MeadowCrown` terraces, `EarthClods`, or `CrustVault` crags; made `ActiveBeamProjection` translucent as well.
- Enforced right-hand placement (`MultiToolAvatar::ensure_right_hand`) whenever the EVA Multi-Tool is drawn, and moved `AvatarPresence for MultiToolAvatar` into `crates/client/src/multi_tool/ports.rs`.
- Increased Multi-Tool / `SurfaceSightRay` reach by `+1` block (`+0.5 m`: `max_span` `3 -> 4` / `4 -> 5`, `steps` `85 -> 98` / `100 -> 113`, `NADIR_MAX_REACH` `3.4 -> 3.9`) in `crates/world/src/relief/sight_ray/mod.rs`.

## [0.154.0] - 2026-12-05

### Added
- Added 3-tier EVA Multi-Tool barrel attachments (`ToolNozzle`: `RegolithNozzle` starter for soil/wood/sand, `CarbideBore` recipe `#30` from `4 × ExcavatedEarth` for stone/copper/iron/carbon-silicate, and `PlasmaCutter` recipe `#31` from `2 × IronOre + 2 × CopperOre` for crust/gold/basalt/titanium-hull) with `NozzleGatedBeam<B>` (`ExcavationBeam` decorator), distinct 3D muzzle sculpting in `ToolSculpture`, multiplayer `PalmMolds` replication, and a dedicated `MODS` tab (`SlateCategory::ToolMods`) in the frameless Holo-Slate (`C`) for crafting, mounting, and swapping attachments.
- Added `ShortcutDockHud` in `crates/client/src/menu/shortcut_dock.rs`, displaying a background-free, caption-proportioned (`0.0052 × 0.0086` shadowed `PixelStamp`) context-aware bottom HUD shortcut line for pedestrian, wheeled, and spacecraft controls wired live to `ActionBindings`.

### Changed
- Aligned `BlockMedium::yields_to` in `crates/world/src/block/timber_grain/mod.rs` with the 3-tier attachment ladder (`CarbonSilicate` on stone tier; `VitrifiedBasalt` and `TitaniumHull` on crust/plasma tier), expanded `RELIC_SLOT_COUNT` to `43` (`CarbideBore = 41`, `PlasmaCutter = 42`), and added `SurfaceFind::CarbideBore` / `SurfaceFind::PlasmaCutter` wire codes.
- Removed dead `HeldRelic::mining_edge` and `ToolTemper::mining_edge` superseded by `ToolNozzle::mining_edge`, and split `HoloSlateAvatar` forwarding ports into `crates/client/src/holo_slate/ports.rs`.

## [0.153.0] - 2026-12-05

### Added
- Added the `ExcavationBeam` contract and Pure-OOP decorator chain (`ResonantBeam<ToolGatedBeam<StratumHardnessBeam<MultiToolBeam>>>`) in `crates/client/src/earthworks/beam.rs`, replacing melee stroke-count mining with continuous 120 Hz tick-driven EVA Multi-Tool excavation (`36` ticks on soft soil, `54` ticks on stone/ore, `72` ticks on crust/gold/basalt/hull) with evenly spaced crack-stage transitions (`1 -> 2 -> 3 -> Cleaved`) and stage-gated acoustic pulses.
- Added `SatchelPort::satchel_open` across `EmbodiedAvatar`, `PlanetaryAvatar`, `BlackBoxAvatar`, and `HoloSlateAvatar` so open-satchel hand transfers are never hijacked by Multi-Tool Left-Click excavation or Right-Click holo-printing.

### Changed
- Removed bare-hand terrain digging (`BarePalmDig`, `DigStroke`, `bare_hand_digging`, `bare_hand_attire`, `excavation_effort`, and `overhead_aim`) across `crates/client/src/earthworks/`, `grip.rs`, `attire/rhythm/martial.rs`, `attire/pose/arms.rs`, and `attire/relic/`: terrain excavation now requires the EVA Multi-Tool (`HeldRelic::RigWrench`), while instant-pickup items (`FieldCamera`, `BlackBoxPod`, `LaserBeacon`), foraging, crane lowering, and seat perching remain available.
- Bound the EVA Multi-Tool (`HeldRelic::RigWrench`) permanently to the suit in `TossCadence::prime` so players can never accidentally cast away their excavation tool via double-tap `E`.

## [0.152.0] - 2026-12-02

### Added
- Added `ToolHologram` and `HoloBeamTarget` (`MeshTarget` decorator) in `crates/client/src/attire/relic/tools/hologram.rs`, projecting a rotating, self-illuminated (`0.68` glow, zero phantom point lights) 3D miniature of the armed blueprint or off-hand placeable block atop the Multi-Tool gun's upper emitter deck with 4 rising light filaments (cyan when ready, warm amber when ingredients are missing).
- Wired `HeldPalms::emit_tool_hologram` and `AvatarPresence::emit_tool_hologram` across `EmbodiedAvatar`, `PlanetaryAvatar`, `BlackBoxAvatar`, and `HoloSlateAvatar` so the gun-mounted block hologram stays locked to the Multi-Tool wrist frame in both first-person and third-person views.

### Changed
- Redesigned `ToolSculpture::emit_multi_tool_gun` (`HeldRelic::RigWrench`) in `crates/client/src/attire/relic/tools/mod.rs` from a C-spanner wrench into a sculpted sci-fi EVA Multi-Tool gun with an angled pistol grip, trigger guard, weathered titanium receiver shroud, flank energy conduits, forward emitter barrel with glowing cyan muzzle ring, and a top holo-projector emitter deck; recentered its 3/4 side profile in `RelicFigure::emit_showcase`.

## [0.151.0] - 2026-12-02

### Added
- Added the frameless Expanse-style `HoloSlateAvatar` (`Avatar` decorator) with `SlateCatalog` / `ReadyFirstCatalog<C>`, `HoloTintTarget` (`MeshTarget` decorator), `FramelessGlassPane`, `SlateConsole`, and `SightCapture` in `crates/client/src/holo_slate/`, exposing all 31 Space-Age recipes across 5 categories (`EVA`, `HULL`, `MACHINES`, `COCKPIT`, `DRIVE`) with rotating 3D holographic previews and live satchel ingredient counts.
- Added rebindable `ControlAction::GlassSlate` (default `C`, shown in Keybindings Settings and the `H` Controls HUD) and `SatchelPort` on `Avatar` so the EVA Multi-Tool (`RigWrench`) projects armed 3D world holograms (`PlannedMount`), prints structures directly into the world on Right-Click while consuming raw ingredients from the satchel, and excavates on Left-Click.

### Changed
- Removed raw block, crane, and ingot rendering from the open EVA glove palm in `RelicFigure::emit_in_palm` (keeping full 3D miniatures in `emit_showcase` for the glass slate hologram and satchel slots) and deleted dead `LimbFrame::emit_cradled_block`.
- Removed obsolete `ARCHITECTURE_REFLECTION.md` (fully implemented through `v0.122.0`) and cleaned up its stale link in `MASSIVE_MULTIPLAYER_DISCUSSION.md`.

## [0.150.2] - 2026-12-02

### Fixed
- Eliminated open triangular gaps along sloped terrain blocks on non-continental worlds (`size = 1`, `256` divisions) by keeping `ReliefCellCache::emit_sector` in watertight `ClipmapLod::SteppedCell` across the entire face instead of switching sectors at `dist > 3` from face center (`24 m` from spawn) to coarse `HorizonRing`/`LimbRing` quads, and removed the unused `HorizonRing`/`LimbRing` dead code from `ClipmapLod` and `PlanetHeightClipmap`.
- Added the `QuadPacking` contract and `DistinctCornerPack<P>` Yegor decorator over `AxisQuadPack` in `crates/engine/src/quad_batch.rs` so triangular slope side walls (with coincident quad corners) are rejected from `8-Byte` rectangular `PackedQuad` encoding and remain true triangles in `FreeQuad`.

## [0.150.1] - 2026-12-02

### Fixed
- Eliminated pitch-black creases between diagonal valley slopes by replacing raw hardware trilinear `t_radiance` sampling with solid-excluding 2×2×2 air interpolation (skipping `alpha < 0.002` solid voxels with an upward open-air fallback) in shared `radiance_optics.wgsl`, composed into `packed_quad.wgsl`, `free_quad.wgsl`, and `module_instance.wgsl` via the `RadianceOpticsWgsl<P>` (`WgslProgram`) Yegor decorator.
- Fixed harsh contrast and sun-fried overexposure by linearizing sRGB albedos before HDR lighting, applying full AgX inset → ACES → AgX outset tone mapping with linear-to-sRGB gamma encoding (`pow(..., 1/2.2)`), and calibrating `VisorExposure` key lux and `SolarPhotometry` low-elevation solar ramp.
- Added the `ReliefGlarePhotometry<P>` (`OpticPhotometry`) decorator guarding against sun-facing valley-slope glare at low solar elevation, softened `CavityPhotometry` partial-shade attenuation (`sqrt`), and added `AirNeighborhoodProbe<P>` (`RadianceProbe`) over `VoxelProbe` so `RadianceVolume::anchor_for` excludes adjacent solid slope voxels when probing viewer sky visibility.

## [0.150.0] - 2026-12-02

### Added
- Physical-scale lighting photometry and Yegor decorator chain (`OpticPhotometry`, `SolarPhotometry`, `CavityPhotometry<P>`, `GlowPhotometry<P>`, `BeamPhotometry<P>`, `ExposureAperture`, `InstantAperture`, `AdaptedVisor`, and `VisorExposure`) in `crates/engine/src/exposure/`, with zero extra VRAM/bandwidth overhead for ThinkPad T480 (Intel UHD 620 / GeForce MX150).
- Viewer sky/emitter cavity probing on `RadianceAnchor` (`anchor_for`, `viewer_sky`, `viewer_glow`) and `SpotlightBeam::bounced_lux` so daytime caves, shafts, and shelters naturally open visor exposure while outdoor sunlight suppresses helmet-lamp reflections on sunlit terrain.
- `StageDispatch` in `crates/engine/src/wgpu_backend/stage_submit.rs` encapsulating per-frame GPU pass submission and photometry binding.

### Changed
- Upgraded `SceneUniformBlock` (`752-Byte` `visor_exposure` slot) and all three forward WGSL shaders (`packed_quad.wgsl`, `free_quad.wgsl`, `module_instance.wgsl`) from SDR clamping to physical solar/ambient/emitter flux with AgX-inset filmic tone mapping applied before horizon sky-haze blending.
- Wired asymmetric `AdaptedVisor` adaptation (fast sunlight darkening, slower eye dark adaptation) into `WgpuPlatformSurface` live frames and `InstantAperture` into Polaroid plate captures.

## [0.149.0] - 2026-12-02

### Added
- Unified `120 Hz` `SimKernel` message-stream architecture in `crates/sanctuary/src/sim_kernel/` (`KernelBus`, `RingBus` zero-copy local ringbuffer, `BlackboxBus<B>` 60-second deterministic replay decorator, `SimClock`, `SimKernel`, and `LoopbackPlanet`), routing both solitary and multiplayer sessions through the exact same `SanctuaryEnvelope` pipeline.
- Pure-Rust deterministic LZ4 block codec (`ByteCodec`, `Lz4Codec`, `RawByteCodec` in `crates/world/src/chronicle/lz4.rs`), LZ4-compressed `BrickDelta` (`8×8×8` sparse voxel delta) and `GridBodyState` (`6-DOF` `BodyMotion` + docking + `BrickDelta`s) `WorldFact` variants, plus LZ4-compressed `LCWAL03` disk journals (`VaultStream`), `HostChronicle` wire envelopes (tag `8`), and MTU-budgeted `HorizonStream` batching.
- `CrewBerthAnchor` and `BerthArrivalSites<F>` Pure-OOP decorator in `crates/world/src/arrival_sites.rs` + `BodySpan::respawned_on`, guaranteeing every fresh singleplayer and multiplayer arrival starts on Earth's `OriginStone` / `SpawnStone` while allowing optional respawn at an intact player-bound `2×4×2` `CrewBerth` after traveling.
- `--headless` CLI verification suite (`HeadlessAudit`, `TimedAudit<C>`, `DeterminismReplayAudit`, `Lz4BrickAudit`, `EarthSpawnBerthAudit`, `ThinkPadProfileAudit` in `crates/client/src/headless_audit.rs`) verifying `120 Hz` dual-run determinism, LZ4 brick-delta streaming, Earth spawn & `CrewBerth` fallback, and ThinkPad T480 (`1920×1080`, `< 250 MB` VRAM) budgets without a display server.

### Removed
- Deleted the legacy `SavedPlanet` direct singleplayer path (`crates/sanctuary/src/saved_planet/`), migrating `DiskWorldVault::mount_solitary` and `PortalConfig::Solitary` onto `LoopbackPlanet` + `120 Hz` `SimKernel`.

### Changed
- Marked Stage 9 complete in `REBUILD_PLAN.md`.

## [0.148.0] - 2026-12-01

### Added
- Translation-free `FrustumRayBasis` (`SkySightBasis`), `CubeFaceRay`, `CubemapAtlas` (`SkyCubeAtlas`), and `PacedCubemap<A>` (`SkyCubeCadence`) Pure-OOP decorator chain in `crates/engine/src/atmosphere_lut.rs`, replacing the `128×64` lat-long LUT with a `32×32×6` (`24 KB`) hardware `Rgba8Unorm` sky cubemap paced at `1` face (`1,024` rays) per tick for spike-free ThinkPad T480 (Intel UHD 620 / GeForce MX150) frames.
- `NormalizedBeaconRing` (`SkyBeaconRing`) in `crates/client/src/firmament/lut_sky.rs` pre-normalizing celestial body directions on the CPU to eliminate per-pixel `normalize()` calls in `firmament_lut.wgsl`.
- `MonitorTarget` extracted into `crates/engine/src/wgpu_backend/monitor_target.rs` to keep `targets.rs` strictly under 300 lines.
- Geometric unit tests in `crates/engine/src/tests.rs` verifying `FrustumRayBasis::from_view_proj` across all 6 camera orientations (preventing sky ray inversion) and `PacedCubemap<CubemapAtlas>` pacing and cubemap face axes.

### Fixed
- Fixed inverted (`-ray_dir`) sky unprojection in `crates/engine/src/wgsl/firmament_lut.wgsl` caused by dividing `near_world` (`w == 0.0`) by `1e-5` against the Z-row-replaced `inv_view_proj`, which previously flipped the sky 180° and projected the lower cubic planet silhouette edge across the sky.

### Changed
- Switched `t_sky_lut` across `firmament_lut.wgsl`, `packed_quad.wgsl`, `free_quad.wgsl`, `module_instance.wgsl`, `layouts.rs`, and `targets.rs` from `texture_2d<f32>` to `texture_cube<f32>`, removing per-pixel `atan2`, `sqrt`, and `up`-axis seam jumps while giving terrain haze true 3D directional sky sampling.

## [0.147.0] - 2026-12-01

### Added
- `ShadowCast` Pure-OOP decorator chain (`NocturnalLampCast<SunShadowCast>` in `crates/engine/src/shadow_cast.rs`) reusing the idle `1024²` depth shadow map at night for a tight perspective EVA helmet spotlight frustum (`SpotlightBeam::shadow_view_proj`) and skipping the shadow pass entirely when both sun and lamp are dormant.
- Column-batched opacity scanning (`PlanetaryWorld::scan_opaque_column`, `ColumnClearance::scan_column_opacity`, `VoxelOcclusion::scan_column`) and incremental border-slice scrolling (`ColumnScan` in `crates/engine/src/radiance_volume/scan.rs`) that reuses overlapping columns across horizontal `2.0 m` walks (`128` border column scans instead of `57,344` point queries).

### Changed
- Switched main color and sky pipelines (`packed_quad.wgsl`, `free_quad.wgsl`, `module_instance.wgsl`, `firmament_lut.wgsl`, `pipelines.rs`, `canvas.rs`) from fragment `@builtin(frag_depth)` logarithmic depth to vertex-stage Reversed-Z (`GreaterEqual`, clear `0.0`), restoring Hardware Early-Z / HiZ for low-power GPUs (MX150, Intel UHD 620).
- Replaced nocturnal 13-step voxel raymarching in `evaluate_helmet_beam` with a single hardware `textureSampleCompareLevel` lookup against the nocturnal spotlight shadow map.
- Decoupled `RadianceVolume` geometry/sky caching from moving `PointLightCluster` emitter updates (`RadianceStamp`), eliminating full world-geometry rebakes when walking with an active third-person or companion helmet lamp, and switched `SkyColumnField` to boundary-only BFS queueing.

## [0.146.0] - 2026-12-01

### Added
- Scalable `B × T × H` propulsion physics decorators (`crates/world/src/grid_body/propulsion/mod.rs` & `stages.rs`): `NozzleOutput` (`AtmosphericNozzle(VacuumNozzle)`) and `PropulsionDrive` (`GimbalTrimDrive(ScalableBellArray(CoastingHull))`) with `BellProfile`, `NozzleBurn`, and `PropulsionWrench` wired into `GridBody::propulsion_wrench` and `GridBody::step_propelled`.
- Cross-section-driven peak thrust (`B × T` area), slenderness-driven vacuum specific impulse `I_sp` (`H / sqrt(B × T)`) with sea-level atmospheric over-expansion attenuation, and exact lever-arm torque `r × F` integrated against the `O(1)` Steiner center of mass and $3\times 3$ inertia tensor (`I_com^-1 * tau`), balanced so compact crane rockets escape Earth while heavy capital ships require orbital construction.
- `ScalableBellStage` (`crates/world/src/relief/vehicle_assembly/impulse/scalable.rs`) with deterministic `BTreeSet`-backed `BellClusterScan` wired into `CraftBlueprint::sample_loaded_impulse` so scalable `PropulsionBell` clusters fire in `VehicleAssembly` flight.
- Atomic unit tests in `crates/world/src/grid_body_tests.rs` verifying quadratic cross-section thrust scaling, length-driven `I_sp` and mass-flow reduction, atmospheric over-expansion penalties, exact `O(1)` Steiner CoM torque, Earth-launch vs. orbital capital-ship TWR balance, gimbal trim authority, and `ScalableBellStage` integration.

### Changed
- Checked off Stufe 6 item 1 in `REBUILD_PLAN.md`.

## [0.145.1] - 2026-12-01

### Fixed
- Decoupled jump height from inventory encumbrance in `BurdenedGait::pace_leap` and removed `SatchelBurden::scale_leap` so carried weight only slows horizontal walking pace while players can always jump cleanly over a full block height (`0.5 m`), including inside dug underground chambers.

## [0.145.0] - 2026-12-01

### Added
- Ship-local `DeckMotion` decorator chain (`HullDeckFloor(MagBootDeck(InertialDeck(BallisticFloat)))`) and `CrustGravity(DeckDynamicsField)` `InertialForce` decorators in `crates/client/src/avatar/deck/kinematics.rs`, bringing `1 g` linear thrust gravity, rotating-ring centrifugal gravity, Coriolis deflection, and `0 g` magnetic boot latching (`MagBootGrip`) into `DeckFooting`.
- Flight seat-lock release (`WheelRelease::FreeDeck`, `SeatTransition::ReleasedToDeck`) and momentum-preserving helm re-boarding (`CraftDrive::flight_dynamics`, `HelmedCraft::boarded_with_momentum`, `RocketDrive::boarded_with_momentum`) so pilots can leave the helm mid-flight while their `GridBody` keeps cruising, spinning, or burning.
- `CockpitConsole` (`crates/client/src/avatar/berth/console.rs`) encapsulating cockpit optics and controls slate cleanly inside `CockpitBerth`.

### Fixed
- Wired `AvatarBody::berth_presence` through `PlanetaryWorld::resolve_nested_berth` and updated `GuestWard`, `Aura`, `CompanionGlide`, and `CabinIntercomMedium` in `crates/sanctuary` to preserve `VesselBerth::Nested` and docked-station cabin intercom across coupled `GridBody`s.
- Fixed `PassengerBerth` dismounting in orbit to step onto the ship deck instead of snapping to planetary ground.
- Marked Stufe 5 complete in `REBUILD_PLAN.md`.

## [0.144.0] - 2026-12-01

### Added
- `BrightenedWave` pre-emphasis decorator (`crates/acoustics/src/dig_decorators/mod.rs`) and `StereoDigBake` 48 kHz stereo encoder (`crates/acoustics/src/dig_decorators/stereo.rs`) raising bare-hand digging pitch (`1.58x`), trimming muddy sub-500 Hz rumble, and adding gentle zero-delay left/right hand panning with a click-free 4 ms onset fade.

### Changed
- Upgraded the `acoustics` real-time mixing stream (`STREAM_RATE = 48_000`, `CHUNK_SAMPLES = 1920`), Linux/Windows hardware sinks, and `RigStrike::titanium` synthesis from 24 kHz to 48 kHz.
- Replaced linear interpolation in `TapeSample` (`crates/acoustics/src/tape.rs`) and `BurstVoice` (`crates/acoustics/src/voice.rs`) with Catmull-Rom cubic interpolation for cleaner pitch shifting and upsampling.

## [0.143.0] - 2026-12-01

### Added
- Neck-pivot head-nod camera arc in `SurfaceSightRay::brow_origin` (`crates/world/src/relief/sight_ray/mod.rs`) and `CameraHorizon::view_matrix_at` (`crates/client/src/horizon.rs`), so pitching the head downward lowers and advances the first-person eye point along the cranium arc (`NECK_RISE = 0.10 m`, `BROW_FORWARD = 0.09 m`, `HEAD_PITCH_RATIO = 0.65`) while keeping the torso upright and keeping the rendered camera aligned with `BodyPose::eye_origin` and crosshair raycasts.

## [0.142.0] - 2026-12-01

### Added
- Shadow-casting off-axis EVA helmet spotlight (`SpotlightBeam` in `crates/engine/src/lighting.rs`, `AvatarOptics::helmet_beam`, toggled via `ControlAction::HelmetLamp` / `L`) creating tense, sweeping shadows across subterranean shafts, ledges, and protruding clods.
- Zero-VRAM solid-voxel occupancy encoding in `RadianceVolume` alpha (`0` = solid, `1..=255` = air `sky_vis`), enabling 14-step L2-cached integer `textureLoad` voxel shadow raymarching inside the helmet spotlight cone across `packed_quad.wgsl`, `free_quad.wgsl`, and `module_instance.wgsl` with cone/range early-outs for ThinkPad T480 MX150 performance.

## [0.141.2] - 2026-12-01

### Fixed
- Fixed 3D perspective camera detection in `CameraRelativePass::bind_camera` (`crates/engine/src/camera_relative.rs`) and across `packed_quad.wgsl`, `free_quad.wgsl`, and `module_instance.wgsl` by checking the full perspective w-row norm `dot(vec3(m[0][3], m[1][3], m[2][3]), ...) > 0.25` instead of `view_proj[2][3] < -0.5` (which only held when looking toward `-Z`). Previously, looking in any other direction dropped out of camera-relative space (`Screen2d`), causing `world_pos` to miss the camera-relative `32³` `RadianceVolume`, `SunShadowCascade`, and logarithmic depth, making enclosed chambers bright everywhere except one direction.

## [0.141.1] - 2026-12-01

### Fixed
- Eliminated camera-rotation stutter inside underground chambers by adding a `2.0 m` hysteresis deadzone (`RadianceAnchor::within_deadzone`) to `RadianceVolume::refresh` so `eye_origin` brow-orbit movement during head turns never triggers full `32³` CPU re-bakes.
- Short-circuited `SkyColumnField::overhead_clear` when a column's top voxel is already solid and tightened `SKY_OVERHEAD_PROBES` from `48` to `24`.

## [0.141.0] - 2026-12-01

### Added
- Camera-anchored `32³` (`16 m³`, `128 KB` `Rgba8Unorm`) 3D `RadianceVolume` (`crates/engine/src/radiance_volume/`) composed via the Yegor decorator chain `OccludedEmitterField(SkyColumnField(DarkCavityField))` for true pitch-black (`#000000`) enclosed underground chambers, soft cave-mouth sky-visibility falloff across all 6 `CubePlanet` faces, and wall-occluded local RGB emitter lighting.
- `Face::opaque_at` and `PlanetaryWorld::opaque_at` (`crates/world`) with `WorldOcclusion`, `SceneRadiance`, and `LocalRadianceRing` (`crates/client/src/session/display/radiance.rs`) updating the GPU 3D radiance texture only on snapped-anchor, terrain-edit, or emitter changes.
- `@group(0) @binding(5..6)` 3D radiance sampling across `packed_quad.wgsl`, `free_quad.wgsl`, and `module_instance.wgsl`, gating ambient sky light and direct sunlight on `sky_vis` so sealed rooms without light sources render completely dark from every camera angle.

### Fixed
- Added the missing `RecordedOp::DrawSlotFree` arm to `PassDraft::execute_shadow_pass` (`crates/engine/src/wgpu_backend/canvas.rs`) so `FreeQuad` terrain facets, slopes, and earth clods cast directional Sun shadows, and tightened `SunShadowCascade::near_field()` depth span (`96 m`) and shader depth bias (`0.0010`) to stop sunlight from leaking through `0.5 m` ceilings.

## [0.140.2] - 2026-12-01

### Fixed
- Prevented enclosed underground chamber walls from flashing dark and bright while turning the camera by isolating non-physical diegetic overlays (`avatar.emit_placement_preview`, `world.emit_dig_cracks`, `world.emit_cosmic_field`) from `LuminanceHarvestTarget` via the `DiegeticCueStage<PhysicalFigureStage>` decorator (`crates/client/src/session/display/stage_cues.rs`), stopping placement hologram brackets (`glow = 0.94` / `1.9`) from injecting phantom `PointLightEntry` floodlights into `PointLightCluster`.

## [0.140.1] - 2026-12-01

### Fixed
- Eliminated disappearing dirt block walls when rotating the camera near large vertical wall quads by keeping `clip.z = (clip.w - 0.03) * 0.99999` linear in the vertex stage (`linear_infinite_clip`) and writing logarithmic depth in the fragment stage (`@builtin(frag_depth)`, `logarithmic_depth`) across `packed_quad.wgsl`, `free_quad.wgsl`, and `module_instance.wgsl`.
- Extracted `WgslInspection` into `crates/engine/src/wgsl/tests.rs` and added `naga` AST verification ensuring all 3D shaders emit `BuiltIn::FragDepth`.

## [0.140.0] - 2026-12-01

### Added
- `CrackOverlay` (`crates/world/src/relief/crack_overlay.rs`) emitting progressive stage `1..=3` digging fractures per frame via `TerrainMesh::emit_dig_cracks` without triggering terrain or meadow sector rebuilds.
- `PriorityUploadRing` (`UploadRing` decorator in `crates/engine/src/upload_ring.rs`) prioritizing interactive live edits (`<= 256 KB`) ahead of background streaming within the shared `<= 1.5 MB / Frame` ThinkPad T480 PCIe budget, with `StagingTarget::seal_slot` completion seals.
- `SlotExchange` (`crates/engine/src/lib.rs`) and polymorphic `StorageSlotEntry` (`Vacant` / `Priming` / `Resident` / `Swapping`) in `WgpuBufferArena` for atomic double-buffered GPU patch replacement.
- `DynamicFrameBelt` (`crates/engine/src/wgpu_backend/frame_belt.rs`) backing `16,384` compact `80-Byte` `PatchFrameUniform` slots in a read-only storage buffer indexed by `@builtin(instance_index)`.

### Fixed
- First-person hands and actors were silently dropped on planar `CubePlanet` worlds when `PackedQuad + FreeQuad` terrain draws exceeded the old `2,048` dynamic-uniform `MAX_PATCH_DRAWS` limit.
- Brief see-through world holes on every mining strike caused by destroying the live GPU sector buffer before `UploadBudgetRing` finished uploading the replacement buffer and by rebuilding full sectors on every crack stage.

## [0.139.0] - 2026-12-01

### Changed
- Replaced spherical `QuadSphere` / `BiomedQuadSphere` / `ShellBoundary` / `FrameShape::QuadSphere` projection with planar **`CubePlanet` & `BiomedCubeWorld`** (`CubicBoundary`, `BeveledBoundary`, `PerimeterFold`, `SeamBevel`, `BeveledGravity`) across `crates/world`, `crates/sanctuary`, and `crates/client`, while preserving deterministic `i64` `CosmicPos`, cross-OS `Brad64` Kepler orbits, and `0 Bytes` untouched `Brick8` RAM (`PlanetHeightClipmap` + `SanctuaryPlinth`).
- Extracted immutable `BevelBelt` (`crates/world/src/topology/boundary.rs`) to eliminate duplicated seam-bevel loops between `BeveledBoundary` and `BeveledGravity` (both reduced to 2-field decorators).
- Updated `REBUILD_PLAN.md`, `ENGINE_CONCEPT.md`, `AGENTS.md`, and `architecture_tests` to enforce `CubePlanet` and ban purged `QuadSphere` symbols.

### Fixed
- Eliminated radial block shrinking when digging downward and skewed dirt-block clods caused by spherical shell curvature.

## [0.138.0] - 2026-11-28

### Added
- Space-Age rocket parts in the starter kit: `PilotSeat`, `PhosphorConsole`, `DockingRing` x2, `PropulsionBell`, `PropellantTank` x2, `ThermalFin` x4.
- `CameraSpan` splitting recorded overlay ops at every `bind_camera` so layered overlays keep their own camera.

### Fixed
- Satchel inspection tray was invisible after pressing Tab because later HUD layers rebound the identity camera for the whole overlay draft.

## [0.137.0] - 2026-11-27

### Added
- Universal `GridBody` (`crates/world/src/grid_body/`) unifying planetary crust, magnetic assembly flanges, settled rovers, orbital stations and spacecraft, with `GridFleet`, `BodyMotion` (6-DOF), `BodyMooring`, `DockedLink`, and exact `O(1)` Steiner mass queries.
- Crane-free magnetic assembly flange: placing a `DockingRing` on the ground deploys a `MagneticFlange` `GridBody` that unlocks directly into a free body; orbital placement spawns a free `GridBody`.
- Physical `2x2x1` `DockingRing` coupling (`DockingPort`, `DockingClamp`, `FleetDockyard`) conserving Steiner momentum, with undocking.
- Inertial force decorators `ThrustGravity`, `CentrifugalRing`, `CoriolisDeflection`, `MagBootGrip`, `DeckDynamics`; `DeckFrame::local_acceleration`; walkable orbital `GridBody` decks.
- `VesselBerth::Nested`, `VesselDeck::resolve_nested_berth` / `couple_docking_rings` / `undock_craft`, `WorldEarthworks::park_moving_vehicle`.

### Changed
- `OrbitalFleetWorld` now holds a `GridFleet` and builds/harvests live on flying bodies; `origin` is private.

### Removed
- Legacy `WorldBlocks`, `CantileverRig`, `ParkedFleet`, `ParkedCraft`, `WorldCraft` (banned by `architecture_tests`).

### Known gaps
- Client-side seat-lock lift and `DeckFooting` force wiring remain open in Stufe 5.

## [0.136.0] - 2026-11-27

### Changed
- Completed **Stufe 4 (Deterministic `i64` `CosmicPos` Cosmos, Cross-OS Kepler Determinism & Sparse `QuadSphere` Planets)** of the Zero-Legacy Space-Age Engine rebuild (`REBUILD_PLAN.md`) across `crates/world`, `crates/engine`, `crates/sanctuary`, and `crates/client`:
  - Introduced `CosmicPos` (`[i64; 3]` in `0.1 mm` steps = `10,000 ticks/m`, `crates/world/src/cosmic_pos.rs`) with exact `i64` `relative_f32(camera)` camera-relative subtraction and `i128` overflow-free `distance_sq_i128` Hill-sphere distance checks, paired with the `CameraRelativePass<'a>` `FramePass` decorator and `CameraAnchor` (`crates/engine/src/camera_relative.rs`) subtracting `i64` camera coordinates before `f32` `wgpu` submission (`0.1 mm` precision even at `30.1 AU` Neptune).
  - Replaced OS `libm` transcendental calls in Kepler orbits, asteroid-belt dynamics, and planetary spin (`kepler.rs`, `belt.rs`, `spin.rs`, `ephemeris.rs`, `bubble.rs`, `cosmic_frame.rs`) with pure-Rust `Brad64` (`u64` binary radians `[0, 2π)` + `i128` `Q2.60` Horner polynomial `sin_cos_f64` and double half-angle `sqrt` `atan2_radians`), guaranteeing bit-identical `SolarEphemeris` states across Linux, Windows, x86_64, and ARM64.
  - Deleted `CubePlanet`, `BiomedCubeWorld`, `BeveledBoundary`, `CubicBoundary`, `PerimeterFold`, `BeveledGravity`, and `OrbitalShell`, replacing cubic `90°` bevels with round 6-shell **`QuadSphere` & `BiomedQuadSphere` planets** (`FrameShape::QuadSphere`, `ShellBoundary`, `ZoneGravity`, curvature-compensated `SurfaceClearance`, and radial `WheelTrack` / `GradedRoad`) that remain locally orthogonal (`0.5 m` grid) on the ground while forming seamless $C^\infty$ spheres from orbit.
  - Enforced **Sparse-Planet-Edits (`0 Bytes` untouched `Brick8` RAM)**: untouched planet shells stream surface heights directly from seed-evaluated `PlanetHeightClipmap` (`clipmap.rs`) and zero-brick `SanctuaryPlinth` crowns (`sanctuary_plinth.rs`), instantiating `Brick8` blocks strictly upon real excavation, building, or impact craters.

## [0.135.0] - 2026-11-27

### Changed
- Completed **Stufe 3 (`wgpu` + `8-Byte` Packed Quads + ThinkPad-60-FPS Rendering Engine)** of the Zero-Legacy Space-Age Engine rebuild (`REBUILD_PLAN.md`), removing all OpenGL (`glow`, `glutin`, `glutin-winit`, `CpuMeshBatch`, `GlMesh`) dependencies across the workspace (`crates/engine` & `crates/client`):
  - Built a pure-Rust `wgpu` backend (`WgpuStage`, `PassDraft`, `WgpuHostEnvironment`, `WgpuPlatformSurface`) targeting Vulkan on Linux and DirectX 12 / Vulkan on Windows with explicit Optimus hybrid-GPU selection (`ServerGpuChoice` composing `ArgumentGpuChoice<EnvironmentGpuChoice<FileGpuChoice<AcPowerChoice>>>` between `DiscreteHighPerformance` MX150 and `IntegratedLowPower` Intel UHD 620), `PresentMode::Fifo` `60 Hz` VSync pacing, `< 250 MB` `StrictVramGuard(VramLedger)`, and a throttled `<= 1.5 MB / Frame` (`1,572,864 B`) PCIe `UploadBudgetRing`.
  - Implemented CPU `u64` bitwise `GreedyBrickQuads` + `CornerOcclusion` + `SliceBitMerge` over `Brick8` occupancy bitmasks (`~15 µs` per `8×8×8` brick with precomputed `4 × 2-Bit` corner voxel AO and cross-brick seam culling) feeding an index-free **`8-Byte` `PackedQuad` (`vec2<u32>`, `23×` smaller than `184 B`)** `WGSL` storage-buffer vertex-pulling pipeline (`packed_quad.wgsl`) alongside `AxisQuadPack` / `QuadBatch`.
  - Added hardware-instanced low-poly `SpaceModule` rendering (`ModuleArchetypeBank`, `ModuleInstance`, `InstancedModuleStage`, `module_instance.wgsl`, `< 150` triangles per archetype scaled to `B × H × T`), a texel-snapped `1024²` directional `SunShadowCascade` + `<= 16` dynamic `PointLightCluster` (`LuminanceHarvestTarget` decorator), a `128 × 64` `2 Hz` (`0.5 s`) `AtmosphereSkyLut` (`firmament_lut.wgsl`), and shadow-free `240 × 160` Round-Robin (`RoundRobinGate`, `max. 1` monitor/frame) diegetic phosphor flight monitors (`PreviewAtlas`, `monitor_blit.wgsl`).

## [0.134.0] - 2026-11-27

### Changed
- Completed **Stufe 2 (`BrickArena` & Multi-Block Anchor System)** of the Zero-Legacy Space-Age Engine rebuild (`REBUILD_PLAN.md`), replacing per-block heap structures with flat `8×8×8` (`0.5 m`) voxel bricks, multi-block `ModuleAnchor`/`ModuleProxy` machines, interactive `B × T × H` scalable modules, and incremental `O(1)` Steiner inertia (`crates/world`, `crates/sanctuary` & `crates/client`):
  - Deleted `VoxelCells`, `ElevatedShape` (`Box<dyn VoxelShape>`), `TurfCoat`, `NaturalOverhang`, and `SodColumn` across `crates/world`, replacing them with unboxed `Copy` `BrickCell` (`Empty`, `RawAtom`, `ModuleAnchor(ModuleSpec)`, `ModuleProxy(AnchorOffset)`), `Brick8` (`512` cells + `8 × u64` occupancy & `8 × u64` granular bitmasks), and contiguous slot-recycling `BrickArena` with zero-allocation stack column scans (`visit_column`, `find_in_column_rev`).
  - Added **8 fixed multi-block Space-Age machines** (`> 1` block: `ArcFurnace` `2×2×3`, `AssemblyBench` `2×1×2`, `ElectrolysisPlant` `2×2×3`, walkable `AirlockChamber` `2×2×4`, `PilotSeat` `2×2×3`, `PhosphorConsole` `2×2×2`, `DockingRing` `2×2×1`, and `CrewBerth` `2×4×2`) and **3 grid-scalable functional modules** (`PropulsionBell`, `PropellantTank`, and `ThermalFin` in `B × T × H`) with low-poly 3D `ModuleSculpture` meshes, `SpanHologram` 12-corner docking previews, `ScaleDrag` interactive drag-and-scroll client placement, `WorldFact::ModulePlaced` WAL/P2P replication, and atomic dismantling via any `ModuleProxy` cell.
  - Integrated the `InertialBricks<V: BrickVolume>` Elegant-Objects decorator (`SteinerMass`, `SymmetricInertia`) maintaining exact incremental `O(1)` Parallel-Axis Theorem (Satz von Steiner) mass $M$, center of mass $\vec{c}$, and $3\times 3$ rotational inertia tensor $\mathbf{I}_{\text{CoM}}$ across atom and multi-block mutations.

## [0.133.0] - 2026-11-27

### Changed
- Completed **Stufe 1 (Tabula Rasa)** of the Zero-Legacy Space-Age Engine rebuild (`REBUILD_PLAN.md`), removing all fauna, Stone-Age, and medieval remnants in favor of a pure Space-Age EVA foundation (`crates/acoustics`, `crates/world`, `crates/sanctuary` & `crates/client`):
  - Deleted `crates/fauna` across the workspace along with `host_sounder.rs`, `remote_wildlife.rs`, `WoodlandLife`, `WorldFact::BoarStruck`, `hearth_works.rs` (`BakingOven`, `BloomeryForge`, `SmithyAnvil`), `earthworks/hearth/`, `attire/tome/` (`ArtisanTome`), medieval melee/smithing items (`KnightlySword`, `WoodenMallet`, `IronSpade`, `WoodmanAxe`, `TimberTorch`), and animal/eating audio waves.
  - Rebuilt crew wardrobe and gear around **100 % Space-Age EVA Pressure Suits** (`EvaAttire`, `SuitEnsemble`, `CrewIdentity`, `HeldHands`, `LampBeam` toggled via `KeyL` and replicated in `PresenceAttire` with zero extra wire bytes) composed through Elegant-Objects `TorsoSculpture` (`ChestDcuTorso`, `PlssPackTorso`) and `HeadSculpture` (`HelmetLampHead<RadioMastHead<PressureHelmHead<NeckRingHead<...>>>>`) decorator chains.
  - Provisioned Space-Age starter equipment from second 1 (`RigWrench`, `SuitRadio`, illuminated `HelmetLamp`, `RigStrike` acoustics, `EvaKitSatchel`, and `RelicCatalog` `0..=29`) and removed legacy `< 16`-byte seed tails, 36-byte `LKNK` handshakes, unstructured `LWEL` welcomes, and headerless WAL/survivor streams (`LCWAL02` magic header).

## [0.132.0] - 2026-11-26

### Added
- Replaced the exocentric Nose-Camera orrery table with an *Expanse*-style egocentric Newton Flight Director and added a Belly-Camera Predictive Touchdown Ghost via composable `OpticOverlay` decorators (`crates/client/src/menu/orrery_hud/` & `crates/client/src/drive/`):
  - `CompassRingOverlay`, `ProgradeDriftOverlay`, `BurnMagnetOverlay`, and `CourseAlignmentOverlay` (`NoseFlightHud` in `crates/client/src/menu/orrery_hud/`) paired with `FlightKinematics` & polymorphic `BurnVector` (`crates/client/src/drive/kinematics.rs`): projects a 360° boresight compass dial clamping off-axis `HOME` and `LUNA` bearings without sign reversal, Newtonian `(o)` Prograde / `(x)` Retrograde flight-path vectors with elastic drift tethers, and a drift-cancelling `BURN` / `RETRO` / `LOCKED` diamond lead magnet.
  - `TouchdownGhostOverlay` and `LateralSlipOverlay` (`BellyFlightHud` in `crates/client/src/menu/orrery_hud/`) paired with `TouchdownTrace`, `TouchdownFootprint`, and `TouchdownTone` (`crates/client/src/drive/touchdown_trace.rs`): integrates live ventral ballistic descent onto voxel terrain, projecting a 3D surface-aligned landing footprint ring, spire, and off-screen guard chevron color-coded across `SafeEmerald`, `CautionAmber`, and `CrashCoral` sink/slip regimes alongside a horizontal `SLIP` arrest reticle.
  - `HudSightStage` and `HudPen` (`crates/client/src/menu/orrery_hud/sight_stage.rs` & `hud_pen.rs`): Tell-Don't-Ask 3D-to-NDC ray/world projection and aspect-calibrated vector drawing collaborators eliminating public field getters and world-fixed `OrreryConsole` / `OrreryFrame` tables.

## [0.131.0] - 2026-11-26

### Added
- Added persistent player-created worlds, startup `CREATE WORLD` / `MY WORLDS` studio, and Pure-OOP Elegant-Objects decorators (`crates/client/src/menu/worlds/`, `crates/client/src/menu/lobby_modal.rs`, `crates/client/src/world_vault/`, `crates/sanctuary/src/saved_planet/` & `crates/world/src/seed.rs`):
  - `LobbyGateModal` `SessionModal` decorator (`crates/client/src/menu/lobby_modal.rs` & `crates/client/src/launch.rs`): opens normal sessions into `CREATE WORLD` (or `MY WORLDS` when worlds already exist) instead of dropping directly into an uncreated world, guards against premature menu dismissal, opens upon world activation or remote join, and re-engages if the active world is deleted.
  - `WorldPanel`, `WorldStudio`, `SavedWorldStudio`, and `PersistedWorldSink` (`crates/client/src/menu/worlds/`) paired with domain value objects `WorldTitle`, `WorldSlug`, `ScaleTier`, `SeedPhrase`, `WallEpoch`, and `DiskWorldVault` (`crates/client/src/world_vault/` & `crates/client/src/session/mounted_realm.rs`): lets players configure world name, world scale (`128 m` Moonlet up to `4,096 m` Continental via `SeededCosmos<EpsteinReachCosmos<...>>`), and custom or randomized seeds, and create, load, switch, or delete multiple worlds under `worlds/<slug>/` without shared `Rc<RefCell<...>>` state.
  - `SavedPlanet` & `LocalRealmLedger` (`crates/sanctuary/src/saved_planet/`), `SanctuaryHost::bind_journaled_cosmos` (`crates/sanctuary/src/sanctuary_host/`), and `BeltSatchel::survivor_manifest` (`crates/client/src/attire/pouch/`): persists blocks, excavations, cranes, commissioned/parked vehicles, offworld mutations, and player Hill-bubble position + satchel inventory across solitary sessions and live Co-op portals (`chronicle.wal` & `chronicle.wal.survivors`).
  - `WorldSeed` (`SplitMix64` in `crates/world/src/seed.rs`), `SeededFrequency` (`crates/world/src/noise/seeded.rs`), and `SeededGround` (`crates/world/src/tree/seeded_ground.rs`), plus lossless 64-bit seed sync inside `SolarProportions::inscribe_tail` / `decode_tail` (`crates/world/src/celestial/proportions.rs`): drives distinct procedural relief, subterranean mineral veins, and woodland groves across solitary and P2P multiplayer sessions.

## [0.130.1] - 2026-11-26

### Fixed
- Fixed `OriginStone` protruding above the ground and first-person downward camera projection aiming past the underfoot spawn block (`crates/world/src/biome.rs`, `crates/world/src/block/spawn_plinth.rs`, `crates/world/src/block/timber_grain/medium_shape.rs`, `crates/world/src/relief/molded_structure/world_blocks.rs`, `crates/world/src/relief/overhang_molds/mod.rs`, `crates/world/src/relief/facet.rs`, `crates/client/src/horizon.rs` & `crates/client/src/orientation/mod.rs`):
  - Restored full `GridCell::SPAN` (`0.5 m`) cube geometry with flush planar top inlays on `OriginPlinthMesh` and `SpawnPlinthMesh`, inlaid `OriginPlinthRelief` at `-GridCell::SPAN..0.0` via `WorldBlocks::inlay_sanctuary` so `OriginStone` sits completely flush (`bündig`) with neighboring `y = half` terrain blocks without sloping surrounding grass, and suppressed redundant grass caps/tufts on inlaid cells in `ReliefFacet::emit_ground_with_vault`.
  - Anchored `CameraHorizon::view_matrix_at` to a constant `0.09 m` cranial offset above the avatar's boot insteps (eliminating forward pitch projection when looking down) and extended unobstructed `MouseLook` pitch to `1.54 rad` (`88.2°`) so looking down in `FirstPersonSight` centers the `OriginStone` directly underfoot.

## [0.130.0] - 2026-11-26

### Added
- Added `KnuckleWince` vocal `"Aua!"` pain exclamation when striking hard rock bare-handed (`crates/acoustics/src/knuckle_wince.rs`, `crates/acoustics/src/dig_decorators.rs`, `crates/client/src/earthworks/debris.rs`, `crates/client/src/earthworks/reach.rs` & `crates/client/src/pickaxe_tests/`):
  - Synthesized `24 kHz` knuckle-on-stone impact transient followed by a two-syllable `/a/ -> /ʊ/ -> /ɐ/` formant-shaped `"Au-a!"` cry (`VowelTract` & `KnuckleWince::inflected` cycling across 4 natural pitch inflections).
  - Extended `StrokeResonance::rebound` and `DigOperation::rebound_stroke` in `SurfaceReach::strike` and `SurfaceReach::sustain` so bare-hand strikes against unyielding stone and ore emit `KnuckleWince` while tool rebounds, empty-sky swings, and soft earth/sand digging do not.

## [0.129.1] - 2026-11-26

### Fixed
- Fixed spawn plinth arrival stance and walkability so avatars always stand directly on `OriginStone` and `SpawnStone` instead of landing or getting stranded beside them (`crates/world/src/block/spawn_plinth.rs`, `crates/world/src/block/timber_grain/medium_shape.rs`, `crates/world/src/block/elevated_shape/mod.rs`, `crates/world/src/relief/molded_structure/cells.rs`, `crates/sanctuary/src/link_state/arrival.rs`, `crates/sanctuary/src/remote_planet/facets.rs`, `crates/sanctuary/src/cohort/directory.rs`, `crates/client/src/avatar/span.rs`, `crates/client/src/launch.rs` & `crates/client/src/session/headless/mod.rs`):
  - Sculpted `OriginPlinthMesh` and `SpawnPlinthMesh` at a walkable `0.25 m` (`PLINTH_HEIGHT`) architectural dais height (`<= 0.35 m` human stride) and anchored `VoxelCells::collect_medium_sites` to `ElevatedShape::crown_elevation` so avatars spawn cleanly atop the plinth and smoothly walk back onto it from any side even under full starter-satchel encumbrance.
  - Preserved unstreamed `WelcomeSpawn::Beacon` plinth support across `BodySpan::spawned_on` and `RemotePlanet::constrain_to_surface` before initial chronicle delivery, re-anchored legacy `(0, half, 0)` datum survivor records onto active sanctuary plinths, and aligned `SessionLaunch` and `HeadlessSession::solitary` directly onto `BodySpan::landed_on`.

## [0.129.0] - 2026-11-26

### Added
- Added indestructible planetary `OriginStone` arrival plinth and Pure-OOP spawn/ward decorators (`crates/world/src/block/spawn_plinth.rs`, `crates/world/src/arrival_sites.rs`, `crates/world/src/biome.rs`, `crates/world/src/relief/molded_structure/layers.rs` & `crates/client/src/avatar/mortal_motor.rs`):
  - `BlockMedium::OriginStone` (`code 30`) and `OriginPlinthMesh` (`CrownedPlinth<PlinthSlab, ...>` `PlinthSculpture` decorator chain in `crates/world/src/block/spawn_plinth.rs`), automatically seeded onto the temperate `+Y` sanctuary clearing via `ForestedZone(OriginPlinthRelief(LivingRelief / HollowRelief))` and `BarrenZone(OriginPlinthRelief(LivingRelief))` (`crates/world/src/biome.rs`).
  - `SanctuaryStructure` `MoldedStructure` decorator (`RiggedStructure(ParkedStructure(SanctuaryStructure(&WorldBlocks)))` in `crates/world/src/relief/molded_structure/layers.rs` & `world_blocks.rs`) locking indestructible sanctuary columns against loosening, excavation, undermining, overhead block stacking, and forged `SectorSnapshot` overwrites.
  - `ArrivalSites`, `MediumArrivalSites`, and `PrioritizedArrivalSites::sanctuary()` (`crates/world/src/arrival_sites.rs`) unifying `PlanetaryWorld::assigned_spawn_point` and multiplayer `SpawnBeacons::refresh_from` so admin `SpawnStone` plinths take priority while falling back to the world's `OriginStone`.

### Fixed
- Fixed post-death outer-space respawn in `HeliosphereWorld` (`crates/client/src/avatar/span.rs`, `crates/client/src/avatar/mortal_motor.rs`, `crates/client/src/launch.rs` & `crates/client/src/mortality_tests.rs`):
  - Replaced out-of-band `1,088 m..4,160 m` sky probe heights in `BodySpan::spawned_on` (which exceeded `HeliosphereWorld::near_earth` and stranded revived players in zero-g space) with `OriginStone` / `SpawnStone` surface anchoring and a near-crust fallback (`earth_half + 8 m`).
  - Added polymorphic `RevivalLocus` (`Grounded` / `Earthbound`) inside `MortalMotor` (`crates/client/src/avatar/mortal_motor.rs`) so dying offworld re-anchors `HeliosphereWorld` to `CosmicFrame::Earth` on the `OriginStone` without boolean flags in `BodySpan`.

## [0.128.0] - 2026-11-26

### Added
- Added storm-darkened overcast sky, foliage/terrain sunlight attenuation, and multi-stage precipitation acoustics (`crates/world/src/weather/`, `crates/client/src/rayleigh_shell/`, `crates/client/src/diurnal_pipeline/`, `crates/acoustics/src/rain_patter/` & `crates/client/src/avatar/rain_ear.rs`):
  - `PlanetaryWeather::overcast_at`, `StormDarkenedProjection`, `AtmosphericEnvelope::darkened`, and `OvercastCanopyEpoch` (`crates/world/src/weather/mod.rs`, `crates/client/src/rayleigh_shell/planets.rs`, `mod.rs`, `crates/client/src/diurnal_pipeline/epoch.rs` & `crates/engine/src/shader/glsl.rs`): swells active rain clouds into a closed dark Nimbostratus canopy, darkens Rayleigh sky optics and solar corona halos beneath storm decks without triggering false daytime stars or polar aurora, and attenuates direct terrain/grass sunlight while clearing back to full sunshine above the cloud deck.
  - `MuffledCanopy(WindSwell(PatterDrops(CanopyWash)))`, `ShowerDemand`, `RainWaveTrace`, `PrecipitationCue`, and `RainEarMotor` (`crates/acoustics/src/rain_patter/`, `deck.rs`, `tape.rs` & `crates/client/src/avatar/rain_ear.rs`): streams exact-periodic `24 kHz` woodland rain patter, cabin-muffled roof rain, and hushed polar snowfall loops through `SoundDeck` with zero runtime heap allocations and smooth lease fadeout.

### Fixed
- Fixed Wayland/X11/DWM compositor destination-alpha bleed-through across translucent clouds, plumes, and modal backdrops by enforcing opaque window surfaces in `GlHostEnvironment::attach` (`crates/client/src/host_env.rs`), switching all blend passes to `gl.blend_func_separate` (`vessel_stage.rs`, `chat_modal.rs`, `solar_chart/mod.rs`, `escape_menu/panels.rs`), and adding a permanent `SourceFileAudit` guard in `crates/client/src/architecture_tests.rs`.
- Replaced threshold-switching cloud billboard axes in `CloudVolume::emit_puff` (`crates/world/src/weather/strata.rs`) with continuous `Quat::from_rotation_arc` alignment, removed internal grid-Moiré terms in `glsl.rs`, and gated test-only hearth/folio constructors under `#[cfg(test)]` for zero compiler warnings across `--bins` and `--tests`.

## [0.127.1] - 2026-11-26

### Fixed
- Raised troposphere cloud strata (`34 m / 48 m / 60 m` baselines in `CloudStratum`), lowered moisture condensation coverage to keep skies predominantly open (`> 65 %` clear in `Temperate`), gated adjacent cube-face horizons in `TroposphereDeck`, and replaced hard-edged 6-sided cloud slabs with camera-facing multi-puff billows (`CloudVolume`) rendered via multi-lobed radial `discard` feathering and sunlit silver rims in `crates/engine/src/shader/glsl.rs`.
- Refined `LocalDownpour` raindrops and snowflakes with radial shader falloff and separated `CloudVeil` cockpit vapor immersion (`v_glow < -7.5`) from feathered cloud puffs (`crates/world/src/weather/precipitation.rs`).

### Removed
- Removed hanging rectangular `RainShaft` Virga curtain quads so distant showers never project oppressive rectangular slabs from the sky (`crates/world/src/weather/strata.rs`, `mod.rs` & `crates/world/src/lib.rs`).

## [0.127.0] - 2026-11-26

### Added
- Added diegetic culinary baking, bloomery ore smelting, **Space-Forged** vacuum titanium metallurgy, and `SmithyAnvil` tool forging (`crates/world/src/block/hearth_works.rs`, `crates/client/src/earthworks/hearth/`, `crates/client/src/attire/tome/` & `crates/sanctuary/src/cohort/mod.rs`):
  - `BakingOven` (`BAKING OVEN`, recipe `#30`: `2 QuarriedStone + 1 DeadwoodBough`), `BloomeryForge` (`SMELTING FORGE`, recipe `#31`: `3 QuarriedStone + 1 TimberTorch`), and `SmithyAnvil` (`SMITHY ANVIL`, recipe `#32`: `2 QuarriedStone + 1 TimberBlock`) with directional 3D sculpted meshes (`BakingOvenMesh`, `BloomeryForgeMesh`, `SmithyAnvilMesh`).
  - Pure-OOP `ThermalHearth` decorator chain (`CulinaryOven(ColdStone)` for `~250 °C` wood-fired `BoarMeat -> RoastedBoar` baking with full bruise relief and `24 s` vigor, and `VacuumForge(AtmosphericBloomery(ColdStone))` for `~1,300 °C` `CopperOre -> CopperBloom` & `IronOre -> IronBloom` atmospheric reduction plus oxygen-free `CrustBlock + IronOre -> 2 TitaniumBillet` vacuum reduction in orbital space or on airless moons/asteroids; `crates/client/src/hearth_smithy_tests.rs`).
  - Server-authoritative `SolarProportions::vacuum_locus` & `GuestCohort::apply_inventory_notice` validation rejecting oxygen-sensitive titanium reduction (`#103`) inside planetary atmospheres and rejecting wood-fired hearth recipes (`#100..=#102`) in airless vacuum (`crates/sanctuary/src/tests/vacuum_forge.rs`).

### Changed
- Gated all forged copper, iron, and titanium tools (`WoodmanAxe`, `CopperSpade`, `CopperPickaxe`, `IronSpade`, `IronPickaxe`, `KnightlySword`, `TitaniumSpade`, `TitaniumPickaxe`) and `TitaniumHull` plates behind `CraftVenue::SmithyAnvil` (`ArtisanTome` opened by interacting with a placed `SmithyAnvil`) and smelted `CopperBloom`, `IronBloom`, and Space-Forged `TitaniumBillet` feedstock instead of raw ores or `TitaniumHull` blocks.

## [0.126.0] - 2026-11-26

### Added
- Added realistic 4-tier tool material progression (`Wood/Flint -> Copper -> Iron -> Titanium`) and diegetic 3D tool wear (`crates/client/src/attire/relic/`, `crates/client/src/attire/pouch/`, `crates/world/src/survivor/` & `crates/world/src/block/timber_grain/mining_edge.rs`):
  - `HeldRelic::WoodenSpade`, `CopperSpade`, `TitaniumSpade`, `CopperPickaxe`, and `TitaniumPickaxe` (`codes 37..=41` in `RelicCatalog` and `SurfaceFind` `codes 11..=15`, `MiningEdge::CopperPick` & `TitaniumPick`, and `ArtisanTome` recipes `#25..=#29` filling all `12` slots of the `3 × 4` `1 TOOLS` folio page without scrolling): scales spade excavation from `4 -> 3 -> 2 -> 1` strikes, adds tough ductile copper tools (`64` endurance vs. `24` for wood/flint), and unlocks 1-strike aerospace titanium tools (`420` endurance vs. `160` for forged iron; `crates/client/src/tool_wear_tests.rs`).
  - `ToolCondition` (`Pristine`, `Scuffed`, `Chipped`, `Splintered`), `ToolTemper`, `SatchelTemper` (`crates/client/src/attire/pouch/temper.rs`), `SpadeSculpture`, `PickaxeSculpture`, and `ToolSculpture` (`crates/client/src/attire/relic/tools/`): accumulates hardness-dependent wear across block excavation (`1..=3` strain), deflected strikes on impenetrable rock, timber felling, and wildlife combat, sculpting progressive tarnish, chipped asymmetric blades/tines, loose canted sockets, and shaft splinters directly onto held, multiplayer-replicated (`PresenceAttire`, `0` extra wire bytes), and stowed `SatchelTray` 3D tool figures before shattering exhausted tools and syncing `SatchelManifest` expenditure.

### Changed
- Corrected forged metal tool recipes in `RECIPE_CATALOG` and `RelicCatalog::recipe_spec` (`IronSpade` `#5`: `1 PlankBlock + 2 IronOre`, `WoodmanAxe` `#0`: `1 PlankBlock + 2 IronOre`, `KnightlySword` `#6`: `1 PlankBlock + 3 IronOre`, and pure-hardwood `WoodenMallet` `#4`: `2 DeadwoodBough`) so steel blades require `IronOre` rather than `FlintStone`.

## [0.125.0] - 2026-11-26

### Added
- Added deterministic 3-layer fly-through troposphere clouds, moisture-converging dark rain clouds, distant Virga rain shafts, near-camera rain/snowfall, and cockpit cloud-immersion fog (`crates/world/src/weather/` & `crates/engine/src/shader/`):
  - `TroposphereDeck`, `CloudStratum`, `CloudVolume`, and `CloudVeil` (`crates/world/src/weather/mod.rs`, `strata.rs`, `precipitation.rs`): renders three distinct altitude corridors (`Cumulus/Nimbostratus`, `Altostratus`, and `Cirrus` below the 3D `Arctic` aurora ionosphere) in logarithmic-depth alpha space (`v_glow < -3.5`) with solar facet shading, golden twilight blush, nocturnal silhouettes, and smooth `0.065 m` cockpit vapor immersion when aircraft fly through clouds (`O(1)` local `9 × 9` cell window, `0` heap allocations, `0` extra multiplayer wire bytes).
  - `MoistureField`, `ConvergenceCell`, `ClimateHumidity`, `RainShaft`, and `LocalDownpour` (`crates/world/src/weather/moisture.rs` & `precipitation.rs`): advects two converging wind trains per `ClimateZone`, darkening cloud bellies via Beer-Lambert self-shadowing as moisture accumulates, triggering local `RainShaft` curtains and toroidal falling rain streaks (`Arctic` snowflakes) above the saturation threshold before draining back to fair skies, while evaporating low rain over arid `Desert` (`crates/world/src/weather/tests.rs`).

## [0.124.0] - 2026-11-26

### Added
- Added penetrable 3D `Arctic (-X)` ionosphere aurora curtains, $C_4$-symmetric $L^4$ superellipse magnetic ovals, diegetic `-X` horizon compass glow, and polymorphic planetary magnetospheres (`crates/client/src/rayleigh_shell/ionosphere.rs`, `magnetosphere.rs`, `catalog.rs` & `crates/client/src/firmament_glsl/`):
  - Decoupled the geomagnetic aurora pole (`ClimateZone::Arctic` `-X`) from the corner-to-corner `ApexSpin` diurnal rotation axis so polar lights crown the center of `Arctic` symmetrically across all four quadrants while neighboring `Temperate`, `Jungle`, and `Steppe` skies remain clear overhead with a subtle western `-X` horizon glow.
  - Replaced the flat 2D ceiling plane and `on_earth` distance cutoff with a 5-step 3D AABB ionosphere slab occluded by the solid planetary crust, allowing rockets to fly directly through `557.7 nm` emerald-to-`630 nm` violet/crimson curtains into orbit and scaling dynamically with `body_h` across continental worlds (`up to 4096³`) and remote servers.
  - Added polymorphic `Magnetosphere` spectra to `SolarAirCatalog` (`Earth` emerald-violet `Arctic` dipole, `Titan` Saturnian indigo-magenta methane curtains, `Mars` crustal cyan-UV wisps, and `Magnetosphere::void()` on `Venus` and airless moons).

### Refactored
- Split `firmament`, `gl_firmament`, and `firmament_glsl` into focused Pure-OOP submodule directories (`<= 250` lines per file, `<= 4` fields per struct) and extracted `GrainCubeMesh`, `RelicTokenLexicon`, `CohortGate`, and `AuthoredChronicle` trait implementations to satisfy workspace-wide local-`impl` architectural audits.

## [0.123.1] - 2026-11-26

### Changed
- Simplified `ArtisanTome` right-page inspection clarity (`crates/client/src/attire/tome/polaroid.rs`, `pages.rs` & `crates/client/src/attire/burden/slot.rs`):
  - Removed the `LOCKED` plaque and trailing `-> [Product]` preview from `IngredientFormula` so only the centered required ingredients (`[Ing 1] + [Ing 2]` or `[Ing 1]`) and, when craftable, the `CRAFT` action button appear below the Polaroid showcase (`crates/client/src/attire/tests/tome.rs`).
  - Framed unready recipe compartments in `LeftGridFolio` in red to match missing ingredient borders.
  - Replaced the button-shaped `SlotBurden::emit_grade_badge` plaque with `SlotBurden::emit_polaroid_chin`, stamping unframed `WEIGHT: <GRADE>` ink directly onto `PolaroidCard`'s cream paper margin beneath the item title.

## [0.123.0] - 2026-11-26

### Added
- Redesigned `ArtisanTome` (`crates/client/src/attire/tome/`) into a tactile two-page ringed Field Folio built from Pure-OOP Elegant Objects decorator chains (`<= 270` lines per file, `<= 4` private fields per struct):
  - `RecipeShelf` domain decorator chain (`ReadyStockShelf(TabbedShelf(CanonicalShelf))` in `crates/client/src/attire/tome/shelf.rs`) and `TomeBookmark` / `FolioTab` / `StockScope` / `FolioSelection` (`bookmark.rs` & `domain.rs`): partitions all `25` canonical multiplayer recipes across four zero-scroll `3 × 4` index sections (`1 TOOLS`, `2 BLOCK`, `3 ROVER`, `4 ORBIT` switched via `Tab` or `1`–`4`), navigates the 2D compartment grid via `WASD` and mouse wheel, and toggles `[X] READY TO CRAFT` (`F`) with automatic jump to stocked tabs and Null-Object `VacantScopePlaque` protection.
  - `FolioSpread` 3D layout decorator chain (`RightPolaroidFolio(LeftGridFolio(IndexTabbedFolio(RingSpineFolio(SlateFolioCovers))))` in `spread.rs` & `pages.rs`) and `SlotPlaque` decorators (`ReadinessPipCompartment`, `PinnedPolaroid(PolaroidCard)`, `IngredientFormula`, and `SlotBurden::emit_grade_badge` in `polaroid.rs` & `burden/slot.rs`, plus `LimbFrame::rolled` in `limb.rs` and `HeldRelic::short_title` in `relic/`): sculpts four metallic spine rings, protruding color-coded side index tabs, emerald readiness corner pips, a tilted thumbtack-pinned Polaroid showcase on the right page, 3D visual ingredient equations (`[Ing 1] + [Ing 2] -> [Yield]`), and weight-grade badges (`crates/client/src/attire/tests/tome.rs`).
- Added crafting UI concept board (`crafting_book_variants.jpg`) in the repository root.

## [0.122.0] - 2026-11-25

### Added
- Added telescope `FusionDriveStar`s, orbital line-of-sight `LaserBeacon`s, centralized `PresenceAttire` 6-bit hand packing (`0..=63`), and `OffworldVault` Idle-TTL cold `SectorSnapshot` RAM eviction:
  - `SkySignal` & `SignalKind` (`FusionDriveStar` vs. `OpticalBeacon` in `crates/world/src/celestial/sky_signal.rs`, `11` bytes on wire), `SkyHorizon` (`crates/sanctuary/src/sky_signals.rs`), `PulseCodec` (`crates/sanctuary/src/envelope/pulse_codec.rs` with `0`-byte trailers when idle), `CompanionPortal::sync_sky_watch`, and `EmbodiedAvatar::sync_world_presence` (`6×/24×` `OpticZoom` detection): streams up to `4` bright cyan-white cruciform `FusionDriveStar`s (`> 2.4 km` distant burning `FusionTorch` ships) strictly to vacuum/orbital observers or nighttime surface observers actively peering through a `6×/24×` camera into their open sky hemisphere (`0` extra wire bytes for daytime, underground, or unzoomed players; `crates/sanctuary/src/tests/sky_signals.rs`).
  - `BlockMedium::LaserBeacon` / `LaserBeaconMesh` (`code 26` in `crates/world/src/block/forensic_blocks.rs` & `timber_grain/`), `HeldRelic::LaserBeacon` (`code 36`, `ArtisanTome` recipe `#24`: `2 GoldOre + 1 CopperOre`), `PresenceAttire::pack_hands` / `unpack_hands` (`crates/world/src/presence/attire.rs`, `0` extra wire bytes), `SectorSnapshot::collect_medium_sites`, and `SpawnBeacons::optical_beacons` (`crates/sanctuary/src/admin_ward.rs`): renders sculpted emerald optical beacons locally and projects pinpoint orbital `OpticalBeacon` markers (`160 m .. 65 km`) strictly above the beacon's `ClimateZone` tangent horizon plane (`0` extra wire bytes to other `ClimateZone`s and behind the planet) in both singleplayer (`HeliosphereWorld::emit_cosmic_field`) and multiplayer (`RemotePlanet::emit_cosmic_field`).
  - `OFFWORLD_IDLE_TTL_SECS` (`180.0 s`) and `OffworldVault::evict_to_cold` (`crates/world/src/celestial/heliosphere/vault.rs` & `vicinity.rs`): folds modified sectors of uninhabited moons and `BeltRock` asteroids into compact raycast-free `WorldFact::SectorSnapshot`s after `180 s` idle (or longest-idle at the `32`-body pool cap), drops the `CubePlanet` instance from RAM (`0 Bytes`), scans cold `SectorSnapshot`s without waking `CubePlanet`s, and rehydrates identically on return (`crates/world/src/offworld_eviction_tests.rs`).

### Changed
- Updated reference documentation across `docs/ROADMAP.md`, `docs/BLOCKS.md`, `docs/MULTIPLAYER.md`, `server.toml`, `ARCHITECTURE_REFLECTION.md`, and `MASSIVE_MULTIPLAYER_DISCUSSION.md` to match the `v0.122.0` architecture (`<= 300` lines, `<= 4` fields, 37 `HeldRelic` items, `SurvivorStore`, `ChatMedium`, `SkyHorizon`, and cold `OffworldVault` eviction).

## [0.121.0] - 2026-11-25

### Added
- Added emergent Hard-Sci-Fi sandbox decorators (`Paket 5` — 100% horizon-local with zero global broadcasts):
  - `CargoBallast<S>` (`ImpulseStage` decorator in `crates/world/src/relief/vehicle_assembly/impulse/stages.rs` and `RigidImpulse::with_cargo_ballast` in `impulse/mod.rs`), physical mineral hull densities (`GoldOre > IronOre > CopperOre > QuarriedStone` in `part/propulsion.rs`), `SatchelBurden::ballast_tonnage` (`crates/client/src/attire/burden/mod.rs`), and `TransferArc::sample_flip_burn_with_accel` (`crates/client/src/drive/transfer_arc/mod.rs` and `RocketDrive`): scales spacecraft `a = F / m` acceleration, principal rotational inertia, `SolarChartModal` Brachistochrone plotting, and `FlipBurnReadout` turnaround warnings dynamically with hull ore blocks and pilot satchel cargo (`crates/client/src/drive/hard_scifi_sandbox_tests.rs`).
  - `ChatMedium` decorator chain (`SuitTransceiverMedium(AtmosphericVoiceMedium(CabinIntercomMedium(HelmetContactMedium)))` in `crates/sanctuary/src/chat_medium.rs`, `CosmicFrame::atmospheric_sound` in `crates/world/src/celestial/bubble.rs`, and `ProximityUtterance::radio_silent` in `crates/world/src/presence/utterance.rs`, wired into `CohortPulse::relay_utterance` and `HostAura::receive_utterance`): carries open voice up to `96 m` on atmosphere-bearing worlds (`Earth`, `Mars`, `Venus`, `Titan`), `0 m` open sound in airless vacuum (`Luna`, `BeltAsteroid`, `DeepSpace`), `<= 32 m` EVA suit VHF radio unless silenced with `~`, `<= 1.85 m` visor-to-visor helmet conduction under total radio silence, and `240 km/s` pressurized cabin intercom across shared `VesselBerth::Aboard` hulls (`crates/sanctuary/src/tests/vacuum_chat.rs`).
  - `BlockMedium::VitrifiedBasalt` / `VitrifiedBasaltMesh` (`code 24`, `HeldRelic::VitrifiedBasalt = 34`), `BlockMedium::BlackBoxPod` / `BlackBoxPodMesh` (`code 25`, `HeldRelic::BlackBoxPod = 35` with single-click `instant_pickup`, `ArtisanTome` recipe `#23` in `crates/world/src/survivor/catalog.rs` & `crates/client/src/attire/tome.rs`), and `FlightResidue` (`crates/client/src/drive/rocket/residue.rs`): vitrifies planetary launchpads beneath active `FusionTorch` plumes into obsidian-glassy basalt with glowing cooling fissures, ejects salvageable safety-orange `BlackBoxPod` capsules upon severe spacecraft impacts (`v_norm < -26 m/s`), and unfolds the tilted ruled `IncidentSheet` telemetry log on `WheelClick` in hand.

### Changed
- Consolidated solar-system scaling directly onto `[world] size = 1..=32` plus optional `asteroid_density` (`COSMOS_PLAN.md` Phase 2), removing independent distortion overrides (`body_scale`, `sun_scale`, `distance_scale`, `[cosmos] scale`, `--*-scale`, `BodyRatios`, and `CosmosOverrides`) across `SolarProportions` (`crates/world/src/celestial/proportions.rs`), `BeltDensity` (`crates/client/src/cosmos_scale.rs`), `ServerCosmosScale` (`crates/sanctuary/src/config/cosmos.rs`), `server.toml`, and `docs/SETTINGS.md`.

## [0.120.0] - 2026-11-25

### Added
- Added raycast-free `SectorSnapshot` cell-state WAL compaction and multi-core `ClimateZone` / `PulseInbox` sharding (`Paket 4`):
  - `SectorSnapshot`, `SectorColumnState`, `SnapshotBlock`, and `RigSnapshot` (`crates/world/src/chronicle/snapshot.rs`, wire tag `16` on `WorldFact::SectorSnapshot`), `NaturalOverhang` (`crates/world/src/relief/molded_structure/overhang.rs`), and `SectorMoldsView` / `SectorMoldsTarget` (`crates/world/src/relief/overhang_molds/snapshot.rs`): captures and applies net `4 m × 4 m` (`8 × 8` `GridCell`) `ShaftExcavation` deltas, `64`-bit `TurfScars` bare-soil masks, air-exposed `SubterraneanVeins` mineral seams (preserving Zero-Knowledge X-Ray anti-cheat), `WorldBlocks` (all sculpted `MoldArchetype`s, 8-way `FieldCamera` tripod angles, living `TurfCoat` sod, and undercut natural slope crowns), and `CantileverRig` cranes with suspended `CraftCluster`s in `O(cells)` with **zero `SurfaceSightRay` raycasts**.
  - `SnapshottedChronicle<S>` (`crates/sanctuary/src/snapshot_chronicle.rs`), `ChronicleEntry` (`Superseded` vs. `Active` in `crates/sanctuary/src/chronicle_log.rs`), atomic startup WAL compaction in `DiskVaultChronicle::replay_and_open` (`crates/sanctuary/src/chronicle_decorators.rs` and `vault_stream.rs`), and `SpatialFactIndex::prune_superseded` + `HorizonStream` unacked-tail pruning (`crates/sanctuary/src/spatial_chronicle/`): folds hot `3 × 3` sector neighborhoods into compact `SectorSnapshot`s live and rewrites SSD WAL journals atomically on server restart while rejecting untrusted guest `SectorSnapshot` petitions and withholding premature `Temperate` stream gathering before a guest's first live `GuestPulse` (`crates/sanctuary/src/tests/sector_sharding.rs`).
  - `ZoneShards` (`crates/world/src/planet/shards.rs`, wired into `CubePlanet`, `HeliosphereWorld`, `OffworldVault::step_warm_bodies`, `SanctuaryHost::step_active_surface`, and `HostedPlanet`) plus `PulseInbox` with `ParallelInbox(SequentialInbox)` (`crates/sanctuary/src/inbox_batch.rs`): keeps uninhabited undisturbed `ClimateZone`s at `0 %` CPU (`Dormant`), steps multiple occupied/regrowing `ClimateZone` faces and warm off-world bodies concurrently across CPU cores via `std::thread::scope`, and decrypts inbound ChaCha20-Poly1305 companion packet bursts in parallel across CPU cores in deterministic arrival order.

## [0.119.0] - 2026-11-24

### Added
- Added Expanse-inspired `TitaniumHull` and `CarbonSilicate` spacecraft hull materials, ultralight keel mass scaling, high-G Epstein burn authority, and ceramic atmospheric entry aerobraking:
  - `BlockMedium::TitaniumHull` & `BlockMedium::CarbonSilicate` (`crates/world/src/block/timber_grain/`), `AerospacePlating` (`crates/world/src/block/aerospace_hull.rs`), `HeldRelic::TitaniumHull` & `HeldRelic::CarbonSilicate` (`crates/client/src/attire/relic/`), `ArtisanTome` (`2× IronOre + 1× CrustBlock -> 4× TitaniumHull`, `1× GoldOre + 2× FlintStone -> 4× CarbonSilicate`), `RelicCatalog` (`RELIC_SLOT_COUNT = 34`), and 6-bit dual-palm wire packing in `YouthAttire::multiplayer_bytes` & `SatchelManifest::reconcile_from_presence`: sculpts riveted matte titanium keel plates and staggered stealth ceramic tiles over glowing cyan-blue carbon-silicate lace across all 16 `MoldArchetype` forms with zero extra network wire bytes.
  - `PartPropulsion::part_mass` (`crates/world/src/relief/vehicle_assembly/part/propulsion.rs`), `CraftBlueprint::aerospace_framed` / `thermal_shielded`, `RigidImpulse::keel_fusion_velocity_delta` (`crates/world/src/relief/vehicle_assembly/impulse/mod.rs`), `SurfaceContact::resolve_gas` (`crates/world/src/surface_contact.rs`), and `AtmosphericEntryStep` (`crates/client/src/drive/reentry_step.rs`, wired into `RocketDrive`): reduces aerospace hull dry mass (`0.12` titanium, `0.08` carbon-silicate vs. `0.35` timber/earth), unlocks ~11G (`108 m/s²`) sustained Epstein burns and faster `HelmChart` Brachistochrone transfers on aerospace-framed hulls, and aerobrakes smoothly without rotational buffeting during steep planetary reentry and gas-envelope flight (`crates/client/src/drive/expanse_hull_tests.rs`).

## [0.118.0] - 2026-11-24

### Added
- Added two-tier `FlintPickaxe` & `IronPickaxe` mining progression and solid rock/ore hardness guards:
  - `MiningEdge` (`BarePalm`, `FlintPick`, `IronPick` in `crates/world/src/block/timber_grain/mining_edge.rs`), `BlockMedium::yields_to`, `ReliefElevation::layer_yields_to`, `Face::surface_yields_to`, and `WorldEarthworks::surface_yields_to` across planetary, celestial, woodland, and Sanctuary world decorators: prevents bare hands and `IronSpade` from cracking or harvesting solid rock and ores (`QuarriedStone`, `CrustRock`, `CopperOre`, `IronOre`, `GoldOre`) while keeping `TurfEarth`, `Sand`, and placed timber/craft blocks diggable without a pickaxe.
  - `HeldRelic::FlintPickaxe` (`1× DeadwoodBough + 3× FlintStone` in `ArtisanTome` and `RelicCatalog`, cleaving `QuarriedStone`, `CopperOre`, and `IronOre` in 3 strikes) and `HeldRelic::IronPickaxe` (`1× PlankBlock + 2× IronOre`, cleaving deep `CrustRock` and `GoldOre` in 2 strikes), complete with 3D `ToolSculpture` palm/showcase meshes (`crates/client/src/attire/relic/tools.rs`), `GroundToolFigure` floor litter (`SurfaceFind::FlintPickaxe` & `SurfaceFind::IronPickaxe`), 5-bit multiplayer attire sync, and `SatchelManifest` survivor persistence (`crates/client/src/pickaxe_tests.rs`).

## [0.117.0] - 2026-11-24

### Added
- Added server-issued `PassportStamp` survivor identities, disambiguated `Callsign`s, human-readable server inventory rosters, and callsign-labeled proximity chat:
  - `Callsign` (`crates/world/src/presence/callsign.rs`), `ProximityUtterance::named` / `formatted_line` (`crates/world/src/presence/utterance.rs`), `SurvivorRecord::with_callsign` / `inscribe_roster_entry` (`crates/world/src/survivor/record.rs`), and `RelicCatalog::slug` / `SatchelManifest::inventory_summary` (`crates/world/src/survivor/`): models stack-allocated `<= 24 B` UTF-8 player callsigns (`Copy`), strips `#` from client submissions so only the server assigns `#2`/`#3` collision suffixes, and formats proximity chat lines (`Tom: ...`, `Tom#2: ...`, `HOST: ...`) via Tell-Don't-Ask (`crates/client/src/menu/chat_modal.rs`).
  - `PassportVault`, `DiskPassports(MemoryPassports)`, `FixedPassport`, `PassportStamp`, `PassportDocument`, `HexKey`, and `KnockPassport` (`crates/sanctuary/src/passport/`), wired into `ClientPassportBook` (`crates/client/src/portal_config.rs`, `--passports` / `--name` / `LOW_CUBE_NAME` / `passports.toml` / `character.toml`), `WelcomeFrame` (`crates/sanctuary/src/link_state/welcome.rs`), and `RemoteLink` (`crates/sanctuary/src/remote_link/`):
    - Requests a fresh identity on first join to any server (`KnockIntent::RequestIdentity`), receives the server-minted `32-byte` secret sealed inside `LWEL` via ChaCha20-Poly1305, persists isolated per-server passports in `passports.toml` (indexed by `host_key` and direct endpoint, including across 12-char `Wormhole` resolution), and proves possession via X25519 Diffie-Hellman on reconnect without transmitting cleartext secrets.
  - `SlotLedger`, `CohortAdmission`, and `IdentityGrant` (`crates/sanctuary/src/cohort/`), `WardCredential` (`crates/sanctuary/src/ward/`), `RosterSheet` (`crates/sanctuary/src/survivor_ledger/`), and `<journal>.host.key` persistence in `SanctuaryEndpoint::serve` (`crates/sanctuary/src/config/mod.rs`):
    - Mints idempotent server-issued identities in `GuestCohort::admit_knock`, disambiguates colliding or unnamed callsigns (`Tom` vs. `Tom#2`, `Survivor#1`), logs admissions/restorations on the server console, writes human-readable `<journal>.survivors.toml` inventory ledgers alongside `<journal>.survivors`, and keeps dedicated-server `LC1-...` tickets stable across restarts (`crates/sanctuary/src/tests/passport_identity.rs`).

## [0.116.0] - 2026-11-24

### Added
- Added server-authoritative `SurvivorStore` inventory & Hill-bubble position persistence bound to persistent X25519 player keys:
  - `SatchelManifest`, `SurvivorRecord`, `SurvivorWelcome`, and `RelicCatalog` (`crates/world/src/survivor/`), plus `WorldEarthworks::harvest_offworld`, `CompanionPortal::note_crafted_recipe` / `note_consumed_provision`, and `PlanetaryWorld::assigned_survivor` / `anchor_to_frame`: models all `30` `HeldRelic` item counts, equipped `(right, left)` palms, and `19` `ArtisanTome` crafting recipes as an authoritative domain value object (`crates/client/src/attire/tests/camera.rs`).
  - `SurvivorStore` with `DiskVaultSurvivors(MemorySurvivors)` (`crates/sanctuary/src/survivor_ledger.rs`), `HandshakeIdentity::load_or_create` (`crates/sanctuary/src/seal.rs`), `SurvivorKeyFile` (`crates/client/src/portal_config.rs`, `--identity` / `LOW_CUBE_IDENTITY` / `survivor.key`), `InventoryNotice` (`crates/sanctuary/src/envelope.rs`), `WelcomeArrival` (`crates/sanctuary/src/link_state/arrival.rs`), and `<journal>.survivors` WAL replay in `SanctuaryPlan` (`crates/sanctuary/src/config/mod.rs`):
    - Overwrites client-local `server.toml` `[inventory]` kits upon joining (`EmbodiedAvatar::land_from_world`, `BeltSatchel::from_survivor_manifest`) with the server's `[inventory] items` starter kit (stripping admin `SpawnStone`s) or the returning survivor's saved checkpoint, while rejecting forged recipe crafts when ingredients are missing.
    - Tracks Earth and off-world (`Mars`, `Europa`, `BeltRock`) mining yields, timber felling, foraging, block placement, blueprint construction, `BoarMeat` consumption, and `ArtisanTome` crafting in `GuestWard`, renews `SessionSeal` cleanly on rapid `< 12 s` reconnects, and restores returning miners directly onto moving planetary or `2.70 AU` `BeltAsteroid` voxel crusts even after hours of orbital drift and full server WAL restarts (`crates/sanctuary/src/tests/survivor_persistence.rs`).

## [0.115.0] - 2026-11-24

### Added
- Added hull-relative multi-crew presence & trajectory decorators eliminating high-speed cabin desync (`0.000 m` slip up to `240,000 m/s` and across `180°` Flip-&-Burn maneuvers):
  - `VesselBerth` (`Planetary` vs. `Aboard(CraftIdentity)` in `crates/world/src/presence/berth.rs`), `CompanionPresence::localized_to_hull` / `folded_onto_hull` (`crates/world/src/presence/mod.rs`), `CraftPose::hull_rotation` / `world_point_at` (`crates/world/src/relief/craft_entity/pose.rs`), and `CompanionPortal::sync_berth_presence`: captures pilot, seated `PassengerBerth`, and unseated `DeckFooting::Aboard` crew kinematics in orthonormal hull-local coordinates with `0` extra wire bytes for planetary players.
  - `VesselDeckCurve<C>` (`PresenceCurve` decorator in `crates/sanctuary/src/glide/curve.rs`), `SightRole` (`FullActor(VesselBerth)` vs. `DistantVessel` in `crates/sanctuary/src/glide/mod.rs` and `roster.rs`), `HostDeckView` (`crates/sanctuary/src/cohort/deck_view.rs`), and `CohortPulse` hull-anchor indexing (`crates/sanctuary/src/cohort/pulse.rs`): interpolates crew stride/posture smoothly in cabin space and folds onto the local pilot's sub-tick `HelmedCraft::visual_pose` or `SmoothRoster`'s interpolated `CraftPose`, preserves cabin `ProximityUtterance` chat at `200+ km/s`, and keeps distant `160..2,400 m` `CosmicCraftSight` vessels smooth in `SmoothRoster` (`crates/sanctuary/src/tests/multi_crew.rs`).

### Fixed
- Fixed `DeckFooting::step_aboard` (`crates/client/src/avatar/deck.rs`) dropping unseated ship-deck crewmates in `HeliosphereWorld` orbit where solar/orbital `apply_pull` exceeds `1e-4`, applying Einstein free-fall equivalence in space and smooth planetary-to-thrust gravity handoff from launchpad liftoff into orbit (`crates/client/src/drive/multiplayer_tests.rs`).

## [0.114.0] - 2026-11-24

### Added
- Added moving Hill-sphere Gravity Bubbles (`CosmicFrame`, `FrameHandoff`, and `GravityBubble` in `crates/world/src/celestial/bubble.rs`, wired into `SolarEphemeris`, `HeliosphereWorld`, `VicinityCache::recenter_active`, `OrbitalFleetWorld`, `PlanetaryWorld`, `SessionStage::step_frame`, `AvatarBody::reconcile_cosmic_frame`, `RocketDrive`, and `HelmChart`):
  - Anchors local `f32` (`Vec3`) physics dynamically to `CosmicFrame::Body(BodyId)`, `CosmicFrame::BeltAsteroid { id, cell }`, or hysteresis-guarded `4,096 m` `CosmicFrame::DeepSpace([i64; 3])` sectors (`|local_pos| <= 2,560 m`, `< 0.13 mm` ULP), preserving sub-millimeter `0.5 m` `GridCell` walking, Flip-&-Burn `0 m/s` turnarounds, and rocket touchdowns from Earth out to `3.20 AU` belt rocks and `30.07 AU` Triton (`crates/world/src/continental_cosmos_tests.rs`).
  - Removed the `if !locked` orbital freeze in `HeliosphereWorld::step_surface` (`crates/world/src/celestial/heliosphere/mod.rs`), added free-fall tidal gravity compensation (`-frame_accel`) in `SolarEphemeris::gravity_accel_at`, and enabled 3D `CosmicBodyCube::emit_distant_earth` whenever `!earth_centered()` so Earth, planets, and the Sun orbit continuously across alien skies while parked crafts remain stationary at `0.000 m` local drift.
- Added multiplayer `LWEL` `epoch_secs` synchronization and `CosmicFrame`-aware Sanctuary audience decorators (`CosmicBubbleAudience` and `CosmicCraftSight` in `crates/sanctuary/src/bubble_audience.rs`, `EpochSync` in `crates/sanctuary/src/link_state/sync.rs`, `CohortPulse` in `crates/sanctuary/src/cohort/`, `AbandonedDock` in `crates/sanctuary/src/host_state/`, `GuestWard::cosmic_frame` in `crates/sanctuary/src/ward.rs`, `WardedPlanet::enact_offworld`, `HorizonStream::gather_in_frame`, and `SectorCracks` per-frame buckets):
  - Synchronizes the server's live `SolarEphemeris` orbital clock during `LWEL` welcome handshakes (`HostWire::answer_knock` and `RemoteLink::try_accept_welcome`), replicates off-world `CosmicFrame` tags with `0` extra wire bytes on Earth, validates off-world reach and crust clearance locally in each body's Hill bubble, projects `<= 2,400 m` cross-seam crafts in `f64` via `4,096 m` heliocentric macro-cells, and keeps distant planets at `0 Hz` (`crates/sanctuary/src/tests/horizon_isolation.rs`).

## [0.113.0] - 2026-11-24

### Added
- Added strict horizon & `ClimateZone` isolation decorators eliminating cross-continent and far-field CPU, RAM, GPU, and network leakage across `4096³` worlds and large multiplayer servers:
  - `SectorForest` and `SectorGrove` (`crates/world/src/tree/sector_forest.rs`, `sector_grove.rs`, `zoned_forest.rs`, and `forested_face/mod.rs`): starts `4096³` forested planets with `0` eager heap-allocated trees, evaluates untouched trunk collision and canopy drag on the CPU stack with zero heap allocations (`constrain_untouched_sector` / `canopy_drag_untouched_sector`), ticks `step_flora` exclusively on active notched/felled `4m × 4m` sectors, and streams continental woodland flora per local `MeadowRing` sector (`crates/world/src/continental_cosmos_tests.rs`).
  - `PlanetaryMesh::with_horizon` (`crates/engine/src/composite_mesh.rs`, wired into `crates/client/src/launch.rs`, `SessionDisplay::refresh_world_mesh`, `ShadedScenePass`, `ModifiedSlices::horizon_mask`, and `HeliosphereWorld::visible_slice_mask`) plus `VesselDeck::present_vessels_near`: builds and uploads only the player's visible `ClimateZone` face at ground level (streaming adjacent `ClimateZone` faces within `180 m` of a cube seam or upon ascending into orbit) and skips off-horizon `ClimateZone` faces during per-frame vessel rendering.
  - `SectorGridAudience` and `VelocityScaledSight` (`crates/sanctuary/src/sector_audience.rs`), `SpatialFactIndex` and `HorizonStream` (`crates/sanctuary/src/spatial_chronicle.rs`), and `SectorCracks` (`crates/sanctuary/src/aura.rs`): replaces `O(N²)` audience scanning with `O(N)` `160 m` spatial buckets + hemisphere/seam isolation, extends sight distance up to `2,400 m` for fast descending spacecraft in the local sky dome, isolates `PeerCrack` queues per `160 m` sector, omits all `93` wildlife bytes outside `160 m` boar earshot, and streams `HostChronicle` `WorldFact`s exclusively within each guest's `256 m` `ClimateZone` / approached-body horizon (`crates/sanctuary/src/tests/horizon_isolation.rs`).
  - `VaultStream` buffered WAL (`DiskVaultChronicle` in `crates/sanctuary/src/chronicle_decorators.rs`), ring-evicted `ReliefCellCache` (`crates/world/src/relief/face/cache.rs`), and `OffworldVault` (`crates/world/src/celestial/heliosphere/vault.rs`): eliminates per-fact `open()`/`close()` syscalls via tick-flushed `BufWriter<File>`, retains local cell rings instead of `cells.clear()`, and keeps up to `32` warm authoritative off-world `CubePlanet`s in server RAM to prevent `2`-slot LRU thrashing.

## [0.112.0] - 2026-11-24

### Added
- Added Pure-OOP massive multiplayer & continental solar-system decorator chains scaling dedicated P2P/UDP servers to `500–2,500` concurrent players and `4096³` (`100.7 km²`) World-Cubes:
  - `PulseAudience` with `MtuBudgetAudience(ProximityAudience(WorldAudience))` (`crates/sanctuary/src/audience.rs`) plus `SmoothRoster` `0.85 s` Sight-Lease (`crates/sanctuary/src/glide/`): reduces far-field and off-planet companions (`> 160 m`) to `0 Hz / 0 Bytes`, guarantees immediate closest neighbors every pulse, and rotates `80–120+` crowded hotspot peers smoothly within a `16`-companion (`<= 1,240 B`) MTU-safe UDP frame without flicker (`crates/sanctuary/src/tests/massive.rs`).
  - `ChronicleStore` with `DiskVaultChronicle(CompactedChronicle(ChronicleLog))` (`crates/sanctuary/src/chronicle_log.rs` and `chronicle_decorators.rs`, configured via `[storage] journal`, `LOW_CUBE_JOURNAL`, or `--journal`): deduplicates idempotent `StratumDisclosed` / `CraftCommissioned` facts and persists/replays world history from an append-only binary SSD WAL, folding historical `HelmClaimed` + `HelmReleased` pairs to each vehicle's final parked pose on server restart.
  - `AdminBlockWard<W>` and `SpawnBeacons` (`crates/sanctuary/src/admin_ward.rs`), `BlockMedium::SpawnStone` / `SpawnPlinthMesh` (`crates/world/src/block/spawn_plinth.rs`), and `HeldRelic::SpawnStone` (`crates/client/src/attire/relic/`): restricts `SpawnStone` placement, cracking, and harvesting to the server host while distributing joining guests round-robin across placed `SpawnStone` plinths via `WelcomeSpawn::Beacon` in `LWEL`.
  - `PulseDelivery` with `ParallelSeals(SequentialDelivery)` (`crates/sanctuary/src/seal_batch.rs`): parallelizes ChaCha20-Poly1305 AEAD outbound packet sealing across CPU cores via `std::thread::scope` once `>= 12` peers are active.
  - `ProximityUtterance` (`crates/world/src/presence/utterance.rs`) and `ProximityChatModal<M>` (`crates/client/src/menu/chat_modal.rs`): adds `<= 96 m` earshot-isolated local text chat (`Enter` / `T` with fading 6-line HUD feed and zero global spam, verified in `crates/client/src/menu/tests/chat_tests.rs`).
  - Landable procedural `BeltRock` voxel asteroids (`2.20..3.20 AU` in `AsteroidBelt::nearest_rock` and `ActiveVicinity` in `crates/world/src/celestial/heliosphere/`) with minable `LivingVeins` mineral strata (`crates/world/src/continental_cosmos_tests.rs`).
  - Polymorphic `SurfaceContact` (`Vacuum`, `GasEnvelope`, `SolidCrust` with Tell-Don't-Ask `resolve_crust` in `crates/world/src/surface_contact.rs`, wired into `PlanetaryWorld`, `PerimeterFold`, `SeamBoundary`, `HullClearance`, and `TouchdownStep`), eliminating phantom ground bounces in interplanetary vacuum and gas giants.

### Changed
- Converted `ReliefCellCache` (`crates/world/src/relief/face/cache.rs`, `patch_grid.rs`, `orbital_shell.rs`, and `face/mod.rs`) from eager full-face `Vec<CachedCell>` allocation to a lazy on-demand `HashMap` (`<= 65,536` cached cells per face) paired with `16×16` continental `OrbitalShell` macro-patches and local `MeadowRing` `0.5 m` surface cells, enabling instant `size = 1..=32` (`128³..4096³` blocks) world startup without multi-gigabyte RAM spikes.
- Capped astronomical `1 AU` scaling via `SolarProportions::EPSTEIN_HOUR_AU_CAP` (`48,087,040 m` in `crates/world/src/celestial/proportions.rs` and `EpsteinReachCosmos<C>` in `crates/client/src/cosmos_scale.rs`), raised `MAX_FUSION_SPEED` to `240,000 m/s` (`crates/client/src/drive/rocket/mod.rs`), scaled chemical rocket ceilings with `sqrt(earth_blocks / 128)`, and extended Outerra GPU shader log-depth to `10,000,000,000 m` (`10 Gm` in `crates/engine/src/shader.rs` while keeping `PerspectiveLens` invertible in `f32`), guaranteeing Epstein-Drive (`FusionTorch`) Flip-&-Burn transits to the outer Mars–Jupiter Asteroid Belt (`3.20 AU`, including worst-case `4.40 AU` solar conjunction) complete in under 1 hour (`~41–55 min`) even at maximum `size = 32`.

## [0.111.0] - 2026-11-23

### Added
- Bundled 4 distinct real woodland turf, humus, and hand-scooping earth recordings plus real settling soil-clod crumbles (`palm_dig_0..3.wav` and `soil_crumble.wav` in `crates/acoustics/assets/`, wired into `TapeSample`, `PalmScrape` in `crates/acoustics/src/work_waves.rs`, and `CrumbledWave` / `CadencedWave::palm` in `crates/acoustics/src/dig_decorators.rs`) for warm, varied bare-hand digging acoustics without synthetic hash noise.

## [0.110.1] - 2026-11-23

### Fixed
- Eliminated digital clipping and PipeWire/PulseAudio/ALSA underrun scratching on 5-horn RCS Steuerdüsen (`SoundDeck` in `crates/acoustics/src/deck.rs`, `SoundOutbox` in `crates/acoustics/src/outbox.rs`, `LoopTrack` and `BurstVoice` in `crates/acoustics/src/voice.rs`, `PlatformSink` in `crates/acoustics/src/sink/`, `HullBurnPulse` in `crates/client/src/drive/rocket/acoustics.rs`, and laminar `90–820 Hz` `rcs_*.wav` assets): replaced the hard-clipping `1/(1 + 0.28|x|)` waveshaper (`|x| > 1.38` square-wave overload when `rcs_loop` + `rcs_burst` summed together) with a true `tanh` soft-knee limiter and single-track `LoopTrack` RCS envelope (`8 ms` valve attack, `140 ms` minimum pulse hold, sample-accurate `stereo_pan` glide), removed heap allocations in `BurstVoice::from_tape`, and added a `60 ms` 3-chunk pre-buffer cushion plus `3 s` stream keep-alive to prevent OS scheduler XRUNs.

## [0.110.0] - 2026-11-23

### Added
- Bundled real Public Domain spacecraft & foley thruster recordings directly inside the executable via `include_bytes!` (`TapeSample` in `crates/acoustics/src/tape.rs` and `crates/acoustics/assets/*.wav` — NASA crew-cabin launch hull resonance, NASA rocket-bell combustion roar, and mechanical solenoid switch + pressurized gas bursts) paired with a zero-dependency 24 kHz 16-bit polyphonic stereo streaming engine (`SoundDeck` and `HullDriveDemand` in `crates/acoustics/src/deck.rs`, `LoopTrack` and `BurstVoice` in `crates/acoustics/src/voice.rs`, and `WaveSink` in `crates/acoustics/src/sink/` using Win32 `waveOutOpen` ring buffers on Windows and persistent `pw-cat`/`pacat`/`aplay` raw PCM streams on Linux).
- Added *The Expanse*-style hull-conducted thruster acoustics (`AttitudeHiss` in `crates/acoustics/src/attitude_hiss.rs`, `HullChorus`, `HullWaveTrace`, and `PropulsionCue` in `crates/acoustics/src/hull_chorus.rs`, `FusionHum` in `crates/acoustics/src/fusion_hum.rs`, `NozzleRoar` in `crates/acoustics/src/nozzle_roar.rs`, and `HullBurnPulse` in `crates/client/src/drive/rocket/acoustics.rs`): streams continuous seamless-looped Epstein cabin rumble and rocket-bell roar with live throttle modulation and smooth release tails, stereo-pans 5-horn RCS "teakettle" valve + compressed-gas bursts to active `HullWireframe` hull pods, and layers RCS steering bursts polyphonically over sustained main burns (`crates/client/src/drive/expanse_acoustics_tests.rs`).

## [0.109.0] - 2026-11-23

### Changed
- Replaced the coarse bounding-box and synthetic nose-pyramid rocket HUD envelope with a unified 3D merged outer-hull crease wireframe (`HullSolid`, `HullFacet`, `FacetSink`, `HullContour`, `CollinearTrack`, and `WireframeEdge` in `crates/world/src/relief/craft_entity/blueprint/hull_solid.rs`, `hull_facet.rs`, `contour.rs`, `wire_primitives.rs`, and `wireframe.rs`, rendered via `CameraStage::emit_hull_edge` and `WireframeShipCard` in `crates/client/src/menu/orrery_hud/wire_stage.rs` and `wire_ship.rs`): fuses all assembled structural, cabin, and `RocketCamera` fairing blocks across all 16 `MoldArchetype`s into one seamless pure outer-edge wireframe matching the rocket's true silhouette without surface fills, interior block seams, or internal RCS crossbar struts (`crates/world/src/relief/craft_entity/blueprint/contour_tests.rs` and `crates/client/src/drive/wireframe_hud_tests/mod.rs`).

## [0.108.0] - 2026-11-23

### Added
- Added superellipse (`L^5`) `PlateauZenith` (`ZenithField`), `AirSample` (`StratumPoint`), `CobaltShadowArch`, and directional low-sun `CrimsonDusk` `AirStratum` decorators (`crates/client/src/rayleigh_shell/strata.rs`, `optics.rs`, and `FIRMAMENT_FRAGMENT_SRC` in `crates/client/src/firmament_glsl.rs`), keeping sunlit cube continents uniformly azure out to the world edge, confining crimson-gold glow to low-sun sunward horizons and orbital limbs, and shading anti-solar shadow boundaries with a cool cobalt-indigo Earth-shadow arch (`crates/client/src/rayleigh_shell/tests.rs`).

### Removed
- Removed dead legacy rendering remnants: unused `ForwardPipeline` (`crates/engine/src/pipeline.rs`), ignored `surface_rot: Quat` pipeline/preview parameters and the 5-layer `surface_rotation()` pass-through getter chain (`AvatarOptics`, `PlanetaryAvatar`, `BlackBoxAvatar`, `EmbodiedAvatar`, `AvatarSight`, `GlPlatformSurface`, and `PreviewAtlas`), legacy flat-sky uniforms (`u_sky_color`, `u_night_factor`, `u_local_up`) in `GlFirmament` / `VaultView` / `VaultGlow`, and the obsolete non-heliosphere Arctic-only aurora branch in `polar_aurora`.

## [0.107.0] - 2026-11-23

### Added
- Added penetrable 3D cubic Rayleigh atmosphere decorator chains (`AirStratum` with `BarometricStratum`, `CrimsonDusk`, `TropopauseRim`, and `SmoothBand` in `crates/client/src/rayleigh_shell/strata.rs`; `OpticalMedium` with `VacuumMedium`, `CubicAirVolume`, `HorizonHazeMedium`, `SolarFluxMedium`, and `CubicSlab` in `medium.rs`; `CubicRayleighShell` in `optics.rs`; `SolarAirCatalog` in `catalog.rs`; and `AtlasSkyProjection` / `FirmamentPlanets` in `planets.rs`), rendering full-altitude `[-outer, +outer]^3` cubic sky scattering with sharp 90° outer corners and a luminous `h ≈ 0.88` stratospheric ceiling from the ground through rocket ascent into space (`crates/client/src/firmament_glsl.rs` and `crates/client/src/rayleigh_shell/tests.rs`).
- Added encapsulated Tell-Don't-Ask firmament & diurnal stage objects (`VaultView`, `VaultGlow`, and polymorphic `VaultEphemeris` in `crates/client/src/firmament.rs`; `MeasuredEpoch`, `FirmamentQuadSource`, and `GlDiurnalStage` in `crates/client/src/diurnal_pipeline/`; and `FirmamentShaderSource` / `FirmamentGlslPair` in `gl_firmament.rs` and `firmament_glsl.rs`), removing `#[allow(clippy::too_many_arguments)]`, releasing GPU quad buffers cleanly, and early-exiting occluded inner-core ground rays (`body_h * 0.50`) in the fragment shader.

### Fixed
- Fixed hard 90° day/night sky, starfield, sun-halo, and aurora cuts when walking or driving across `ClimateZone` seams (`AtmosphericShell` in `crates/client/src/rayleigh_shell/mod.rs`, `DiurnalPipeline` in `crates/client/src/diurnal_pipeline/`, and `FIRMAMENT_FRAGMENT_SRC` in `crates/client/src/firmament_glsl.rs`) by replacing discrete `ClimateZone::dominant` zenith snaps and flat ground `u_sky_color` fills with continuous radial zeniths, per-ray 3D cubic Rayleigh integration, and per-pass camera re-centering for placed tripod and hull cameras.

## [0.106.0] - 2026-11-22

### Added
- Added 3D focal Keplerian elliptical orbits (`OrbitalLocus`, `KeplerAnomaly`, `EllipticShape`, `OrbitalPlane`, and `OrbitElements` in `crates/world/src/celestial/kepler.rs` and `SolarCatalog` in `crates/world/src/celestial/catalog.rs`) solving `M = E - e sin E` with exact Vis-Viva energy and Kepler second-law velocities across all planets and moons, pairing `EARTH`'s `e = 0.20` perihelion (`0.80 AU`) with Southern Summer Solstice (`Desert`, `Volcanic`, `Jungle`) and aphelion (`1.20 AU`) with Northern Summer Solstice (`Arctic`, `Temperate`, `Steppe`), and rendering focal-displaced 3D ellipses on `ChartHologram` (`crates/client/src/menu/solar_chart/hologram.rs`).
- Added corner-to-corner World-Cube diurnal rotation (`PlanetarySpin` and `ApexSpin` in `crates/world/src/celestial/spin.rs`, wired into `SolarEphemeris::sun_direction_from`, `CosmicBodyCube` in `crates/world/src/celestial/heliosphere/cosmic_sky.rs`, `FirmamentPlanets`, `AtmosphericShell::sky_illumination_with_flux`, `DiurnalPipeline`, and `polar_aurora` in `crates/client/src/firmament_glsl.rs`): spins the World-Cube every 20 minutes around its `(-1, +1, -1)` ↔ `(+1, -1, +1)` diagonal apex so all six fixed `ClimateZone` continents receive full diurnal day/night transitions without grazing-horizon dead zones, scales sky radiance with elliptical solar flux, crowns the northern `Arctic`/`Temperate`/`Steppe` tri-corner with perihelion-boosted aurora, and visibly rotates distant Earth from deep space (`crates/world/src/celestial_tests.rs` and `crates/client/src/celestial_tests.rs`).

## [0.105.0] - 2026-11-22

### Added
- Added 3D octahedral thruster pod rosettes (`CameraStage::emit_pod_rosette` in `crates/client/src/menu/orrery_hud/wire_stage.rs`), nozzle-mouth ignition sparks, back-to-front jet depth sorting, and a live `RCS:X  BELL:Y` hardware tally header in `WireframeShipCard` (`crates/client/src/menu/orrery_hud/wire_ship.rs`).

### Changed
- Collapsed multi-block structural spacecraft hulls into a single translucent ghost `CellRole::Fuselage` prism (`HullWireframe` in `crates/world/src/relief/craft_entity/blueprint/wireframe.rs` and `PartPropulsion::collect_wireframe` in `crates/world/src/relief/vehicle_assembly/part/propulsion.rs`), isolated active main-bell highlighting (`ActiveMainBell` / `ActiveFusionBell`) from RCS-only burns, and normalized linear `STEER >` vectors across heavy multi-block hulls (`crates/client/src/drive/wireframe_hud_tests.rs`).

## [0.104.0] - 2026-11-22

### Added
- Added camera-synchronized 3D wireframe rocket thruster HUD (`HullWireframe`, `WireframeCell`, `ExhaustJet`, `CellRole`, and `JetTone` in `crates/world/src/relief/craft_entity/blueprint/wireframe.rs`, `PartPropulsion::collect_wireframe` in `crates/world/src/relief/vehicle_assembly/part/propulsion.rs`, and `CameraStage`, `WireframeShipCard`, and `WireframeShipOverlay` in `crates/client/src/menu/orrery_hud/wire_stage.rs` and `wire_ship.rs`), projecting the assembled voxel craft, live 5-horn RCS / main-bell / fusion `EXHAUST` cones, and the resulting 6-DOF phosphor-green `STEER >` / `< STEER` vector in lockstep with `NOSE`, `BELLY`, and `SIDE` hull camera views (`crates/client/src/drive/wireframe_hud_tests.rs`).
- Added `[`, `]`, and `%` 5×7 pixel glyph stamps to `PixelStamp` (`crates/client/src/menu/glyph.rs`).

### Changed
- Increased baseline starting `RocketNozzle` satchel provision from `4` to `6` (`server.toml`, `TestKitSatchel` in `crates/client/src/server_satchel.rs`, and `SatchelIntake` in `crates/client/src/attire/pouch/intake.rs`) so custom rockets can mount main bells alongside 4-way perimeter attitude pods out of the box.

## [0.103.0] - 2026-11-22

### Added
- Added Outerra-style logarithmic depth buffer (`0.03 m .. 100,000,000 m` in `VoxelShaderSource` in `crates/engine/src/shader.rs` and `PerspectiveLens` in `crates/client/src/lens.rs`), rendering all 21 solar-system bodies (`SOL`, 8 planets, 11 moons) and procedural belt asteroids (`CosmicBodyCube`, `GiantCloudShell`, and `AsteroidBelt` in `crates/world/src/celestial/`) at true 1:1 metric coordinates and radii without `4096 m` far-plane clipping or `2800 m` proxy shrinking (`crates/client/src/heliosphere_tests.rs`).
- Added unified `[cosmos] scale` solar-system scale factor (`server.toml`, `CosmosScale` in `crates/client/src/cosmos_scale.rs`, `CosmosServerConfig` in `crates/sanctuary/src/config/cosmos.rs`, and `SolarProportions::with_system_scale` in `crates/world/src/celestial/proportions.rs`) governing planetary/lunar orbital distances, planet sizes, moon sizes, and Sun size across both 3D world geometry and holographic charts (`OrreryFrame` and `SolarChartModal`, verified in `crates/client/src/cosmos_scale_tests.rs`).
- Added dual-slot LRU off-world terrain pool (`VicinityCache` and `ActiveVicinity` in `crates/world/src/celestial/heliosphere/vicinity.rs` and `awakened.rs`, backed by `24` GPU terrain slices in `CompositeVoxelMesh`), keeping two nearby rocky bodies (such as Mars and Phobos or two Co-Op destinations) simultaneously awakened without mutual eviction.
- Added multi-world `AtmosphericShell` (`crates/client/src/rayleigh_shell/mod.rs`, `DiurnalPipeline`, and `FIRMAMENT_FRAGMENT_SRC` in `crates/client/src/firmament_glsl.rs`) casting azure Rayleigh sky on `Earth`, salmon-butterscotch dust haze on `Mars`, amber haze on `Venus` and `Titan`, and pure vacuum black sky on airless moons such as `Luna` even in broad daylight.
- Added `1× / 6× / 24×` hull-camera optical telescope magnification (`OpticZoom` in `crates/client/src/avatar/helm_optics.rs`, cycled via `ControlAction::MoldForm` / `F`), moving-ephemeris `CourseProfile::MovingBody` target locks (`crates/client/src/drive/transfer_arc/`), and right-handed `SO(3)` two-stage `OrreryFrame` (`TRANSFER` 1:1 scale vs. automatic `LUNAR APPROACH ZOOM` in `crates/client/src/menu/orrery_hud/frame.rs`).

### Changed
- Removed legacy duplicate sky structures (`StarVault`, `StarryPipeline`, and 2D shader planet/moon billboards) in favor of the unified 3D metric `Heliosphere` + infinite firmament starfield and subpixel planet beacons.

### Fixed
- Fixed central `SOL` appearing to follow spacecraft steering by decoupling `DiurnalPipeline` solar/firmament directions from avatar `surface_rot`, tilting `EARTH`'s orbital plane by `23.4°` (`SolarCatalog` in `crates/world/src/celestial/catalog.rs`) for natural spawn daylight, and rendering `SOL` as a fixed 3D solar cube at the center of the Solar System.
- Fixed Nose-Cam lunar approach where `OrreryConsole` displayed the spacecraft inside the Moon-Cube while no 3D Moon appeared ahead due to `4096 m` far-plane clipping, improper reflection basis in `OrreryCanvas`, and unawakened off-world GPU slices (`crates/client/src/session/stage.rs` and `shaded.rs`).

## [0.102.0] - 2026-11-22

### Added
- Added 5-layer boresight-locked `RangeScale` decorator chain (`ReticleStandoffScale`, `BoresightTape`, and `ShiftedTarget` in `crates/client/src/menu/orrery_hud/standoff.rs`, `GlassPlateScale` in `scale_decorators.rs`, `PhosphorTone` and `ClosureKinematics` in `phosphor.rs`, and `Quad::shifted` in `crates/world/src/quad.rs`), plus `ChannelStripOverlay` (`overlays.rs`) and `HullBoresight` (`crates/client/src/avatar/helm_optics.rs`), consolidating cockpit HUD emission into Tell-Don't-Ask messages across `EmbodiedAvatar`, `AvatarBody`, `CockpitBerth`, and `HelmOptics`.

### Changed
- Anchored the `RocketNose` (`TGT`) and `RocketBelly` (`ALT`) vertical laser range scales rigidly to the projected 3D boresight reticle crosshair (`HullBoresight::reticle_point`) at a clear `0.25` horizontal standoff so the scale remains fixed beside the crosshair instead of following mouse gimbal gaze, and unified all scale layers onto a monochromatic 129° avionics Head-Up Display phosphor-green tonal palette (`PhosphorTone::GlassTint` .. `PeakPhosphor`, verified in `crates/client/src/drive/optic_scale_tests.rs`).

## [0.101.0] - 2026-11-22

### Added
- Added scalable 21-body cubic Solar System (`SolarCatalog`, `BodyId`, `SolarEphemeris`, `HeliosphereWorld`, `VicinityCache`, and `AlienWorld` in `crates/world/src/celestial/`, configured via the `CosmosScale` decorator chain in `crates/client/src/cosmos_scale.rs`, `[cosmos]` server configuration in `crates/sanctuary/src/config/`, and `LWEL` multiplayer handshake tails): simulates moving 64-bit `DVec3` Keplerian orbits and long-range `1/r²` multi-body gravity with hyperbolic Jupiter gravity-assist slingshots, rotating nested cloud shells and Saturn's square ring (`GiantCloudShell`), on-demand single-slot off-world `CubePlanet` generation, and body-local `WorldFact::OffWorld` multiplayer chronicle synchronization (`crates/world/src/chronicle/`, `crates/sanctuary/src/tests/offworld_sync.rs`, and `crates/client/src/heliosphere_tests.rs`).
- Added orbital Earth Rayleigh atmosphere, cubic 3D solar corona, live planet uniform projection, and square solar-eclipse occultation (`CubicRayleighShell`, `CubicSolarBody`, and `FirmamentPlanets` in `crates/client/src/rayleigh_shell.rs`, `GlFirmament` in `crates/client/src/gl_firmament.rs`, `DiurnalPipeline` in `crates/client/src/diurnal_pipeline.rs`, `FIRMAMENT_FRAGMENT_SRC` in `crates/client/src/firmament_glsl.rs`, and `VoxelShaderSource` in `crates/engine/src/shader.rs`).
- Added interactive 3D holographic Solar System Map (`SolarChartModal`, `ChartViewport`, and `ChartHologram` in `crates/client/src/menu/solar_chart/`, bound to rebindable `ControlAction::SystemMap` / `KeyM` in `crates/client/src/controls/bindings.rs` and `ControlsSlateHud`), coupled with `SymplecticOrbit` (`Velocity-Verlet` curved Keplerian and slingshot arcs with moving-planet arrival lead solving) and `BrachistochroneArc` (`50%` *Flip-and-Burn* continuous-thrust transfers) in `crates/client/src/drive/transfer_arc/` (`crates/client/src/solar_chart_tests.rs`).
- Added *The Expanse*-style `BlockMedium::FusionTorch` / `HeldRelic::FusionTorch` Epstein magnetic-nozzle propulsion (`FusionTorchMesh` in `crates/world/src/block/space_parts/fusion_torch.rs`, `FusionTorchStage` in `crates/world/src/relief/vehicle_assembly/impulse/stages.rs`, and `MAX_FUSION_SPEED` in `crates/client/src/drive/space_step.rs`), `FlipBurnReadout` (`TIME TO FLIP` / `RETRO FLIP NOW` / `BRAKE BURN`) in `NoseOrreryHud` and `ViewfinderHud`, sustained `> 4 G` `HighGStrain` tunnel vision in `AvatarPosture` (`crates/client/src/posture/high_g.rs`), and synthesized `FusionHum` reactor acoustics (`crates/acoustics/src/fusion_hum.rs`).
- Added deterministic zero-baseline-memory 3D toroidal `AsteroidBelt` (`2.20 .. 3.20 AU` in `crates/world/src/celestial/belt.rs`) with `O(1)` spatial neighborhood queries, on-demand landable/mineable asteroid `CubePlanet` materialization, and `0`-heap-allocation flythrough streaming verified in `crates/client/src/allocation_audit.rs`.

## [0.100.0] - 2026-11-21

### Added
- Added decorator-composed vertical hull-camera laser range scales (`RangeScale`, `ScaleDomain`, `GraduatedSpine`, `ApproachZoneScale`, and `ChevronReadoutScale` in `crates/client/src/menu/orrery_hud/spine.rs` and `scale_decorators.rs`, composed via `OpticOverlay`, `SilentOverlay`, `TargetLockOverlay`, `RangeTapeOverlay`, and `ShipOpticHud` in `crates/client/src/menu/orrery_hud/overlays.rs`): `OpticMount::RocketNose` projects a `0–1000m` `TGT` target-distance and closing-speed scale once a `TransferArc` destination is locked, while `OpticMount::RocketBelly` projects a high-resolution `0–100m` `ALT` skid-clearance radar scale with dynamic sink-rate caution/danger alerts alongside `[ + ]` surface target brackets (`crates/client/src/drive/optic_scale_tests.rs`).
- Added polymorphic `OpticTelemetry`, `BellySnapshot`, `PadClearance`, and `HullClearance` (`crates/client/src/drive/clearance.rs` and `helm_chart.rs`), sharing hull-sole and nadir terrain clearance across `TouchdownStep` physics and Belly-Camera radar telemetry up to `105m` above Homeworld and Moon surfaces without `Option` state fields.

## [0.99.0] - 2026-11-21

### Changed
- Repositioned the nose-camera 3D `NoseOrreryHud` (`crates/client/src/menu/orrery_hud/mod.rs`) to bottom-center (`cx = 0.0`) and relocated the multi-camera / Intercom preview strip (`PreviewStripLayout::slot_bounds` in `crates/client/src/menu/viewfinder.rs`) to a top-right cluster with 4-column wrapping so the forward reticle and `FLIGHT COMPUTER` banner remain unobstructed.
- Replaced the hologram rocket mesh inside `OrreryCanvas` (`emit_pyramid_frame` in `crates/client/src/menu/orrery_hud/canvas.rs`) with a 3D wireframe triangular-tip pyramid matching the wireframe `Earth-Cube` and `Moon-Cube` hologram aesthetic for clear 3D heading orientation.

## [0.98.0] - 2026-11-21

### Added
- Added cosmic nose-camera target locking and holographic 3D `ConsoleOrrery`-style trajectory guidance (`CelestialAtlas` in `crates/world/src/celestial/atlas.rs`, `TransferArc`, `NavigationCourse`, `RouteTelemetry`, `OrrerySnapshot`, and `HelmChart` in `crates/client/src/drive/transfer_arc.rs`, and `NoseOrreryHud` / `OrreryCanvas` in `crates/client/src/menu/orrery_hud/`): left-clicking in `OpticMount::RocketNose` locks onto lunar or homeworld terrain without releasing `FlightConsole`, integrates two-body `BinaryGravity` (`PlanetaryWorld::apply_pull`) via symplectic shooting into a 3D transfer curve, frames the marked destination with `[ + ]` brackets, and renders a live 3D golden rocket symbol with magenta flight vector and `ON COURSE` / `OFF COURSE` telemetry inside the bottom-right wireframe orrery (`crates/client/src/drive/orrery_route_tests.rs`).
- Added composable stack-allocated `HeadSculpture` decorator hierarchy (`BareVisage` in `crates/client/src/attire/visage.rs`, `CollaredHead` and `StyledCrown` in `crates/client/src/attire/crown.rs`, `TressedHead` / `HairCoiffure` in `crates/client/src/attire/coiffure.rs`, `BeardedHead` / `BeardCut` in `crates/client/src/attire/beard.rs`, `CrownedHead` / `BrowAdornment` in `crates/client/src/attire/headgear.rs`, and `HeadsetHead` in `crates/client/src/attire/intercom.rs`) plus `CrownStyle::VoyagerCrest`, sculpting cheekbone planes, 3D nasal bridges, almond eyes with corneal catchlights, anatomical facial hair, open-faced hoods/helms, and 3/4 portrait Intercom lighting across all male and female characters.

### Changed
- Localized the `H` controls legend (`ControlsSlateHud` in `crates/client/src/menu/controls_slate.rs`), `ControlAction::title` (`crates/client/src/controls/bindings.rs`), and nose-camera flight computer banner (`ViewfinderHud` in `crates/client/src/menu/viewfinder.rs`) to English (`ROCKET CONTROLS`, `VEHICLE CONTROLS`, `CONTROLS`, `FLIGHT COMPUTER: ON/OFF`, `MARK TARGET`).

## [0.97.0] - 2026-11-21

### Added
- Added toggleable on-screen controls HUD (`ControlsSlate`, `ControlsSlateHud`, and `SlateContext` in `crates/client/src/menu/controls_slate.rs`, bound to `ControlAction::ControlsLegend` / `H` by default and rebindable in `ControlStudio`) displaying live bound shortcuts tailored to pedestrian, wheeled vehicle, and spacecraft flight contexts (`crates/client/src/drive/rcs_guidance_tests.rs`).

### Changed
- Bound `ControlAction::RollLeft` and `ControlAction::RollRight` to `Q` and `E` by default with domain-scoped swap uniqueness (`ControlAction::spaceflight_domain` in `crates/client/src/controls/bindings.rs`) and cockpit trigger routing (`EmbodiedAvatar` in `crates/client/src/avatar/embodied/mod.rs`) so holding `Q` / `E` rolls spacecraft without stowing or casting held palm items.

## [0.96.0] - 2026-11-21

### Added
- Added 5-nozzle `RcsManifold` (`Outward`, `Dorsal`, `Ventral`, `Port`, `Starboard` in `crates/world/src/block/space_parts/rcs_manifold.rs`) shared 1:1 between 3D mesh emission (`AttitudeNozzleMesh`) and rigid-body `r × F` lever-moment propulsion (`PartPropulsion::attitude_burn` and `VernierAttitudeStage`), plus mass-weighted center-of-mass and principal-axis `InertiaTensor` integration (`HullBallast` and `RigidImpulse` in `crates/world/src/relief/vehicle_assembly/impulse/`) so missing or asymmetric side thrusters produce authentic rotational coupling and lateral drift (`crates/client/src/drive/hollow_nozzle_tests.rs`).
- Added toggleable spacecraft flight guidance (`AttitudeGuidance::Engaged` vs. `AttitudeGuidance::Manual` in `crates/world/src/relief/vehicle_assembly/impulse/` and `RocketDrive` in `crates/client/src/drive/rocket.rs`) with persistent 3D vacuum `angular_velocity`, console screen status feedback (`FlightConsoleMesh`), and a live `FLUGCOMPUTER: EIN` / `FLUGCOMPUTER: AUS` telemetry badge in the nose camera viewfinder (`ViewfinderHud` and `GuidanceReadout` in `crates/client/src/menu/viewfinder.rs` and `crates/client/src/drive/rcs_guidance_tests.rs`).
- Extended customizable keybindings (`ActionBindings` and `ControlAction` in `crates/client/src/controls/bindings.rs` and 3-column `SPACEFLIGHT` studio in `crates/client/src/menu/settings/mod.rs`) with `FlightGuidance` (`T`), `RollLeft` (`Z`), `RollRight` (`X`), `RcsTranslate` (`LALT` + `WASD` pure linear translation), and `RetroFlip` (`R`).

### Changed
- Sculpted `RocketNozzleMesh` and `AttitudeNozzleMesh` around hollow 3D De Laval bells (`HollowBell` in `crates/world/src/block/space_parts/hollow_bell.rs`) that remain dark and unlit when idle and emit layered, alpha-blended supersonic exhaust plumes (`VoxelShaderSource` in `crates/engine/src/shader.rs`, `DiurnalPipeline` in `crates/client/src/diurnal_pipeline.rs`, and `PlumeSplitTarget` / `SceneActors` in `crates/client/src/session/display/vessel_stage.rs`) strictly from active bells and individual firing RCS horns.

## [0.95.0] - 2026-11-21

### Added
- Segregated `PlanetaryWorld` into focused, narrow decorator contracts (`TerrainMesh`, `WoodlandLife`, `VesselDeck`, and `CompanionPortal` alongside `GravityField` and `WorldEarthworks` in `crates/world/src/contracts.rs` and `crates/world/src/planet/facets.rs`), plus the 3-method `FaunaRealm` wildlife contract (`AmbientRealm` in `crates/fauna/src/planet/ambient.rs`), the 1-method `PortalBeat` standby UDP socket contract (`HostWire` in `crates/sanctuary/src/host_wire.rs` and `StandbyLink` in `crates/sanctuary/src/standby_link.rs`), and the 1-method immutable `PresenceCurve` trajectory decorator chain (`CircularStrideCurve(WaypointCurve)` and `TimelineClock` in `crates/sanctuary/src/glide/`).

### Changed
- Decoupled `PlanetaryWorld` terrain, meshes, and flora completely from cross-thread `Mutex` locking (`SanctuaryHost` / `HostedPlanet::spawning` and `GuestJournal` / `RemotePlanet::spawning` in `crates/sanctuary/src/`), keeping `Box<dyn PlanetaryWorld>` owned lock-free on the main simulation thread while restricting `SocketLoop` standby (`>= 20 ms`) strictly to `Arc<Mutex<dyn PortalBeat>>` UDP wire sessions (`crates/sanctuary/src/tests/conduit.rs`).
- Converted `CompanionGlide` and `RemoteWildlife` (`crates/sanctuary/src/glide/mod.rs` and `remote_wildlife.rs`) into pure `Copy` immutable time-window trajectories evaluated at `render_secs` (`presence_at`, `craft_at`, `sounder_at`) without mutable `subtick_secs` fields or per-entity `advance_tick` / `blend_subtick` mutation.

### Removed
- Removed `ConduitPlanet` (`crates/sanctuary/src/conduit_planet.rs`) and its `Arc<Mutex<Box<dyn PlanetaryWorld>>>` global planet lock, as well as duplicated `PlanetaryWorld` pass-through boilerplate in `crates/fauna/src/planet/ambient.rs`.

## [0.94.1] - 2026-11-21

### Fixed
- Eliminated fundamental local and remote walking stutter in multiplayer (`ConduitPlanet`, `PortalMailbox`, and `SocketLoop` in `crates/sanctuary/src/conduit_planet.rs` and `crates/sanctuary/src/mailbox/`, `WakeGate` and `ElasticHorizon` in `crates/client/src/session/pulse/cadence.rs` and `mod.rs`, `GlideClock` and `CompanionGlide` in `crates/sanctuary/src/glide/`, `LinkSync` and `GuestCohort` in `crates/sanctuary/src/link_state.rs` and `cohort.rs`, `PresenceRhythm` in `crates/world/src/presence/rhythm.rs`, `MeadowRing` / `MeadowSweep` and `MeadowScan` in `crates/world/src/relief/face/meadow_ring.rs` and `crates/world/src/planet/patches.rs`, and `SessionStage` / `ShadedScenePass` in `crates/client/src/session/`): drove P2P socket pumping synchronously on the 120 Hz `EpochPulse` simulation tick while keeping `SocketLoop` as a lock-free standby heartbeat (`>= 20 ms` stall failover) so active gameplay incurs zero cross-thread `Mutex` contention or clock drift, anchored `WakeGate` frame pacing to pre-swap `frame_origin` rather than post-VSync `presented_at` so 60 Hz VSync never shifts sampling phase or drops to 30 FPS under load, replaced unsmoothed 40 Hz `GlideClock` clamping with 60 Hz phase-preserving pulses and an asymmetric EMA playout horizon, wrapped companion stride phase modulo `TAU` and swing arcs forward via `PresenceRhythm`, removed per-tick `Vec<DrivenCraft>` heap allocations in multiplayer surface/deck collision, guarded `SectorGridMesh` against monolithic full-face rebuilds, and streamed stale `MeadowRing` grass sectors center-outward across frames (`crates/sanctuary/src/tests/conduit.rs`, `crates/client/src/session/pulse_tests.rs`, and `crates/client/src/allocation_audit.rs`).

## [0.94.0] - 2026-11-21

### Added
- Added customizable `ControlAction::Sprint` (`LCTRL` + `W` by default, rebindable under `MOVEMENT` in `ControlStudio` and persisted as `sprint` in `controls.toml`) along with the `SprintControls` `KeyboardControls` decorator, stack-allocated `SprintTarget` `LocomotionTarget` decorator, and self-governing `SprintChord` / `ChordGrip` state machine (`crates/client/src/controls/sprint.rs`, `crates/client/src/controls/bindings.rs`, `crates/client/src/menu/settings/mod.rs`, and `crates/client/src/sprint_tests.rs`).

### Changed
- Simplified `KeyMotion` (`crates/client/src/controls/mod.rs`) into a pure two-field momentary trigger registry and encapsulated Tell-Don't-Ask `active_in`, `label_for`, and `rebind_token` methods on `ActionBindings` (`crates/client/src/controls/bindings.rs` and `crates/client/src/controls/file_bindings.rs`).

### Removed
- Removed double-tap `W` sprint cadence (`crates/client/src/cadence.rs`) in favor of `SprintControls` chord latching while `MoveForward` remains held.

## [0.93.1] - 2026-11-21

### Fixed
- Aborted active digging, partial `TurfScars` wall cracks, `bare_hand_attire` digging hand posture, and open inspection overlays immediately upon lethal core contact or fatal strain (`MortalMotor` in `crates/client/src/avatar/planetary.rs`, `EmbodiedAvatar::advance_blackout` in `crates/client/src/avatar/embodied/mod.rs`, `AvatarGear::relinquish_perished` and `dispatch_trigger` in `crates/client/src/avatar/gear.rs`, and `PalmEarthworks::relinquish_perished` in `crates/client/src/earthworks/mod.rs`), and flushed urgent `GuestPulse` updates before post-respawn petitions (`LinkSync::update_presence` and `RemoteLink::send_petition` in `crates/sanctuary/src/link_state.rs` and `remote_link.rs`) so companions never observe lingering digging hands during the 2.6-second blackout and immediate surface actions after respawning enact on `SanctuaryHost` (`crates/client/src/mortality_tests.rs`).

### Changed
- Replaced boolean state flags in `VitalStrain` (`perished: bool` in `crates/client/src/posture/vital.rs`) and `DebrisSplash` (`active: bool` in `crates/client/src/earthworks/debris.rs`) with polymorphic `VitalStrain::Breathing` / `VitalStrain::Perishing` and `DebrisSplash::Calm` / `DebrisSplash::Spraying` representations.

## [0.93.0] - 2026-11-21

### Added
- Added authoritative multiplayer wild boar synchronization (`BoarPresence`, `BoarStance`, `SounderPresence`, `GoreStamp`, and `WildlifePulse` in `crates/world/src/presence/boar.rs`, `WorldFact::BoarStruck` in `crates/world/src/chronicle/`, `HostSounder` in `crates/sanctuary/src/host_sounder.rs`, `RemoteWildlife` in `crates/sanctuary/src/remote_wildlife.rs`, and `RemoteSounder` in `crates/fauna/src/wild_boar/remote.rs`), simulating one shared 3-boar sounder on `SanctuaryHost` across all co-op companions, streaming interpolated boar kinematics and deduplicated tusk knockback impulses in `SanctuaryEnvelope::HostPulse`, vetting melee `BoarStruck` petitions through `WardedPlanet` / `HostState` reach guards, and chronicling dropped `SurfaceFind::BoarMeat` to all players (`crates/sanctuary/src/tests/wildlife.rs`).
- Added `WoodlandPlanet` and `AmbientWoodland` `PlanetaryWorld` wildlife decorators (`crates/fauna/src/planet/mod.rs` and `ambient.rs`, plus `PlanetaryWorld::step_wildlife`, `PlanetaryWorld::emit_wildlife`, `WorldEarthworks::strike_boar`, and `SightCone` in `crates/world/src/sight_cone.rs`), encapsulating fauna inside the world boundary instead of `SessionStage` so joining a multiplayer server atomically discards solitary boars (`crates/client/src/wild_boar_tests.rs`).

### Fixed
- Eliminated phantom and underground wild boar attacks (`BoarTerrain` in `crates/fauna/src/wild_boar/kinematics.rs`, plus polymorphic `SounderRoster`, `HerdRoster`, and `FlockRoster` replacing `anchored: bool` half-born sky states in `crates/fauna/src/wild_boar/mod.rs`, `roe_deer/mod.rs`, and `sparrow/mod.rs`), keeping boars reconciled to live ground beneath oak canopies, relocating boars buried under newly built structures, and blocking tusk charges across walls, pedestals, and excavated shafts (`crates/fauna/src/wild_boar_tests.rs`).

## [0.92.2] - 2026-11-21

### Fixed
- Isolated open 3D satchel (`SatchelTray`), crafting book (`ArtisanTome`), and vehicle blueprint (`BlueprintFolio`) stages from world and rocket hull depth buffers via the `InspectionModal` `SessionModal` decorator (`crates/client/src/menu/inspection_modal.rs`, `AvatarOptics::emit_inspection_stage` in `crates/client/src/avatar/embodied/optics.rs`, `BodyPose::inspection_light` in `crates/client/src/attire/pose/mod.rs`, `AvatarGear::emit_inspection` in `crates/client/src/avatar/gear.rs`, and `PalmEarthworks::emit_inspection` in `crates/client/src/earthworks/mod.rs`), clearing `DEPTH_BUFFER_BIT` after world, firmament, and hull-camera preview passes so close-up rocket or terrain blocks never clip through open inspection menus and external cameras never film floating UI trays (`crates/client/src/menu/tests/inspection_tests.rs`).

### Removed
- Removed the legacy `SatchelWardrobe` wrapper (`crates/client/src/attire/wardrobe.rs`), `DigOperation::bare_hand_digging` tuple extraction (`crates/client/src/earthworks/debris.rs`), and `PalmEarthworks::emit_folio` world-actor coupling (`crates/client/src/earthworks/mod.rs`) in favor of `DigOperation::bare_hand_attire` and `MoldedWardrobe`.

## [0.92.1] - 2026-11-21

### Changed
- Redesigned `BlueprintBlockMesh` (`crates/world/src/block/blueprint_block/mod.rs` and `schematic.rs`) from a flat wooden crate into a vertically wall-mounted medieval guildmaster's blueprint tablet ("Zunftmeister-Holz-Pad") without a kickstand, featuring a flush upright carved-oak bezel, rear forged-iron wall cleats with brass studs, hammered brass L-corner brackets with rivets, a glowing brass compass-gear medallion button, a leather-looped walnut-and-brass stylus ("Griffel"), and a recessed cobalt-sapphire slate display showing glowing cyan rover and rocket schematics (`crates/world/src/block/blueprint_block/tests.rs`).

## [0.92.0] - 2026-11-21

### Added
- Added a bottom-center multi-camera telemetry HUD strip (`PreviewAtlas` in `crates/client/src/preview_strip.rs`, `ViewfinderHud`, `PreviewStripLayout`, `CameraFeed`, and `ActiveChannel` in `crates/client/src/menu/viewfinder.rs`, `IntercomBust` in `crates/client/src/attire/intercom.rs`, `CoarseMesh` in `crates/engine/src/composite_mesh.rs`, and `HullOptic` / `OpticMount` in `crates/world/src/relief/craft_entity/blueprint/mount.rs`), combining a live studio-lit 3D `YouthAttire` flight-comms bust in Slot `0` (whose head turns with mouse input) with an active `● CAM X / NOSE|BELLY|SIDE` status badge and MSAA-compatible round-robin `24×16` `NEAREST` coarse previews of all inactive hull cameras (`crates/client/src/drive/camera_look_tests.rs`).

### Changed
- Doubled the hull-mounted camera pan-tilt cone radius to `0.52 rad` (`~30°`) and projected the HUD crosshair onto each active camera's fixed 3D boresight target (`HelmOptics::resolve_boresight`, `AvatarSight::reticle_point`, `VitalStrain::emit_reticle_at`, and `ReticleHud`) so the reticle remains locked on the craft's flight or landing target while panning the camera view (`crates/client/src/drive/camera_look_tests.rs`).

## [0.91.2] - 2026-11-21

### Changed
- Confined hull-mounted camera mouse pan and tilt within a small circular gimbal radius (`ConeLook` in `crates/client/src/orientation/cone.rs`, `HelmOptics` in `crates/client/src/avatar/helm_optics.rs`, and `CockpitBerth::rotate_view` in `crates/client/src/avatar/berth.rs`), clamping camera sight movement to a `0.26 rad` (`~15°`) circular cone around each `NoseCone`, `BellyPod`, `SideFairing`, or vehicle-mounted `FieldCamera` optical axis instead of rotating 360 degrees into the craft hull (`crates/client/src/drive/camera_look_tests.rs` and `crates/client/src/orientation/tests.rs`).

## [0.91.1] - 2026-11-21

### Fixed
- Fixed cameras attached underneath crane-suspended rockets rendering the hollow interior of the World-Cube (`SensorPodAxis::lens_ray` in `crates/world/src/block/space_parts/rocket_camera.rs`, `BlueprintOptics` in `crates/world/src/relief/craft_entity/blueprint/optics.rs`, `BlockMold::mounted_on_underside` and `SurfaceSightRay::oriented_placement_for_mold` in `crates/world/src/relief/sight_ray/mod.rs`, `PadCommission` in `crates/world/src/relief/craft_cluster/commission.rs`, and `TouchdownStep` in `crates/client/src/drive/space_step.rs`), anchoring the `BellyPod` lens directly outside its half-block sapphire dome (`+0.20m` above the cell floor instead of `-0.325m` below `min_floor`), auto-orienting underside `RocketCamera` placements to `BellyPod`, and clearing full multi-column rocket soles across stepped terrain (`crates/client/src/drive/camera_look_tests.rs`).

## [0.91.0] - 2026-11-20

### Added
- Added mouse pan-tilt free-look across all rocket hull cameras (`HelmOptics` and `CockpitBerth::rotate_view` in `crates/client/src/avatar/helm_optics.rs` and `crates/client/src/avatar/berth.rs`) and handheld external `SightMode` camera framing during rocket flight (`BodyPose::camera_orbit_frame` in `crates/client/src/attire/pose/mod.rs` and `SightMode::view_matrix` in `crates/client/src/attire/sight.rs`), enabling 360-degree camera observation across `NoseCone`, `BellyPod`, `SideFairing`, and handheld `FieldCamera` views without steering or tilting the spacecraft (`crates/client/src/drive/camera_look_tests.rs`).

## [0.90.0] - 2026-11-20

### Changed
- Replaced monolithic `blueprints.toml` vehicle blueprint persistence with directory-backed per-vehicle TOML files (`DirectoryBlueprints`, `BlueprintSheet`, `BlueprintSlug`, and `CleanTitle` in `crates/client/src/blueprint/archive.rs` and `crates/client/src/blueprint/sheet.rs`, plus `BlueprintArchive::store` and `BlueprintArchive::expunge`), saving each named rocket or vehicle in its own `blueprints/<slug>.toml` file with slug collision disambiguation and isolated single-file updates/deletions (`crates/client/src/blueprint_tests.rs`).

## [0.89.0] - 2026-11-20

### Changed
- Provisioned `BLUEPRINT BLOCK` (`vehicle_blueprint`) in the default `server.toml` starting satchel (`[inventory] items`) alongside `TestKitSatchel` and `SatchelIntake` so players start with a reusable blueprint block in their inventory (`crates/client/src/attire/tests/camera.rs`).

### Removed
- Removed the `CROSS AXLE` block (`BlockMedium::CrossAxle`, `VehicleBlockMesh::emit_cross_axle`, `HeldRelic::CrossAxle`, `ArtisanTome` recipe, starting satchel entries, and lexicon tokens) across `crates/world`, `crates/client`, `server.toml`, and block/inventory documentation.

## [0.88.0] - 2026-11-20

### Added
- Added reusable `BLUEPRINT BLOCK` (`BlockMedium::VehicleBlueprint` and `BlueprintBlockMesh` in `crates/world/src/block/blueprint_block.rs`, `HeldRelic::VehicleBlueprint`, `BlueprintFolio`, `SavedBlueprint`, `BlueprintArchive`, and `FileBlueprints` in `crates/client/src/blueprint/`, `BlueprintHoist` in `crates/world/src/relief/cantilever_rig/blueprint_mount.rs`, and `WorldFact::RigBlueprintBuilt` in `crates/world/src/chronicle.rs`) enabling players to capture crane-mounted or parked vehicles with custom typed names into `blueprints.toml` and select saved blueprints on any empty cantilever crane arm to assemble the complete vehicle while consuming required parts from `BeltSatchel` (`crates/client/src/blueprint_tests.rs`).

## [0.87.1] - 2026-11-20

### Changed
- Refactored spacecraft propulsion into an immutable 4-stage `ImpulseStage` decorator chain (`VernierAttitudeStage(MainBellStage(ConsoleGyroStage(HullBallast)))` and `CockpitAxes` in `crates/world/src/relief/vehicle_assembly/impulse/`, plus `PartPropulsion` and `PartWire` in `crates/world/src/relief/vehicle_assembly/part/`) replacing procedural `&mut RigidImpulse` accumulation while preserving strictly linear `F / m` mass scaling.

### Fixed
- Fixed compact skeleton and RCS-only rockets failing to lift off from the launchpad on `Space` (`PartPropulsion::part_mass`, `VernierAttitudeStage::resolve`, `AttitudeNozzleMesh`, and `NozzleAxis::plume_glow`) by calibrating half-meter voxel material masses (`0.20` light frame vs. `0.45` stone/ore hull) so single-bell skeleton craft lift off cleanly while heavy hulled ships require multiple main bells, and included `FlightConsole` and `RocketNozzle` in `VehiclePart::kinematic_part` so `VesselStage` streams live thruster plumes and cockpit levers every frame (`crates/client/src/drive/liftoff_tests.rs`).

## [0.87.0] - 2026-11-20

### Added
- Added shape-faithful 3D hologram placement previews (`PlannedMount`, `MountSite`, and `MountDomain` in `crates/world/src/relief/planned_mount.rs`, `PlanetaryWorld::plan_molded_block`, and `AvatarPresence::emit_placement_preview` in `crates/client/src/avatar/`) sharing a single source of truth with `place_molded_surface_block`, rendering oriented sculpted molds and 12 glowing corner docking brackets in electric cyan for `MountDomain::CraftRig` and warm emerald green for `MountDomain::WorldCube` (`crates/client/src/drive/preview_vessel_tests.rs`).
- Added GPU `u_model` (`Mat4`) local-hull vehicle rendering (`VoxelProgram::apply_model` and `Mesh::draw_posed` in `crates/engine/src/`, `CraftPose::model_matrix`, `VesselSink`, and `PosedHull` in `crates/world/src/relief/craft_entity/`, and `VesselStage` / `SceneActors` in `crates/client/src/session/display/vessel_stage.rs`) uploading rigid vehicle hulls once per `CraftIdentity` while streaming only animated wheels, steering columns, and `ConsoleOrrery` indicators.

### Changed
- Decoupled planetary surface-parked vehicles (`ParkedCraft` and `ParkedFleet` in `crates/world/src/relief/craft_cluster/fleet.rs`, `FacetedReliefFace`, `CubePlanet`, and `HelmedCraft::release_wheel`) from 90-degree `VoxelCells` terrain sectors so parking and re-boarding preserve continuous 360-degree 6-DOF `CraftPose` orientations with zero terrain sector rebuilds or meadow tuft invalidations.

### Removed
- Removed Tron wireframe mode across `crates/engine`, `crates/world`, `crates/sanctuary`, and `crates/client` (`TronShaderSource`, `TronPipeline`, `TronMesh`, `CpuTronBatch`, `TronScenePass`, `ControlAction::TronMode`, and the `LWEL` Tron aura byte).

### Fixed
- Fixed `CantileverRig` boom targeting (`CantileverRig::boom_slot_at`, `RigMountTarget`, and `StanceClearance` in `crates/world/src/relief/sight_ray/`) so standing one free block in front of the crane arm mounts `FlightConsole` and adjacent craft blocks directly without stepping back and forward (`crates/client/src/drive/nozzle_tests.rs` and `crates/world/src/relief/cantilever_rig_tests.rs`).

## [0.86.1] - 2026-11-20

### Changed
- Resculpted `RocketCameraMesh` (`PodMount` and `SensorPodAxis` in `crates/world/src/block/space_parts/rocket_camera.rs`) into a compact half-block (`0.25m`) V1 nose-cone dome with brass collars, dark graphite drum, glowing ruby status tally lamp, tapered ceramic cone, and two-tier glowing sapphire dome across zenith, belly, and side hull mounts, and added the six-variant showcase sheet (`rocket_camera_versions.jpg`).

## [0.86.0] - 2026-11-19

### Added
- Added dedicated aerodynamic spacecraft hull cameras (`BlockMedium::RocketCamera`, `HeldRelic::RocketCamera`, `RocketCameraMesh`, and `SensorPodAxis` in `crates/world/src/block/space_parts/rocket_camera.rs` and `crates/client/src/attire/relic/`) with three mouse-wheel selectable mounting profiles (`NoseCone` zenith dome, `BellyPod` nadir landing turret, and wall-bolted `SideFairing`), Crafting Book synthesis in `ArtisanTome`, and `4` starting `rocket_camera` units in `TestKitSatchel` and `server.toml`.
- Added automatic nose-camera engagement when clicking a rocket's `FlightConsole` while seated (`CraftDrive::helm_optic_channel` in `crates/client/src/drive/`, `CockpitBerth::mount_assembly` in `crates/client/src/avatar/berth.rs`, and zenith-first sorting in `CraftBlueprint::push_camera_views`), switching immediately to the highest `RocketCamera` on the spacecraft without affecting compact `FieldCamera` tripods or camera-less rockets.
- Added HOTAS rocket cockpit arm and hand kinematics (`RocketControls` and `CockpitPosture` in `crates/client/src/attire/pose/helm.rs`), polymorphic `CraftDrive::shape_pilot_pose` (`RocketDrive` vs. `WheeledDrive` in `crates/client/src/drive/`), sculpted fore/aft thrust throttle lever and 4-way flight control stick on `FlightConsoleMesh` (`crates/world/src/block/space_parts/console.rs`), and the `StudioAnimation::RocketPilot` (`ROCKET PILOT`) showcase animation in the Character Studio (`crates/client/src/menu/stage.rs`).

### Changed
- Extracted `CraftIdentity` into `crates/world/src/relief/craft_entity/identity.rs` and added `PlanetaryWorld::woodland_habitat` and `PlanetaryWorld::local_body_point` across `BinaryPlanet`, `TranslatedWorld`, `OrbitalFleetWorld`, `HostedPlanet`, `RemotePlanet`, and `ConduitPlanet`.

### Fixed
- Fixed spacecraft nose-first impacts penetrating into the Moon's interior by enforcing full-hull clearance (`CraftBlueprint::hull_envelope`), auto-righting touchdown kinematics (`TouchdownStep::resolve` in `crates/client/src/drive/space_step.rs`), and body-local seam offsets (`FaceContact` and `SeamRoad` in `crates/client/src/drive/`).
- Fixed woodland house sparrows, roe deer, and wild boars flying across vacuum onto the airless Moon (`WoodlandFauna::step_spatial`, `SparrowFlock::step_spatial`, and `TemperateGlade::temperate_surface` in `crates/fauna/`), and prevented underside nozzle grazes or non-seat crane clicks from consuming wall-mounted pods or perching off-seat.

## [0.85.0] - 2026-11-19

### Added
- Added lateral reaction-control Steuerdüsen (`AttitudeNozzleMesh` and `NozzleAxis::Attitude` in `crates/world/src/block/space_parts/`, `AttitudeImpulse` in `crates/world/src/relief/vehicle_assembly/impulse.rs`) toggled via mouse wheel scroll on `RocketNozzle` (`crates/world/src/block/mold/`), oriented with the nozzle cone facing the player in hand and bolting flush onto rocket side walls for active 6-DOF pitch/yaw steering and braking (`crates/client/src/drive/nozzle_tests.rs`).
- Added live cockpit outboard hull cameras (`CraftBlueprint::push_camera_views` in `crates/world/src/relief/craft_entity/blueprint.rs` and `CockpitBerth::handle_cockpit_trigger` in `crates/client/src/avatar/berth.rs`) providing Zenith nose-cone, Nadir landing-pad, and directional hull camera feeds with one-click Polaroid space photography for spacecraft carrying `FieldCamera` blocks.
- Added floating 3D holographic Earth-Moon-Spacecraft wireframe orrery `ConsoleOrrery` (`crates/world/src/block/space_parts/orrery.rs`) projected above helmed `FlightConsole` decks and automated 180-degree retrograde Flip-and-Burn maneuvers (`RocketDrive::step_retro_flip` in `crates/client/src/drive/rocket.rs`).
- Added zero-allocation ship-local Thrust Gravity and `0.0g` cabin float (`DeckFrame` in `crates/world/src/relief/craft_entity/deck.rs` and `DeckFooting` in `crates/client/src/avatar/deck.rs`) across `OrbitalFleetWorld`, `HostedPlanet`, `RemotePlanet`, and `ConduitPlanet` so unseated Co-op crew walk on accelerating spacecraft decks and float inside coasting cabins without falling behind (`crates/client/src/drive/expanse_tests.rs`).

### Changed
- Bounded maximum spacecraft acceleration (`MAX_THRUST_ACCEL` in `crates/world/src/relief/vehicle_assembly/impulse.rs`) and enforced quartic thrust tapering plus a strict `45.0 m/s` cosmic speed cap (`SpaceState::bounded` and `NozzleThrustStep` in `crates/client/src/drive/space_step.rs`) so sustained burns or stacked nozzles never accelerate infinitely.

### Fixed
- Fixed `RocketNozzle` palm mold initialization (`HeldRelic::independent_palm_mold` in `crates/client/src/attire/relic/mod.rs`, `BeltSatchel::transition_attire` in `crates/client/src/attire/pouch/mod.rs`, `PalmStack::reconcile_attire`, and `SatchelIntake`) and sculpted `RocketNozzleMesh` (`crates/world/src/block/space_parts/nozzle.rs`) with a closed top bulkhead and octagonal bottom bell so equipping a thruster always starts downward.

## [0.84.1] - 2026-11-19

### Changed
- Decoupled cockpit mouse free-look from spacecraft attitude steering across `ConsolePedals` and `RocketDrive` (`crates/client/src/drive/rocket.rs`), `GyroStep` (`crates/client/src/drive/space_step.rs`), `CraftDrive` / `HelmedCraft` (`crates/client/src/drive/mod.rs`), `VehiclePilot` (`crates/client/src/drive/pilot.rs`), `CockpitBerth` (`crates/client/src/avatar/berth.rs`), and `PilotOrder` / `RigidImpulse` (`crates/world/src/relief/vehicle_assembly/impulse.rs`), restricting mouse input to camera gaze while `FlightConsole` gyros hold spacecraft attitude during 6-DOF directional thruster burns (`crates/client/src/drive/rocket_tests.rs`).

## [0.84.0] - 2026-11-19

### Added
- Added spacecraft construction and 6-way physical thruster nozzles (`BlockMedium::FlightConsole` & `BlockMedium::RocketNozzle` in `crates/world/src/block/timber_grain/mod.rs`, `HeldRelic::FlightConsole` & `HeldRelic::RocketNozzle` in `crates/client/src/attire/relic/`, `NozzleAxis`, `FlightConsoleMesh`, and `RocketNozzleMesh` in `crates/world/src/block/space_parts/`, `ClusterHelm` in `crates/world/src/relief/craft_cluster/helm.rs`, `PilotOrder` & `RigidImpulse` in `crates/world/src/relief/vehicle_assembly/impulse.rs`, and `NozzleRoar` in `crates/acoustics/src/nozzle_roar.rs`) with off-center lever-arm torque and console reaction-wheel stabilization.
- Added polymorphic `CraftDrive` (`HelmedCraft`, `WheeledDrive`, and `RocketDrive` in `crates/client/src/drive/`) and the stack-allocated 5-layer `SpaceStep` decorator chain (`TouchdownStep(GyroStep(NozzleThrustStep(GravitationStep(InertialDrift))))` in `crates/client/src/drive/space_step.rs`).
- Added the Earth-Moon `CelestialSystem` decorator hierarchy (`RadialWell`, `BinaryGravity`, `LunarCraterRelief`, `LunarWorld`, `TranslatedWorld`, `BinaryPlanet`, `OrbitalFleetWorld`, and `StarVault` in `crates/world/src/celestial/`), `StarryPipeline` (`crates/engine/src/composite_mesh.rs`), stratosphere-to-space sky transition (`crates/client/src/firmament_glsl.rs`), and `ZeroGFlight` (`crates/client/src/zero_g_flight.rs`) enabling `0.0g` EVA spacewalks, `0.22g` lunar leaps, and multiplayer lunar excavation.

### Changed
- Replaced `BlockMedium::RocketEngine` and `HeldRelic::RocketEngine` with dedicated `FlightConsole` (rocket helm) and `RocketNozzle` (directional thruster) recipes in `ArtisanTome` (`crates/client/src/attire/tome.rs`), generalized `DrivenCar` into `HelmedCraft`, extended `GravityField::apply_pull` across `HostedPlanet`, `RemotePlanet`, and `ConduitPlanet`, and raised `PerspectiveLens::human_eye` far plane to `4096.0` (`crates/client/src/lens.rs`).

## [0.83.0] - 2026-11-19

### Added
- Added focused 2-method `SeamBoundary` (`OpenBoundary`, `CubicBoundary`, and `BeveledBoundary` in `crates/world/src/topology/boundary.rs`), `PerimeterFold` (`crates/world/src/topology/folded_face.rs`), `BeveledGravity` (`crates/world/src/beveled_world.rs`), and `WorldEarthworks` (`crates/world/src/lib.rs` and `crates/world/src/planet/earthworks.rs`) composed directly into `CubePlanet`.
- Segregated `Avatar` (`crates/client/src/avatar/mod.rs`) into narrow `AvatarMotor`, `AvatarOptics`, `AvatarPresence`, `PhotoPort`, and `BlackBoxDeck` contracts.

### Changed
- Narrowed `WardedPlanet` (`crates/sanctuary/src/warded_planet.rs`), `ChronicledPlanet` (`crates/sanctuary/src/chronicled_planet.rs`), `FleetLedger::park_by_id` (`crates/sanctuary/src/fleet_ledger.rs`), and `WorldFact::enact_on` (`crates/world/src/chronicle.rs`) to decorate `WorldEarthworks` without `PlanetaryWorld` or `GravityField` forwarding boilerplate.
- Narrowed `SatchelAvatar` (`crates/client/src/avatar/satchel_guard.rs`), `MortalMotor` (`crates/client/src/avatar/planetary.rs`), and `ReticleHud` (`crates/client/src/menu/portal/beacon.rs`) to `AvatarMotor`, and narrowed `BlackBoxPanel` / `BlackBoxBody` (`crates/client/src/menu/black_box_panel.rs`) to `BlackBoxDeck`.

### Removed
- Removed 418-line `BeveledWorld` and `FoldedFace` pass-through wrapper shells (`crates/world/src/beveled_world.rs` and `crates/world/src/topology/folded_face.rs`), eliminating seven redundant heap-allocated wrapper boxes per cubic planet and fixing missing `portal_phrase` / `punch_nat_peer` delegation on beveled worlds.

## [0.82.0] - 2026-11-19

### Added
- Added live multiplayer synchronization of dual-palm field-camera and block mold orientations via `PalmMolds` (`crates/world/src/block/mold/palms.rs`), `PresenceAttire` (`crates/world/src/presence/attire.rs`), `HeldPalms` (`crates/client/src/attire/hands.rs`), and `MoldedWardrobe` (`crates/client/src/attire/wardrobe.rs`), enabling peers to see 8-way handheld `FieldCamera` rotations and 16-form / 4-turn block shapes in a companion's right and left hands (`crates/client/src/companion.rs`).

### Changed
- Replaced raw `([u8; 9], [u8; 4])` byte-tuple attire payloads in `CompanionPresence` (`crates/world/src/presence/mod.rs`) with encapsulated `PresenceAttire`, decoupled `VambraceStyle::emit` (`crates/client/src/attire/hands.rs`) from `BeltSatchel`, refactored `YouthAttire::new` (`crates/client/src/attire/mod.rs`) and `AvatarArchetype` (`crates/client/src/menu/archetype.rs`) to compose `GarmentEnsemble`, `IdentityTraits`, and `HeldHands` without `#[allow(clippy::too_many_arguments)]`, and narrowed `AttireProfile` (`crates/client/src/attire/file_attire.rs`) to persistence methods.

### Removed
- Removed legacy ghost `placed_camera` tracking from `PalmStack` (`crates/client/src/attire/pouch/palms.rs`, `crates/client/src/attire/pouch/intake.rs`, `crates/world/src/block/mold/mod.rs`), half-born `FileAttire::new(String::new())` decoding in `YouthAttire` (`crates/client/src/attire/mod.rs`), and duplicate `YouthAttire::emit_companion` / `emit_peer` wrappers.

## [0.81.0] - 2026-11-18

### Added
- Added seamless 90-degree planetary cube-seam traversal for land vehicles via the zero-allocation `SlidingRoad(BumperRoad(GradedRoad(SeamRoad)))` `RoadProbe` decorator chain (`crates/client/src/drive/road.rs`), `WheelTrack` and `FaceContact` (`crates/client/src/drive/track.rs`), `PassengerBerth` (`crates/client/src/drive/passenger.rs`), and `AvatarSight::reorient_cockpit` / `HorizonPacing` (`crates/client/src/avatar/sight.rs`), enabling continuous 360-degree circumnavigation, `0.5m` step climbs, `1.0m` wall arrest, and multiplayer driver + passenger seam crossings.
- Added handedness-aware 2x2 grid basis projection (`VehicleAxes::grid_basis` in `crates/world/src/relief/vehicle_assembly/axes.rs`, `VehiclePart::park_into` in `crates/world/src/relief/vehicle_assembly/part.rs`, `CraftBlueprint::clamped_seat` in `crates/world/src/relief/craft_entity/blueprint.rs`, and canonical orientation normalization in `CraftCluster::into_vehicle_with_id` in `crates/world/src/relief/craft_cluster/mod.rs`) so vehicles park within face bounds and re-board without left/right mirroring across all six cube faces.

### Changed
- Converted `DriveKinematics` (`crates/client/src/drive/mod.rs`) into an immutable value object, encapsulated `PedalInput` fields privately with Tell-Don't-Ask dismount methods, replaced quantized `meadow_anchor` with face-aware `sector_stamp`, `visible_slices`, and `drain_meadow` (`crates/client/src/avatar/body.rs`), and unified 12-byte finite vector wire serialization in `WireVector` / `WireSlice` (`crates/world/src/wire_vector.rs`) eliminating duplicate procedural `push_vec3` / `read_vec3` functions.

## [0.80.0] - 2026-11-18

### Added
- Added stack-allocated `BurdenedGait<G>` decorator (`crates/client/src/gait/burdened.rs`) and `LocomotionGait::pace_leap` (`crates/client/src/gait/mod.rs`) scaling horizontal stride distance and vertical leap velocity polymorphically without heap allocations in the 120 Hz simulation loop.
- Added `CockpitBerth` (`crates/client/src/avatar/berth.rs`) encapsulating cockpit boarding, passenger perching, steering release, helm reconciliation, and vehicle mesh emission for `AvatarBody` (`crates/client/src/avatar/body.rs`).

### Changed
- Decoupled `SurfaceFlight` (`crates/client/src/flight.rs`), `LeapIntent`, `LocomotionOrder` (`crates/client/src/order.rs`), and `AvatarBody::prepare_stride` / `step_pedestrian` (`crates/client/src/avatar/body.rs`) from `SatchelBurden`, and replaced `carried_burden()` pass-through getters on `PalmEarthworks` (`crates/client/src/earthworks/mod.rs`) and `AvatarGear` (`crates/client/src/avatar/gear.rs`) with Tell-Don't-Ask `encumber_order`.
- Converted `SatchelTray` (`crates/client/src/attire/tray.rs`) into a pure immutable value object (`closed`, `focused_on`, `opened_if_populated`, `stowed_with`, `taken_stowed`, `toggled_open`, `navigated`) across `BeltSatchel` (`crates/client/src/attire/pouch/mod.rs`) and `SatchelIntake` (`crates/client/src/attire/pouch/intake.rs`).
- Split `crates/client/src/attire/burden/` into `mod.rs` and `slot.rs`, privately encapsulating `WeightGrade`, `SlotBurden::unit_grade`, `summed_grade`, and `corner_pigment` while testing `SlotBurden` exclusively through `Display`, `CarryLoad`, and `SlotPlaque` (`crates/client/src/attire/tests/burden.rs` and `encumbrance.rs`).

### Removed
- Removed `GravitationalFlight::jump_burdened`, `PendingLeap` (`crates/client/src/flight.rs`), and completed root refactoring checklists (`YEGOR_CHECKLIST.md` and `YEGOR_MULTIPLAYER_CHECKLIST.md`).

## [0.79.0] - 2026-11-18

### Added
- Added entity-identified multiplayer vehicles (`CraftIdentity`, `CraftBlueprint`, `CraftPose`, `SeatOccupancy`, `WorldCraft`, `BlueprintCatalog`, and `HelmLocks` in `crates/world/src/relief/craft_entity/`, `DrivenCraft` and `PilotCraft` in `crates/world/src/presence/craft.rs`, `WorldFact::CraftCommissioned` / `HelmClaimed` / `HelmReleased` in `crates/world/src/chronicle.rs`, and `FleetLedger` in `crates/sanctuary/src/fleet_ledger.rs`) with atomic host helm ownership locks, automatic guest race revocation (`VehiclePilot::reconcile_helm`), 80-byte zero-allocation pose pulses, moving-vehicle surface collision, passenger riding on secondary `CabinSeat`s (`VehiclePilot::Passenger`), and automatic parking on companion disconnect.
- Added phase-locked 40 Hz P2P snapshot interpolation (`CompanionGlide`, `GlideClock`, and `SmoothRoster` in `crates/sanctuary/src/glide.rs`) with sub-tick frame blending (`PlanetaryWorld::blend_companions`) so remote companions and driven vehicles move continuously without teleporting.
- Added `16x16`-cell sector GPU terrain updates (`SectorGridMesh` in `crates/engine/src/sector_mesh.rs`, `DirtySectors` in `crates/world/src/relief/face/patch_grid.rs`, and `PatchCoord` in `crates/world/src/planet/patches.rs`), toroidal `9x9` grass sector caching (`MeadowRing` and `MeadowStamp` in `crates/world/src/relief/face/meadow_ring.rs`), and persistent `STREAM_DRAW` actor buffer reuse (`StreamingMesh` in `crates/engine/src/streaming_mesh.rs`).
- Added autonomous 120 Hz network heartbeat decoupling (`PortalMailbox` and `SocketLoop` in `crates/sanctuary/src/mailbox/`, decorated onto live sessions via `ConduitPlanet` in `crates/sanctuary/src/conduit_planet.rs` and `crates/client/src/portal_config.rs`) so window drags or VSync stalls never pause P2P packet relay.
- Added `YEGOR_MULTIPLAYER_CHECKLIST.md` documenting the three-phase Elegant Objects multiplayer architecture refactoring.

### Fixed
- Fixed ~5 FPS frame-time collapse while driving by offloading OS audio syscalls onto a non-blocking background queue (`SoundOutbox` in `crates/acoustics/src/outbox.rs`), pacing `EngineRumble` triggers to match its combustion cycle (`crates/client/src/drive/mod.rs`), interpolating `DrivenCar` across sub-ticks, and replacing whole-face / whole-meadow VBO rebuilds with `O(1)` sector updates in `ShadedScenePass` (`crates/client/src/session/display/shaded.rs`).

### Removed
- Removed obsolete `Avatar::emit_surroundings` delegation chain across `crates/client/src/avatar/` and `crates/client/src/black_box/avatar.rs` in favor of toroidal `MeadowRing` sector updates.

## [0.78.2] - 2026-11-18

### Changed
- Renamed Step 1/2 Join screen buttons (`JOIN WORLD (ENTER)` to `JOIN HOST`, `PASTE (CTRL+V)` to `PASTE`, and `BACK TO MULTIPLAYER` to `BACK`) in `PortalLayout::emit` (`crates/client/src/menu/portal/layout.rs`).

### Removed
- Removed unused `PortalBounds::expanded` constructor from `crates/client/src/menu/portal/layout.rs` to eliminate the `dead_code` compiler warning on binary builds.

## [0.78.1] - 2026-11-18

### Changed
- Renamed Multiplayer Hub buttons (`OPEN CO-OP PORTAL` to `OPEN`, `JOIN CO-OP / SERVER` to `JOIN`, and `BACK TO MAIN MENU` to `BACK`) in `MultiplayerHubBody` (`crates/client/src/menu/portal/layout.rs`) and updated the dedicated server console join hint in `SanctuaryEndpoint` (`crates/sanctuary/src/config.rs`).
- Aligned the unhosted Multiplayer Hub card width (`-0.36..0.36`) and uniform vertical button spacing (`0.06` gap across `OPEN`, `JOIN`, and `BACK`) with `PausePanel` (`MAIN MENU`) via `PortalBounds::compact` / `PortalBounds::expanded` (`crates/client/src/menu/portal/layout.rs` and `mod.rs`), expanding only while hosting a live portal or awaiting a host NAT punch.

### Removed
- Removed the redundant idle caption line between the `JOIN` and `BACK` buttons on `MultiplayerHubBody` (`crates/client/src/menu/portal/layout.rs`) and simplified `PunchBeacon::emit_hub_summary` (`crates/client/src/menu/portal/beacon.rs`) to a pure Tell-Don't-Ask command.

## [0.78.0] - 2026-11-17

### Added
- Added persistent background Co-op NAT counter-punching across menu closes (`PunchBeacon`, `PortalStatus`, `ReticleHud`, and `BeaconHud` `MenuView` decorator in `crates/client/src/menu/portal/beacon.rs`, plus `StageOverlay::advance_dial` in `crates/client/src/session/overlay.rs` and `stage.rs`) so guests closing the menu with `Escape` continue playing with a live top-screen signal banner until the host punches back.
- Added dedicated Step 2/2 Waiting card `PunchWaitBody` (`crates/client/src/menu/portal/waiting.rs`) with self-explaining clipboard export (`CO-OP REPLY CODE: XXXX-XXXX-XXXX`), animated signal countdown, `PLAY WHILE WAITING (ESC)`, and explicit `CANCEL CONNECTION`.
- Added `AutoPunchModal` `SessionModal` decorator (`crates/client/src/menu/portal/auto_punch.rs`), window-focus sensing (`WindowEvent::Focused(true)` in `crates/client/src/session/mod.rs`), one-click `PASTE GUEST REPLY (CTRL+V)` on `MultiplayerHubBody` (`crates/client/src/menu/portal/layout.rs`), and `ChatExcerptCodec` `CodeCodec` decorator (`crates/sanctuary/src/wormhole/crockford.rs`) extracting checksum-verified 12-char portal and counter-punch codes out of pasted chat messages.

### Changed
- Replaced static procedural helpers `PortalConfig::open_live_portal`, `CrockfordStamp::strip_code_prefix` / `resembles_twelve_char_code`, and `NatAperture::local_ipv4` with encapsulated `LivePortal` (`crates/client/src/portal_config.rs`), `CrockfordStamp` (`crates/sanctuary/src/wormhole/crockford.rs`), and `NatAperture` (`crates/sanctuary/src/nat/mod.rs`) instance methods, extracted `StageOverlay` (`crates/client/src/session/overlay.rs`) and `ModalPhase` (`crates/client/src/menu/escape_menu/phase.rs`), and replaced `PortalDraft::as_str` and `PortalInvite::punch_reply` getters with Tell-Don't-Ask methods.

## [0.77.0] - 2026-11-17

### Added
- Added `SettingsPanel` (`crates/client/src/menu/settings_panel.rs`) and `ModalPhase::SettingsHub` (`crates/client/src/menu/escape_menu/panels.rs`) grouping `KEYBINDINGS` and `LOG` under a dedicated `SETTINGS` submenu with hierarchical `Escape` and `BACK` navigation.
- Added composable `MenuView` decorators `TitledCard` and `VersionedView` (`crates/client/src/menu/view.rs`) alongside profile-persistence decorators `SavedControls` (`crates/client/src/menu/settings/saved.rs`) and `SavedWardrobe` (`crates/client/src/menu/studio/saved.rs`) over narrow Tell-Don't-Ask `BindingSink` / `AttireSink` interfaces.

### Changed
- Renamed Main Menu buttons `RESUME GAME` to `RESUME` and `QUIT GAME` to `QUIT` in `PausePanel` (`crates/client/src/menu/pause_panel.rs`), encapsulated all `StudioPanels` fields privately, replaced static layout helper functions with `ControlLayout`, `BlackBoxLayout`, `PortalBounds`, and `StudioBounds` instances, and renamed `-er`-suffixed `StudioPointer` to `StageGrip`.

### Removed
- Removed `ControlStudio::current_bindings` and `WardrobeStudio::current_attire` getters, `(SettingsDirective, bool)` change-flag tuples, hardcoded `FileBindings` / `FileAttire` disk writes inside UI studios, and seven duplicated `VersionStamp` / five duplicated dialog-frame emissions across menu panels.

## [0.76.0] - 2026-11-17

### Added
- Added zero-allocation Flight Log (`BlackBoxAvatar`, `FlightTape`, `LiveTape`, `SilentTape`, `IncidentMedium`, `DiskDossier`, `MemoryDossier`, `FileBlackBox`, and `IncidentReplay` in `crates/client/src/black_box/`), in-game `LOG` menu (`PausePanel::log_button` and `BlackBoxPanel` in `crates/client/src/menu/black_box_panel.rs`) switching polymorphically between a 15-second (1,800-tick @ 120 Hz) ring buffer and a zero-overhead `SilentTape` Null Object, TOML bug-report export (`reports/incident_<millis>.toml` + clipboard path copy), and tilted ruled clipboard `IncidentSheet` HUD overlay (`PrintSubject::LogSheet` in `crates/client/src/photo_plate/exposure.rs` and `log_sheet.rs`).
- Added windowless `HeadlessSession` and `HeadlessSurface` Fake-Object harness (`crates/client/src/session/headless/`), flora-free `BiomedCubeWorld::barren` / `barren_beveled` terrain factories (`crates/world/src/biome.rs`), and getter-free `PresenceProbe` / `Avatar::report_presence` kinematics inspection (`crates/client/src/black_box/avatar.rs`), documented in `AGENTS.md` and `docs/DEVELOPMENT.md`.

### Fixed
- Fixed falling through the planetary surface into the solid corner wedge when sprinting and jumping at shallow grazing angles across `ClimateZone` seams by checking cardinal zone normals alongside smoothed `SeamBevel` normals in `SurfaceClearance::between` (`crates/client/src/threshold.rs`), carrying destination-normal clearance in `SurfaceClearance::FoldedSeam`, encapsulating `reference_up` inside `AirborneFlight` (`crates/client/src/phase/mod.rs`, `aerial.rs`, `context.rs`) so `FlightContext::reorient_edge_flight` projects 3D velocity across seam bevels, and enforcing fail-fast handshake completion in `RemotePlanet::connect` (`crates/sanctuary/src/remote_planet.rs`).

## [0.75.2] - 2026-11-16

### Changed
- Replaced passive `RenderPass` bags and repeated `tron_active: bool` branching in `SessionDisplay` (`crates/client/src/session/display/`) with the `ScenePass` trait, `ShadedScenePass` (`shaded.rs`), `TronScenePass` (`tron.rs`), and `PolaroidScenePass` shutter decorator (`pass.rs`), and simplified `GameSession::new` (`crates/client/src/session/mod.rs`) to accept `(SessionStage, SessionDisplay)` without `#[allow(clippy::too_many_arguments)]`.
- Decomposed `PlanetaryAvatar` into the zero-allocation `PlanetaryAvatar(SatchelAvatar(EmbodiedAvatar))` `Avatar` decorator chain (`crates/client/src/avatar/planetary.rs`, `satchel_guard.rs`, `embodied.rs`, `condition.rs`), removing repeated procedural `perished` / `satchel_open` / `lethal_at` guard checks from core living avatar mechanics.
- Extracted `ShaftLook` (`crates/client/src/orientation/mod.rs`) as a `ViewOrientation` decorator between `SensitivityLook` and a 2-field `MouseLook`.

## [0.75.1] - 2026-11-16

### Fixed
- Fixed getting trapped inside a newly placed block when looking down in a 1-block-wide vertical shaft, falling through the solid shaft floor into the lethal core / teleporting onto the highest rim or spawn block when digging out, and sluggish post-respawn movement in multiplayer by introducing the `PlacementTarget` decorator `StanceClearance` (`crates/world/src/relief/sight_ray/clearance.rs`) and `StepCrossing` (`crates/world/src/relief/sight_ray/contact.rs`) to reject underfoot or body-overlapping placements without stacking phantom blocks onto the shaft rim, clamping pitch immediately upon entering `ShoulderArc::Wedged` (`MouseLook::constrain_shoulders` in `crates/client/src/orientation/mod.rs` and `CrustEnvelope::axis_wedged` in `crates/client/src/envelope/crust.rs`), gating 1x1 rim bridging in `ShaftColumn::support_height` (`crates/world/src/relief/column_clearance/decorators.rs`) on `foot_elev >= rim_h - BLOCK_STEP`, and clearing held `DigOperation` / `KeyMotion` triggers across blackout respawns and modal transitions (`crates/client/src/avatar/planetary.rs`, `crates/client/src/session/stage.rs`, and `crates/client/src/session/mod.rs`).

### Changed
- Split `VehiclePilot` (`crates/client/src/drive/pilot.rs`) from `DrivenCar` (`crates/client/src/drive/mod.rs`) and `orientation` unit tests (`crates/client/src/orientation/tests.rs`) from `MouseLook` (`crates/client/src/orientation/mod.rs`), decoupled `[profile.dev]` (`opt-level = 1` for fast live terrain meshing) from `[profile.test]` (`opt-level = 0` for ~1s incremental test builds) in `Cargo.toml`, pre-sized 262k-quad terrain upload buffers in `SessionDisplay` (`crates/client/src/session/display.rs`), and documented the Reproduce-First `--offline` rule in `AGENTS.md`.

## [0.75.0] - 2026-11-15

### Added
- Added quantized 120 Hz monotonic world heartbeat (`EpochPulse`, `PulseBeat`, `PulseCadence`, `ElasticHorizon`, and `WakeGate` in `crates/client/src/session/pulse/`), sub-tick pedestrian camera interpolation (`BodySpan` in `crates/client/src/avatar/span.rs`), elastic far-horizon wildlife visibility (`SightCone::scaled` in `crates/fauna/src/lib.rs`), reusable actor scratch batches (`CpuMeshBatch::clear`, `CpuLineBatch::clear`, `CpuTronBatch::clear` in `crates/engine/src/`), and kernel `ControlFlow::WaitUntil` + input-urgent waking (`Session::pace_event_loop` and `PlatformSurface::present_frame` / `request_redraw`) so office laptops and high-end GPUs share identical simulation speed with late-latched gaze and zero idle spin.

### Fixed
- Fixed supersonic wildlife flight, accelerated avatar physics, and P2P `GuestWard` anti-cheat/timeout drift on >240 FPS hardware by replacing frame-clamped floating-point delta summation with exact rational nanosecond ticks since `epoch`, measuring active pre-swap hardware work duration before `swap_buffers`, and configuring `SwapInterval::Wait(1)` on `GlPlatformSurface`.

### Removed
- Removed legacy `FramePace` (`crates/client/src/session/display.rs`), duplicate `dt.clamp(1.0 / 240.0, 0.10)` and procedural `(total_dt * 45.0).ceil()` substepping (`crates/client/src/session/stage.rs`), busy-spinning `ControlFlow::Poll` (`crates/client/src/main.rs`), unconditional `window.request_redraw()` inside `GlPlatformSurface::render_frame` (`crates/client/src/surface.rs`), per-frame actor `Vec` heap reallocations in `SessionDisplay::render_scene`, boolean `directional` branching in `SightCone`, and `-er`-suffixed `DiurnalChronometer` (`crates/client/src/diurnal_pipeline.rs`).

## [0.74.0] - 2026-11-15

### Added
- Added `WardedPlanet` (`crates/sanctuary/src/warded_planet.rs`) and `ChronicledPlanet` / `FactJournal` (`crates/sanctuary/src/chronicled_planet.rs`) `PlanetaryWorld` decorators, replacing procedural `match fact` anti-cheat branching in `SanctuaryHost` and duplicated `WorldFact` synthesis across `HostedPlanet` and `RemotePlanet` with composable runtime delegation.
- Added `ModifiedSlices` (`crates/world/src/planet/slices.rs`), `PlanetaryWorld::pending_slices`, and `PlanetaryWorld::drain_modified_slice` so concurrent local and remote world mutations across multiple terrain and flora slices queue in a unified bitmask and upload together in `SessionDisplay::refresh_modified_face` (`crates/client/src/session/display.rs`).

### Fixed
- Fixed simultaneous P2P excavation across `HostedPlanet` and `RemotePlanet` by replacing the global single-cell `DigStageFocus` with per-cell `ExcavationCracks` and self-healing `LayerCrack` leases (`crates/world/src/relief/turf_scars.rs`), broadcasting concurrent per-author `PeerCrack` notices (`crates/sanctuary/src/cohort.rs` and `crates/sanctuary/src/envelope.rs`) without echoing a guest's own stale crack stages back onto itself, eliminating `||` short-circuit starvation of `PlanetaryWorld::step_surface` during active digging in `SessionStage::step_frame` (`crates/client/src/session/stage.rs`), and gating tripod instant-pickup probes on `PlanetaryWorld::placed_camera_tripod` (`crates/client/src/earthworks/reach.rs`).

### Removed
- Removed legacy single-cell `DigStageFocus`, `ReliefElevation::clear_dig_stage`, `(i32, i32)` previous-cell tuple plumbing across `ReliefElevation` / `TerracedRelief` / `OverhangMolds` / `ShaftExcavation`, half-born `CrackNotice::Quiet`, and duplicated `Cell<u16>` `DirtySlices` (`crates/sanctuary/src/chronicle_log.rs`).

## [0.73.0] - 2026-11-14

### Added
- Added huntable Temperate wild boar sounder (`BoarSounder`, `WildBoar`, `BoarActivity`, and `BoarFigure` in `crates/fauna/src/wild_boar/`) inhabiting `ClimateZone::Temperate` oak woods with sculpted 3D anatomy (humped shoulder crest, dorsal bristles, snout disc, curved ivory tusks, ears, tail, and cloven hooves), behavioral phases (`Rooting`, `BristledWarning`, `TuskCharge`, `Trotting`, `Fallen`), weapon-scaled melee reach (`HeldRelic::hunting_reach`), sounder threat alerting (`WildBoar::alert_to_threat`), tusk knockback, dark-crimson first-person shock vignette with FOV tunnel-vision and vertigo sway (`VitalStrain` in `crates/client/src/posture/vital.rs`), 3D spatialized guttural wild-boar vocalizations (`BoarSnort` in `crates/acoustics/src/boar_snort.rs`), and `SurfaceFind::BoarMeat` / `HeldRelic::BoarMeat` drops that heal bruises and grant a temporary sprint vigor boost when eaten (`HeartyBite` in `crates/acoustics/src/hearty_bite.rs`).
- Added camera `SightCone` view-cone and distance culling (`crates/fauna/src/lib.rs`) for woodland sparrows, roe deer, and wild boars.

### Changed
- Extracted standalone `acoustics` (`crates/acoustics`) and `fauna` (`crates/fauna`) workspace crates out of `crates/client`, replacing `crate::cardiac` and scattered `#[cfg(test)]` blocks with `SoundStage` live-playback gating (`SoundStage::live().activate()`), centralizing 3D stereo distance/ITD RIFF encoding in `SpatialStage` (`crates/acoustics/src/spatial.rs`), caching Linux audio backends with non-zombie child reaping, eliminating `HeldRelic` / `SatchelTray` magic-number duplication via `HeldRelic::COUNT` and `HeldRelic::TRAY_ORDER`, refactoring `SessionStage` / `SessionDisplay` / `PortalInvite` to strict "Tell, Don't Ask", and extending `SourceFileAudit` (`crates/client/src/architecture_tests.rs`) across all 6 workspace crates.

## [0.72.0] - 2026-11-14

### Added
- Added European roe deer herd (`RoeHerd`, `RoeDeer`, `RoeActivity`, `TemperateGlade`, `RoeFigure`, and composite `WoodlandFauna` in `crates/client/src/roe_deer/`) native to `ClimateZone::Temperate` oak glades and meadows, featuring sculpted 3D anatomy (snow-white rump mirror, articulated grazing neck, ears, slender cloven-hoofed legs, and forked roebuck antlers), crouch-aware stealth thresholds (`Avatar::step_fauna`), and alternating 3D spatialized stereo bounding hoofbeats with grass rustling (`RoeHoofbeats` in `crates/client/src/cardiac/hoofbeats.rs`) and hoarse laryngeal alarm barks (`RoeBark` in `crates/client/src/cardiac/roe_bark.rs`).

## [0.71.0] - 2026-11-13

### Added
- Added double-tap `Q` / `E` item tossing onto the ground (`TossCadence` in `crates/client/src/earthworks/toss.rs`, `PalmEarthworks::try_cast_relic` in `crates/client/src/earthworks/mod.rs`, and `Avatar::cast_triggered_relic`) so single-tapping `Q` / `E` continues to stow held items into `BeltSatchel` while double-tapping within `0.38s` casts any held block, ore, mechanical part, camera, tool, or weapon onto the planetary floor for later click-to-retrieve pickup (`SurfaceFind`, `FloorLitter`, `GroundToolFigure`, `LitterLanding` in `crates/world/src/tree/`, and P2P `WorldFact::LitterCast` sync across `crates/world/src/chronicle.rs` and `crates/sanctuary/src/`).

## [0.70.0] - 2026-11-13

### Changed
- Grouped the two `CO-OP` actions (`OPEN CO-OP PORTAL` / `COPY INVITE TICKET` and `JOIN CO-OP / SERVER` / `PUNCH NAT / JOIN`) into a dedicated `MULTIPLAYER` submenu (`ModalPhase::MultiplayerHub`, `PortalLayout::emit_multiplayer_hub`, and `PortalStudio::press_hub_pointer` in `crates/client/src/menu/portal/`) and positioned the `MULTIPLAYER` button directly above `QUIT GAME` on the Main Menu (`PausePanel` in `crates/client/src/menu/pause_panel.rs`).

## [0.69.0] - 2026-11-13

### Added
- Added bottom-right compile-time release version watermark (`VersionStamp` in `crates/client/src/menu/version_stamp.rs`, `PixelStamp::emit_bottom_right` in `crates/client/src/menu/glyph.rs`, and `StudioPanels::emit_ui` in `crates/client/src/menu/escape_menu/panels.rs`) rendered with a 1-pixel contrast shadow across all open Escape menu views while remaining hidden during gameplay.

## [0.68.1] - 2026-11-13

### Fixed
- Upgraded `PixelStamp` (`crates/client/src/menu/glyph.rs`) from a 3x5 bitmap (where `'S'` and `'5'` shared an identical pixel mask) to a 5x7 glyph matrix with distinct silhouettes across all 36 alphanumeric characters, title-scale portal code rendering in `PortalLayout` (`crates/client/src/menu/portal/layout.rs`), automatic `XXXX-XXXX-XXXX` 3x4-block input grouping in `PortalDraft` (`crates/client/src/menu/portal/draft.rs`), `'U' -> 'V'` Crockford normalization and `CODE:` prefix stripping in `CrockfordStamp` (`crates/sanctuary/src/wormhole/crockford.rs`), unspecified-IP fallback in `PortalCode::from_endpoint` (`crates/sanctuary/src/wormhole/phrase.rs`), and `logical_key` text fallback in `GameSession` (`crates/client/src/session/mod.rs`).

## [0.68.0] - 2026-11-13

### Added
- Added serverless 12-character P2P Co-op Portal & FRITZ!Box NAT Counter-Punch codes (`XXXX-XXXX-XXXX`, e.g. `K7M9-P2X4-R8W3`) authenticated via RFC 9382 SPAKE2 over Ristretto255 + ChaCha20-Poly1305 (`CrockfordStamp`, `PortalCode`, `PunchCode`, `WormholePledge`, `WormholeGate` in `crates/sanctuary/src/wormhole/`), combined with cross-platform pure-Rust RFC 5389 STUN and local router UPnP IGD / NAT-PMP discovery (`NatAperture`, `StunProbe`, `GatewayLease` in `crates/sanctuary/src/nat/`) and live non-blocking Ping-Pong NAT hole-punching (`PortalDial` in `crates/client/src/portal_config.rs`, `PortalStudio` & `PortalLayout` in `crates/client/src/menu/portal/`).

### Removed
- Removed `RelayBeacon`, `BeaconRoute`, `--relay`, `--relay-only`, and `LOWCUBE_RELAY` across `crates/sanctuary`, `crates/client`, and `server.toml` so multiplayer operates 100% peer-to-peer without any intermediate relay server.

### Fixed
- Replaced external CLI-only Linux clipboard shelling (`wl-copy`/`xclip`/`xsel`) with in-process Wayland display seat binding (`WaylandClipboard` via `smithay-clipboard` attached to `GlPlatformSurface`) and persistent X11/data-control selection ownership (`SelectionClipboard` via `arboard`), keeping `PipeClipboard` and `ScratchClipboard` as fallbacks (`crates/client/src/menu/clipboard/`) and reporting accurate clipboard state in `PortalStudio` (`crates/client/src/menu/portal/mod.rs`).

## [0.67.0] - 2026-11-13

### Added
- Added in-game `JOIN CO-OP / SERVER` studio (`PortalStudio` in `crates/client/src/menu/portal.rs`, `PausePanel` in `crates/client/src/menu/pause_panel.rs`, and `EscapeMenu` in `crates/client/src/menu/escape_menu.rs`) with cross-platform clipboard copy/paste (`SystemClipboard` in `crates/client/src/menu/clipboard.rs`), keyboard address/ticket entry, live target validation, and hot world-swap connection (`PortalConfig::join_live_portal` and `Avatar::land_on_world`).
- Added zero-flag `server.toml` configuration support (`SanctuaryToml`, `SanctuaryEndpoint`, `SanctuaryPlan` in `crates/sanctuary/src/config.rs`) with `128`-block (`size = 1`) default scale and default `:27777` port resolution on bare hostnames in `JoinTarget::parse` (`crates/sanctuary/src/ticket.rs`).
- Added pre-built standalone dedicated server executables (`low-cube-server-linux` and `low-cube-server-windows.exe`) alongside the game executables in `.github/workflows/release.yml`.

### Changed
- Separated player-facing single-file & server documentation (`README.md`, `docs/MULTIPLAYER.md`, `docs/SETTINGS.md`, `server.toml`) from developer `cargo run` workflows (`docs/DEVELOPMENT.md`).

## [0.66.0] - 2026-11-13

### Added
- Added zero-knowledge `crates/sanctuary` multiplayer crate and standalone server/relay binary (`SanctuaryHost`, `HostedPlanet`, `RemotePlanet`, `RemoteLink`, `ChronicleLog`) decorating `PlanetaryWorld` so singleplayer, live co-op hosting, and remote guest play share identical gameplay logic (`crates/sanctuary/src/`).
- Added pure-Rust end-to-end encryption (`HandshakeIdentity`, `SessionSeal` via X25519 + ChaCha20-Poly1305), shareable `LC1-...` invite tickets (`PortalTicket`), UDP hole-punching with encrypted blind relay fallback (`RelayBeacon`), and authoritative reach/cadence/block-credit anti-cheat (`GuestWard` in `crates/sanctuary/src/ward.rs`).
- Added stratified subterranean mineral veins (`LivingVeins`, `HollowVeins`, `EntropyWell`, `ExposedStratum` in `crates/world/src/relief/mineral_vein/`) with air-exposure X-ray culling, geological elevation bands, finite vein bud propagation, and per-band `16x16` sector saturation, plus sculpted 3D `MineralSeam` nuggets for `CopperOre`, `IronOre`, and `GoldOre` (`crates/world/src/block/mineral_seam.rs`).
- Added `CompanionPresence` (`crates/world/src/presence.rs`), binary `WorldFact` chronicle serialization (`crates/world/src/chronicle.rs`), 3D companion avatar rendering in gameplay and Polaroid exposures (`CompanionFigure` in `crates/client/src/companion.rs`), CLI `--host` / `--join` / `--relay` (`PortalConfig` in `crates/client/src/portal_config.rs`), and a live `OPEN CO-OP PORTAL` button in `EscapeMenu` (`crates/client/src/menu/mod.rs`).
- Added player multiplayer guide (`docs/MULTIPLAYER.md`) and architectural decision record (`docs/adr/0004-zero-knowledge-sanctuary-multiplayer.md`).

### Changed
- Extended `HeldRelic`, `RelicLexicon`, `SlotBurden`, and `ArtisanTome` (`crates/client/src/attire/`) with `CopperOre`, `IronOre`, and `GoldOre` handheld nuggets, weight grades (`MODERATE` / `WEIGHTY` / `HEAVY`), and ore-forged crafting recipes for `SteeringWheel`, `FieldCamera`, `AircraftEngine`, and `RocketEngine`.

## [0.65.2] - 2026-11-13

### Fixed
- Aligned the handheld and showcase cantilever crane geometry (`RelicFigure::emit_cantilever` in `crates/client/src/attire/relic/mesh.rs`) with the placed crane (`RigGeometry::emit`) via `SquarePlinth` and `SlopedBeam` (`crates/client/src/attire/relic/plinth.rs`), replacing the octagonal baseplate, hexagonal collar, and round steel rod with a compact square stone baseplate, square forged-iron pedestal ring, mast/crossbar iron shoes, and a rectangular timber-and-iron sloped knee brace (`crates/client/src/attire/tests/mod.rs`).

## [0.65.1] - 2026-11-13

### Fixed
- Suspended `HangingSack` (`crates/client/src/attire/sack.rs`) from the top-right slot corner via a clearly visible taut hemp cord (`corner_hitch -> cinch_knot`) with an outward-tilted mouth tuft so the cord is never occluded, and aligned its octagonal left flank (`SLOT_WALL_X = 0.1508`) in direct physical contact against the right slot border (`x = 0.1512`) across all burden weights (`crates/client/src/attire/tests/burden.rs`).

## [0.65.0] - 2026-11-13

### Added
- Added intermediate `WeightGrade::Weighty` (`WEIGHTY`) tier between `Moderate` and `Heavy` (`LIGHT -> MODERATE -> WEIGHTY -> HEAVY`) and `WeightGrade::escalated` (`crates/client/src/attire/burden.rs`).
- Added unframed 3D `HangingSack` (`crates/client/src/attire/sack.rs`) hanging directly from the top-right slot corner tip of the `3x5` satchel palette (`SatchelTray::emit_with_burden` in `crates/client/src/attire/tray.rs`), progressively bulging outward to the right and sagging lower along the palette as `SatchelBurden` increases.

### Changed
- Updated `SlotBurden::summed_grade` and `SlotBurden::corner_pigment` (`crates/client/src/attire/burden.rs`) so stacked items in a slot escalate one weight tier every 10 items (`1..=9` base grade, `10..=19` `+1` tier, `20..=29` `+2` tiers, `30+` `+3` tiers), and updated `docs/BLOCKS.md`, `docs/CHARACTER.md`, and unit tests in `crates/client/src/attire/tests/burden.rs`.

## [0.64.0] - 2026-11-12

### Added
- Added composable `AcousticWave` decorators (`InflectedWave`, `CrumbledWave`, and `CadencedWave` in `crates/client/src/cardiac/dig_decorators.rs`) that warp pitch/duration, overlay delayed soil-clod crumble textures, and cycle across 8 distinct excavation contours while keeping `PalmScrape` and `SpadeStrike` untouched.
- Added polymorphic `StrokeResonance` interface (`crates/client/src/earthworks/debris.rs`) implemented for `HeldRelic` plus `#[cfg(test)] DigWaveTrace` and unit test `test_sustained_digging_varies_palm_and_spade_sound_via_decorators` (`crates/client/src/earthworks_tests.rs`).

### Changed
- Updated `DigOperation` (`crates/client/src/earthworks/debris.rs`), `SurfaceReach` (`crates/client/src/earthworks/reach.rs`), and `PalmEarthworks` (`crates/client/src/earthworks/mod.rs`) to advance stroke cadence across sustained digging without boolean tool flags or raw progress getters.

## [0.63.0] - 2026-11-12

### Added
- Added 3-tier English item and block weight system (`WeightGrade::Light`, `Moderate`, `Heavy`), stack weight summation (`SlotBurden`), composable `CarryLoad` / `JoinedLoad` mass folding, and total carried inventory burden (`SatchelBurden`) in `crates/client/src/attire/burden.rs`, plus unit tests in `crates/client/src/attire/tests/burden.rs`.
- Added composable `SlotPlaque` compartment decorators (`CompartmentBackplate`, `WeightedCompartment`, `ShowcasedCompartment`, `TalliedCompartment`, `LegendCompartment` in `crates/client/src/attire/compartment.rs`) and `LimbFrame::projected_toward` (`crates/client/src/attire/limb.rs`) rendering an unframed weight-colored backplate corner triangle behind the 3D item and a white foreground stack count badge.
- Added locomotion and jump encumbrance scaling (`SatchelBurden::scale_pace`, `SatchelBurden::scale_leap`, `GravitationalFlight::jump_burdened` in `crates/client/src/flight.rs`, `order.rs`, `avatar/body.rs`, and `avatar/planetary.rs`) so carrying heavier blocks and tools across hands and stowed slots progressively reduces movement speed and peak jump height.
- Documented all 21 block and item weight grades in `docs/BLOCKS.md` and `docs/CHARACTER.md`, and recorded remaining Elegant Objects refactoring steps in `YEGOR_CHECKLIST.md`.

### Changed
- Updated `SatchelTray` (`crates/client/src/attire/tray.rs`) and `BeltSatchel::transfer_hand` (`crates/client/src/attire/pouch/mod.rs`) to always display all 15 satchel compartments (`3x5` grid) whether occupied or empty, support free `WASD` cursor navigation across empty and occupied slots, and stow held items directly into unoccupied slots.

## [0.62.0] - 2026-11-12

### Added
- Added pending seat-perch grip flags (`DigGrip::with_pending_perch`, `pending_perch_any`, `pending_perch_on`, `pending_click_any`, `pending_click_on` in `crates/client/src/grip.rs`), `DigOperation::ready_to_perch` (`crates/client/src/earthworks/debris.rs`), and `DrivenCar::seat_intact` (`crates/client/src/drive.rs`) so holding down a mouse button on a `CabinSeat` dismantles the seat—both while standing and while seated looking down—and automatically transitions `VehiclePilot::Perch` back to `Pedestrian`, whereas a short click perches on the seat.
- Added `SurfaceReach` (`crates/client/src/earthworks/reach.rs`) to encapsulate 3D eye ray, view direction, stance origin, and perch eligibility for surface strikes, sustained excavation, and release actions, plus `#[cfg(test)] HandGesture` (`crates/client/src/avatar/gesture.rs`) and polymorphic `CodebaseAudit` (`SourceFileAudit`, `SourceTreeAudit` in `crates/client/src/architecture_tests.rs`).

### Changed
- **Pure OOP Modularization (Elegant Objects)**:
  - Decomposed `crates/client/src/avatar/` into focused collaborators (`mod.rs`, `planetary.rs`, `body.rs`, `sight.rs`, `bearing_gear.rs`, `gesture.rs`) with a clean 4-field primary constructor on `PlanetaryAvatar`.
  - Extracted `SatchelIntake` (`crates/client/src/attire/pouch/intake.rs`) from `BeltSatchel` (`crates/client/src/attire/pouch/mod.rs`) and split `crane_drive_tests.rs` out of `posture_tests.rs`.
  - Split `crates/world/src/block/{earth_clods,mold,timber_grain,vehicle_parts}` into dedicated submodule directories (`earth_clods/patterns.rs`, `mold/archetype.rs`, `timber_grain/medium_shape.rs`, `vehicle_parts/steering.rs` with `SteeringColumn`) and extracted subterranean shaft and multi-story tests into `crates/world/src/relief/shaft_story_tests.rs` so every source file across the workspace stays well below the 300-line ceiling.

## [0.61.4] - 2026-11-12

### Added
- Added the `TurfCoat` `VoxelShape` decorator and immutable `TurfSod` biological state (`crates/world/src/block/elevated_shape/coat.rs` and `sod.rs`), plus `SodColumn` (`crates/world/src/relief/molded_structure/sod.rs`) and the `TurfHabitat` / `CanopyHabitat(NaturalHabitat)` 3D turf-contact decorator chain (`crates/world/src/relief/turf_habitat.rs`) so static `WorldBlocks` earth blocks start bare on placement and only regrow grass through real `±0.5m` 3D neighbor contact with living turf.
- Added `CachedCell` (`crates/world/src/relief/face/cache.rs`) to partition cached planetary ground quads from molded overhang quads per cell and `ReliefElevation::ground_bare_at` (`crates/world/src/relief/elevation.rs` and `facet.rs`) to distinguish scarred or smothered ground from overhanging blocks.

### Changed
- Split `crates/world/src/block/elevated_shape.rs` into `crates/world/src/block/elevated_shape/{mod.rs,coat.rs,sod.rs,niche.rs}` and reduced `ElevatedShape` to a pure 2-field spatial decorator (`shape`, `elevation_offset`) where uncoated `VoxelShape` soil is bare by nature (`!self.shape.verdant_turf()`).

### Fixed
- Fixed earth blocks (`BlockMedium::TurfEarth`) placed on cantilever crane arms (`CraftCluster`), driven vehicles (`VehicleAssembly`), and parked cars (`ParkedFleet`) rendering with an immediate green grass cap and grass tufts; all harvested and placed earth blocks now always start bare and never grow grass on cranes or vehicles.
- Fixed floating cranes, bridges, and parked cars stripping 3D meadow tufts from unscarred planetary ground underneath (`CachedCell`), unexcavated smothered ground rendering green instead of `EarthClods::LOAM_CROWN` (`ReliefFacet`), and crane dismantling (`CraftCluster::dismantle_into`) dropping remaining non-engine blocks onto per-cell ground height as bare `TurfCoat` soil.

## [0.61.3] - 2026-11-12

### Fixed
- Advanced the cantilever crane boom (`RigArm::advance_toward_craft`, `RigArm::reset_reach`, `CantileverRig::remove_craft_layer`, `RigRegistry::remove_craft_layer` in `crates/world/src/relief/cantilever_rig/`) forward to the next remaining craft block along the boom axis whenever the block directly gripped by the crane arm is removed, and refreshed the `4`-cell neighborhood in `FacetedReliefFace::harvest` and `FacetedReliefFace::place_molded_block` (`crates/world/src/relief/face/mod.rs`) so mast geometry updates immediately.
- Expanded the ground stone pedestal in `RigGeometry::emit` (`crates/world/src/relief/cantilever_rig/mesh.rs`) to span the full `0.5m x 0.5m` cell bounds (`cell.u_bounds()` and `cell.v_bounds()`).

## [0.61.2] - 2026-11-11

### Changed
- Parameterized `MediumShape<S = Box<dyn VoxelShape>>` (`crates/world/src/block/timber_grain.rs` and `crates/world/src/block/shape.rs`) over generic `S: VoxelShape` to eliminate double-boxing in `BlockMold::shape_for` and execute `BlockMold::emit_miniature` (`crates/world/src/block/mold.rs`) entirely on the stack with zero heap allocations.
- Cached `lod = 0` meadow tuft quads per cell (`cached_tufts`) and replaced the hardcoded 81-cell (`9x9`) invalidation window with action-scoped radii (`0`, `1`, `4`) in `ReliefCellCache` and `FacetedReliefFace` (`crates/world/src/relief/face/cache.rs` and `mod.rs`), while gating `SessionDisplay::refresh_modified_and_meadow` (`crates/client/src/session/mod.rs`) on actual world modification.
- Precomputed the `6x6` `depth_tier_at` grid on the stack in `MeadowCrown::emit_contour_terraces`, skipped `depth_tier_at` on distant `lod = 0` tufts (`crates/world/src/mesh_target/crown.rs` and `mod.rs`), skipped clod/terrace/tuft emission on actively cratered blocks (`stage > 0`) in `ElevatedShape::emit_terraced` (`crates/world/src/block/elevated_shape.rs`), and removed 51 buried inner clod quads per dirt block in `EarthClods` (`crates/world/src/block/earth_clods.rs`).
- Optimized `FRAGMENT_SHADER_SRC` (`crates/engine/src/shader.rs`) with edge-gated neighbor `contour_tier` sampling and early `discard` on faded grass blades, added `CpuMeshBatch::with_quad_capacity` (`crates/engine/src/buffer.rs` and `crates/client/src/session/display.rs`), and switched single-frame `CpuMeshBatch::draw` and `CpuLineBatch::draw` uploads to `glow::STREAM_DRAW`.

## [0.61.1] - 2026-11-11

### Removed
- Removed all legacy remnants of the spherical magma core and hollow-world weightlessness concept: deleted `MagmaCore` (`crates/world/src/relief/magma_core.rs`), `InvertedShape` (`crates/world/src/block/inverted_shape.rs`), and `hollow_world_tests.rs` (`crates/world/src/relief/hollow_world_tests.rs`).
- Removed hollow-dome ceiling geometry (`VaultCeilingTarget`, `emit_ceiling`, `emit_skirt`, `emit_upward_shaft`), upward crust-breach tracking (`ceilings`, `upward_at`, `breached_at`, `ContactFace::CrustCeiling`), and weightlessness queries (`weightless_at`) across `CrustVault`, `VaultGeometry`, `ShaftExcavation`, `ColumnClearance`, `SurfaceSightRay`, `TerracedRelief`, `FacetedReliefFace`, `PlanetaryWorld`, and `Face` while preserving the 4-layer `BlockMedium::CrustRock` crust and indestructible lethal core floor (`floor_steps_at`, `emit_crust_floor`, `emit_crust_flank`, `emit_crust_sole`).
- Removed `WeightlessTrajectory`, `weightless_ascent`, `in_upward_shaft`, `LeapIntent::Descend`, `calm_beneath_crust`, `GravitationalFlight::descend`, `VitalStrain::advance_core_hover`, `BodyPose::with_hover_pose`, and `StudioAnimation::WeightlessHover` across `crates/client` while preserving the lethal core-floor heart-attack blackout and surface respawn sequence (`VitalStrain::perish`, `advance_perish`, `MonitoredPulse::clinical`).

## [0.61.0] - 2026-11-10

### Added
- Added `CraftCluster` and `ParkedFleet` (`crates/world/src/relief/craft_cluster/mod.rs` and `fleet.rs`) so everything built onto a `CantileverRig` is encapsulated as an independent multi-block object separate from World-Cube blocks, allowing any block medium on both World-Cube buildings and crane crafts without turning decorative wheels, seats, or steering wheels on houses into vehicles.
- Added the `MoldedStructure` trait, strictly private `VoxelCells`, and the `RiggedStructure(ParkedStructure(&WorldBlocks))` decorator chain (`crates/world/src/relief/molded_structure/mod.rs`, `cells.rs`, and `decorators.rs`) so support, collision, raycast hits, perching, and mesh emission compose polymorphically in `OverhangMolds` (`crates/world/src/relief/overhang_molds.rs`).

### Changed
- Updated `CantileverRig`, `RigArm`, and `RigRegistry` (`crates/world/src/relief/cantilever_rig/mod.rs`, `arm.rs`, and `registry.rs`) to accept any initial block medium on an empty crane, forbid sitting when no `CabinSeat` is installed in the crane object, and keep the object attached to the crane whenever no `SteeringWheel` is installed.
- Removed the obsolete `"ON CRANE FIRST"` steering-wheel notice (`TrayState::SteeringNotice`) from `SatchelTray` (`crates/client/src/attire/tray.rs`) and `BeltSatchel` (`crates/client/src/attire/pouch/mod.rs`), and restored `ControlAction::MoldForm` quarter-turn palm rotation (`HeldRelic::turnable_in_palm`, `BeltSatchel::turn_mold`) in `PalmEarthworks::handle_trigger` (`crates/client/src/earthworks/mod.rs`).

## [0.60.0] - 2026-11-10

### Added
- Added 5-tier 3D contour grass terraces (`MeadowCrown::emit_contour_terraces`, `MeadowCrown::depth_tier_at`, `MeadowCrown::tier_style` in `crates/world/src/mesh_target/crown.rs`), overhanging 3D green turf rims and stepped sod fringes (`EarthClods::emit_turf_flank`, `EarthClods::emit_wall_turf`, `TURF_FRINGE_PATTERN` in `crates/world/src/block/earth_clods.rs`), and distance-graded local meadow emission (`NaturalMeadowTarget::with_lod`, `ReliefCellCache::emit_meadow_around` in `crates/world/src/mesh_target/mod.rs` and `crates/world/src/relief/face/cache.rs`) paired with 30°-splayed 3D grass tufts (`emit_splayed_cross_fan`, `emit_hybrid`, `emit_natural_patch`) across both placed verdant earth blocks and the World-Cube surface.
- Added world-space 5-tier contour terrace shading (`contour_tier`, `tier_scale`) in `FRAGMENT_SHADER_SRC` (`crates/engine/src/shader.rs`) and `glow = 0.02` verdant surface tagging in `ReliefCorner`, `ReliefFacet`, `BlockMedium::emit_box`, and `TurfMeshTarget` so multi-depth grass contour lines continue seamlessly to the planetary horizon at zero extra polygon cost.

### Changed
- Split `crates/world/src/mesh_target.rs` into `crates/world/src/mesh_target/mod.rs` and `crates/world/src/mesh_target/crown.rs` and unified soil/turf clod geometry in `EarthClods` (`crates/world/src/block/earth_clods.rs`) and `ReliefWall` (`crates/world/src/relief/wall.rs`).

## [0.59.3] - 2026-11-10

### Changed
- Updated `SparrowChirp::spatial`, `SparrowChirp::channel_gains`, and `SparrowChirp::stereo_riff_wave` (`crates/client/src/cardiac/birdsong.rs`) along with `SparrowFlock::step_spatial` (`crates/client/src/sparrow/mod.rs`) and `PlanetaryAvatar::step_fauna` (`crates/client/src/avatar/mod.rs`) so woodland sparrow chirps attenuate with 3D listener distance, pan across left/right stereo channels with interaural delay according to the listener's gaze direction, vary in pitch per bird, and use a longer variable cooldown (`4.2s–8.3s`).

## [0.59.2] - 2026-11-10

### Fixed
- Fixed `VehicleAssembly::wheel_ground_lift`, `VehicleAssembly::park_into_blocks`, `VehiclePart::park_into`, `VehiclePart::wheel_floor_drop` (`crates/world/src/relief/vehicle_assembly/mod.rs` and `part.rs`), `CantileverRig::adjust_assembly` (`crates/world/src/relief/cantilever_rig/mod.rs`), and `ElevatedShape::wheel_ground_lift` (`crates/world/src/block/elevated_shape.rs`) so the entire vehicle assembly is elevated above ground by the full lugged wheel clearance while driving, parked, or lowered on a crane instead of sinking the lowered wheel hubs into the terrain.
- Fixed `ContactFace::classify` (`crates/world/src/relief/sight_ray/contact.rs`), `CantileverRig::retract_for_placed_block`, `CantileverRig::connected_cluster` (`crates/world/src/relief/cantilever_rig/mod.rs`), and `RigRegistry::hit_top` (`crates/world/src/relief/cantilever_rig/registry.rs`) so lateral block placement against an underslung pedal cluster beneath a hoisted steering wheel attaches wheels at the pedal layer and retracts the crane arm cleanly instead of triggering the crane steering-wheel notice.

## [0.59.1] - 2026-11-10

### Fixed
- Fixed `AvatarBody::interact_vehicle` and `AvatarBody::step_driving` (`crates/client/src/avatar/body_sight.rs`) so head yaw rotation remains constrained to `±1.42 rad` (`constrain_shoulders(true, 1.42)`) whenever the avatar is seated with an immobilized torso (`VehiclePilot::Perch` as well as `VehiclePilot::Driving`), instead of unlocking 360-degree head rotation upon releasing the steering wheel.

## [0.59.0] - 2026-11-10

### Added
- Added `SparrowFlock`, `Sparrow`, `SparrowActivity`, and `SparrowFigure` (`crates/client/src/sparrow/mod.rs`, `crates/client/src/sparrow/activity.rs`, and `crates/client/src/sparrow/mesh.rs`) for 3D sculpted house sparrows that fly between clearings and trees, peck seeds on the ground, perch in tree crowns, and flee away when a player approaches within `4.5m`.
- Added `SparrowChirp` (`crates/client/src/cardiac/birdsong.rs`) implementing `AcousticWave` to synthesize 24 kHz three-syllable woodland birdsong chirps.
- Added `TreeSpecies::perch_offset` (`crates/world/src/tree/species.rs`), `Arboreal::crown_perch` (`crates/world/src/tree/arboreal.rs` and `standing.rs`), and `PlanetaryWorld::arboreal_perch_near` / `Face::arboreal_perch_near` (`crates/world/src/lib.rs` and `crates/world/src/tree/forested_face.rs`) so sparrows discover standing tree crown perches across all biomes and take flight when a perched tree is felled.

### Changed
- Split `SessionStage` and `StageOverlay` into `crates/client/src/session/stage.rs` to orchestrate per-frame sparrow flock simulation (`Avatar::step_fauna`) and dynamic mesh emission alongside the player avatar.

## [0.58.0] - 2026-11-10

### Added
- Added stack count badges to each stowed slot in `SatchelTray::emit_on_waist` (`crates/client/src/attire/tray.rs`) and stack count headers (`X<count>`) in `RelicFigure::emit_legend` (`crates/client/src/attire/relic/mesh.rs`).

### Fixed
- Fixed `BeltSatchel::collect_excavated_block` (`crates/client/src/attire/pouch/mod.rs`) and `DigGrip::bare_hand_digging` (`crates/client/src/grip.rs`) so excavating a block with a hand that already holds a placeable block keeps the excavated block in the active hand (stowing extra copies in the satchel) instead of placing it into the opposite empty hand.

## [0.57.1] - 2026-11-10

### Changed
- Updated `SatchelTray::emit_on_waist` (`crates/client/src/attire/tray.rs`) to display a concise English crane notice (`STEERING WHEEL` / `ON CRANE FIRST`) accompanied by the 3D `HeldRelic::SteeringWheel` block icon.
- Added `cross_axle:4` (`HeldRelic::CrossAxle`) to the default starting inventory in `server.toml`.
- Updated `VehicleAssembly::board_from_blocks` and `VehicleAssembly::nearest_seat` (`crates/world/src/relief/vehicle_assembly/mod.rs`) so clicking any block of a connected vehicle assembly from outside seats the player on its nearest `CabinSeat`, and split `vehicle_assembly` into `mod.rs` and `part.rs`.

### Fixed
- Fixed `LoosenedPartTarget` shrinking `PedalCluster` to 86% scale after block placement by resetting probe dig stages in `PalmEarthworks::act_with_hand` (`crates/client/src/earthworks/mod.rs`) and `OverhangMolds::stack_molded` (`crates/world/src/relief/overhang_molds.rs`).
- Fixed clicking a `CantileverRig` while seated in a ground vehicle (`VehiclePilot::Perch`) re-grabbing the steering wheel instead of hoisting the vehicle onto the crane by prioritizing `RigRegistry::find_aimed_rig` and `RigRegistry::reconnect_seated_car` (`crates/world/src/relief/cantilever_rig/registry.rs` and `crates/world/src/relief/vehicle_assembly/mod.rs`).
- Fixed inverted steering wheel rotation direction in `VehicleBlockMesh::emit_steering_wheel` (`crates/world/src/block/vehicle_parts.rs`).
- Fixed equipping and using handheld items (such as `FieldCamera`) while seated in `VehiclePilot::Perch` by returning `None` from `AvatarBody::interact_vehicle` (`crates/client/src/avatar/body_sight.rs`) when no steering wheel or crane is hit and clearing held movement triggers in `SessionStage::dispatch_avatar_or_control` (`crates/client/src/session/display.rs`).

## [0.57.0] - 2026-11-10

### Added
- Added `BlockMedium::CrossAxle` (`crates/world/src/block/timber_grain.rs`), `VehicleBlockMesh::emit_cross_axle` (`crates/world/src/block/vehicle_parts.rs`), and `HeldRelic::CrossAxle` (`crates/client/src/attire/relic/mod.rs`, `SatchelTray`, `BeltSatchel`, `TestKitSatchel`, and `ArtisanTome`) for connecting lateral wheels to a vehicle chassis.
- Added `TrayState::SteeringNotice` (`crates/client/src/attire/tray.rs`) and crane placement validation (`OverhangMolds::stack_molded` in `crates/world/src/relief/overhang_molds.rs` and `BeltSatchel::place_from_hand` in `crates/client/src/attire/pouch/mod.rs`) requiring `SteeringWheel` as the first block mounted on an empty `CantileverRig` and displaying a HUD notice when another block is attempted first.
- Added `RigRegistry::cluster_hoisted`, `RigRegistry::find_aimed_rig`, and `RigRegistry::reconnect_seated_car` (`crates/world/src/relief/cantilever_rig/registry.rs`) together with `OverhangMolds::car_locked_at` (`crates/world/src/relief/overhang_molds.rs`) so parked vehicles not connected to a hoisted crane cannot be modified, and clicking a crane while seated reconnects and hoists the vehicle.
- Added `PalmScrape`, `SpadeStrike`, and `EngineRumble` (`crates/client/src/cardiac/work_waves.rs`) implementing `AcousticWave` for distinct bare-hand digging, iron-spade digging, and vehicle driving sounds.

### Changed
- Updated `VehiclePilot` and `DrivenCar` (`crates/client/src/drive.rs`) and `AvatarBody::interact_vehicle` / `AvatarBody::step_driving` (`crates/client/src/avatar/body_sight.rs`) so clicking while driving releases hands from the steering wheel back to the seated perch state, and pressing movement keys (`W`/`A`/`S`/`D`) while seated stands the player up next to the vehicle in the pressed direction.
- Updated `EarthClodfigure` (`crates/world/src/block/earth_clods.rs`) and `LimbFrame::emit_upright_block` (`crates/client/src/attire/relic/mesh.rs`) to apply the full-cube soil clod and pebble relief across all 16 block forms and render handheld dirt blocks with bare soil on top instead of grass.
- Removed handheld block rotation on `WheelClick` (`crates/world/src/block/mold.rs` and `crates/client/src/earthworks_tests.rs`) so block orientation follows player movement and sight direction.
- Expanded `WalnutFloorPan` and `PedalClusterMesh` (`crates/world/src/block/pedal_cluster.rs`) to fill the full `0.5m × 0.5m` cell footprint and raise the rear wall to `y = 0.50m`, and updated `VehicleBlockMesh::emit_wheel` (`crates/world/src/block/vehicle_parts.rs`) to remove the protruding axle, orient the wheel rim toward the player, shift the wheel laterally to dock flush with `CrossAxle`, and lower the wheel hub (`0.11m`) so vehicles sit above the world cube.

## [0.56.1] - 2026-11-08

### Changed
- Changed `VehicleBlockMesh::emit_wheel` (`crates/world/src/block/vehicle_parts.rs`) to emit a single-sided connecting steel axle rod and brass mounting collar oriented toward the adjacent vehicle chassis block instead of protruding from both sides of the wheel.
- Refactored `VehiclePart` and `VehicleAxes` (`crates/world/src/relief/vehicle_assembly.rs`) and `DriveKinematics` (`crates/client/src/drive.rs`) to encapsulate part parking, driven part emission, cardinal grid rotation, yaw stepping, and displacement via message passing ("Tell, Don't Ask").
- Added `pedal_cluster:2` to default starting satchel items in `server.toml`.

### Fixed
- Fixed mid-air `SteeringWheel` mounting onto `CantileverRig` by intercepting sight rays against empty crane boom cells (`CantileverRig::occupies_empty_boom_layer` and `RigRegistry::hit_top` in `crates/world/src/relief/cantilever_rig/mod.rs` and `registry.rs`).
- Fixed wheelless vehicle assemblies altering their block layout on dismount by requiring at least one `CarWheel` before `VehicleAssembly::board_from_blocks` (`crates/world/src/relief/vehicle_assembly.rs`) extracts and lowers blocks when `engage_engine` is triggered, gating chassis yaw rotation on non-zero speed (`DriveKinematics::yaw_step` in `crates/client/src/drive.rs`), rotating parked block shapes by `quarter_turns` (`VehiclePart::park_into`), aligning adjacent crane block placement to the lowest neighbor floor (`CantileverRig::attach_elevation`), and refreshing cell caches around the boarded vehicle seat (`FacetedReliefFace::board_vehicle` in `crates/world/src/relief/face/mod.rs`).

## [0.56.0] - 2026-11-08

### Added
- Added `FootwellPlinth` interface, `WalnutFloorPan`, and `PedalClusterMesh` decorator (`crates/world/src/block/pedal_cluster.rs`) alongside `BlockMedium::PedalCluster` (`crates/world/src/block/timber_grain.rs`) and `HeldRelic::PedalCluster` (`crates/client/src/attire/relic/mod.rs`, `SatchelTray`, `BeltSatchel`, `TestKitSatchel`, and `ArtisanTome`), providing a placeable and craftable gas-and-brake pedal block with an angled firewall toe-board, center transmission tunnel rib, red brake pedal, and green organ-style throttle pedal.
- Added full-width connecting steel axle rods with brass mounting collars to `VehicleBlockMesh::emit_wheel` (`crates/world/src/block/vehicle_parts.rs`) so lateral wheels visibly anchor to the vehicle body instead of floating beside it.
- Added sculpted walnut and leather dashboard cowl with brass trim and three glowing instrument dials to `VehicleBlockMesh::emit_steering_wheel` (`crates/world/src/block/vehicle_parts.rs`).

### Changed
- Extended `CabinSeatMesh::emit` (`crates/world/src/block/cabin_seat.rs`) to emit `WalnutFloorPan` across the full `0.5m × 0.5m` `GridCell` beneath the recessed half-block seat cushion, bridging the lower chassis gap between the front steering column block and the cabin seat while keeping legroom open above the floor pan.
- Added `HeldRelic::blocks_perch` (`crates/client/src/attire/relic/mod.rs`) and updated `AvatarGear::holding_placeable_on` (`crates/client/src/avatar/bearing_gear.rs`) so holding `FieldCamera` still permits sitting on a `CabinSeat` when aiming at the seat cushion.

## [0.55.0] - 2026-11-07

### Added
- Added `NaturalMeadowTarget` decorator (`crates/world/src/mesh_target.rs`) implementing `MeshTarget` and world-anchored natural meadow patch emission (`MeadowCrown::emit_natural_patch`) with precomputed 8-orientation 3-wing star fans (`WING_DIRS`), organic clearings, and tall-grass islands across an expanded 88-cell (`44m` radius / `88m` diameter) horizon meadow (`ReliefCellCache::emit_meadow_around` in `crates/world/src/relief/face/cache.rs`).
- Added `FramePace` and `MonotonicTime` / `SystemClock` (`crates/client/src/session/mod.rs` and `crates/client/src/session/display.rs`) for real-time frame delta stepping (`SessionStage::step_frame`) decoupled from VBO slice refreshes.

### Changed
- Refactored `MeadowCrown` (`crates/world/src/mesh_target.rs`) to Pure OOP / Elegant Objects with a code-free primary constructor (`with_cell`) and zero static methods, coarsened `PlanetaryAvatar::meadow_anchor` (`crates/client/src/avatar/mod.rs`) to a `4.0m` grid, and optimized grass fragment cutout shading (`VoxelShaderSource` in `crates/engine/src/shader.rs`) with trig-free algebraic operations and a `42.0m` distance fade.

### Fixed
- Fixed sun jitter when walking and jumping towards the sun by normalizing the depth row of the view-projection matrix before inversion (`DiurnalPipeline::render` in `crates/client/src/diurnal_pipeline.rs`), computing translation-free ray directions in `FIRMAMENT_VERTEX_SRC` (`crates/client/src/firmament_glsl.rs`), and using `Mat4::look_to_rh` in `CameraHorizon::view_matrix_at` (`crates/client/src/horizon.rs`).

## [0.54.0] - 2026-11-07

### Changed
- Replaced single-blade grass quads with $30^\circ$-splayed 3-wing Cross-Billboard fans (`MeadowCrown::emit_splayed_cross_fan` in `crates/world/src/mesh_target.rs`) and `gl_VertexID`-derived procedural 7-blade silhouette cutout shading (`VoxelShaderSource` in `crates/engine/src/shader.rs`), cutting grass quad count by $3.5\times$ (`18` quads per block / `~2,100` quads in the local $O(1)$ meadow ring) while increasing visible grass density to `126` curved blades per block across 3 fan size variants.

## [0.53.0] - 2026-11-07

### Added
- Added 3-variant 3D low-poly grass blade geometry (`MeadowCrown` in `crates/world/src/mesh_target.rs`) combining tall 2-segment arching blades (`emit_arched_blade`), medium 3-blade fan tufts (`emit_fan_tuft`), and short wide ground sprouts (`emit_broad_sprout`) atop verdant earth blocks (`EarthClods::emit_terraced`, `BlockMold::emit_placed`, `TurfMeshTarget`, and `RelicFigure::emit_in_palm`).
- Added $O(1)$ camera-centered, 3-tier LOD local meadow streaming (`ReliefCellCache::emit_meadow_around` in `crates/world/src/relief/face/cache.rs`) and cell-anchored GPU VBO caching (`SessionDisplay::refresh_meadow_slice` in `crates/client/src/session/display.rs` and `PlanetaryAvatar::meadow_anchor` in `crates/client/src/avatar/mod.rs`) so dense 3D grass renders in constant time independent of world-cube scale (`--size`).
- Added planetary horizon and opposite-hemisphere flora slice culling (`PlanetaryMesh::select_visible` in `crates/engine/src/composite_mesh.rs` and `CubePlanet::visible_slice_mask` in `crates/world/src/planet.rs`) to skip occluded cube faces and distant flora slices during surface traversal.

## [0.52.0] - 2026-11-07

### Added
- Added 3-legged tripod field camera object (`FieldCameraTripod` in `crates/world/src/block/field_camera.rs`) with three splayed wooden legs at $120^\circ$ angles, brass feet, central tripod hub, and 8-way lens rotation (`ForwardAngledSight`, `ProfileSight`, `AngledSight`, `LookingGlassSight`, `LeftAngledSight`, `LeftProfileSight`, `LeftForwardAngledSight` in `crates/client/src/attire/sight.rs` and `MoldArchetype::palm_camera_yaw` / `placed_camera_yaw` in `crates/world/src/block/mold.rs`).
- Added world-space tripod lens projection (`TripodMount::lens_ray` in `crates/client/src/attire/sight.rs` and `AvatarSight::project_lens_view` in `crates/client/src/avatar/body_sight.rs`) so self-timer exposures from a placed camera capture the scene from the placed tripod's actual 3D world position and lens direction while keeping the live player view in first-person (`PlanetaryAvatar::view_projection_matrix`).
- Added single-click portable item pickup (`BlockMedium::instant_pickup` in `crates/world/src/block/timber_grain.rs`, `TerracedRelief::mark_dig_layer`, and `PalmEarthworks::act_with_hand`) so clicking a placed camera picks it up immediately into the player's hand without crack stages or digging animations.

### Changed
- Extracted `CameraExposure` and `PolaroidPrint` into `crates/client/src/photo_plate/exposure.rs`, `PalmStack` into `crates/client/src/attire/pouch/palms.rs`, `NicheColumn` into `crates/world/src/block/elevated_shape.rs`, and `CubePlanet::try_aimed_faces` into `crates/world/src/planet.rs` to keep domain modules well below the 300-line ceiling.
- Restricted `CameraMount` self-timer countdowns (`6` down to `1` in white digits) exclusively to placed cameras (`CameraMount::Placed`) while handheld cameras (`CameraMount::Handheld`) snap immediately on `InputTrigger::WheelClick`.

### Fixed
- Fixed stacked dirt blocks beneath a placed `FieldCamera` losing their horizontal top quads by gating `flank_only` in `OverhangMolds::emit_molded_top` (`crates/world/src/relief/overhang_molds.rs`) on `ElevatedShape::full_cube_envelope`.
- Fixed middle-clicking (`InputTrigger::WheelClick`) on a placed camera rotating the camera via `ControlAction::MoldForm` instead of starting the 6-second self-timer countdown (`PalmEarthworks::try_adjust_rig` and `PalmEarthworks::handle_trigger` in `crates/client/src/earthworks/mod.rs`).

## [0.51.0] - 2026-11-07

### Added
- Added 6-way camera rotation (`SightMode::AngledSight` and `SightMode::LeftAngledSight` alongside `ProfileSight` and `LeftProfileSight` in `crates/client/src/attire/sight.rs`, `BlockMold::next_camera_turn` in `crates/world/src/block/mold.rs`, and `RelicFigure::emit_in_palm` in `crates/client/src/attire/relic/mesh.rs`) so the player can take angled (`_angled.png`) as well as side (`_side.png`), front (`_front.png`), and landscape (`_landscape.png`) photos.
- Added block-mountable field camera (`BlockMedium::FieldCamera` in `crates/world/src/block/timber_grain.rs`, `CabinSeatMesh::emit_camera` in `crates/world/src/block/cabin_seat.rs`, and `HeldRelic::FieldCamera` in `crates/client/src/attire/relic/mod.rs`) allowing the player to place the camera onto a block and rotate its direction.
- Added mouse-wheel-click shutter trigger (`InputTrigger::WheelClick`) with an animated 6-second center-screen countdown (`6` down to `1`) where each digit shrinks from large to small before firing the shutter (`CameraExposure` in `crates/client/src/photo_plate.rs` and `AvatarGear::dispatch_trigger` in `crates/client/src/avatar/bearing_gear.rs`).

### Changed
- Shortened the `CabinSeat` block front by half (`FRONT_RECESS = 0.25` in `CabinSeatMesh::seat_bounds`, `crates/world/src/block/cabin_seat.rs`) so the seat occupies a half block and the seated player's legs hang freely in front of the cushion without clipping into the seat.
- Consolidated camera trigger and inventory delegation inside `AvatarGear::dispatch_trigger` (`crates/client/src/avatar/bearing_gear.rs`) and expanded the `AGENTS.md` Domain & Decorator Map for faster navigation.

## [0.50.0] - 2026-11-07

### Added
- Added rotatable hand-held field camera item (`HeldRelic::FieldCamera` and `RelicFigure::emit_camera` in `crates/client/src/attire/relic/`) that captures PNG screenshots to `screenshots/` (`PhotoPlate` in `crates/client/src/photo_plate.rs`) of the landscape in front (`_landscape.png`), the player from the side (`_side.png`), or the player from the front (`_front.png`) depending on camera rotation (`SightMode::from_camera_turn` in `crates/client/src/attire/sight.rs`), including when seated on a `CabinSeat`.
- Added 2D-rotated instant Polaroid print overlay (`PolaroidPrint`, `CameraExposure`, and `SquareScreenTarget` in `crates/client/src/photo_plate.rs`), dynamic camera viewpoint elevation tracking the held camera height (`BodyPose::held_camera_elevation` and `SightMode::view_matrix`), and broadband mechanical shutter acoustics (`ShutterClick` in `crates/client/src/cardiac.rs`).
- Added server-configurable starting inventory provisioning (`StartingSatchel` decorator chain in `crates/client/src/server_satchel.rs` and `server.toml`) supporting `--inventory`, `LOW_CUBE_START_ITEMS`, and `server.toml`.
- Added left/right mouse button item selection and mouse-wheel navigation inside the open item satchel (`PalmEarthworks::act_with_hand` and `PalmEarthworks::handle_trigger` in `crates/client/src/earthworks/mod.rs`).

### Changed
- Decoupled seated posture (`BodyPose::seated_factor` in `VehiclePilot::Perch`) from steering-wheel hand grip (`BodyPose::driving_factor` in `VehiclePilot::Driving`) so sitting on a `CabinSeat` keeps the player's hands free until clicking the `SteeringWheel`, and updated `DrivenCar::dismount_position` (`crates/client/src/drive.rs`) so dismounting places the player in front of the seat rather than on top of it.

## [0.49.0] - 2026-11-06

### Changed
- Renamed `CarEngine` to `SteeringWheel` across `BlockMedium`, `HeldRelic`, `BeltSatchel`, `SatchelTray`, and `VehicleAssembly`, and replaced the engine console mesh with an angled 3D steering column, beveled directional pedestal, 8-segment steering wheel rim with 12-o'clock red marker, 3 chrome spokes, and glowing brass horn hub (`VehicleBlockMesh::emit_steering_wheel` in `crates/world/src/block/vehicle_parts.rs`).
- Redesigned `CabinSeat` (`CabinSeatMesh` in `crates/world/src/block/cabin_seat.rs`) as a richly upholstered flat-square-top seat block restricted to `MoldArchetype::FullCube` (`0.5m`) and `MoldArchetype::HalfSlab` (`0.25m`) via `MoldArchetype::flat_square_top` and `BlockMold` (`crates/world/src/block/mold.rs`), featuring a dark walnut plinth, gold-brass welt trim, padded side bolsters, four 2-tier beveled leather cushion pillows, five glowing brass tufting buttons, and a front thigh-bolster roll with directional brass crest so players can custom-build their own seat and cockpit around the block while keeping it immediately recognizable in the world cube.

### Added
- Added in-game 3D geometry variant sheet `seat_and_steering_variants.png` showcasing `SteeringWheel` (neutral and turned), upholstered `CabinSeat` (`FullCube` and `HalfSlab`), player-designed cockpit assembly, and world-cube terrain recognition.

## [0.48.0] - 2026-11-06

### Added
- Added four selectable 3D seat profiles (`SeatProfile::Bucket`, `ParkBench`, `WorkshopStool`, and `RegalThrone` via `CabinSeatMesh` in `crates/world/src/block/cabin_seat.rs`) usable both on vehicles and anywhere on the planetary world cube.
- Added two-stage vehicle boarding (`VehiclePilot::Perch` and `VehiclePilot::Driving` in `crates/client/src/drive.rs` and `VehicleAssembly::board_from_blocks` in `crates/world/src/relief/vehicle_assembly.rs`) where clicking a `CabinSeat` seats the player while leaving a hoisted car on the crane, and clicking the `CarEngine` steering wheel while seated lowers the crane and enters driving mode.
- Added multi-angle driver proportion turnaround sheet `fahrer_im_auto.png`.

### Fixed
- Fixed mined `CarWheel`, `CabinSeat`, and `CarEngine` blocks vanishing at dig stage 1 and reappearing on mouse release by routing `rig_mountable()` shapes through `LoosenedPartTarget` (`crates/world/src/block/elevated_shape.rs`) so all sculpted facets contract and darken progressively during stages `1..=3` instead of being discarded by `CrateredMeshTarget`'s `min_span < 0.22` soil-clod filter.
- Fixed `PalmEarthworks::act_with_hand` (`crates/client/src/earthworks/mod.rs`) re-arming `w_place` (`pending_place`) while a mouse button remains held during or immediately after harvesting a block, preventing `release_hand` from re-placing a harvested wheel on mouse release.

## [0.47.0] - 2026-11-06

### Added
- Added selectable wheel profiles (`WheelProfile::Compact`, `Touring`, `Offroad`, and `Monster` in `crates/world/src/block/vehicle_parts.rs`) via form switching (`MoldArchetype`), visibly rotating 8-sided polygonal wheels (`emit_driven_part`), and wheel-diameter chassis lift (`VehicleAssembly::wheel_ground_lift`).
- Added human-like seated head look bounds (`anchor_vehicle_heading` and `steer_yaw` in `crates/client/src/orientation.rs` and `crates/client/src/avatar/body_sight.rs`) where mouse look rotates only the driver's head while the torso and legs remain anchored to the car seat.
- Added steering-wheel hand kinematics (`BodyPose::with_seated_steer` and `ArmKinematics` in `crates/client/src/attire/pose/`) and reverse driving after full braking when holding `S` (`DriveKinematics` in `crates/client/src/drive.rs`).
- Added cabin seat backrest lateral placement resolution (`seat_backrest_cell` in `crates/world/src/relief/overhang_molds.rs` and `ContactFace::classify` in `crates/world/src/relief/sight_ray/contact.rs`) so blocks aimed at a seat backrest attach laterally behind the seat instead of stacking on top of the seat.

### Fixed
- Fixed mining of placed `CarWheel` blocks across all wheel profiles by decoupling vehicle voxel raycast bounds (`MediumShape::elevation_at` at `GridCell::SPAN`) from visual wheel radii and allowing `SurfaceSightRay::trace_contact` to hit occupied vehicle blocks in front of the avatar's standing cell.

### Changed
- Optimized workspace incremental build profiles in `Cargo.toml` (`debug = false`, `incremental = true`, dependency-scoped `opt-level = 1`) and expanded the `AGENTS.md` Domain & Decorator Map for direct vehicle and crane navigation.

## [0.46.0] - 2026-11-05

### Added
- Added 4-way rotatable cabin seat (`BlockMedium::CabinSeat` / `HeldRelic::CabinSeat`) and car wheel (`BlockMedium::CarWheel` / `HeldRelic::CarWheel`) blocks (`VehicleBlockMesh` in `crates/world/src/block/vehicle_parts.rs`) with artisan tome recipes and startup satchel stock.
- Added crane lowering and interactive car driving (`VehicleAssembly` in `crates/world/src/relief/vehicle_assembly.rs`, `DrivenCar` and `VehiclePilot` in `crates/client/src/drive.rs`) allowing the player to lower a hoisted car onto the ground by clicking the crane mast and board, accelerate (`W`), steer (`A`/`D`), and brake (`S`/`Space`) by clicking the cabin seat.
- Added seated driving posture and steering kinematics (`BodyPose::with_seated` in `crates/client/src/attire/pose/mod.rs` and `ArmKinematics` in `crates/client/src/attire/pose/arms.rs`) and integrated `StudioAnimation::SeatedDrive` with an interactive animation toggle button into the Character Studio (`crates/client/src/menu/stage.rs`, `crates/client/src/menu/studio/mod.rs`, and `crates/client/src/menu/studio/layout.rs`).

### Changed
- Redesigned `BlockMedium::CarEngine` (`VehicleBlockMesh::emit_car_steering`) as a 4-way rotatable steering wheel and directional front console block that defines the assembled vehicle's forward driving axis (`WedgeHeading::forward_vector`), and removed the steering wheel from `CabinSeat`.
- Evaluated `CrustVault::corners_at` directly from corner drops without boxing `InvertedShape` and deferred `NaturalStrata` grid memoization to mesh generation so `PlanetaryAvatar::step_motion` maintains zero runtime heap allocations.

## [0.45.0] - 2026-11-05

### Added
- Added polyhedral non-block cantilever crane (`CantileverRig`, `RigRegistry`, and `RigGeometry` in `crates/world/src/relief/cantilever_rig/`) with continuous 45-degree diagonal knee brace, auto-retracting telescopic gripper, vertical hoisting, 90-degree vehicle cluster rotation, and artisan tome recipe (`HeldRelic::CantileverCrane`).
- Added three vehicle engine blocks (`CarEngine`, `AircraftEngine`, and `RocketEngine` in `BlockMedium` and `HeldRelic`) that snap into the deployed crane's lateral clamping jaw and dismantle together with the crane when packed up.
- Added unified 3D block model features: gravity-settling `BlockMedium::Sand`, interior horizontal face culling (`FlankMeshTarget` in `crates/world/src/block/elevated_shape.rs`), and concept sheet `hebebuehne_varianten.png`.

### Changed
- Unified subterranean crust floor with the indestructible lethal Magma/Core block floor (`MagmaCore` / `VaultGeometry`), removing the hollow subterranean cavity and weightlessness while preserving multi-story surface building confinement (`MoldedColumn`).
- Seeded player startup gear (`SessionLaunch::assemble` and `BeltSatchel::with_test_engines`) with the cantilever crane in the right hand and all three vehicle engines in the belt satchel for immediate testing.

## [0.44.5] - 2026-11-05

### Added
- Added `VerticalColumn` decorator chain (`NaturalColumn`, `ShaftColumn`, `MoldedColumn` in `crates/world/src/relief/column_clearance/decorators.rs`) and `AerialTrajectory` decorator chain (`ParabolicTrajectory`, `CliffReboundTrajectory`, `WeightlessTrajectory` in `crates/client/src/phase/aerial.rs`).
- Added dedicated decorator objects `VaultGeometry` (`crates/world/src/relief/crust_vault/mesh.rs`), `CrustEnvelope` (`crates/client/src/envelope/crust.rs`), `ArmKinematics` (`crates/client/src/attire/pose/arms.rs`), `RelicFigure` (`crates/client/src/attire/relic/mesh.rs`), and `StudioLayout` (`crates/client/src/menu/studio/layout.rs`).

### Changed
- Replaced split inherent `impl` blocks across files with dedicated decorator objects and extended `test_workspace_architecture_guard_enforces_line_and_field_limits` (`crates/client/src/earthworks_tests.rs`) to forbid cross-file inherent `impl` blocks.
- Short-circuited `ShaftExcavation::in_upward_shaft` and `ColumnClearance::weightless_at` before vault floor evaluation to preserve zero heap allocations during `PlanetaryAvatar::step_motion`.

## [0.44.4] - 2026-11-05

### Added
- Added `ColumnClearance` (`crates/world/src/relief/column_clearance.rs`) and `TurfScars` (`crates/world/src/relief/turf_scars.rs`) to unify 3D vertical column support, subterranean ceiling confinement, weightlessness, ray-hit resolution, and surface turf regrowth.
- Added automated Elegant Objects architecture guard (`test_workspace_architecture_guard_enforces_line_and_field_limits` in `crates/client/src/earthworks_tests.rs`) enforcing the 300-line file limit and 4-field struct limit across all workspace crates.

### Changed
- Modularized terrain relief, avatar kinematics, attire, and session subsystems into focused sub-modules (`relief/sight_ray/`, `relief/crust_vault/`, `relief/face/`, `avatar/`, `envelope/`, `earthworks/`, `attire/relic/`, `attire/rhythm/`, `attire/pose/`, `posture/`, `session/`, and `menu/studio/`).

### Fixed
- Fixed subterranean Dirt ceiling contact during `Space` ascent from the magma core (`ColumnClearance::confine`, `OverhangMolds::confine_niche_elevation`, `ShaftExcavation::excavate_layer`, `AirborneFlight::advance`, `FlightContext::constrain_surface`) so head contact against unbreached upward shaft ceilings or placed niche roofs clamps vertical motion beneath the block without ejecting the avatar to the surface or stripping surface grass.

## [0.44.3] - 2026-11-04

### Changed
- Unified camera viewpoint and sight-ray brow origin in `CameraHorizon::view_matrix_at` (`crates/client/src/horizon.rs`) by delegating directly to `SurfaceSightRay::brow_origin`.
- Updated `RayProbe::step_hit_top` and `ContactFace::classify` (`crates/world/src/relief/sight_ray.rs`) to evaluate full 3D cell-entry coordinates `(entry_u, entry_v, entry_elev)` and attach lateral wall placements at `block_top - CELL_SPAN` instead of the 2D-heightmap column top.
- Updated `DigStageFocus::layer_stage` (`crates/world/src/relief/overhang_molds.rs`) and `ShaftExcavation::confine` (`crates/world/src/relief/shaft_excavation.rs`) to evaluate exact 3D layer indices and overhang niche ceilings without 2D-heightmap top-layer fallbacks.

### Removed
- Removed legacy 2D-heightmap methods across `ReliefElevation`, `TerracedRelief`, `OverhangMolds`, `CrustVault`, `SurfaceSightRay`, `PlanetaryWorld`, and `Face` (`mark_dig_stage`, `excavate_cell`, `stack_cell`, `top_layer_at`, `target_cell`, `excavated_steps`, `place_surface_block`, `place_block`).

## [0.44.2] - 2026-11-04

### Fixed
- Eliminated downward crosshair parallax against close block walls in `SurfaceSightRay::trace_contact` and `RayProbe` (`crates/world/src/relief/sight_ray.rs`) by removing the `0.28m` backward ray-origin retreat and interpolating the exact vertical cell-boundary entry elevation (`RayProbe::step_hit_top`), ensuring the head-height block is targeted until the crosshair crosses below its lower seam.

## [0.44.1] - 2026-11-04

### Fixed
- Restored live palm-molded block shape preview in `BeltSatchel::emit_in_palm` (`crates/client/src/attire/pouch.rs`) while resetting the palm mold to `BlockMold::cube()` whenever a newly excavated block type is equipped into an empty hand or replaces a different block type.

## [0.44.0] - 2026-11-04

### Added
- Added `HeldRelic::CrustBlock` (`crates/client/src/attire/relic.rs`, `SatchelTray` in `crates/client/src/attire/tray.rs`) and polymorphic full-cube crust rock emission (`BlockMedium::emit_crust_rock_cube`, `MediumShape::emit_terraced_shape` in `crates/world/src/block/timber_grain.rs`) so excavated planetary crust layers equip, stow, and render as distinct crust blocks.
- Added atomic "Tell, Don't Ask" excavation and loosening messages returning the affected `Option<BlockMedium>` (`PlanetaryWorld::harvest_surface`, `PlanetaryWorld::loosen_surface`, `Face::harvest`, `Face::loosen`, `ReliefElevation::harvest_layer`, `ReliefElevation::mark_dig_layer`).

### Changed
- Updated `BeltSatchel::collect_excavated_block` and `BeltSatchel::emit_in_palm` (`crates/client/src/attire/pouch.rs`) so excavating a different block medium with a tool in one hand and a placeable block in the other hand stows the previously held block into the satchel, replaces it in-hand with the newly harvested block reset to `BlockMold::cube()`, and always renders palm-held blocks in cuboid form.
- Delegated `OverhangMolds::emit_molded_top` (`crates/world/src/relief/overhang_molds.rs`) polymorphically through `ElevatedShape::emit_terraced` and `MediumShape` instead of inspecting `BlockMedium::CrustRock`.

### Removed
- Removed "Ask, Then Tell" medium query methods (`PlanetaryWorld::surface_medium`, `Face::surface_medium`, `ReliefElevation::layer_medium_at`, `TerracedRelief::layer_medium_at`, `CrustVault::emit_crust_block`).

## [0.43.1] - 2026-11-04

### Changed
- Unified downward, lateral, and upward excavation layer addressing (`ShaftExcavation::crust_hit_top_at`, `ShaftExcavation::diggable_at`, `ShaftExcavation::excavate_layer`, `ShaftExcavation::deepened_steps`, `ContactFace::classify`) so every `0.5m` column block layer `step` is targeted, cracked (`stage = 1..=3`), and excavated via its true midpoint `step * 0.5 + 0.25` regardless of direction.
- Preserved full-width `0.035m` block mortar seams and subterranean glow during active digging (`Quad::emit_crater`), added 3D digging craters to upward shaft ceilings (`ReliefStrata::emit_upward_shaft`), sealed dome-to-shaft ceiling steps (`CrustVault::emit_skirt`), and maintained weightlessness throughout upward shafts (`TerracedRelief::weightless_at`, `ShaftExcavation::in_upward_shaft`).

### Removed
- Removed legacy layerless digging stage methods (`ReliefElevation::dig_stage_at`, `TerracedRelief::dig_stage_at`, `OverhangMolds::dig_stage_at`, `DigStageFocus::ground_stage`).

## [0.43.0] - 2026-11-04

### Added
- Introduced `BlockMedium::CrustRock` and `BlockMedium::debris_tones` (`crates/world/src/block/timber_grain.rs`, `HeldRelic::from_medium`, `DebrisSplash` in `PalmEarthworks`) so excavating planetary crust layers emits dark rock debris and preserves `TurfEarth` identity on player-placed dirt blocks inside crust cavities.
- Added `NaturalCrown` (`crates/world/src/relief/corner.rs`) unifying 3x3 neighborhood slope, ridge, and valley classification across `ZonedRelief::surface_height_at`, `NaturalStrata::crown_shape_at`, and `ReliefFacet::emit_with_vault`.
- Added `Arboreal::settle_onto` (`StandingTree`, `SolidArboreal`, `ClearedPlot`, `FloorLitter`, `ForestedFace::settle_flora`) so trees, fallen boughs, and flint nodules settle onto the newly exposed block when the ground beneath them is excavated.

### Changed
- Replaced whole-row mesh caching in `FacetedReliefFace` with per-cell 3x3 neighborhood caching (`ReliefCellCache`, `FacetedReliefFace::refresh_neighborhood`), rebuilding at most 9 cells per block edit instead of 768 cells across 3 rows.
- Extracted `RayProbe` in `SurfaceSightRay` (`crates/world/src/relief/sight_ray.rs`), added cross-seam target resolution in `CubePlanet::aimed_indices`, and accelerated shaft wall probing in `BodyEnvelope::wall_distance` and `BodyEnvelope::in_upward_shaft`.

### Fixed
- Eliminated residual dirt layers, soil clods, and brown digging craters on top of the 4-layer planetary crust (`CrustVault::crust_top_step_at`, `CrustVault::crust_layer_at`, `CrustVault::crust_surface_at`, `ReliefFacet::emit_with_vault`, `OverhangMolds::retain_overhang`, `OverhangMolds::emit_molded_top`).
- Fixed double-counted `half_size` in `SolidArboreal::constrain_surface` and datum-relative canopy height evaluation in `ForestedFace::canopy_drag`.

### Removed
- Removed 2D-heightmap legacy parameters and unused aliases (`ElevatedShape::ceiling_above`, `ReliefElevation::stack_molded_cell` `_full_flat` parameter, `OverhangMolds::hit_top_at` `ground_h` parameter, `TerracedRelief::pristine`, `FoldedFace::on_cube`, `CubeFace`).

## [0.42.7] - 2026-11-03

### Fixed
- Sealed triangular see-through gaps in the subterranean crust vault ceiling (`CrustVault::corners_at`, `CrustVault::emit_ceiling`) by splitting crossed neighbor edge steps at their midpoint into inward-facing triangles, correcting East/West step-wall winding, and clamping outer pyramid-seam corners directly to the spherical shell surface.

## [0.42.6] - 2026-11-03

### Fixed
- Restored gravitational descent back to the hollow-world Earth's core when digging upward above the spherical 4-layer crust by evaluating weightlessness against the spherical crust boundary (`CrustVault::encloses` in `TerracedRelief::weightless_at`) and re-engaging gravity immediately above the crust shell (`FlightContext::gravitational_acceleration`, `PlanetaryAvatar::step_motion`, `SurfaceFlight::advance`).

## [0.42.5] - 2026-11-03

### Fixed
- Restored 3D excavation craters on all sides and bottoms of blocks and terrain walls by suppressing occluding micro-clod facets during active digging (`Quad::emit_crater`), correcting inward pyramid face normals (`PyramidPeak::emit_shape`), and evaluating per-layer digging stages across terrain walls and upward shafts (`ReliefElevation::layer_dig_stage_at`, `OverhangMolds::layer_dig_stage_at`, `ReliefWall::emit_side`, `ReliefStrata::emit_upward_shaft`).

## [0.42.4] - 2026-11-03

### Fixed
- Prevented blocks and sloped terrain facets from expanding outward during or after excavation (`Quad::emit_crater`, `ShaftExcavation::crust_hit_top_at`, `NaturalStrata::crown_shape_at`, `OverhangMolds::retain_overhang`, `ReliefFacet::emit_dig_crater`, `ReliefWall::emit_walls`).

## [0.42.3] - 2026-11-03

### Changed
- Eliminated all remaining procedural patchwork ("Flickwerk") across `world` and `client` in strict adherence to Elegant Objects principles:
  - Replaced raw raycast contact flags (`is_side`, `is_bottom`, `is_ceiling`) with polymorphic `ContactFace` (`Top`, `Underside`, `Lateral`, `CrustCeiling`) in `SurfaceSightRay`.
  - Encapsulated shaft excavation, overhang preservation, and grass regrowth inside `ShaftExcavation` and `OverhangMolds` (`DigStageFocus`), and unified shaft-rim physics (`BodyEnvelope::in_deep_shaft`, `BodyEnvelope::catch_shaft_rim`, `BodyEnvelope::chest_reach`).
  - Decomposed `AvatarPosture` (`LeapSpring`, `VitalStrain`), `FlightContext` (`FlightStep`, `FlightBody`, `FlightDynamics`, `FlightTerrain`), and `MiniatureTarget` (`MiniatureBasis`, `MiniatureCoat`) to strictly obey the 4-field limit, and hardened `test_workspace_architecture_guard_enforces_line_and_field_limits` to count colons across every struct field.
  - Unified CLI flag and TOML configuration parsing via `CommandFlags` (`crates/client/src/command_flags.rs`) and `TomlDocument` (`crates/client/src/toml_document.rs`), eliminating duplicated parsers across `argument_*`, `file_*`, `FileBindings`, and `FileAttire`.
  - Replaced ad-hoc RGB/color-equality heuristics and setters with explicit domain contracts (`ReliefPalette::inspect_subterranean`, `CraftingEntry::batch_yield`, `SatchelTray::with_selected`, `HeldRelic::emit_in_satchel_slot`, `VoxelShape::emit_terraced`, `TimberYield::OakTimber`, `ClearedPlot::vacant`, `SolidArboreal::retain_if_standing`, `SessionDisplay::step_and_render`).

### Removed
- Removed all unused first-generation prototype modules and dead scaffolding (`chunk/*`, `landscape/*`, `block/material/*`, `block/form.rs`, `trait Block`, `face.rs`, `cluster.rs`, `elevated_face.rs`, `tinted_face.rs`, `mountain.rs`, `centripetal_world.rs`, `gallery.rs`, `relief/cavity.rs`, `examples/export_blocks.rs`) along with all `#[allow(dead_code)]` suppressions.

## [0.42.2] - 2026-11-02

### Fixed
- Prevented avatar head and camera clipping into overhanging ceiling blocks when jumping inside 3-block-high subterranean tunnels (`ElevatedShape::constrain_support`, `OverhangMolds::constrain_support`, `OverhangMolds::confine_niche_elevation`, `ShaftExcavation::confine`, `BodyEnvelope::constrain_with_height`, `BodyEnvelope::overhead_obstructed`, `PlanetaryAvatar::step_motion`).

## [0.42.1] - 2026-11-02

### Fixed
- Prevented the arm from slapping inward across the screen when picking up or cradling items (`MartialStyle::external_drive`, `MartialStyle::external_wrist_orient`, `MartialStyle::first_person_swing`, `MartialStyle::first_person_wrist_orient`, `PalmEarthworks::act_with_hand`) by giving `MartialStyle::PalmCradle` dedicated neutral kinematics instead of falling back to the diagonal `LumberjackCleave` swing and omitting the cleave strike trigger when foraging surface items.

### Changed
- Accelerated incremental compilation and test execution (`Cargo.toml`, `AGENTS.md`) via `debug = "line-tables-only"`, `opt-level = 1` for `world` in `dev`/`test` profiles, and targeted module test verification rules.

## [0.42.0] - 2026-10-28

### Added
- Sculpted 3D fractured deep-rock crags and glowing quartz/amber mineral veins (`CrustVault::emit_crag_relief`, `CrustVault::emit_crust_floor`, `CrustVault::emit_shaft_ceiling`, `CrustVault::emit_crust_flank`, `CrustVault::emit_crust_block`) across all floors, ceilings, and side flanks of the 4-layer planetary crust.

### Fixed
- Replaced soil clods and dirt wall coloring on lateral walls of the 4-layer planetary crust with crust rock flanks (`ReliefWall::emit_side`, `ReliefWall::emit_walls`, `OverhangMolds::emit_molded_top`, `ReliefFacet::emit_facet`, `TerracedRelief`).
- Grounded `Full-Cube` staircase jump-climbing when holding Spacebar (`AirborneFlight::advance`, `AerialTrial::passable`, `BodyEnvelope::unobstructed_aerial`) by landing on each block top and pausing horizontal ledge overshoot until the feet reach step height instead of flying continuously over multiple steps.

## [0.41.0] - 2026-10-28

### Added
- Acoustic waveform interface and clinical pulse-monitor decorator (`AcousticWave`, `CardiacPulse`, `MonitoredPulse` in `crates/client/src/cardiac.rs`) overlaying a `1046.5 Hz` pulse-monitor beep onto slowing heartbeats during the death animation (`AvatarPosture::advance_perish`, `AvatarPosture::perish_cycles`, `PlanetaryAvatar::step_perish`).
- Bidirectional zero-gravity vertical movement (`LeapIntent::Descend`, `LocomotionOrder::calm_beneath_crust`, `GravitationalFlight::descend`, `SurfaceFlight::advance`) and distance-weighted core strain (`AvatarPosture::advance_core_hover`, `PlanetaryAvatar::step_motion`) accelerating FOV constriction and cardiac failure closer to the magma core.
- Multi-layer stacked Earth's crust block rendering in upward shafts (`CrustVault::emit_shaft_ceiling`, `CrustVault::emit_crust_flank`, `CrustVault::emit_crust_floor`, `ReliefStrata::emit_upward_shaft`, `ReliefFacet::emit_facet`) displaying 4 distinct beveled crust block layers before transitioning to clodded soil.

### Fixed
- Preserved gravity and floor support inside lateral shaft niches excavated from upward shafts (`OverhangMolds::solid_wall_at`, `OverhangMolds::confine_niche_elevation`, `OverhangMolds::constrain_support`, `ShaftExcavation::confine`, `TerracedRelief::excavate_layer`, `BodyEnvelope::confine_beneath_crust`, `BodyEnvelope::unobstructed_aerial`, `AerialTrial::passable`, `AirborneFlight::advance`) so floating sideways into a niche lands on the niche floor instead of teleporting back to the core, while preventing camera wall clipping (`0.21m` lateral wall clearance) and softened the central blackout aperture feather (`AvatarPosture::emit_reticle`).

## [0.40.3] - 2026-10-28

### Fixed
- Eliminated frame stuttering when chopping and felling trees with an axe (`ForestedFace`, `CubePlanet`, `SessionLaunch`, `GameSession`) by caching quad geometry per individual tree specimen (`Vec<Vec<Quad>>`) and isolating terrain and flora GPU mesh slices (`0..face_count` vs `face_count..face_count * 2`) so tree strikes and shudder animations never rebuild or re-upload the terrain mesh.
- Preserved held tools in both hands when excavating a block with no free palm (`BeltSatchel::collect_excavated_block`), stowing the excavated block directly into the belt satchel instead of replacing the held spade.

## [0.40.2] - 2026-10-28

### Changed
- Enforced strict Elegant Objects / Pure OOP architecture across `crates/world`, `crates/engine`, and `crates/client` ($\le 4$ encapsulated fields per struct, $\le 300$ lines per file, polymorphic dispatch, and zero raw bitmask state), guarded automatically by `test_workspace_architecture_guard_enforces_line_and_field_limits`.
- Decomposed `TerracedRelief`, `PlanetaryAvatar`, `BodyPose`, and `PalmEarthworks` into focused domain collaborators (`StrataShell`, `ShaftExcavation`, `OverhangMolds`, `NaturalStrata`, `AvatarBody`, `AvatarSight`, `AvatarBearing`, `AvatarGear`, `StrideRhythm`, `MartialStyle`, and `DigGrip`) and encapsulated coordinate/grid arithmetic inside `SurfaceFrame` and `GridCell`.

### Fixed
- Preserved turf clod and river-pebble structure on the top, sides, and overhanging underside of natural dirt blocks (`EarthClods::emit_sole`, `OverhangMolds::preserve_above`, `CuboidShape::emit_shape`) when excavating laterally into a soil wall.
- Enabled targeting and excavating all four block layers of a vertical dirt wall from head height down to foot height (`SurfaceSightRay::brow_origin`, `SurfaceSightRay::target_excavation`, `SurfaceSightRay::target_placement`) without shifting the ray origin when looking down.

## [0.40.1] - 2026-10-27

### Fixed
- Preserved all overlying blocks when mining a single side block from inside a shaft (`TerracedRelief::excavate_layer`, `TerracedRelief::emit_molded_top`, `ElevatedShape::floating_above`, `ReliefFacet::emit_facet`) by converting the unmined upper column layers `(next_elev + 1)..elev` into `ElevatedShape` blocks in `TerracedRelief` instead of collapsing the entire column down to the shaft floor.

## [0.40.0] - 2026-10-27

### Added
- Circular alpha-gradient tunnel-vision blackout and surface respawn (`AvatarPosture::emit_reticle`, `AvatarPosture::advance_perish`, `AvatarPosture::blackout_complete`, `PlanetaryAvatar::step_perish`, `VoxelShaderSource::embedded`) with per-vertex alpha blending (`GL_SRC_ALPHA`, `GL_ONE_MINUS_SRC_ALPHA`), replacing the rectangular `"YOU DIED"` banner box with a smoothly closing dark-red-to-black circular aperture that awakens the player at the surface spawn once vision is completely black.
- Lateral shaft-widening excavation in both deep downward shafts and upward core-to-surface shafts (`TerracedRelief::hit_top_at`, `TerracedRelief::adjacent_upward_at`, `TerracedRelief::mark_dig_layer`, `TerracedRelief::excavate_layer`, `SurfaceSightRay::trace_hit`, `PalmEarthworks::act_with_hand`, `PalmEarthworks::continue_digging`) allowing the player to dig sideways from inside a 2×2 downward shaft or an upward shaft.

### Changed
- Raised the inner planetary crust vault 12 blocks (`6.0 m`) higher and further away from the magma core (`CrustVault::beneath`, `CrustVault::core` at radius `54.0 m` vs core radius `40.0 m` on the baseline 128-block moonlet, expanding the hollow world clearance to 28 blocks / `14.0 m`).
- Extended the core-proximity survival time to 2 minutes (`120 s`) in `AvatarPosture::advance_hover` and arrested the player safely in weightless hover when excavating the final crust block above the hollow world (`FlightContext::gravitational_acceleration`, `SurfaceStride::resolve_ground`, `SurfaceFlight::advance`) instead of plummeting into the magma core.
- Suppressed sprinting / fast floating while weightless beneath the planetary crust (`LocomotionOrder::calm_beneath_crust`, `PlanetaryAvatar::step_motion`).

### Fixed
- Sealed see-through triangle gaps in the hollow-world crust ceiling (`CornerHeading::valley_elevation`, `GentleValley::emit_shape`, `ValleyCorner::emit_shape`, `DiagonalSlope::emit_shape`, `CrustVault::emit_ceiling`, `CrustVault::emit_skirt`) by aligning `SouthEast` and `SouthWest` valley corner elevations and diagonal splits with `InvertedShape::ceiling_corners`, splitting seam-straddling quads along their radial diagonal, and extending shaft skirts down to the beveled ceiling corners.
- Prevented false shoulder-wedging yaw locks inside 2×2 shafts and upward shafts (`BodyEnvelope::wedged_in_shaft`, `FlightContext::weightless_ascent`) by evaluating full-body pair support (`BodyEnvelope::constrain_with_height`) against shoulder-height (`>= 1.25 m`) walls.

## [0.39.0] - 2026-10-24

### Added
- Core-proximity survival timer, progressive FOV constriction, dark-red tunnel-vision vignette, and accelerating heartbeat pulse (`CardiacPulse`, `AvatarPosture::advance_hover`, `AvatarPosture::cardiac_constriction`, `AvatarPosture::cardiac_fov`, `AvatarPosture::emit_reticle`) when lingering in the hollow world near the magma core, recovering once the player retreats into or above the planetary crust (`TerracedRelief::in_upward_shaft`, `TerracedRelief::excavate_layer`).
- Character-proportioned 3D body dimensions (`YouthPhysique::stature_height`, `YouthPhysique::upper_body_span`, `YouthPhysique::body_depth`, `YouthPhysique::shaft_yaw_play`, `BodyEnvelope::for_physique`, `BodyEnvelope::with_crouch_and_facing`) and upper-body yaw clamping (`ShoulderArc`, `ViewOrientation::constrain_shoulders`) governing doorway clearance, crouch retention under low lintels (`BodyEnvelope::overhead_obstructed`, `ElevatedShape::constrain_support`), and shaft turning limits (`BodyEnvelope::wedged_in_shaft`).

### Changed
- Evaluated excavated pit support across adjacent 2×1 cell pairs (`TerracedRelief::pair_elevation`, `TerracedRelief::body_elevation_at`) and measured shaft wall spans against the character's upper-body width (`BodyEnvelope::axis_wedged`, `BodyEnvelope::wall_distance`), preventing the player from falling into a 1×1 hole while allowing falling into 2×1 and 2×2 holes, restricting 360° rotation in a 2×1 shaft, and permitting full 360° rotation in a 2×2 shaft when the upper body is narrower than 2 blocks.

### Fixed
- Aligned downward digging rays with the exact first-person camera eye origin and look direction of the crosshair (`PlanetaryAvatar::hand_ray`, `SurfaceSightRay::trace_hit`) and forbade excavating the ground block directly supporting the player's feet.

## [0.38.0] - 2026-10-24

### Added
- Configurable server world-cube scale factor (`PlanetaryScale`, `MoonletScale`, `ScaledCube`, `FileScale`, `EnvironmentScale`, `ArgumentScale`, `ServerScale` in `crates/client/src/server_scale.rs`) supporting `[world] size` in `server.toml`, `--size` / `--scale`, and `LOW_CUBE_SIZE` (`size >= 1`, baseline factor `1 = 128` blocks) with fail-fast validation and documentation in `docs/SETTINGS.md`.
- Weightless horizontal hover posture and swimming limb animation (`AvatarPosture::advance_hover`, `BodyPose::with_hover`, `BodyPose::neck_frame`, `CrownDetails`, `Headgear`, `PreviewStage::step`) with torso-anchored neck articulation and a live `FLOATING` / `STANDING` preview toggle in the Character Studio menu.
- Lethal magma core death state and `"YOU DIED"` HUD banner (`AvatarPosture::perish`, `AvatarPosture::perished`, `AvatarPosture::emit_reticle`) arresting the player in place upon touching the magma core instead of teleporting back to the surface.

### Changed
- Rendered the planetary magma core as a glowing incandescent sphere (`MagmaCore`, `Quad::glowing`, `Quad::radiate`) tiled seamlessly across all six faces with molten orange-to-yellow swirls, drawn self-luminous by a new per-vertex glow attribute in the voxel shader; breached crust shafts now open straight into the hollow world instead of ending on a flat magma tile.
- Made magma contact, weightlessness, and hollow-world support follow the spherical core surface (`ReliefElevation::lethal_at`, `ReliefElevation::weightless_at`, `MagmaCore::engulfs`, `MagmaCore::crest_at`) rather than a flat per-face plane.
- Scaled the inner 4-layer (`2.0 m`) planetary block crust (`CrustVault`, `InvertedShape`) and central magma core (`MagmaCore`) to half of the world-cube radius (`CrustVault::beneath`, `CrustVault::core`, `CrustVault::circumference`), separated by a 12-block (`6.0 m`) weightless hollow space, with the hollow-world ceiling sculpted from inverted beveled block shapes (`CuboidShape`, `GentleWedge`, `GentleRidge`, `GentleValley`, `RampWedge`, `RidgeCorner`, `ValleyCorner`, `DiagonalSlope`) and earthy magma-lit rock veins (`CrustVault::emit_ceiling`, `CrustVault::emit_skirt`).
- Dressed excavated terrain soil (bare pit floors and dug walls) in the same clods, pebbles, and loam tones as the hand-held earth block (`EarthClods`, `ReliefWall`).

### Fixed
- Prevented jumping or repeated head collisions in the hollow world from lifting the camera through the crust or catapulting the player to the outer surface (`PlanetaryWorld::confine_beneath_crust`, `CrustVault::confine`, `SurfaceFrame::confine_radius`, `TerracedRelief::support_height_at`).
- Enabled upward ceiling excavation from inside the weightless hollow world to remove the targeted ceiling block and breach an exit shaft back to the outer surface (`SurfaceSightRay::trace_hit`, `TerracedRelief::hit_top_at`, `TerracedRelief::excavate_layer`, `PalmEarthworks::act_with_hand`, `SurfaceFlight::advance`).

## [0.37.0] - 2026-10-23

### Added
- Sculpted 3D clodded-loam and river-pebble geometry for `EARTH BLOCK` (`BlockMedium::TurfEarth`, `BlockMedium::emit_turf_earth_cube`, `MediumShape::emit_terraced_shape`, `BlockMold::emit_miniature`) rendering protruding soil clods and embedded stones identically in the avatar's hand, satchel slot, and placed world blocks.

### Fixed
- Preserved the material medium of placed blocks (`WOOD PLANKS`, `WOOD BLOCK`, `STONE BLOCK`, `EARTH BLOCK`) during excavation (`VoxelShape::block_medium`, `ElevatedShape::block_medium`, `TerracedRelief::layer_medium_at`, `PlanetaryWorld::surface_medium`, `HeldRelic::from_medium`, `BeltSatchel::collect_excavated_block`, `PalmEarthworks::act_with_hand`) so mining a placed wooden plank returns `WOOD PLANKS` into the hand instead of `EARTH BLOCK`.

## [0.36.0] - 2026-10-22

### Added
- Interactive medieval Crafting Book (`ArtisanTome`, `CraftingEntry`, `ControlAction::CraftingBook` bound to `KeyC`) displaying craftable tools, weapons, torches, and building blocks with live resource tallies across both hands and stowed satchel slots (`BeltSatchel::resource_tally`, `BeltSatchel::consume_and_equip`).
- Gatherable forest-floor resources (`FloorLitter`, `SurfaceFind::DeadwoodBough`, `SurfaceFind::FlintStone`, `HeldRelic::DeadwoodBough`, `HeldRelic::FlintStone`) spawning branched deadwood boughs with snapped heartwood ends and leaf buds exclusively within `1.0m` of standing trees, and multi-faceted conchoidal flint nodules with chalky cortex bases and sharp cleavage shards near rocky slopes (`ZonedForest::populate_face`).
- Tree-felling timber harvest (`CleaveOutcome`, `BeltSatchel::collect_felled_timber`, `HeldRelic::TimberBlock`) awarding 3 `WOOD BLOCK`s into the player's free hand and belt satchel upon felling a tree (`StandingTree::cleave_at`), accompanied by axe-cleave trunk shudder, progressive heartwood V-notches, flying woodchips, and falling leaves (`HewnTimberTarget`).
- Sculpted 3D wood and plank building blocks (`BlockMedium`, `MediumShape`, `HeldRelic::TimberBlock`, `HeldRelic::PlankBlock`) rendering identical geometry in the hand, satchel, and placed world blocks: `WOOD BLOCK` (`BlockMedium::RawTimber`) with vertical bark ridges and concentric annual rings on top, and craftable `WOOD PLANKS` (`BlockMedium::PlanedPlanks`, yielding 4 planks per wood block) with 4 alternating honey-oak floorboards separated by deep shadow grooves.

### Fixed
- Doorframe jump-catapulting physics defect (`BodyEnvelope::resolve_step`, `SurfaceSightRay::placement_cell`, `ElevatedShape::constrain_support`, `TerracedRelief::hit_top_at`, `FoldedFace::constrain`) by rejecting sub-`0.30m` horizontal step-ups as vertical walls when squeezing or jumping through 1-block-wide doorframes and enabling underside block attachment to overhead lintels.
- First-person palm orientation for held deadwood boughs and flint stones (`LimbFrame::palm_cradle`) so foraged items rest horizontally atop the upturned open palm instead of piercing through the hand.

## [0.35.0] - 2026-10-22

### Added
- Keybinding Settings screen in the Escape menu (`ControlStudio`, `ActionBindings`, `ControlAction`, `InputTrigger`, `TriggerNotation`, `FileBindings`) enforcing strictly one key or mouse-wheel trigger per action with conflict swapping, `RESET KEYS`, and persistent storage in `controls.toml`.
- Mouse wheel and middle-click input triggers (`InputTrigger::WheelClick`, `InputTrigger::WheelUp`, `InputTrigger::WheelDown`) bound by default to `MOLD SHAPE` (`WHEEL CLICK`), `MOLD TURN L` (`WHEEL UP`), and `MOLD TURN R` (`WHEEL DOWN`).
- Studio-lit satchel slot decorator (`LitSlotTarget`) and per-tool count storage (`BeltSatchel`) so multiple tools of the same type (such as dual axes) are preserved in separate satchel slots and rendered with bright, angle-independent facet lighting.

### Changed
- Framed the open satchel menu (`SightMode::arm_joints`, `BeltSatchel::emit_on_waist`, `HeldRelic::emit_in_satchel_slot`, `HeldRelic::emit_satchel_legend`) in front of outward-positioned held tools and weapons without screen-space overlap, locked player movement and camera look while the satchel is open, hid the gameplay crosshair during satchel inspection, allowed closing the satchel with `Escape`, and updated the satchel legend to English.

### Removed
- Showcase spawn figures (`SpawnTroupe`, `TroupeAvatar`) and ground items (`FieldAxe`) from the player spawn area (`LaunchPad::launch_session`).
- Camera axis inversion (`InvertibleLook`, `AxisPolarity`), `Mirror View` (`KeyM`), and direct hand-relic cycle keys (`KeyG`, `KeyH`).

## [0.34.0] - 2026-10-22

### Added
- Hold-to-dig excavation while holding a block in hand (`PalmEarthworks::act_with_hand`, `PalmEarthworks::continue_digging`, `PalmEarthworks::release_hand`) so a short click places the held block on release while holding the mouse button down transitions into bare-hand excavation.
- Framed inventory slot background plaques (`LimbFrame::emit_framed_plaque`, `HeldRelic::emit_in_satchel_slot`) and a framed 3D pixel-font legend plaque underneath the satchel grid (`HeldRelic::emit_satchel_legend`, `PixelStamp::emit_on_frame`, `BeltSatchel::emit_on_waist`) displaying the selected item title and key controls (`WASD`, `Q`/`E`, `R`/`V`).
- Pure OOP Decorator pattern classes (`CrateredMeshTarget`, `TurfMeshTarget`, `ElevatedShape`, `SatchelWardrobe`) composing 3D digging crater subdivision, canopy/wall coloration with underside sealing, elevated voxel block layers, and bare-hand digging attire.

### Changed
- Enlarged held blocks cradled in the avatar's palm (`LimbFrame::emit_cradled_block`) while hiding the held block during active digging strikes (`SatchelWardrobe::emit`).
- Unified stacked block storage in `TerracedRelief` around `Vec<ElevatedShape>` per cell without mutating terrain `deltas` on placement so placed and natural blocks never alter their shape when additional blocks are stacked on top.

### Fixed
- Rendered 3D digging craters and debris spray directly on laterally attached floating blocks and targeted intermediate stack layers (`Quad::emit_crater`, `CrateredMeshTarget`, `TerracedRelief::hit_top_at`, `TerracedRelief::excavate_layer`) rather than on the ground below or the topmost block.
- Preserved natural terrain `RidgeCorner` slopes when stacking molded blocks on top and corrected upward slope normals in `ReliefCorner::emit_ridge`.
- Colored side walls exposed by excavation (`ReliefFacet::emit_walls`) in earth brown instead of slate cliff grey.

## [0.33.0] - 2026-10-22

### Added
- Synchronized dual-hand block molding and rotation (`BeltSatchel::target_mold_sides`, `BeltSatchel::collect_excavated_block`, `BeltSatchel::toggle_pocket`, `BeltSatchel::reconcile_attire`) so scrolling or rotating modifies both held blocks simultaneously when both hands hold blocks, and newly excavated or drawn blocks inherit the opposite hand's form and rotation regardless of material.
- Lateral side-wall block attachment without ground contact (`SurfaceSightRay::placement_cell`, `TerracedRelief::stack_molded_cell`, `TerracedRelief::emit_molded_top`, `ReliefFacet::emit_facet`) allowing blocks (including `FullCube` and `RidgeCorner`) to be attached horizontally to the topmost block of an elevated pillar with empty air underneath.

### Changed
- Sculpted `RidgeCorner` and `GentleRidge::lower` with a true triangular base (`Dreieckbodenfläche`) omitting the opposite half-cell triangle while preserving the underlying biome surface color (`surf_col`) on the uncovered ground half when placed on terrain.
- Removed the redundant third `Latest Build` download button from `README.md`.

### Fixed
- Corrected inverted cross-product normal on the diagonal slope face of `RidgeCorner::emit_shape` and `GentleRidge::emit_shape` so the diagonal slope points upward and renders on placed blocks.
- Aligned left and right palm roll and forearm yaw compensation (`BodyPose::external_arm`, `BodyPose::first_person_arm`, `LimbFrame::emit_cradled_block`) so blocks held in both hands display identical 3D orientation.

## [0.32.0] - 2026-10-22

### Changed
- Updated bare-hand digging animation (`BodyPose::external_arm`, `BodyPose::first_person_arm`, `BodyPose::finger_curl`) to stretch both arms forward while pronating the hands inward so the palms face downward, followed by a downward wrist flexion and inward finger curl during the digging strike.
- Rebuilt palm geometry in `VambraceStyle::emit` as a flat-faced 8-sided anatomical `TaperedPrism` with synchronized `arm_girth`-scaled finger and thumb knuckle roots and scaled-up masculine hand proportions (`hs = 1.18`, `hg = 1.16`).

### Fixed
- Eliminated the protruding central triangular ridge in the palm that caused cradled blocks to appear sunken into the hand (`VambraceStyle::emit`).
- Preserved held blocks and tools in `PlanetaryAvatar::apply_attire`, `SpawnTroupe::apply_attire`, and `WardrobeStudio::press_pointer` when switching between male and female or selecting archetypes in the Character Studio.

## [0.31.0] - 2026-10-21

### Added
- Shared invisible satchel inventory and 3D camera-aligned inspection grid (`BeltSatchel::toggle_open`, `BeltSatchel::navigate`, `BeltSatchel::toggle_pocket`, `HeldRelic::emit_in_satchel_slot`, `BodyPose::view_frame`) toggled with `Tab` / `B` (including when empty), navigated with `W`/`A`/`S`/`D` or arrow keys while pausing locomotion, and drawn into the left (`Q`) or right (`E`) hand.
- Hollow 4-bar slot border frames (`AxialLimb`) with upright isometric 3D block previews (`LimbFrame::emit_upright_block`) and proportionally scaled tool/weapon previews (`LimbFrame::scaled`) centered inside each satchel slot.
- Direct 1-click download badges for Windows (`.exe`) and Linux (`x86_64`) at the top of `README.md` with `make_latest: true` in `.github/workflows/release.yml`.

### Changed
- Concealed stowed blocks and tools completely while the satchel is closed (`BeltSatchel::emit_on_waist`) instead of rendering external pouches on the avatar's waist.

## [0.30.0] - 2026-10-21

### Added
- Persistent Palm Molding system (`BlockMold`, `MoldArchetype`, `CardinalTurn`) allowing held earth and stone blocks to be sculpted across all 16 base block forms (`MouseWheel` / `KeyR`) and rotated across all 4 cardinal directions (`MouseButton::Middle` / `KeyV` / `KeyC`) while facing the player's placement direction by default.
- Dual-hip belt satchels and tool holsters (`HipPouch`, `BeltSatchel`, `PalmEarthworks::toggle_hand_pocket`) bound to `KeyQ` (left hand) and `KeyE` (right hand) to stow held blocks, spades, and weapons into visible 3D hip pouches that swell with stowed block count, display miniature molded block previews, auto-refill the hand while building, and retain independent left/right block molds.
- Upturned hollow-palm cradling posture (`MartialStyle::PalmCradle`, `LimbFrame::emit_cradled_block`, `BodyPose::finger_curl`) supinating the forearm and cupping the palm, thumb, and fingers underneath held blocks.
- Minecraft-authentic grass loss and neighbor-driven regrowth (`TerracedRelief::step_grass`, `TerracedRelief::bare_dirt_at`, `PlanetaryWorld::step_surface`) stripping grass from excavated/placed dirt blocks and regrowing grass over `40s–95s` (at 8 adjacent grass blocks within `|dh| <= 1`) scaled by neighbor count.

### Fixed
- Completed watertight 14-quad geometry for convex and concave stair corners (`StairCorner::emit_quads`) across all 4 corner headings and aligned diagonal crease triangulation on ridge and valley corners (`RidgeCorner`, `ValleyCorner`, `GentleRidge`, `GentleValley`).

## [0.29.0] - 2026-10-21

### Added
- Hold-to-dig excavation lifecycle (`PalmEarthworks`, `Avatar::release_hand`, `Avatar::step_digging`, `PlanetaryWorld::loosen_block`, `TerracedRelief`) requiring continuous mouse button hold across strikes and aborting excavation progress upon early release.
- True 3D sunken excavation crater (`ReliefFacet::emit_dig_crater`) with 4 outer rim trapezoids, 4 shaded inner walls, and 1 sunken floor scaling across digging stages (1/4 to 3/4) with automatic material depth shading.
- Ground-anchored outward ballistic soil clod splash (`PalmEarthworks::emit_debris`) emitted directly above the targeted block during active excavation strikes.
- Dedicated spade and bare-hand digging martial kinematics (`MartialStyle::SpadeDig`, `MartialStyle::Unarmed`, `BodyPose::external_arm`, `BodyPose::first_person_arm`) with outward-then-inward elbow motion, forward-reaching forearm arcs, inward wrist rotation plunging the spade tip diagonally forward-downward toward the target block, and dual-button bare-hand scooping that brings both palms together in a diagonal outward cup.
- Two additional spawn showcase figures (`GaitFigure::digging_at`, `GaitFigure::palm_digging_at`, `SpawnTroupe`) and Character Studio preview animations (`StudioAnimation::SpadeDig`, `StudioAnimation::PalmDig`) demonstrating spade and bare-hand digging.

### Changed
- Renamed `HeldRelic::IronShovel` to `HeldRelic::IronSpade` (`HeldRelic::spade_blade`) and doubled excavation thresholds (`EXCAVATION_THRESHOLD = 8`: 2 strikes with iron spade, 4 strikes with both empty hands when holding both mouse buttons, 8 strikes with a single empty hand).
- Replaced fixed distance ray sampling in `SurfaceSightRay::aimed_cell` with discrete 3D grid traversal (18 steps up to `1.5m`) constrained to a maximum reach of 3 blocks (`|du| <= 3`, `|dv| <= 3`) around the avatar.

## [0.28.0] - 2026-10-21

### Added
- Block excavation and placement system (`SurfaceSightRay`, `TerracedRelief`, `PalmEarthworks`, `HeldRelic::IronShovel`, `HeldRelic::ExcavatedEarth`) allowing players to dig terrain and placed blocks with bare hands (4 strikes with 1 free hand, 2 strikes with 2 free hands) or an iron shovel (1 strike) and place collected earth blocks back into the world using the hand holding the block.
- Ground iron shovel relic (`FieldAxe`) stationed near the planetary spawn point alongside the woodman's axe and knightly sword.
- Multi-face planetary GPU mesh (`PlanetaryMesh`, `PlanetaryWorld::face_count`, `PlanetaryWorld::emit_face`, `PlanetaryWorld::emit_modified_face`, `GlPlatformSurface::replace_mesh`, `Mesh::release`) uploading each of the 6 planetary faces as an independent GPU buffer and replacing only the single modified face slice upon block excavation or placement.
- Row-level relief quad cache (`FacetedReliefFace`), `O(1)` natural elevation grid cache (`TerracedRelief`), and static flora quad cache (`ForestedFace`) so block updates recompute only the 3 affected cell rows (`cv - 1 ..= cv + 1`) on the modified face without re-evaluating untouched terrain or trees.

### Fixed
- Preserved natural slope, ridge, and valley geometry and collision heights on neighboring cells when excavating sloped blocks (`ReliefFacet::emit_facet`, `ReliefFacet::emit_walls`, `TerracedRelief::surface_height_at`).

## [0.27.0] - 2026-10-21

### Added
- Rendered 12 high-resolution 3D character portraits (`docs/images/character/{knight,valkyrie,ranger,huntress,woodsman,herbalist,blacksmith,weaver,sentinel,shieldmaid,noble,lady}.png`) and added a complete male and female **Character Archetypes Gallery** with descriptions in `docs/CHARACTER.md`.

### Changed
- Scaled all full-cube and non-full-cube block shapes (`CuboidBlock`, `WedgeBlock`, `GentleWedgeBlock`, `GentleRidgeBlock`, `GentleValleyBlock`, `RidgeCornerBlock`, `ValleyCornerBlock`, `PyramidBlock`, `StairBlock`, `StairCornerBlock`, `GridCell`, `FormBlock`) to half size (`0.5m × 0.5m × 0.5m` with `0.25m` slabs/steps and `0.125m` quarter-height increments) and adapted planetary relief (`ElevatedFacet`, `ElevationStrata`, `SeamCorner`, `SubterraneanCavity`), biome factory (`BiomedWorld`), forestry ground checks (`FullCubeGround`, `MeridianGround`, `SpawnGround`, `SurfaceGround`, `WoodlandGround`, `ForestedFace`), and mountain/biome landscapes accordingly.
- Refined the female bust in `TunicStyle::emit` and `PolygonAccoutrement::emit_tunic_details` into a clearly recognizable, non-pointy, continuous clothed 3-tier bust with a subtle center indentation (`x = 0.0`) and underbust bodice framing across all archetypes.
- Removed the `Architectural Design` section from `docs/CHARACTER.md` and updated the `create git message` workflow in `AGENTS.md` to stage all files and execute the commit via CLI.

## [0.26.0] - 2026-10-21

### Added
- Fifth spawn showcase character with continuous sneaking animation (`GaitFigure::sneaking_at`, `StrideRhythm::sneaking`, `SpawnTroupe`) placed alongside standing, walking, running, and jumping figures.
- Gender switch (`MALE` / `FEMALE` buttons and hotkey `F`) in the 3D Character Studio (`WardrobeStudio`, `YouthPhysique::feminine`, `YouthAttire::feminine`) with 6 dedicated female character archetypes (`AvatarArchetype::gender_title`, `AvatarArchetype::female_attire`: `VALKYRIE`, `HUNTRESS`, `HERBALIST`, `WEAVER`, `SHIELDMAID`, `LADY`).
- Distinctly feminine 3D character anatomy and wardrobe (`TunicStyle::emit`, `Accoutrement::emit`, `CrownStyle::emit`, `PolygonHeadgear::emit`, `FootwearStyle::emit`) featuring narrower shoulders, hourglass corset waist, flared A-line skirt/dress hem, sculpted 3D bust and Valkyrie breastplate, softer facial jawline with rosy lips and eyelashes, long flowing rear hair with twin front shoulder braids, and open-faced feminine headgear (winged diadem, huntress hood, floral wreath, high ribbon bun, shieldmaiden circlet, lady tiara and veil).

### Changed
- Deepened sneaking posture kinematics (`SneakGait::crouching`, `BodyPose::hip_elevation`, `BodyPose::leg_joints`, `BodyPose::torso_frame`, `BodyPose::external_arm`, `SightMode::arm_joints`) with deeper knee flexion (`elevation = 0.36`), forward-leaning upper torso hinged from the hips, forward-bent elbows, slightly inward-angled forearms, and diagonally inward-rotated hands.

## [0.25.0] - 2026-10-20

### Added
- Independent left-hand and right-hand weapon strike routing (`MouseButton::Left` for left offhand, `MouseButton::Right` for right relic, `StrideRhythm::trigger_left_strike`, `StrideRhythm::trigger_right_strike`, `BodyPose::with_strikes`) with centered HUD aiming crosshair.
- Calibrated 3-phase axe and sword strike kinematics (`BodyPose::axe_joints`, `BodyPose::sword_joints`, `BodyPose::wrist_snap`, `HeldRelic::hand_roll`) featuring downward wrist hinge flexion, overhead semicircular axe cleave (`wind` -> `bow` -> `strike`) with outward hand/axe-head roll touching the crosshair at apex, and tucked-elbow diagonal sword cross-slash aligning the sword tip directly with the crosshair.
- Four-phase two-legged jumping animation (`BodyPose::with_leap`, `AvatarPosture::advance_leap`, `GaitFigure::jumping_at`, `StudioAnimation::JumpingLeap`) modeling deep takeoff knee crouch, airborne full straight-leg backward extension, landing knee absorption, upright recovery, and $C^1$-continuous arm swing across the player avatar, the 4th spawn showcase figure (`SpawnTroupe`), and the 7-animation 3D Character Studio turntable (`TurntableStage`).
- Character Studio showcase screenshot (`docs/images/character/character-studio.png`) and expanded English documentation in `docs/CHARACTER.md` and `README.md`.

### Changed
- Decoupled First-Person camera `eye_origin` from `leap` posture flex (`BodyPose`) and anchored anatomical torso/head vertical proportions above `hip_elevation()` (`TunicStyle::emit`, `GirdleStyle::emit`, `PolygonAccoutrement::emit`) so crouching and jumping bend only the knees without squashing the torso or detaching the head.
- Shortened Character Studio right-hand panel title (`CharacterStudio`) to `"BODY PARTS"` so the header fits cleanly inside the border box.

### Fixed
- Resolved sprint-jump slope collision hang (`BodyEnvelope::unobstructed_aerial`, `BodyEnvelope::unobstructed_ground`, `AerialTrial::destination`) by evaluating radial clearance in two `0.16 m` half-steps and letting `AirborneFlight::advance` detect and land cleanly on inclined terrain up to `2:1` (`63°`).

## [0.24.0] - 2026-10-20

### Added
- Interactive in-game `Esc` modal menu (`EscapeMenu`, `SessionModal`, `ModalDirective`) with `RESUME GAME`, `CHARACTER`, and `QUIT GAME` buttons, keyboard shortcuts, and cursor release/re-capture.
- Full-height 3D Character Studio (`WardrobeStudio`, `TurntableStage`, `StudioAnimation`, `PixelStamp`, `ScreenPoint`, `ScreenBounds`) rendering a single centered character figure on a stone pedestal at `z = 4.65` with 360-degree mouse-drag and button/key turntable rotation (`< ROTATE`, `FRONT`, `ROTATE >`) and automatic sequential demonstration of all 6 animations (`StandingIdle`, `WalkingStride`, `RunningSprint`, `CrouchingSneak`, `AxeCleave`, `SwordSlash`).
- Six fundamentally distinct Polygon-City-style character body archetypes (`AvatarArchetype`: `Knight`, `Ranger`, `Woodsman`, `Blacksmith`, `Sentinel`, `Noble`) with bespoke 3D silhouette architecture (`PolygonAccoutrement`, `PolygonHeadgear`) including sallet visors, hooded cloaks, blacksmith aprons, tower shields, and velvet capes.
- Independent per-body-part `SIZE` (length/height) and `THICKNESS` (width/girth) customization (`BodyRegion`: `Head`, `Torso`, `Arms`, `Legs`, `PartProportion`, `YouthPhysique`) with real-time 3D joint chain and bone-length scaling (`BodyPose`).
- Expanded skin complexion palette (`ComplexionSwatch`) with 8 selectable skin tones (`Birch`, `Meadow`, `Amber`, `Umber`, `Porcelain`, `Olive`, `Bronze`, `Ebony`) and dedicated clothing selection controls (`TUNIC`, `SLEEVES`, `BELT`, `BOOTS`, `HEADGEAR`, `DYE COLOR`) alongside a single `BACK` navigation button.

### Changed
- Extended `FileAttire` (`character.toml`) and deterministic 16-byte wire serialization to persist per-region `SIZE` and `THICKNESS` proportions and expanded wardrobe variants.

## [0.23.0] - 2026-10-20

### Added
- Spawn showcase figure troupe (`FigureTroupe`, `SpawnTroupe`, `GaitFigure`, `TroupeAvatar`) placing three animated character instances in front of the spawn point facing the player to demonstrate standing (*Stehen*), walking (*Gehen*), and running (*Laufen*) gaits with zero runtime heap allocations.
- Interactive medieval ground weapons near spawn (`RelicSite`, `FieldAxe`, `FieldRelic`) featuring an authentic medieval bearded felling axe (`HeldRelic::WoodmanAxe`) and a medieval knightly sword (`HeldRelic::KnightlySword` with wheel pommel, leather grip, cruciform crossguard, and double-edged blade with fuller).
- Dual-hand item holding (`YouthAttire` with `relic` for right hand and `offhand` for left hand, hotkeys `8`/`H` and `9`/`G`, plus `E` pickup and `Q` ballistic throw) allowing the avatar to hold and wield items in both hands simultaneously in First-Person and Third-Person views.
- Weapon-specific mouse-click martial animations (`MartialStyle::LumberjackCleave` and `MartialStyle::SwordplaySlash`, `StrideRhythm::trigger_strike`, `cleave_arc`, `cleave_surge`) featuring a full-arm lateral woodcutter felling swing (*seitlicher Schwung*) with forward upper-arm surge and inward-and-forward axe shaft inclination stopping at the body center line (`x >= 0.0`), alongside a distinct diagonal sword cross-slash.
- Dedicated `SightMode` module (`crates/client/src/attire/sight.rs`) and troupe/weapon test suite (`crates/client/src/troupe_tests.rs`).

### Changed
- Refined 3D anatomical character proportions: broad-shouldered V-taper torso (`TunicStyle::emit`), 3-tier sculpted head with full rear-cranium hair/headgear coverage (`CrownStyle::emit`), hip sockets aligned cleanly at the tunic skirt hem (`y = 0.78 m`) to prevent thigh-torso clipping, and low running elbows (`>= 0.20 m` below shoulders) with slight lateral abduction.
- Seamless wrist-to-palm transition and tapered hand geometry (`VambraceStyle::emit`) with wristbands (`RawhideWraps`, `StuddedVambraces`) terminating cleanly behind the wrist joint (`z = -0.018 m`), tapered palm and 4-cm thumb, and demand-driven First-Person hand raising (`SightMode::arm_joints`) so empty hands hang naturally at the sides.
- Pulled First-Person camera eye position slightly forward (`CameraHorizon`, `BodyPose::eye_origin`) and expanded `BodyEnvelope` radius (`0.30 m`) for clear downward foot visibility without chest occlusion.
- Updated `docs/CHARACTER.md` with spawn showcase troupe, dual-wielding controls, interactive ground weapons, and martial kinematics documentation.

## [0.22.0] - 2026-10-19

### Added
- Faceted low-poly medieval youth / squire avatar system (`Wardrobe`, `YouthAttire`, `BodyPose`, `StrideRhythm`, `LimbFrame`, `FacetedSolid`, `TaperedPrism`, `AxialLimb`) with full First-Person Body Awareness and Multiplayer / Looking-Glass Mirror (`M`) rendering (`SightMode`).
- Articulated 5-finger hands with 3 phalanges per finger, natural anatomical wrist inflection, collinear forearm-to-wrist frame alignment, and gait-responsive finger curl (`VambraceStyle`, `BodyPose::finger_curl`).
- Constant-length 3D trigonometric leg joint chain (`BodyPose::leg_joints`) with human swing-through flexion, forward step extension, 3D knee perspective flare, wide hip sockets, sculpted thighs, knee garters, muscular calf bellies, and medieval boots (`FootwearStyle`).
- Live wardrobe customization hotkeys (`1`–`8`, `H`, `M`) across upper tunics (`TunicStyle`), forearm bracers (`VambraceStyle`), waist girdles (`GirdleStyle`), footwear (`FootwearStyle`), hair and headgear (`CrownStyle`), natural cloth dyes (`PigmentSwatch`), skin complexions (`ComplexionSwatch`), stature builds (`YouthPhysique`), and held relics (`HeldRelic`).
- Persistent TOML character profile storage (`character.toml`) and deterministic 9-byte multiplayer wire codec (`AttireProfile`, `FileAttire`).
- Octagonal physical body collision envelope (`BodyEnvelope`) preventing First-Person camera and upper torso clipping into solid block walls while preserving smooth wall sliding.
- Dynamic per-frame avatar mesh compositing over static world geometry (`CompositeMesh`, `GpuBuffer::render_combined`, `LineBuffer::render_combined`).
- Comprehensive character concept and wardrobe customization documentation in `docs/CHARACTER.md` with showcase illustrations in `docs/images/character/`.

### Changed
- Forward-sloped torso geometry (`TunicStyle::emit`, `GirdleStyle::emit`) with recessed collarbone yoke and wide flared hip skirt so the upper chest never occludes the waist or hips when looking down from First-Person.
- Partitioned forearm and bracer geometry (`BareForearms`, `RawhideWraps`, `SplintedVambraces`) into non-overlapping axial segments to eliminate skin Z-fighting through leather wraps.
- Completed Pure OOP / Elegant Objects refactoring across `client`, `engine`, and `world` crates and resolved all compiler and Clippy warnings.

## [0.21.0] - 2026-10-16

### Added
- Nocturnal Arctic polar lights (auroras) with dynamic waving green and violet curtains constrained to the Arctic face (`AuroraCanopy`, `CalibratedCanopy`, `VoidCanopy`).
- Server-configurable aurora scheduling via `[aurora]` section in `server.toml`, `--aurora` CLI flag, and `LOW_CUBE_AURORA` env var, supporting `nightly`, `off`, `rare`, `normal`, and `frequent` modes (`AuroraCadence`, `NightlyAuroraCadence`, `DormantAuroraCadence`, `StochasticAuroraCadence`, `ServerAurora`, `FileAurora`, `ArgumentAurora`, `EnvironmentAurora`).
- Server-configurable day/night cycle duration in minutes via `cycle = <minutes>` in `server.toml`, `--cycle <minutes>` CLI flag, and `LOW_CUBE_CYCLE=<minutes>` env var (`CycleDuration`, `ServerCelestial`, `FileCelestial`, `ArgumentCelestial`, `EnvironmentCelestial`).
- In-game screenshot capturing nocturnal polar lights over the Arctic face in `docs/images/climates/arctic-night.png`.

### Changed
- Refactored `TunedCadence` into a pure `CelestialCadence` decorator delegating sun trajectory and sky coloring to inner origin.
- Refactored `StochasticAuroraCadence` into a pure `AuroraCadence` decorator modulating base nocturnal activity.
- Refactored `FileCelestial`, `ArgumentCelestial`, and `EnvironmentCelestial` to evaluate configuration once at startup, eliminating runtime disk I/O, regex/string scanning, and per-frame heap allocations in the 60 FPS animation loop.
- Eliminated static utility functions in favor of encapsulated domain objects (`StochasticHash`) and message passing (`Vec4::lerp`).
- Updated `docs/SETTINGS.md` and `server.toml` to document minute-based cycle durations and polar light settings.

## [0.20.0] - 2026-10-16

### Added
- Dynamic diurnal day/night cycle and celestial vault rendering pipeline (`DiurnalPipeline`, `CelestialCadence`, `TerrestrialCadence`, `TunedCadence`).
- Celestial sky vault shader (`GlFirmament`, `firmament_glsl.rs`) rendering a fiery sun with atmospheric extinction and corona, twinkling starfield, and an opaque, cratered lunar sphere.
- High-contrast multi-scale procedural crater field generator (`crater_field`, `lunar_basin`) modeling large dark basalt maria (Oceanus Procellarum, Imbrium, Serenitatis, Tranquillitatis, Crisium), medium impact craters with raised rims, dense micro-craterlets, and Tycho impact ejecta rays.
- Complete star occlusion behind solid celestial bodies (moon and sun) and solid lunar body compositing, preventing stars from shining through the moon.
- Stable celestial pole alignment (`u_celestial_pole`) preventing gimbal flips, rotation snaps, or singularity distortions as the moon traverses the zenith.
- Server-configurable day/night cadence supporting CLI flags (`--day-cycle <seconds>`, `--day-cycle-seconds=<seconds>`), environment variable (`LOW_CUBE_DAY_CYCLE`), and configuration file (`server.toml`), defaulting to 1200 seconds (20 minutes).
- Principle of Static Configuration on Startup documented in `docs/SETTINGS.md`.
- In-game day and night comparison gallery across all 6 biomes in `docs/CLIMATES.md` and `README.md`.

### Changed
- Extended `GraphicPipeline::render` signature and `Avatar::surface_rotation` to pass current planetary surface rotation for horizon and celestial alignment.
- Split firmament GLSL shader sources into dedicated `firmament_glsl.rs` to maintain strict adherence to the 200-line ceiling rule.

### Added
- Climate-adapted procedural low-poly tree and forestry system (`Arboreal`, `TreeSpecies`, `StandingTree`, `ClearedPlot`) across all six planetary biomes (`TemperateOak`, `ArcticPine`, `JungleEmergent`, `DesertSucculent`, `SteppeAcacia`, `VolcanicSpire`).
- Solid physical trunk collision and direct timber harvesting lifecycle with haptic strikes, wood particle bursts, and instant zero-stump vanishing to direct inventory deposit.
- Forestry decorator pipeline (`PlantingGround`, `FullCubeGround`, `WoodlandGround`, `MeridianGround`, `SpawnSanctuaryGround`, `ForestedFace`) providing flat-cube ground support checks, climate density modulation, and spawn sanctuary protection.
- Aerodynamic canopy drag physics (`CanopyBraking`) softening vertical falls and enabling high-altitude tree canopy navigation.
- Asymmetric slope pacing (`InclinePace`) modulating stride vectors across uphill inclines (-25% penalty) and downhill declines (+35% boost) across all gaits (walking, sneaking, and sprinting).
- Comprehensive planetary climate zones documentation in `docs/CLIMATES.md` with in-game photography, hazard profiles, and geological breakdown.
- Tree catalog and forestry reference documentation in `docs/TREES.md`.
- Interactive Python tree visualization script in `scripts/tree_catalog.py`.
- In-game climate zone screenshots in `docs/images/climates/` (Temperate, Arctic, Desert, Jungle, Steppe, Volcanic).

### Changed
- Refactored material blocks (`DirtBlock`, `SandBlock`, `SnowBlock`, `StoneBlock`) from fake inheritance wrapper structs into clean factories producing the canonical `MaterialBlock` decorator directly.
- Refactored landscape entities (`VolcanicCaldera`, `DesertDunes`, `GlacialMassif`, `JungleKarst`, `SteppeTerrace`, `VoxelMountain`, `BlockGallery`) from simulated subclasses into direct `VoxelCluster` decorator factories, eliminating double-boxing and forwarding boilerplate.
- Refactored `BiomedCubeWorld` into a factory assembling `CubePlanet` and its surrounding decorators directly.
- Embedded 6-climate showcase slideshow grid and documentation links into `README.md`.
- Renamed internal decorator implementation files (`decorator.rs` -> `modulation.rs`, `trial.rs`) to eliminate design pattern jargon.

## [0.18.0] - 2026-10-15

### Added
- Flush 2-row wedge seam alignment across all 12 planetary cube seams, terminating slope coordinates at the symmetric midpoint boundary line ($u \pm 0.5, v \pm 0.5$) with zero gap and zero polygon overlap.
- 3-way tri-chamfer corner cap convergence across all 8 cube vertices, joining orthogonal edge wedge rows at the shared triple point ($H - 0.5, H - 0.5, H - 0.5$).
- Seam wedge verification test suite in `crates/world/src/relief/wedge_seam_tests.rs` testing flush edge contact, corner cap convergence, and biome-differentiated palette preservation.
- Active Milestone 3 roadmap in `docs/ROADMAP.md` tracking flush 2-row wedge seams, corner caps, and edge-inward terrain heightfield anchoring.

### Fixed
- Eliminated geometry interpenetration and nested polygon clipping between adjacent planetary cube faces along 90-degree seams.

## [0.17.0] - 2026-10-14

### Added
- Diagonal slope block form (`DiagonalSlope`) and typed constructors (`diagonal_slope_ne`, `diagonal_slope_nw`, `diagonal_slope_se`, `diagonal_slope_sw`) across all material blocks (`DirtBlock`, `SandBlock`, `SnowBlock`, `StoneBlock`) providing 45-degree diagonal slopes with watertight boundary triangles.
- Watertight wall sealing regression test suite in `crates/world/src/relief/watertight_tests.rs` and corner seam test suite in `crates/world/src/relief/corner_seam_tests.rs`.

### Fixed
- Watertight relief mesh sealing between Full-Cube blocks and all non-flush adjacent shapes (ramp wedges, valley corners, ridge corners, and seam chamfers), preventing see-through gaps into cube interiors.
- Preserved sub-second client launch latency with zero-cost plateau early-exit and short-circuited boundary seam elevation lookups.

### Changed
- Updated gameplay demonstration screenshot in `docs/images/gameplay.png` and `README.md`.
- Documented diagonal slope block forms in `docs/BLOCKS.md`.

## [0.16.0] - 2026-10-14

### Added
- Diagnostic Tron wireframe rendering mode (`--tron` CLI argument and in-game toggle key `T`) rendering terrain and block geometries purely as glowing unlit neon vector lines against a pitch-black cosmic void.
- Emissive diagnostic signature colors for all 15 block shapes (`VoxelShape::shape_color`) enabling immediate visual classification of cuboids, ramps, diagonal ridge/valley corners, stairs, pyramids, and gentle slopes.
- Elevation discontinuity and seam mismatch diagnostics: non-matching adjoining blocks and vertical cliff steps emit high-contrast warning red lines (`#FF1744`).
- Tron GPU rendering pipeline (`TronPipeline`, `TronShaderSource`, `TronProgram`) with black occlusion face pass via polygon offset preventing see-through backfaces, paired with emissive line mesh drawing (`glow::LINES`).
- CPU wireframe line batching (`CpuLineBatch`, `CpuTronBatch`, `GlLineMesh`, `TronMesh`).
- Faceted relief Tron palettes in `ReliefPalette::tron()` and `FacetedReliefFace::tron` for planetary cube terrain.
- Decoupled OpenGL host environment initialization into `GlHostEnvironment` (`crates/client/src/host_env.rs`) maintaining strict single-responsibility and file line limits.
- Comprehensive Tron wireframe color and mismatch reference documentation in `docs/BLOCKS.md`.

## [0.15.0] - 2026-10-14

### Added
- Complete shape constructors across all typed material blocks (`DirtBlock`, `SandBlock`, `SnowBlock`, `StoneBlock`) supporting gentle lower/upper wedges, gentle ridge/valley corners, and stair corners (`stair_corner_convex`, `stair_corner_concave`).
- Concave stepped inner corner mesh generation in `StairCorner::emit_shape`.
- Block geometry exporter in `crates/world/examples/export_blocks.rs`.
- Interactive block catalog and snapshot CLI in `scripts/block_catalog.py` providing listing (`list`, `list --forms`, `list --materials`), single-block rendering (`render`), and batch rendering (`render-all`).
- Comprehensive block catalog and geometry reference documentation in `docs/BLOCKS.md` with visual matrix across all materials and shapes.
- High-resolution (512x512 with 2x SSAA and alpha transparency) snapshot images for all 105 available blocks in `docs/images/blocks/`.
- Markdown-only commit workflow exception and line-count exemption in `AGENTS.md`, alongside CI `paths-ignore` filter in `.github/workflows/release.yml`.

### Changed
- Linked block catalog documentation in `README.md`.

### Added
- Procedural planetary relief generation in `crates/world/src/relief/` (`ReliefElevation`, `ZonedRelief`, `ReliefFace`, `ReliefFacet`, `ReliefCorner`, `ReliefPalette`, `ReliefStrata`, `ReliefCavity`) generating continuous, watertight terrain facets and slopes.
- Coherent gradient noise engine in `crates/world/src/noise/` (`SpatialFrequency`, `CoherentNoise`, `DomainWarp`, `FractalHarmonics`) providing continuous multi-octave 3D frequency sampling.
- Distinct biome landscape topologies in `crates/world/src/landscape/`:
  - `GlacialMassif` (Alpine horns, arêtes, and cirque basins in Arctic)
  - `VolcanicCaldera` (Summit crater, caldera rim, and basalt lava flows in Volcanic)
  - `KarstTowers` (Limestone tower karst pillars and river valleys in Jungle)
  - `SteppeTerrace` (Stratified mesas and terraced plateaus in Steppe)
  - `DesertDunes` (Barchan sand dunes, slip faces, and interdune corridors in Desert)
- Slope and corner block forms in `crates/world/src/block/`:
  - `GentleWedge` (half-pitch gentle slope along primary axes)
  - `GentleRidge` (diagonal ridge corner connecting gentle slopes)
  - `GentleValley` (concave diagonal valley corner connecting gentle slopes)
  - `StairCorner` (stepped corner block)
- Ridge and valley diagonal corner generation in `ReliefCorner` with closed manifold facets and slope surface collision height in `ZonedRelief`.
- Test suites in `relief/tests.rs`, `noise/tests.rs`, and `landscape/tests.rs`.

### Changed
- Refactored `crates/client/src/launch.rs` and `main.rs` to launch directly with zoned procedural relief planet mesh assembly.
- Streamlined `Biome` in `crates/world/src/biome.rs` to configure distinct biome-specific relief surfaces and stratum color palettes.
- Purged `crates/client/src/world_choice.rs`.

## [0.13.0] - 2026-10-13

### Added
- 3D volume-partitioned cubic planet architecture (`VolumePlanet`, `SparsePlanetaryGrid`, `VoxelVolume`, `StratifiedVolume`, `MonolithVolume`, `VoidVolume`) with multi-layer surface voxel crusts across all 6 faces.
- Impenetrable bedrock containment shell (`BedrockShell`, `VoxelBarrier`, `PlanetaryCrust`) sealing the 0-byte hollow core void.
- Greedy meshing (`GreedyMesh`, `emit_volume_mesh`) with cross-volume boundary occlusion culling across internal and external seams.
- Integrated `PlanetaryTopology` seam coordinate folding into `VolumePlanet::constrain_to_surface`, enabling seamless 90° edge traversal and continuous 360° circuits on voxel worlds.
- Sneak cliff-arrest policy (`permits_seam_fold`) at 90° planetary cube seams preventing accidental edge crossings and camera flips, while enabling lateral sliding along edges.
- Polymorphic world assembly (`WorldAssembly`, `VolumeAssembly`, `BiomedAssembly`, `ArgumentWorld`), setting `VolumePlanet` as the default world when launching the client.
- Integration test suite in `crates/client/src/chunk_traversal_tests.rs` verifying voxel planet locomotion, jumping, edge crossing, and sneak cliff arrest.

### Changed
- Purged all legacy aliases and shims (`VoidChunk`, `UniformChunk`, `StratifiedChunk`, `FacetedChunk`, `ChunkCoord`, `Chunk`, etc.), strictly standardizing the domain model around `VolumePlanet`, `VoxelVolume`, `VolumeCoord`, and `VoxelCoord`.
- Replaced vague constructor `BedrockShell::standard_shell` with expressive domain constructor `BedrockShell::boundary`.

### Added
- Completed Roadmap Phases 4, 5, and 6: Decoupled camera horizon convergence, ballistic flight, 360° circuit verification, visual continuity, and performance audit.
- Decoupled physical locomotion surface reorientation (`surface_rot`) and visual camera horizon convergence (`camera_rot`) in `PlanetaryAvatar`.
- Time-damped smooth camera horizon convergence (`converge_camera`) with gradual exponential slerp upon reaching and traversing seams.
- Automated end-to-end 360° planetary circuit test in `crates/client/src/circuit_tests.rs` verifying continuous 4-face traversal and steady-state horizontal view pitch.
- Ballistic edge leap and mid-air trajectory continuity unit tests in `crates/client/src/ballistic_tests.rs`.
- Visual regression tests in `crates/client/src/visual_tests.rs` for directional lighting, shadow umbra continuity, and quad alignment across all 12 seams.
- Hot simulation loop zero-runtime-allocation audit in `crates/client/src/allocation_audit.rs`.
- Architectural rule "Fail Fast (Never Fail Safe)" added to `AGENTS.md`.

### Fixed
- Fixed centripetal altitude calculation in `CentripetalWorld` using cubic $L_\infty$ distance (`max(|x|, |y|, |z|) - half_size`) instead of Euclidean length, eliminating false radial gravity and forced downward tilt on cube surfaces.
- Restored sharp 90° voxel planetary world in `launch.rs` (`BiomedCubeWorld::of_size`), ensuring the avatar's gaze remains level and fully under player control before reaching edges.
- Fixed avatar edge sticking on subsequent seams by ensuring immediate physical gravity frame reorientation and accurate seam clearance classification in `threshold.rs`.

### Changed
- Modularized flight phases by splitting monolithic `phase.rs` into `crates/client/src/phase/` submodules (`grounded.rs`, `airborne.rs`, `context.rs`, `resolution.rs`), enforcing strict 200-line limits across all source files.
- Consolidated gait decorators into `crates/client/src/gait/mod.rs` and streamlined locomotion order dispatch in `crates/client/src/order.rs`.

## [0.11.0] - 2026-10-12

### Added
- Phases 3 & 4 of 90° Edge Traversal Roadmap: Continuous Locomotion Kinematics & Horizon Viewport Orientation.
- `SurfaceClearance` and `StepThreshold` in `crates/client/src/threshold.rs` distinguishing open-air drops from continuous 90° corner transitions without procedural boolean flags.
- `ViewFrame` trait in `crates/client/src/horizon.rs` providing pure Tell-Don't-Ask viewport view-matrix generation.
- `CameraHorizon` encapsulating surface-aligned look direction and `HorizonTilt` decorator applying camera roll without vector leaks.
- `SurfaceHeading` in `crates/client/src/heading.rs` encapsulating tangential locomotion steering.
- `ProjectionLens` trait and `MagnifiedLens` decorator in `crates/client/src/lens.rs`.
- `CentripetalWorld` decorator in `crates/world/src/centripetal_world.rs` (Phase 5 of Roadmap) implementing altitude-dependent radial gravity well falloff toward the planetary core.
- `ClimateZone` domain enum in `crates/world/src/topology/climate_zone.rs` replacing `CubeFace` with expressive domain naming.
- Ken Perlin's $C^2$ quintic smootherstep and elevation-invariant surface delta in `SeamBevel` for seamless, jerk-free edge transitions.
- Comprehensive unit test suites in `tilt_tests.rs`, `seam_clearance_tests.rs`, and `centripetal_tests.rs`.

### Changed
- Purged `basis.rs`, splitting responsibilities into cohesive domain objects `horizon.rs` and `heading.rs` according to Yegor Bugayenko's declarative naming principles.
- Replaced framerate-dependent camera slerp and snap threshold with exponential decay time-damped slerp ($1 - e^{-1.5 \Delta t}$) and widened bevel transition corridor.
- Purged all dead code, eliminated all `#[allow(dead_code)]`, and removed all `is_` / `has_` method prefixes repository-wide.
- Updated `AGENTS.md` to enforce the 200-line limit immediately upon each code edit and streamlined the `create git message` workflow.
- Updated `docs/ROADMAP.md` tracking progress across Phases 3, 4, and 5.

## [0.10.0] - 2026-10-12

### Added
- Phase 2 of 90° Edge Traversal Roadmap: Seam Surface Geometry & Coordinate Folding (`world` crate).
- `SeamBevel` and `BevelTransition` interface in `crates/world/src/topology/bevel.rs` providing continuous spherical slerp normal transitions across 90° edge seams.
- `BeveledWorld` decorator in `crates/world/src/beveled_world.rs` decorating any `PlanetaryWorld` with smooth seam normal interpolation.
- `FoldedFace` decorator in `crates/world/src/topology/folded_face.rs` wrapping any underlying `Face`, cleanly separating seam folding from planar math.
- Comprehensive unit tests in `bevel_tests.rs` and `corner_tests.rs` verifying seamless 4-edge coordinate folding and C1 normal continuity without corner pinning.
- `MeshTarget` decorators in `crates/world/src/mesh_target.rs`: `ColoredMeshTarget`, `TintedMeshTarget`, `OffsetMeshTarget`, and `CountedMeshTarget`.
- `ElevatedFace` and `TintedFace` decorators in `crates/world` for normal offsets and atmospheric surface tints.
- `ElevatedShape` decorator in `crates/world/src/block/elevated_shape.rs` for vertical voxel shape stacking.
- `SensitivityLook` in `crates/client/src/orientation.rs` scaling mouse rotation deltas.
- `InvertibleLook` with polymorphic `AxisPolarity` (`DirectPolarity`, `ReversePolarity`), eliminating primitive boolean flags for view inversion.
- `DampedLocomotionTarget`, `GroundedLocomotionTarget`, `TallyLocomotionTarget`, and `MutedControls` in `crates/client/src/controls/decorator.rs`.
- `OffsetClock` and `FrozenClock` decorators in `crates/client/src/clock.rs` for monotonic timeline manipulation.

### Changed
- Refactored material blocks (`DirtBlock`, `StoneBlock`, `SandBlock`, `SnowBlock`) into living objects implementing `Block` and decorating `MaterialBlock`.
- Refactored `MaterialBlock` to polymorphically wrap any `Box<dyn Block>`, using `ColoredMeshTarget` for surface emission.
- Eliminated procedural `emit_form` from `FormBlock`; mesh emission now runs uniformly through `Block::emit_surface`.
- Eliminated all boolean flags (`invert_x`, `invert_y`) from `MouseLook`.
- Removed passive getters `source_face`, `source_edge`, `destination_face`, and `destination_edge` from `SeamFold`, replacing them with Tell-Don't-Ask methods (`bevel`, `destination`, `reciprocal_on`).
- Removed passive getters `edge` and `overshoot` from `PerimeterCrossing` in favor of polymorphic `dispatch`.
- Removed unused `color` getter from `MaterialBlock`.
- Split `gait.rs` into `gait/mod.rs` and `gait/decorator.rs`, and `controls.rs` into `controls/mod.rs` and `controls/decorator.rs`, enforcing the 200-line limit across all files.
- Updated `docs/ROADMAP.md` marking Phase 2 as completed (4/4).

## [0.9.0] - 2026-10-12

### Added
- Phase 1 of 90° Edge Traversal Roadmap: Planetary Topology & Edge Neighborhoods (`world` crate).
- `PlanetaryTopology` connecting the 6 faces of a cubic world across 12 seam neighborhoods (24 directed seam folds) with $O(1)$ constant-time canonical array indexing.
- `SeamFold` encapsulating 90° rotation, seam axis, center translation, and continuous coordinate/vector folding across seams.
- `FoldedPoint` domain entity encapsulating 3D spatial position on destination frames with Tell-Don't-Ask transfer.
- `FacePerimeter` and `PerimeterCrossing` domain objects classifying tangential boundary states (`Interior`, `Crossing`) and clamping without procedural data extraction.
- `CubeFace` domain enum modeling the 6 canonical cubic planetary faces with normal, tangent, bitangent, and surface frame construction.
- Comprehensive unit test suite in `crates/world/src/topology/tests.rs` verifying coordinate continuity, seam reciprocity, 90° normal switches, and 360° closed planetary circuit.
- Updated gameplay demonstration screenshot in `docs/images/gameplay.png`.

### Changed
- Refactored `BiomedCubeWorld::of_size` to construct all 6 biome faces declaratively via `PlanarFace::on_cube` and `CubeFace` domain entities, eliminating vector duplication.
- Updated `docs/ROADMAP.md` marking Phase 1 (Planetary Topology & Edge Neighborhoods) as completed (4/4).

## [0.8.0] - 2026-10-12

### Changed
- Simplified server physics configuration to a single intuitive `gravity` parameter using clean whole integers without decimals.
- Derived avatar jump height dynamically and naturally from planetary gravity ($h = \frac{5.12}{g}$), preserving constant human leap muscle impulse.
- Replaced verbose Server & World Configuration section in `README.md` with direct link to the dedicated settings guide.
- Streamlined Windows pre-built binary launch instructions in `README.md` to direct double-clicking.
- Rewrote `docs/SETTINGS.md` into a dedicated settings guide featuring integer planetary presets (`10`, `5`, `2`, `1`, `20`), configuration template, and precedence order.
- Updated `FilePhysics`, `ArgumentPhysics`, and `EnvironmentPhysics` to parse only `gravity` and eliminate redundant `jump_height` parameters.
- Updated `CONCEPT.md` and `server.toml` to align with the single-parameter integer gravity model.

### Added
- Decoupled planetary jump height and gravity from world-cube dimensions across all world scales.
- Server and world physics configurability with Earth gravity ($g = 9.81\,\text{m/s}^2$) and realistic human vertical leap ($h \approx 0.522\,\text{m}$) as standard baseline.
- `server.toml` configuration template supporting custom `jump_height` and `gravity` parameters.
- Command-line argument support (`--jump-height <METERS>`, `--gravity <M/S2>`) and environment variable overrides (`LOW_CUBE_JUMP_HEIGHT`, `LOW_CUBE_GRAVITY`).
- Pure OOP `PlanetaryPhysics` interface with `EarthPhysics` and `TunedPhysics` implementations.
- Pure OOP decorator pipeline for physics resolution: `ArgumentPhysics` $\to$ `EnvironmentPhysics` $\to$ `FilePhysics` $\to$ `EarthPhysics`.
- Dedicated player and server-host documentation in `docs/SETTINGS.md` detailing presets, configuration options, and evaluation precedence.
- Comprehensive unit test suite in `crates/client/src/physics_tests.rs` covering all physics decorators, file configuration parsing, and CLI flag evaluation.

### Changed
- Refactored `SurfaceFlight` with `calibrated` secondary constructor computing initial vertical velocity from target peak jump height and gravitational acceleration.
- Refactored `PlanetaryAvatar` with `with_flight` secondary constructor for polymorphic flight injection.
- Updated `CONCEPT.md` Section 2.1 and Section 5.2 to document world-size independence and server physics configuration.
- Updated `README.md` with Server & World Configuration section and links to `docs/SETTINGS.md`.

## [0.6.0] - 2026-10-12

### Added
- Double-tap forward sprint locomotion: tapping `W` twice within 300 ms triggers high-speed sprinting at 160% walking pace.
- High-speed dynamic FOV expansion: `PerspectiveLens` smoothly interpolates field of view from 65° to 78° during sprint locomotion with zero GPU overhead.
- Pure OOP `SprintCadence` state pattern (`RestingCadence`, `EngagedCadence`, `PrimedCadence`, `SprintingCadence`, and `TransitioningCadence`) encapsulating timeout duration without procedural branching, primitive flags, or half-born objects.
- Pure OOP `MonotonicTime` trait decoupling clock reads from static platform calls, with `SystemClock` for hardware time and `ControllableClock` for deterministic microsecond-precision testing.
- Pure OOP `SprintGait` implementing `LocomotionGait` alongside refactored `WalkGait` and `SneakGait`, encapsulating pacing factor, elevation, and target FOV as private fields with expressive secondary constructors (`WalkGait::upright`, `SneakGait::crouching`, `SprintGait::swift`).
- Sprint cancellation upon backward key press (`KeyCode::KeyS`).
- Comprehensive unit tests verifying cadence transitions, timeout rejection, lens expansion/restoration, and deterministic mock clock control.

### Added
- Sneak locomotion activated by `Shift` (`ShiftLeft` / `ShiftRight`) with 35% movement pacing.
- Edge cliff protection restraining the avatar from stepping off elevated blocks while sneaking, while allowing smooth lateral sliding along ledge perimeters.
- Crouch kinematics with smooth avatar viewpoint lowering from standing eye level (0.8) to crouched eye level (0.45).
- Pure OOP `LocomotionGait` trait (`WalkGait` and `SneakGait`) encapsulating gait-specific pacing, posture shaping, and precipice resolution without getters, setters, or procedural branching.
- Pure OOP `AvatarPosture` encapsulating eye-level transitions and orientation basis view matrix generation.
- Polymorphic `LeapIntent` (`RestingLeap` and `ActiveLeap`) eliminating primitive boolean jump request flags from `LocomotionOrder`.
- Comprehensive test coverage for sneak edge restraint, posture transitions, crouch view matrices, and shift key controls.
- Updated gameplay demonstration screenshot in `docs/images/gameplay.png`.

## [0.4.0] - 2026-10-12

### Added
- Multi-form voxel geometry objects in `crates/world/src/block/`: `CuboidShape` (full cube and half slab), `StairFlight` (two-tiered stepped stair), `RampWedge` (45° climbable incline), `RidgeCorner` (convex edge corner), `ValleyCorner` (concave valley corner), and `PyramidPeak` (45° pyramidal apex).
- Pure OOP material blocks derived from `FormBlock` via decorator composition: `StoneBlock`, `DirtBlock`, `SandBlock`, and `SnowBlock` in dedicated `crates/world/src/block/material/` submodules.
- `BlockGallery` exhibition in `crates/world/src/gallery.rs` showcasing all materials in parallel lines with 1-block spacing across all geometric block shapes.
- Alpine `VoxelMountain` massif in `crates/world/src/mountain.rs` with smooth rock slab entrance shelf, continuous 45° slope, and crystalline snow pyramid summit.
- Wall-sliding mechanics preserving lateral strafe motion when running diagonally against obstacle walls in `crates/client`.
- Pure OOP `SurfaceStride`, `WalkTrial`, and `AerialTrial` in `crates/client/src/stride.rs` encapsulating obstacle deflection and step resolution without getters or control-flow `Option`.
- `SurfaceClearance` in `crates/client/src/threshold.rs` encapsulating altitude clearance relative to surface up vectors with precipice, floor contact, and cliff impact semantics.
- `FlightContext` and `FlightProgress` in `crates/client/src/phase.rs` encapsulating simulation environment and phase transitions, reducing `FlightPhase::advance` to a single context parameter.
- `GridCell::corner_points` in `crates/world/src/block/cell.rs` constructing quad vertices directly without coordinate data extraction.
- Comprehensive unit tests verifying block form constraints, material derivation, gallery exhibition, mountain elevation profile, and obstacle wall-sliding traversal.

### Removed
- Legacy `BlockGallery::single_row` compatibility constructor and `VoxelBlock` type alias.
- Redundant `Face` parameter from `Block::emit_surface`, `FormBlock::emit_form`, and `VoxelShape::emit_shape`.
- Dummy `let _ = face.pull_direction()` statements in `StairFlight` and `PyramidPeak`.

## [0.3.0] - 2026-10-12

### Added
- Authentic Earth gravity baseline ($g = 9.81\,\text{m/s}^2$) and realistic human vertical leap ($h \approx 0.5\,\text{m}$, $v_0 \approx 3.2\,\text{m/s}$) in `CONCEPT.md` and `crates/client`.
- Micro-Topology & Multi-Form Voxel Shapes in `CONCEPT.md` Section 2.6 specifying climbable $45^\circ$ Wedges, $0.5\,\text{m}$ rock shelves (Slabs), and vertical precipices.
- Variable World Cube dimensions ($128^3$ to $2048^3$) with $1024^3$ as Earth baseline, scale-derived jump dynamics, and hollow core specification with an indestructible 1-block bedrock shell in `CONCEPT.md` Section 2.1.
- Pure OOP `ReliefFace` and `RidgeElevation` in `crates/world` introducing 3D faceted mountain terrain with continuous $45^\circ$ slope climbing and rock shelves.
- Pure OOP `GravitationalFlight` and polymorphic `FlightPhase` (`GroundedFlight`, `AirborneFlight`) eliminating boolean state flags in `crates/client`.
- Unified `LocomotionTarget` messaging in `crates/client` eliminating primitive boolean bit-bags from `KeyMotion`.
- Steerable Mounts & Domestication in `CONCEPT.md` Sections 3.2 and 4.5 specifying craftable saddles, pack bags, mounted combat, and 90° edge traversal for large fauna.
- Architecture & Interactive Fixtures section to `CONCEPT.md` specifying openable doors and windows with environmental sealing and access controls.
- Updated gameplay screenshot in `README.md` and `docs/images/gameplay.png`.

## [0.2.0] - 2026-10-11

### Added
- GitHub Actions workflow (`.github/workflows/release.yml`) building standalone Linux (`low-cube-linux`) and Windows (`low-cube-windows.exe`) executables published as GitHub Releases and workflow artifacts.
- Dedicated developer guide in `docs/DEVELOPMENT.md` covering setup, dependencies, execution, and controls.
- Pre-built binary download and direct execution instructions in `README.md`.
- Workflow rules for version increments and changelog updates upon `create git message` prompt in `AGENTS.md`.

### Changed
- **Pure OOP Refactoring (Elegant Objects / Alan Kay)**:
  - Eliminated `normal()` getter on `Face` trait in favor of behavioral methods (`surface_up()`, `pull_direction()`, `constrain()`, `emit_surface()`).
  - Encapsulated `half_size` and `divisions` directly within `PlanarFace`, eliminating procedural parameter passing.
  - Replaced procedural data fields in `CubePlanet`, making it a pure composite of `Face` objects.
  - Removed `aspect_ratio()` getter from `PlatformSurface` trait; `render_frame` now takes `avatar: &dyn Avatar` directly ("Tell, Don't Ask").
  - Removed procedural matrix orchestration and data extraction in `GameSession::handle_window_event`.
  - Added `OrientationBasis::aligned` secondary constructor and `view_matrix_at` method to encapsulate coordinate alignment logic.
  - Renamed `KeyState` to `KeyMotion` to avoid passive data container semantics.
  - Added `ForwardPipeline::daylight()` secondary constructor to encapsulate sunlight direction and clear color without magic numbers.

## [0.1.0] - 2026-10-11

### Added
- Minimal runnable prototype for planetary voxel exploration in Rust and OpenGL 3.3.
- `crates/world`: Spherical-cubic planetary world body with multi-biome faces (`BiomedCubeWorld`).
- `crates/engine`: Forward graphics pipeline, shader compilation, and mesh batching.
- `crates/client`: First-person avatar navigation with surface-relative orientation, mouse look, and keyboard controls.
- Architecture and codebase rules enforced via Alan Kay and Yegor Bugayenko (*Elegant Objects*) principles in `AGENTS.md`.
