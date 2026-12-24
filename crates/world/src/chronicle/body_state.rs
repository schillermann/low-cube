use crate::grid_body::BodyMotion;
use crate::relief::{CraftIdentity, CraftPose};
use crate::wire_vector::{WireSlice, WireVector};
use super::brick_delta::BrickDelta;

/// Serializable `GridBody` snapshot uniting identity, 6-DOF `BodyMotion`, docking parent, and LZ4 `BrickDelta`s (`4` fields).
#[derive(Clone, Debug, PartialEq)]
pub struct GridBodyState {
    identity: CraftIdentity,
    motion: BodyMotion,
    docked_to: Option<CraftIdentity>,
    bricks: Vec<BrickDelta>,
}

impl GridBodyState {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(
        identity: CraftIdentity,
        motion: BodyMotion,
        docked_to: Option<CraftIdentity>,
        bricks: Vec<BrickDelta>,
    ) -> Self {
        Self { identity, motion, docked_to, bricks }
    }

    pub const fn identity(&self) -> CraftIdentity {
        self.identity
    }

    pub const fn motion(&self) -> BodyMotion {
        self.motion
    }

    pub const fn docked_to(&self) -> Option<CraftIdentity> {
        self.docked_to
    }

    pub fn bricks(&self) -> &[BrickDelta] {
        &self.bricks
    }

    pub fn translated_by(&self, shift: glam::Vec3) -> Self {
        let next_motion = self.motion.with_pose(
            self.motion.pose().with_origin(self.motion.pose().origin() + shift),
        );
        Self::new(self.identity, next_motion, self.docked_to, self.bricks.clone())
    }

    pub fn inscribe(&self, out: &mut Vec<u8>) {
        self.identity.inscribe(out);
        self.motion.pose().inscribe(out);
        WireVector::new(self.motion.linear_vel()).inscribe(out);
        WireVector::new(self.motion.angular_vel()).inscribe(out);
        WireVector::new(self.motion.proper_accel()).inscribe(out);
        match self.docked_to {
            Some(host) => {
                out.push(1);
                host.inscribe(out);
            }
            None => out.push(0),
        }
        let count = self.bricks.len().min(u16::MAX as usize) as u16;
        out.extend_from_slice(&count.to_le_bytes());
        for delta in self.bricks.iter().take(usize::from(count)) {
            delta.inscribe(out);
        }
    }

    pub const MIN_WIRE_BYTES: usize = 8 + CraftPose::WIRE_BYTES + 36 + 1 + 2;

    pub fn decode(bytes: &[u8]) -> Option<(Self, usize)> {
        if bytes.len() < Self::MIN_WIRE_BYTES {
            return None;
        }
        let p_end = 8 + CraftPose::WIRE_BYTES;
        let (identity, _) = CraftIdentity::decode(&bytes[0..8])?;
        let (pose, _) = CraftPose::decode(&bytes[8..p_end])?;
        let linear_vel = WireSlice::new(&bytes[p_end..p_end + 12]).vec3()?;
        let angular_vel = WireSlice::new(&bytes[p_end + 12..p_end + 24]).vec3()?;
        let proper_accel = WireSlice::new(&bytes[p_end + 24..p_end + 36]).vec3()?;
        let motion = BodyMotion::new(pose, linear_vel, angular_vel, proper_accel);
        let mut cursor = p_end + 36;
        let docked_to = match *bytes.get(cursor)? {
            0 => {
                cursor += 1;
                None
            }
            1 if bytes.len() >= cursor + 9 => {
                let (host, _) = CraftIdentity::decode(&bytes[cursor + 1..cursor + 9])?;
                cursor += 9;
                Some(host)
            }
            _ => return None,
        };
        if bytes.len() < cursor + 2 {
            return None;
        }
        let count = u16::from_le_bytes([bytes[cursor], bytes[cursor + 1]]) as usize;
        cursor += 2;
        if count > 4_096 {
            return None;
        }
        let mut bricks = Vec::with_capacity(count.min(64));
        for _ in 0..count {
            let (delta, used) = BrickDelta::decode(&bytes[cursor..])?;
            bricks.push(delta);
            cursor += used;
        }
        Some((Self::new(identity, motion, docked_to, bricks), cursor))
    }
}
