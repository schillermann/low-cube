use crate::{AimedFace, BlockMedium, MeshTarget, WorldEarthworks};
use super::visuals::{ChannelBadge, SignalProjection, XrayBeacon};
use super::{RadioChannel, SignalCommand, SignalLink, SignalMotion, SignalNode};

/// Polymorphic wireless pairing state avoiding `Option` for half-born state.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PairingState {
    Idle,
    Armed {
        button: SignalNode,
        channel: RadioChannel,
    },
}

/// Outcome of a wireless pairing interaction (`KeyV`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PairingOutcome {
    Armed(RadioChannel),
    Linked(RadioChannel),
    Unlinked(RadioChannel),
    Cancelled,
    Ignored,
}

/// Wireless radio-channel signal relay managing 1:N button→target links and Variant-4 telemetry visuals (`4` fields).
#[derive(Clone, Debug)]
pub struct SignalRelay {
    links: Vec<SignalLink>,
    pairing: PairingState,
    next_channel: u8,
    motion: SignalMotion,
}

impl SignalRelay {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(
        links: Vec<SignalLink>,
        pairing: PairingState,
        next_channel: u8,
        motion: SignalMotion,
    ) -> Self {
        Self { links, pairing, next_channel, motion }
    }

    /// Secondary constructor initializing an empty wireless relay.
    pub const fn empty() -> Self {
        Self::new(Vec::new(), PairingState::Idle, 0, SignalMotion::empty())
    }

    pub fn link_count(&self) -> usize {
        self.links.len()
    }

    pub fn active_pulse_count(&self) -> usize {
        self.motion.pulse_count()
    }

    pub fn active_hatch_count(&self) -> usize {
        self.motion.hatch_motion_count()
    }

    pub const fn pairing_armed(&self) -> bool {
        matches!(self.pairing, PairingState::Armed { .. })
    }

    /// Arms a `SignalButton` for wireless pairing, or links/unlinks an armed button with a switchable target.
    pub fn pair_at(&mut self, aimed: Option<AimedFace>) -> PairingOutcome {
        let Some(face) = aimed else {
            return self.cancel_pairing();
        };
        let node = SignalNode::from_aimed_face(face);
        match self.pairing {
            PairingState::Idle => {
                if !node.button_node() {
                    return PairingOutcome::Ignored;
                }
                let channel = self.channel_for_button(node);
                self.pairing = PairingState::Armed { button: node, channel };
                PairingOutcome::Armed(channel)
            }
            PairingState::Armed { button, channel } => {
                if button.same_cell(node) {
                    return self.cancel_pairing();
                }
                if !node.switchable() {
                    return self.cancel_pairing();
                }
                self.pairing = PairingState::Idle;
                if let Some(idx) = self.links.iter().position(|link| link.matches_pair(button, node)) {
                    let old_ch = self.links.swap_remove(idx).channel();
                    return PairingOutcome::Unlinked(old_ch);
                }
                self.links.push(SignalLink::new(button, node, channel, false));
                self.motion.launch_pulse(button.center(), node.center(), channel);
                PairingOutcome::Linked(channel)
            }
        }
    }

    /// Presses an aimed `SignalButton`, switching linked targets synchronously (and animating Expanse `CockpitHatch` doors).
    pub fn press_at(&mut self, face: AimedFace, world: &mut dyn WorldEarthworks) -> bool {
        let node = SignalNode::from_aimed_face(face);
        if !node.button_node() {
            return false;
        }
        let Some(active) = world.apply_signal_at(node.center(), SignalCommand::Toggle) else {
            return false;
        };
        if !self.links.iter().any(|link| link.button().same_cell(node)) {
            if let Some(hatch) = Self::discover_adjacent_hatch(node, world) {
                let channel = self.channel_for_button(node);
                self.links.push(SignalLink::new(node, hatch, channel, !active));
            }
        }
        let mut retained = Vec::with_capacity(self.links.len());
        for link in self.links.drain(..) {
            if link.button().same_cell(node) {
                let target_pos = link.target().center();
                let alive = if link.target().medium() == BlockMedium::CockpitHatch {
                    self.motion.schedule_hatch(target_pos, active);
                    let first_stage = if active { 1 } else { 7 };
                    world
                        .apply_signal_at(target_pos, SignalCommand::HatchStage(first_stage))
                        .is_some()
                } else {
                    world
                        .apply_signal_at(target_pos, SignalCommand::Switch(active))
                        .is_some()
                };
                if alive {
                    self.motion.launch_pulse(node.center(), target_pos, link.channel());
                    retained.push(link.with_active(active));
                }
            } else {
                retained.push(link);
            }
        }
        self.links = retained;
        true
    }

