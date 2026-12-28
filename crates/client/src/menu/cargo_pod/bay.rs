use glam::Vec3;
use world::{
    AimedFace, BlockMedium, CraftBlueprint, CraftIdentity, CraftPose, HullVolume, PlanetaryWorld,
    SatchelManifest, VesselSink, RELIC_SLOT_COUNT,
};

/// Persistent storage address for either a world-anchored block or a shipboard craft cabinet (`Copy + Eq + Hash`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CargoAnchor {
    World((i32, i32, i32)),
    Vessel(CraftIdentity, (i32, i32, i32)),
}

impl CargoAnchor {
    /// Secondary constructor anchoring a container at quantized `0.5 m` world-space coordinates.
    #[cfg(test)]
    pub const fn new(coords: (i32, i32, i32)) -> Self {
        Self::World(coords)
    }

    /// Secondary constructor anchoring a container inside a commissioned vessel's local grid.
    #[cfg(test)]
    pub const fn on_vessel(craft: CraftIdentity, local: (i32, i32, i32)) -> Self {
        Self::Vessel(craft, local)
    }

    /// Secondary constructor anchoring a container at quantized `0.5 m` world-space coordinates.
    pub fn from_world_point(point: Vec3) -> Self {
        let q = |v: f32| (v * 2.0).round() as i32;
        Self::World((q(point.x), q(point.y), q(point.z)))
    }

    pub fn from_aimed(face: AimedFace) -> Self {
        face.transfer(|center, normal, _, _| {
            let block_center = center - normal * AimedFace::HALF_SPAN;
            let q = |v: f32| (v * 2.0).round() as i32;
            Self::World((q(block_center.x), q(block_center.y), q(block_center.z)))
        })
    }

    /// Resolves a vessel-portable anchor when the aimed container belongs to a commissioned ship, else world coordinates.
    pub fn resolve_in_world(face: AimedFace, world: &dyn PlanetaryWorld) -> Self {
        struct VesselBlockProbe {
            world_pt: Vec3,
            found: Option<CargoAnchor>,
        }
        impl VesselSink for VesselBlockProbe {
            fn receive_vessel(&mut self, blueprint: &CraftBlueprint, pose: CraftPose) {
                if self.found.is_some() || !blueprint.identity().assigned() {
                    return;
                }
                let local = pose.local_point_of(self.world_pt);
                if HullVolume::new(blueprint).local_solid(local) {
                    let q = |v: f32| (v * 2.0).round() as i32;
                    self.found = Some(CargoAnchor::Vessel(
                        blueprint.identity(),
                        (q(local.x), q(local.y), q(local.z)),
                    ));
                }
            }
        }
        let block_center = face.transfer(|center, normal, _, _| center - normal * AimedFace::HALF_SPAN);
        let mut probe = VesselBlockProbe { world_pt: block_center, found: None };
        world.present_vessels_near(block_center, 32.0, &mut probe);
        probe.found.unwrap_or_else(|| Self::from_aimed(face))
    }

    pub fn same_footprint(self, other: Self) -> bool {
        match (self, other) {
            (Self::World((ax, ay, az)), Self::World((bx, by, bz))) => {
                (ax - bx).abs() <= 2 && (ay - by).abs() <= 3 && (az - bz).abs() <= 2
            }
            (Self::Vessel(ca, (ax, ay, az)), Self::Vessel(cb, (bx, by, bz))) => {
                ca == cb && (ax - bx).abs() <= 1 && (ay - by).abs() <= 4 && (az - bz).abs() <= 1
            }
            _ => false,
        }
    }

    pub fn format_key(self) -> String {
        match self {
            Self::World((x, y, z)) => format!("{x}_{y}_{z}"),
            Self::Vessel(craft, (x, y, z)) => {
                let mut hex = String::with_capacity(16);
                craft.inscribe_hex(&mut hex);
                format!("ship_{hex}_{x}_{y}_{z}")
            }
        }
    }

    pub fn parse_key(raw: &str) -> Option<Self> {
        let trimmed = raw.trim();
        if let Some(rest) = trimmed.strip_prefix("ship_") {
            let mut parts = rest.split('_');
            let craft = u64::from_str_radix(parts.next()?, 16).ok().map(CraftIdentity::new)?;
            let x = parts.next()?.parse::<i32>().ok()?;
            let y = parts.next()?.parse::<i32>().ok()?;
            let z = parts.next()?.parse::<i32>().ok()?;
            return parts.next().is_none().then_some(Self::Vessel(craft, (x, y, z)));
        }
        let mut parts = trimmed.split('_');
        let x = parts.next()?.parse::<i32>().ok()?;
        let y = parts.next()?.parse::<i32>().ok()?;
        let z = parts.next()?.parse::<i32>().ok()?;
        parts.next().is_none().then_some(Self::World((x, y, z)))
    }
}

/// Polymorphic container class distinguishing full `CargoPod` crates (`8` slots) from compact `CabinCabinet` lockers (`4` slots).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StorageKind {
    CargoPod,
    CabinCabinet,
}

impl StorageKind {
    pub const fn from_medium(medium: BlockMedium) -> Option<Self> {
        match medium {
            BlockMedium::CargoPod => Some(Self::CargoPod),
            BlockMedium::CabinCabinet => Some(Self::CabinCabinet),
            _ => None,
        }
    }

    /// Maximum distinct item stacks accommodated by this container (`8` for `CargoPod`, `4` for `CabinCabinet`).
    pub const fn slot_limit(self) -> usize {
        match self {
            Self::CargoPod => 8,
            Self::CabinCabinet => 4,
        }
    }

    pub const fn header_title(self) -> &'static str {
        match self {
            Self::CargoPod => "CARGO POD",
            Self::CabinCabinet => "CABIN CABINET",
        }
    }

    pub const fn column_title(self) -> &'static str {
        match self {
            Self::CargoPod => "CARGO POD",
            Self::CabinCabinet => "CABIN LOCKER",
        }
    }

    pub const fn short_tag(self) -> &'static str {
        match self {
            Self::CargoPod => "POD",
            Self::CabinCabinet => "LOCKER",
        }
    }

    pub const fn accent(self) -> Vec3 {
        match self {
            Self::CargoPod => Vec3::new(0.24, 0.88, 1.00),
            Self::CabinCabinet => Vec3::new(0.96, 0.52, 0.18),
        }
    }

    pub fn occupied_slots(manifest: &SatchelManifest) -> usize {
        (1..RELIC_SLOT_COUNT)
            .filter(|&c| manifest.count_of(c as u8) > 0)
            .count()
    }
}

/// Active opened storage target binding its persistent `CargoAnchor` and `StorageKind` (`2` fields).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OpenStorage {
    anchor: CargoAnchor,
    kind: StorageKind,
}

impl OpenStorage {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(anchor: CargoAnchor, kind: StorageKind) -> Self {
        Self { anchor, kind }
    }

    pub const fn anchor(self) -> CargoAnchor {
        self.anchor
    }

    pub const fn kind(self) -> StorageKind {
        self.kind
    }
}
