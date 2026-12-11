use glam::Vec3;
use crate::{AimedFace, BlockMedium, GridCell};
use super::RadioChannel;

const KEY_SCALE: f32 = 8.0; // 0.125 m quantization for drift-free cell matching
const PULSE_DURATION_SECS: f32 = 0.68;

/// Quantized world-space endpoint of a wireless signal link (`4` fields).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SignalNode {
    key: [i32; 3],
    center: Vec3,
    normal: Vec3,
    medium: BlockMedium,
}

impl SignalNode {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(key: [i32; 3], center: Vec3, normal: Vec3, medium: BlockMedium) -> Self {
        Self { key, center, normal, medium }
    }

    /// Secondary constructor resolving a block center node from an `AimedFace`.
    pub fn from_aimed_face(face: AimedFace) -> Self {
        face.transfer(|face_center, normal, _, medium| {
            let center = face_center - normal * AimedFace::HALF_SPAN;
            let key = quantize(center);
            Self::new(key, center, normal, medium)
        })
    }

    /// Secondary constructor for a known world-space block center and outward normal.
    pub fn at_center(center: Vec3, normal: Vec3, medium: BlockMedium) -> Self {
        Self::new(quantize(center), center, normal.normalize_or_zero(), medium)
    }

    pub const fn same_cell(self, other: Self) -> bool {
        self.key[0] == other.key[0] && self.key[1] == other.key[1] && self.key[2] == other.key[2]
    }

    pub const fn center(self) -> Vec3 {
        self.center
    }

    pub const fn normal(self) -> Vec3 {
        self.normal
    }

    pub const fn medium(self) -> BlockMedium {
        self.medium
    }

    pub const fn button_node(self) -> bool {
        matches!(self.medium, BlockMedium::SignalButton)
    }

    pub const fn switchable(self) -> bool {
        self.medium.switchable_target()
    }

    pub const fn half_extent(self) -> f32 {
        GridCell::SPAN * 0.5
    }
}

/// Directed wireless channel binding a `SignalButton` to a switchable target block (`4` fields).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SignalLink {
    button: SignalNode,
    target: SignalNode,
    channel: RadioChannel,
    active: bool,
}

impl SignalLink {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(button: SignalNode, target: SignalNode, channel: RadioChannel, active: bool) -> Self {
        Self { button, target, channel, active }
    }

    pub const fn button(self) -> SignalNode {
        self.button
    }

    pub const fn target(self) -> SignalNode {
        self.target
    }

    pub const fn channel(self) -> RadioChannel {
        self.channel
    }

    pub const fn active(self) -> bool {
        self.active
    }

    pub const fn with_active(self, active: bool) -> Self {
        Self::new(self.button, self.target, self.channel, active)
    }

    pub const fn matches_pair(self, button: SignalNode, target: SignalNode) -> bool {
        self.button.same_cell(button) && self.target.same_cell(target)
    }
}

/// Transient animated wireless radio ping wave traveling from button to target (`4` fields).
#[derive(Clone, Copy, Debug)]
pub struct RadioPulse {
    origin: Vec3,
    destination: Vec3,
    channel: RadioChannel,
    progress: f32,
}

impl RadioPulse {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: Vec3, destination: Vec3, channel: RadioChannel, progress: f32) -> Self {
        Self { origin, destination, channel, progress }
    }

    pub const fn launched(origin: Vec3, destination: Vec3, channel: RadioChannel) -> Self {
        Self::new(origin, destination, channel, 0.0)
    }

    pub fn advance(&mut self, dt: f32) {
        self.progress += dt.max(0.0) / PULSE_DURATION_SECS;
    }

    pub fn finished(self) -> bool {
        self.progress >= 1.0
    }

    pub const fn origin(self) -> Vec3 {
        self.origin
    }

    pub const fn destination(self) -> Vec3 {
        self.destination
    }

    pub const fn channel(self) -> RadioChannel {
        self.channel
    }

    pub const fn progress(self) -> f32 {
        self.progress
    }
}

fn quantize(pos: Vec3) -> [i32; 3] {
    [
        (pos.x * KEY_SCALE).round() as i32,
        (pos.y * KEY_SCALE).round() as i32,
        (pos.z * KEY_SCALE).round() as i32,
    ]
}