    /// Advances active wireless radio ping wave and Expanse hatch animation timers.
    pub fn advance(&mut self, dt: f32) {
        self.motion.advance(dt);
    }

    /// Applies pending Expanse plug-pocket hatch animation stages to the world.
    pub fn step_world_signals(&mut self, world: &mut dyn WorldEarthworks) -> bool {
        self.motion.step_world(world)
    }

    /// Emits subtle on-block channel badges and expanding wireless radio ping waves in normal world depth.
    pub fn emit_world_cues(&self, target: &mut dyn MeshTarget) {
        for link in &self.links {
            ChannelBadge::new(link.button(), link.channel(), link.active()).project(target);
            ChannelBadge::new(link.target(), link.channel(), link.active()).project(target);
        }
        self.motion.emit_pulses(target);
    }

    /// Emits Variant-4 through-walls Holo-Wireframe highlights for aimed buttons, linked targets, or armed pairing.
    pub fn emit_xray(&self, aimed: Option<AimedFace>, target: &mut dyn MeshTarget) {
        if let PairingState::Armed { button, channel } = self.pairing {
            XrayBeacon::new(button, channel, true).project(target);
            if let Some(face) = aimed {
                let candidate = SignalNode::from_aimed_face(face);
                if candidate.switchable() && !candidate.same_cell(button) {
                    XrayBeacon::new(candidate, channel, true).project(target);
                }
            }
        }
        let Some(face) = aimed else {
            return;
        };
        let node = SignalNode::from_aimed_face(face);
        for link in &self.links {
            if link.button().same_cell(node) {
                XrayBeacon::new(link.target(), link.channel(), link.active()).project(target);
            } else if link.target().same_cell(node) {
                XrayBeacon::new(link.button(), link.channel(), link.active()).project(target);
            }
        }
    }

    fn discover_adjacent_hatch(button: SignalNode, world: &dyn WorldEarthworks) -> Option<SignalNode> {
        let origins = [
            button.center() + glam::Vec3::NEG_Z * 0.85,
            button.center() + glam::Vec3::Z * 0.85,
            button.center() + glam::Vec3::X * 0.85,
            button.center() + glam::Vec3::NEG_X * 0.85,
            button.center() + button.normal().normalize_or_zero() * 0.85,
        ];
        for probe_eye in origins {
            for &dx in &[-1.0_f32, -0.5, 0.0, 0.5, 1.0] {
                for &dz in &[-1.0_f32, -0.5, 0.0, 0.5, 1.0] {
                    for &dy in &[-0.5_f32, 0.0, -1.0, 0.5] {
                        let target = button.center() + glam::Vec3::new(dx, dy, dz);
                        let dir = (target - probe_eye).normalize_or_zero();
                        if dir.length_squared() < 1e-4 {
                            continue;
                        }
                        if let Some(face) = world.aimed_surface_face(probe_eye, dir) {
                            if face.medium() == BlockMedium::CockpitHatch {
                                let hatch = SignalNode::from_aimed_face(face);
                                if (hatch.center() - button.center()).length() <= 2.4 {
                                    return Some(hatch);
                                }
                            }
                        }
                    }
                }
            }
        }
        None
    }

    fn channel_for_button(&mut self, button: SignalNode) -> RadioChannel {
        if let Some(existing) = self.links.iter().find(|link| link.button().same_cell(button)) {
            return existing.channel();
        }
        let ch = RadioChannel::from_code(self.next_channel);
        self.next_channel = self.next_channel.wrapping_add(1);
        ch
    }

    fn cancel_pairing(&mut self) -> PairingOutcome {
        if matches!(self.pairing, PairingState::Armed { .. }) {
            self.pairing = PairingState::Idle;
            PairingOutcome::Cancelled
        } else {
            PairingOutcome::Ignored
        }
    }
}
