use glam::Vec3;
use world::MeshTarget;
use crate::attire::LimbFrame;
use crate::holo_slate::{DaylightInk, SlabInk, TabletInk};
use super::super::HeldRelic;

/// Expanse technical dossier describing what a component is and what role it serves (`3` private fields).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RelicDossier {
    classification: &'static str,
    nature: &'static str,
    purpose: &'static str,
}

impl RelicDossier {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(classification: &'static str, nature: &'static str, purpose: &'static str) -> Self {
        Self { classification, nature, purpose }
    }

    /// Authoritative single-source-of-truth specification for every Space-Age component and tool.
    pub const fn for_relic(relic: HeldRelic) -> Self {
        if let Some(entry) = super::cabin_dossiers::CabinDossierCatalog::lookup(relic) {
            return entry;
        }
        match relic {
            HeldRelic::EmptyPalm => Self::new(
                "STANDBY",
                "Unassigned cargo bay slot.",
                "Select any occupied slot to inspect or equip.",
            ),
            HeldRelic::QuarriedStone => Self::new(
                "MINERAL",
                "Dense quarried bedrock building block.",
                "Constructs heavy walls, foundations & craft parts.",
            ),
            HeldRelic::CoreDrill => Self::new(
                "EVA TOOL",
                "Industrial rotary core drill with quick-lock chuck.",
                "Mines regolith, stone, iron & copper ore with bits.",
            ),
            HeldRelic::CarbideBore => Self::new(
                "DRILL BIT",
                "Hardened carbide rotary bore bit for Core Drill.",
                "2x speed on stone/ore; cuts deep crust & alloy hull.",
            ),
            HeldRelic::PlasmaCutter => Self::new(
                "DRILL BIT",
                "Focused plasma cutter head for Core Drill chuck.",
                "Slices gold ore & armored titanium hull plating.",
            ),
            HeldRelic::CoatGun => Self::new(
                "EVA TOOL",
                "Electrostatic hull spray gun with pigment mixer.",
                "Blends 15 coats (Wheel color, MMB pick, R strip).",
            ),
            HeldRelic::SuitRadio => Self::new(
                "COMMS",
                "Short-range EVA suit transceiver unit.",
                "Relays voice & beacon links across vacuum EVA.",
            ),
            HeldRelic::ExcavatedEarth => Self::new(
                "MINERAL",
                "Compact regolith & topsoil terrain block.",
                "Backfills terrain, builds ramps & crafts nozzles.",
            ),
            HeldRelic::TimberBlock => Self::new(
                "ORGANIC",
                "Raw harvested planetary timber log.",
                "Refines into wood planks for early structures.",
            ),
            HeldRelic::PlankBlock => Self::new(
                "STRUCTURAL",
                "Milled lightweight timber plank block.",
                "Builds light frames, decks, cranes & rover seats.",
            ),
            HeldRelic::CrustBlock => Self::new(
                "MINERAL",
                "Deep-strata titanium-bearing planetary crust.",
                "Smelts with iron ore into aerospace titanium.",
            ),
            HeldRelic::CantileverCrane => Self::new(
                "SHIPYARD",
                "Rotating cantilevered shipyard assembly boom.",
                "Suspends & releases custom spacecraft hulls.",
            ),
            HeldRelic::SteeringWheel => Self::new(
                "FLIGHT DECK",
                "Mechanical cockpit helm & yaw steering column.",
                "Steers rovers & releases ships from crane rigs.",
            ),
            HeldRelic::AircraftEngine => Self::new(
                "PROPULSION",
                "Atmospheric turbine propulsion unit.",
                "Generates forward thrust for surface & air craft.",
            ),
            HeldRelic::FlightConsole => Self::new(
                "FLIGHT DECK",
                "Avionics gyro & orbital telemetry deck.",
                "Stabilizes pitch/roll & enables RCS attitude.",
            ),
            HeldRelic::CarWheel => Self::new(
                "MOBILITY",
                "All-terrain motorized suspension wheel.",
                "Provides ground traction & rolling rover drive.",
            ),
            HeldRelic::FieldCamera => Self::new(
                "OPTICS",
                "Deployable tripod optical survey camera.",
                "Captures live surface feeds & field polaroids.",
            ),
            HeldRelic::PedalCluster => Self::new(
                "FLIGHT DECK",
                "Dual throttle & brake floor pedal assembly.",
                "Controls forward acceleration & rover braking.",
            ),
            HeldRelic::CopperOre => Self::new(
                "RAW ORE",
                "Conductive raw copper mineral deposit.",
                "Crafts wiring, avionics, beacons & tool coils.",
            ),
            HeldRelic::IronOre => Self::new(
                "RAW ORE",
                "Ferrous metallic ore mined from rock veins.",
                "Smelts into titanium billets, engines & machines.",
            ),
            HeldRelic::GoldOre => Self::new(
                "RAW ORE",
                "High-density conductive gold mineral ore.",
                "Builds flight consoles, torches & laser optics.",
            ),
            HeldRelic::RocketNozzle => Self::new(
                "PROPULSION",
                "Gimbaled chemical rocket thrust nozzle.",
                "Delivers high-impulse lift & vernier thrust.",
            ),
            HeldRelic::RocketCamera => Self::new(
                "OPTICS",
                "Hull-mounted exterior telemetry camera pod.",
                "Streams docking & landing sightlines to cockpit.",
            ),
            HeldRelic::VehicleBlueprint => Self::new(
                "SHIPYARD",
                "Holographic craft schematic storage cube.",
                "Captures & projects saved vessel blueprints.",
            ),
            HeldRelic::FusionTorch => Self::new(
                "PROPULSION",
                "High-Isp Epstein-class fusion torch drive.",
                "Sustains interplanetary high-G orbital burns.",
            ),
            HeldRelic::SpawnStone => Self::new(
                "SANCTUARY",
                "Quantum-locked sanctuary arrival plinth.",
                "Anchors survivor respawn coordinates on-world.",
            ),
            HeldRelic::TitaniumHull => Self::new(
                "HULL ARMOR",
                "Lightweight titanium-alloy aerospace plating.",
                "Builds airtight ship hulls & orbital frames.",
            ),
            HeldRelic::AlloyHull => Self::new(
                "HULL ARMOR",
                "Smooth riveted aerospace alloy skin plating.",
                "Builds clean UNN & Belt hulls from terrestrial ore.",
            ),
            HeldRelic::CarbonSilicate => Self::new(
                "HULL ARMOR",
                "Woven carbon-silicate thermal shield lattice.",
                "Protects hulls & fins against reentry heat.",
            ),
            HeldRelic::VitrifiedBasalt => Self::new(
                "FOUNDATION",
                "Plasma-fused glassy basalt launchpad slab.",
                "Resists rocket exhaust on heavy landing pads.",
            ),
            HeldRelic::BlackBoxPod => Self::new(
                "FORENSICS",
                "Armored flight-recorder telemetry capsule.",
                "Logs & exports crash data and mission dossiers.",
            ),
            HeldRelic::LaserBeacon => Self::new(
                "ORBITAL NAV",
                "High-power vertical optical orbital beacon.",
                "Marks landing zones visible from high orbit.",
            ),
            HeldRelic::TitaniumBillet => Self::new(
                "REFINED ALLOY",
                "Refined aerospace-grade titanium ingot.",
                "Forges titanium hull plates & EVA Core Drills.",
            ),
            HeldRelic::ArcFurnace => Self::new(
                "FABRICATION",
                "High-temp 2x2x3 electric & vacuum arc smelter.",
                "Click empty-handed to smelt alloys & titanium.",
            ),
            HeldRelic::AssemblyBench => Self::new(
                "FABRICATION",
                "Precision 2x1x2 mechanical fabrication bench.",
                "Assembles complex avionics & ship components.",
            ),
            HeldRelic::ElectrolysisPlant => Self::new(
                "LIFE SUPPORT",
                "Industrial 2x2x3 ice & gas splitter plant.",
                "Produces breathable O2 & rocket propellant.",
            ),
            HeldRelic::AirlockChamber => Self::new(
                "HABITATION",
                "Walkable 2x2x4 pressurized hull airlock.",
                "Seals ship & outpost entries against vacuum.",
            ),
            HeldRelic::PhosphorConsole => Self::new(
                "FLIGHT DECK",
                "Dual-screen 2x2x2 phosphor nav terminal.",
                "Plots solar transfers & monitors ship telemetry.",
            ),
            HeldRelic::DockingRing => Self::new(
                "HABITATION",
                "Standard 2x2x1 magnetic orbital docking collar.",
                "Couples spacecraft & stations for crew transfer.",
            ),
            HeldRelic::CrewBerth => Self::new(
                "HABITATION",
                "Compact 2x4x2 zero-G crew sleeping cabin.",
                "Houses & anchors crew aboard long-range ships.",
            ),
            HeldRelic::PropulsionBell => Self::new(
                "PROPULSION",
                "Scalable main engine exhaust expansion bell.",
                "Scales primary thruster output to hull mass.",
            ),
            HeldRelic::PropellantTank => Self::new(
                "PROPULSION",
                "Scalable cryogenic reaction-mass storage tank.",
                "Stores fuel for sustained orbital maneuvers.",
            ),
            HeldRelic::ThermalFin => Self::new(
                "THERMAL",
                "Scalable radiative hull heat-rejection fin.",
                "Dissipates waste heat from fusion & reactors.",
            ),
            _ => Self::new("UTILITY", "Spacecraft bulkhead fixture.", "Mounted onboard."),
        }
    }
    /// Emits the Expanse obsidian dossier classification, nature, and role onto the inventory viewport frame.
    pub fn emit_inventory_dossier(&self, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        let class_line = format!("CLASS // {}", self.classification);
        SlabInk::body(Vec3::new(1.0, 0.68, 0.26)).left(&class_line, -0.278, 0.038, frame, target);
        SlabInk::dossier(Vec3::new(1.0, 0.66, 0.24)).left("WHAT", -0.278, -0.011, frame, target);
        SlabInk::dossier(Vec3::new(0.96, 0.99, 1.0)).left(self.nature, -0.220, -0.011, frame, target);
        SlabInk::dossier(Vec3::new(0.34, 0.96, 1.0)).left("ROLE", -0.278, -0.037, frame, target);
        SlabInk::dossier(Vec3::new(0.78, 0.96, 1.0)).left(self.purpose, -0.220, -0.037, frame, target);
    }

    /// Emits the compact two-line specification brief inside the Crafting Glass Slate's preview well.
    pub fn emit_slate_brief(&self, center_x: f32, top_y: f32, slate: &LimbFrame, target: &mut dyn MeshTarget) {
        DaylightInk::new(SlabInk::brief(Vec3::new(0.92, 0.97, 1.0))).center(self.nature, center_x, top_y, slate, target);
        DaylightInk::new(SlabInk::brief(Vec3::new(0.66, 0.92, 1.0))).center(self.purpose, center_x, top_y - 0.017, slate, target);
    }

    #[cfg(test)]
    pub(crate) fn audit<T>(&self, inspector: impl FnOnce(&str, &str, &str) -> T) -> T { inspector(self.classification, self.nature, self.purpose) }
}
