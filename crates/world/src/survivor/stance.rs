use glam::Vec3;
use crate::{CosmicFrame, CraftIdentity};

const STANCE_MAGIC: u8 = 0x53;

/// Narrow Tell-Don't-Ask receiver accepting a restored `SurvivorStance` without external enum branching.
pub trait StancePort {
    fn stand_pedestrian(&mut self);
    fn occupy_helm(&mut self, craft: CraftIdentity, optic_channel: u8, near: Vec3);
}

/// Polymorphic persisted survivor berth stance eliminating nullable `Option<CraftIdentity>` fields.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SurvivorStance {
    Pedestrian,
    Helmed { craft: CraftIdentity, optic_channel: u8 },
}

impl SurvivorStance {
    /// Secondary constructor for a helmed cockpit/exterior-camera berth.
    pub const fn helmed(craft: CraftIdentity, optic_channel: u8) -> Self {
        if craft.assigned() {
            Self::Helmed { craft, optic_channel }
        } else {
            Self::Pedestrian
        }
    }

    /// Dispatches this stance to `port` via polymorphism ("Tell, Don't Ask").
    pub fn enact_on<P: StancePort>(&self, near: Vec3, port: &mut P) {
        match *self {
            Self::Pedestrian => port.stand_pedestrian(),
            Self::Helmed { craft, optic_channel } => port.occupy_helm(craft, optic_channel, near),
        }
    }

    pub fn inscribe(&self, out: &mut Vec<u8>) {
        if let Self::Helmed { craft, optic_channel } = *self {
            out.push(STANCE_MAGIC);
            out.push(1);
            craft.inscribe(out);
            out.push(optic_channel);
        }
    }

    /// Decodes an optional trailing stance record, defaulting legacy checkpoints cleanly to `Pedestrian`.
    pub fn decode_trailing(bytes: &[u8]) -> (Self, usize) {
        if bytes.len() >= 11 && bytes[0] == STANCE_MAGIC && bytes[1] == 1 {
            if let Some((craft, used)) = CraftIdentity::decode(&bytes[2..]) {
                let optic_channel = bytes[2 + used];
                return (Self::helmed(craft, optic_channel), 2 + used + 1);
            }
        }
        (Self::Pedestrian, 0)
    }

    pub fn inscribe_roster_line(&self, out: &mut String) {
        if let Self::Helmed { craft, optic_channel } = *self {
            out.push_str("berth = \"helmed:");
            craft.inscribe_hex(out);
            out.push_str(&format!(":cam{optic_channel}\"\n"));
        }
    }
}

/// Persisted spatial anchor uniting Hill-bubble `CosmicFrame`, local `Vec3`, and `SurvivorStance` (`3` fields).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SurvivorLocus {
    frame: CosmicFrame,
    position: Vec3,
    stance: SurvivorStance,
}

impl SurvivorLocus {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(frame: CosmicFrame, position: Vec3, stance: SurvivorStance) -> Self {
        Self { frame, position, stance }
    }

    /// Secondary constructor for a planetary or EVA pedestrian locus.
    pub const fn pedestrian(frame: CosmicFrame, position: Vec3) -> Self {
        Self::new(frame, position, SurvivorStance::Pedestrian)
    }

    /// Secondary constructor for a helmed spacecraft cockpit or exterior-camera locus.
    pub const fn helmed(
        frame: CosmicFrame,
        position: Vec3,
        craft: CraftIdentity,
        optic_channel: u8,
    ) -> Self {
        Self::new(frame, position, SurvivorStance::helmed(craft, optic_channel))
    }

    pub const fn frame(&self) -> CosmicFrame {
        self.frame
    }

    pub const fn position(&self) -> Vec3 {
        self.position
    }

    pub const fn stance(&self) -> SurvivorStance {
        self.stance
    }

    /// Dispatches this locus's persisted berth stance to `port` ("Tell, Don't Ask").
    pub fn enact_stance<P: StancePort>(&self, port: &mut P) {
        self.stance.enact_on(self.position, port);
    }

    /// Reports whether this locus changed frame, berth stance, or moved at least `min_dist_sq` from `previous`.
    pub fn diverged_from(&self, previous: &Self, min_dist_sq: f32) -> bool {
        self.frame != previous.frame
            || self.stance != previous.stance
            || (self.position - previous.position).length_squared() >= min_dist_sq
    }
}
