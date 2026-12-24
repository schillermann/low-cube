use glam::Vec3;
use crate::{Callsign, CosmicFrame};
use super::{SatchelManifest, SurvivorLocus, SurvivorStance};

/// Persistent survivor checkpoint uniting `SurvivorLocus`, `SatchelManifest`, and `Callsign` (`3` fields).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SurvivorRecord {
    locus: SurvivorLocus,
    manifest: SatchelManifest,
    callsign: Callsign,
}

impl SurvivorRecord {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn at_locus(
        locus: SurvivorLocus,
        manifest: SatchelManifest,
        callsign: Callsign,
    ) -> Self {
        Self { locus, manifest, callsign }
    }

    /// Secondary constructor for a pedestrian checkpoint with callsign.
    pub const fn with_callsign(
        frame: CosmicFrame,
        position: Vec3,
        manifest: SatchelManifest,
        callsign: Callsign,
    ) -> Self {
        Self::at_locus(SurvivorLocus::pedestrian(frame, position), manifest, callsign)
    }

    /// Secondary constructor initializing an unnamed pedestrian checkpoint.
    pub const fn new(frame: CosmicFrame, position: Vec3, manifest: SatchelManifest) -> Self {
        Self::with_callsign(frame, position, manifest, Callsign::unnamed())
    }

    pub const fn locus(&self) -> SurvivorLocus {
        self.locus
    }

    pub const fn frame(&self) -> CosmicFrame {
        self.locus.frame()
    }

    pub const fn position(&self) -> Vec3 {
        self.locus.position()
    }

    pub const fn stance(&self) -> SurvivorStance {
        self.locus.stance()
    }

    /// Dispatches this checkpoint's persisted berth stance to `port` ("Tell, Don't Ask").
    pub fn enact_stance<P: super::StancePort>(&self, port: &mut P) {
        self.locus.enact_stance(port);
    }

    pub const fn manifest(&self) -> SatchelManifest {
        self.manifest
    }

    pub const fn callsign(&self) -> Callsign {
        self.callsign
    }

    /// Reports whether this checkpoint changed manifest, callsign, stance, frame, or moved beyond `min_dist_sq`.
    pub fn diverged_from(&self, previous: &Self, min_dist_sq: f32) -> bool {
        self.manifest != previous.manifest
            || self.callsign != previous.callsign
            || self.locus.diverged_from(&previous.locus, min_dist_sq)
    }

    pub const fn with_locus(self, frame: CosmicFrame, position: Vec3) -> Self {
        Self::at_locus(
            SurvivorLocus::new(frame, position, self.locus.stance()),
            self.manifest,
            self.callsign,
        )
    }

    pub const fn with_manifest(self, manifest: SatchelManifest) -> Self {
        Self::at_locus(self.locus, manifest, self.callsign)
    }

    pub const fn renamed(self, callsign: Callsign) -> Self {
        Self::at_locus(self.locus, self.manifest, callsign)
    }

    pub fn inscribe_roster_entry(&self, short_tag: &str, pubkey_hex: &str, out: &mut String) {
        let name = if self.callsign.present() {
            self.callsign.as_str()
        } else {
            "unnamed"
        };
        let locus = match self.locus.frame() {
            CosmicFrame::Body(id) => format!("body_{}", id.raw_code()),
            CosmicFrame::BeltAsteroid { id, .. } => format!("belt_rock_{}", id.raw_code()),
            CosmicFrame::DeepSpace(sec) => format!("deep_space_{}_{}_{}", sec[0], sec[1], sec[2]),
        };
        let pos = self.locus.position();
        out.push_str(&format!(
            "\n[survivor.{short_tag}]\nname = \"{name}\"\nidentity_pub = \"{pubkey_hex}\"\nframe = \"{locus}\"\nposition = [{:.2}, {:.2}, {:.2}]\nitems = \"{}\"\n",
            pos.x,
            pos.y,
            pos.z,
            self.manifest.inventory_summary(),
        ));
        if self.manifest.suit_rig().any_equipped() {
            out.push_str(&format!("rig = \"{}\"\n", self.manifest.suit_rig().roster_summary()));
        }
        self.locus.stance().inscribe_roster_line(out);
    }

    pub fn inscribe(&self, out: &mut Vec<u8>) {
        self.locus.frame().inscribe(out);
        let pos = self.locus.position();
        for c in [pos.x, pos.y, pos.z] {
            out.extend_from_slice(&c.to_le_bytes());
        }
        self.manifest.inscribe_sparse(out);
        self.callsign.inscribe(out);
        self.locus.stance().inscribe(out);
    }

    pub fn decode(bytes: &[u8]) -> Option<(Self, usize)> {
        let (frame, f_used) = CosmicFrame::decode(bytes)?;
        if bytes.len() < f_used + 12 {
            return None;
        }
        let px = f32::from_le_bytes(bytes[f_used..f_used + 4].try_into().ok()?);
        let py = f32::from_le_bytes(bytes[f_used + 4..f_used + 8].try_into().ok()?);
        let pz = f32::from_le_bytes(bytes[f_used + 8..f_used + 12].try_into().ok()?);
        let position = Vec3::new(px, py, pz);
        if !position.is_finite() {
            return None;
        }
        let (manifest, m_used) = SatchelManifest::decode_sparse(&bytes[f_used + 12..])?;
        let manifest_end = f_used + 12 + m_used;
        let (callsign, c_used) = Callsign::decode(&bytes[manifest_end..])?;
        let callsign_end = manifest_end + c_used;
        let (stance, s_used) = SurvivorStance::decode_trailing(&bytes[callsign_end..]);
        let locus = SurvivorLocus::new(frame, position, stance);
        Some((Self::at_locus(locus, manifest, callsign), callsign_end + s_used))
    }
}

/// Polymorphic server welcome assignment distinguishing fresh starter kits from restored survivor checkpoints.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SurvivorWelcome {
    FreshKit(SatchelManifest),
    Restored(SurvivorRecord),
}

impl SurvivorWelcome {
    pub const fn manifest(&self) -> SatchelManifest {
        match *self {
            Self::FreshKit(m) => m,
            Self::Restored(r) => r.manifest(),
        }
    }

    pub const fn restored_record(&self) -> Option<SurvivorRecord> {
        match *self {
            Self::FreshKit(_) => None,
            Self::Restored(r) => Some(r),
        }
    }

    pub fn inscribe(&self, out: &mut Vec<u8>) {
        match *self {
            Self::FreshKit(m) => {
                out.push(1);
                m.inscribe_sparse(out);
            }
            Self::Restored(r) => {
                out.push(2);
                r.inscribe(out);
            }
        }
    }

    pub fn decode(bytes: &[u8]) -> Option<(Self, usize)> {
        let tag = *bytes.first()?;
        match tag {
            1 => {
                let (m, used) = SatchelManifest::decode_sparse(&bytes[1..])?;
                Some((Self::FreshKit(m), 1 + used))
            }
            2 => {
                let (r, used) = SurvivorRecord::decode(&bytes[1..])?;
                Some((Self::Restored(r), 1 + used))
            }
            _ => None,
        }
    }
}
