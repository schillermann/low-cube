use super::super::HeldRelic;
use super::dossier::RelicDossier;

/// Cabin fixture, stowage, and pigment dossier catalog (`0` fields).
pub(super) struct CabinDossierCatalog;

impl CabinDossierCatalog {
    pub(super) const fn lookup(relic: HeldRelic) -> Option<RelicDossier> {
        match relic {
            HeldRelic::ArmoredViewport => Some(RelicDossier::new(
                "FLIGHT DECK",
                "Recessed MCRN tactical armored visor bulkhead.",
                "Seals cockpit noses with shielded forward optics.",
            )),
            HeldRelic::LandingLeg => Some(RelicDossier::new(
                "LANDING GEAR",
                "Retractable hydraulic rocket landing strut.",
                "Press G in flight to fold or deploy gear.",
            )),
            HeldRelic::CockpitHatch => Some(RelicDossier::new(
                "FLIGHT DECK",
                "MCRN octagonal mag-clamp airlock & docking lintel.",
                "Cycle from inner or outer jamb panel (F / RMB).",
            )),
            HeldRelic::UnnHatch => Some(RelicDossier::new(
                "FLIGHT DECK",
                "UNN ceramic dual-jaw umbilical airlock & lintel.",
                "Cycle from inner or outer jamb panel (F / RMB).",
            )),
            HeldRelic::BelterHatch => Some(RelicDossier::new(
                "FLIGHT DECK",
                "Tycho bayonet hard-point airlock & docking lintel.",
                "Cycle from inner or outer jamb panel (F / RMB).",
            )),
            HeldRelic::CommercialHatch => Some(RelicDossier::new(
                "FLIGHT DECK",
                "Commercial arrestor-plate & catch-hook airlock.",
                "Cycle from inner or outer jamb panel (F / RMB).",
            )),
            HeldRelic::BoardingLadder => Some(RelicDossier::new(
                "ACCESS",
                "Static 0.5m exterior climbing ladder segment.",
                "Stack per block along hull; walk up to climb.",
            )),
            HeldRelic::CrashCouch => Some(RelicDossier::new(
                "FLIGHT DECK",
                "Gimbaled high-G Expanse acceleration crash couch.",
                "Reclines under Epstein thrust; paintable per faction.",
            )),
            HeldRelic::CabinLight => Some(RelicDossier::new(
                "FLIGHT DECK",
                "Recessed MCRN cockpit LED status light strip.",
                "Shifts to crimson-amber alert during Epstein burns.",
            )),
            HeldRelic::CabinPanel => Some(RelicDossier::new(
                "FLIGHT DECK",
                "Recessed MCRN life-support bulkhead & zero-G rail.",
                "Mounts flush in hull walls without blocking aisles.",
            )),
            HeldRelic::WallDisplay => Some(RelicDossier::new(
                "SIGNAGE",
                "Programmable wall-mounted digital display screen.",
                "Mount on any block or hull; click empty-handed.",
            )),
            HeldRelic::CargoPod => Some(RelicDossier::new(
                "LOGISTICS",
                "Ribbed Expanse zero-G cargo crate (8-slot bay).",
                "Interact empty-handed to stow or retrieve cargo.",
            )),
            HeldRelic::CabinCabinet => Some(RelicDossier::new(
                "LOGISTICS",
                "Recessed 2.0m MCRN bulkhead cabinet (4-slot bay).",
                "Compact shipboard locker; holds half a Cargo Pod.",
            )),
            HeldRelic::SuitFoundry => Some(RelicDossier::new(
                "EVA FOUNDRY",
                "Dedicated EVA suit equipment fabrication bench.",
                "Interact empty-handed to craft Mag-Boots & Jetpack.",
            )),
            HeldRelic::ChromaSynth => Some(RelicDossier::new(
                "HULL COAT UNIT // CS-05",
                "2x2x3 vacuum-rated ceramic-polymer coating unit.",
                "Synthesizes 5 hull-coat cartridges from raw ore.",
            )),
            HeldRelic::MagBoots => Some(RelicDossier::new(
                "EVA GEAR",
                "Electromagnetic zero-G hull clamping boots.",
                "Equip in Inventory [EVA SUIT] to unlock [B] lock.",
            )),
            HeldRelic::EvaJetpack => Some(RelicDossier::new(
                "EVA GEAR",
                "Twin-nozzle cold-gas EVA thruster backpack (MMU).",
                "Equip in Inventory [EVA SUIT] for 0g flight boost.",
            )),
            HeldRelic::GCompressionVest => Some(RelicDossier::new(
                "EVA GEAR",
                "Pneumatic high-G torso compression rig.",
                "Equip in [EVA SUIT] to resist hard-burn G-forces.",
            )),
            HeldRelic::WeldTorch => Some(RelicDossier::new(
                "EVA ASSEMBLY",
                "Expanse handheld fastener driver & twin-jaw arc torch.",
                "Fastens plank frames, welds hull skeletons & repairs breaches.",
            )),
            HeldRelic::ArcCapacitor => Some(RelicDossier::new(
                "TORCH MK.II",
                "UNN high-current arc capacitor & cyan cooling shroud.",
                "Upgrades EVA Arc Torch to 1.6x speed & 1.35x cooling.",
            )),
            HeldRelic::PlasmaManifold => Some(RelicDossier::new(
                "TORCH MK.III",
                "MCRN twin plasma manifold with vacuum heat-pipe collar.",
                "Upgrades EVA Arc Torch to 2.5x speed & 1.8x cooling.",
            )),
            HeldRelic::BlackPigment
            | HeldRelic::WhitePigment
            | HeldRelic::RedPigment
            | HeldRelic::OrangePigment
            | HeldRelic::YellowPigment
            | HeldRelic::BluePigment
            | HeldRelic::GreenPigment
            | HeldRelic::GreyPigment => Some(RelicDossier::new(
                "PIGMENT",
                "Pressurized spacecraft pigment canister.",
                "Fuels Coat Nozzle; consumed per painted block.",
            )),
            _ => None,
        }
    }
}
