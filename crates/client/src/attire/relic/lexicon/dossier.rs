use glam::Vec3;
use world::MeshTarget;
use crate::attire::LimbFrame;
use crate::menu::{HaloInkTarget, PixelStamp};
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
    pub const fn new(
        classification: &'static str,
        nature: &'static str,
        purpose: &'static str,
    ) -> Self {
        Self { classification, nature, purpose }
    }

    /// Authoritative single-source-of-truth specification for every Space-Age component and tool.
    pub const fn for_relic(relic: HeldRelic) -> Self {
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
            HeldRelic::RigWrench => Self::new(
                "EVA TOOL",
                "Handheld EVA Multi-Tool with holo-emitter deck.",
                "Excavates terrain & prints armed blueprints.",
            ),
            HeldRelic::CarbideBore => Self::new(
                "NOZZLE MOD",
                "Hardened carbide rotary bore muzzle attachment.",
                "Doubles Multi-Tool excavation speed on hard rock.",
            ),
            HeldRelic::PlasmaCutter => Self::new(
                "NOZZLE MOD",
                "Focused plasma arc nozzle for the Multi-Tool.",
                "Rapidly cuts dense crust, stone & metal blocks.",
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
            HeldRelic::CabinSeat => Self::new(
                "FLIGHT DECK",
                "Compact braced rover & shuttle cabin seat.",
                "Lets crew board & pilot mounted vehicles.",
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
                "Forges titanium hull plates & EVA Multi-Tools.",
            ),
            HeldRelic::ArcFurnace => Self::new(
                "FABRICATION",
                "High-temp 2x2x3 electric arc smelter unit.",
                "Refines raw ores & crust into alloy billets.",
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
            HeldRelic::PilotSeat => Self::new(
                "FLIGHT DECK",
                "Crash-couch 2x2x3 orbital command seat.",
                "Braces the pilot during high-G orbital burns.",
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
        }
    }

    /// Emits the Expanse obsidian dossier classification, nature, and role onto the inventory viewport frame.
    pub fn emit_inventory_dossier(&self, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        let mut ink = HaloInkTarget::daylight(target);
        let class_line = format!("CLASS // {}", self.classification);
        PixelStamp::new(0.00140, 0.00140, Vec3::new(1.0, 0.66, 0.24))
            .emit_left_on_frame(&class_line, -0.234, 0.036, 0.014, frame, &mut ink);

        PixelStamp::new(0.00145, 0.00145, Vec3::new(1.0, 0.64, 0.22))
            .emit_left_on_frame("WHAT", -0.234, -0.014, 0.014, frame, &mut ink);
        PixelStamp::new(0.00145, 0.00145, Vec3::new(0.92, 0.97, 1.0))
            .emit_left_on_frame(self.nature, -0.186, -0.014, 0.014, frame, &mut ink);

        PixelStamp::new(0.00145, 0.00145, Vec3::new(0.32, 0.94, 1.0))
            .emit_left_on_frame("ROLE", -0.234, -0.034, 0.014, frame, &mut ink);
        PixelStamp::new(0.00145, 0.00145, Vec3::new(0.68, 0.94, 1.0))
            .emit_left_on_frame(self.purpose, -0.186, -0.034, 0.014, frame, &mut ink);
    }

    /// Emits the compact two-line specification brief inside the Crafting Glass Slate's preview well.
    pub fn emit_slate_brief(
        &self,
        center_x: f32,
        top_y: f32,
        slate: &LimbFrame,
        target: &mut dyn MeshTarget,
    ) {
        let mut ink = HaloInkTarget::daylight(target);
        PixelStamp::new(0.00120, 0.00120, Vec3::new(0.92, 0.97, 1.0))
            .emit_on_frame(self.nature, center_x, top_y, 0.014, slate, &mut ink);
        PixelStamp::new(0.00120, 0.00120, Vec3::new(0.66, 0.92, 1.0))
            .emit_on_frame(self.purpose, center_x, top_y - 0.017, 0.014, slate, &mut ink);
    }

    #[cfg(test)]
    pub(crate) fn audit<T>(&self, inspector: impl FnOnce(&str, &str, &str) -> T) -> T {
        inspector(self.classification, self.nature, self.purpose)
    }
}
