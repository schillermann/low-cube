use crate::wire_vector::WireVector;
use super::WorldFact;

/// Binary serializer encoding an authoritative `WorldFact` into compact little-endian bytes (`1` field).
pub(super) struct FactCodec<'a> {
    fact: &'a WorldFact,
}

impl<'a> FactCodec<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(fact: &'a WorldFact) -> Self {
        Self { fact }
    }

    pub(super) fn inscribe(&self, out: &mut Vec<u8>) {
        match *self.fact {
            WorldFact::Loosened { eye, direction, stage } => {
                out.push(1);
                WireVector::new(eye).inscribe(out);
                WireVector::new(direction).inscribe(out);
                out.push(stage);
            }
            WorldFact::Harvested { eye, direction } => {
                out.push(2);
                WireVector::new(eye).inscribe(out);
                WireVector::new(direction).inscribe(out);
            }
            WorldFact::StratumDisclosed { face, stratum } => {
                out.push(3);
                out.push(face);
                stratum.transfer(|u, v, step, med| {
                    out.extend_from_slice(&u.to_le_bytes());
                    out.extend_from_slice(&v.to_le_bytes());
                    out.extend_from_slice(&step.to_le_bytes());
                    out.push(med.code());
                });
            }
            WorldFact::MoldPlaced { eye, direction, avatar_pos, mold } => {
                out.push(4);
                WireVector::new(eye).inscribe(out);
                WireVector::new(direction).inscribe(out);
                WireVector::new(avatar_pos).inscribe(out);
                out.extend_from_slice(&mold.chronicle_bytes());
            }
            WorldFact::TimberStruck { eye, direction } => {
                out.push(5);
                WireVector::new(eye).inscribe(out);
                WireVector::new(direction).inscribe(out);
            }
            WorldFact::Foraged { eye, direction } => {
                out.push(6);
                WireVector::new(eye).inscribe(out);
                WireVector::new(direction).inscribe(out);
            }
            WorldFact::RigAdjusted { eye, direction, delta_steps, rotate_quarter } => {
                out.push(7);
                WireVector::new(eye).inscribe(out);
                WireVector::new(direction).inscribe(out);
                out.extend_from_slice(&delta_steps.to_le_bytes());
                out.push(u8::from(rotate_quarter));
            }
            WorldFact::RigLowered { eye, direction } => {
                out.push(8);
                WireVector::new(eye).inscribe(out);
                WireVector::new(direction).inscribe(out);
            }
            WorldFact::LitterCast { eye, direction, find } => {
                out.push(9);
                WireVector::new(eye).inscribe(out);
                WireVector::new(direction).inscribe(out);
                out.push(find.code());
            }
            WorldFact::CraftCommissioned { ref blueprint } => {
                out.push(10);
                blueprint.inscribe(out);
            }
            WorldFact::HelmClaimed { craft, pilot_slot, eye, direction } => {
                out.push(11);
                craft.inscribe(out);
                out.extend_from_slice(&pilot_slot.to_le_bytes());
                WireVector::new(eye).inscribe(out);
                WireVector::new(direction).inscribe(out);
            }
            WorldFact::HelmReleased { craft, pose } => {
                out.push(12);
                craft.inscribe(out);
                pose.inscribe(out);
            }
            WorldFact::RigBlueprintBuilt { eye, direction, ref blueprint } => {
                out.push(13);
                WireVector::new(eye).inscribe(out);
                WireVector::new(direction).inscribe(out);
                blueprint.inscribe(out);
            }
            WorldFact::OffWorld { body, ref fact } => {
                out.push(14);
                out.extend_from_slice(&body.raw_code().to_le_bytes());
                FactCodec::new(fact).inscribe(out);
            }
            WorldFact::SectorSnapshot { ref snapshot } => {
                out.push(15);
                snapshot.inscribe(out);
            }
            WorldFact::ModulePlaced { eye, direction, avatar_pos, spec } => {
                out.push(16);
                WireVector::new(eye).inscribe(out);
                WireVector::new(direction).inscribe(out);
                WireVector::new(avatar_pos).inscribe(out);
                out.extend_from_slice(&spec.wire_bytes());
            }
            WorldFact::BrickDelta { ref delta } => {
                out.push(17);
                delta.inscribe(out);
            }
            WorldFact::GridBodyState { ref state } => {
                out.push(18);
                state.inscribe(out);
            }
            WorldFact::SurfaceCoated { eye, direction, coat } => {
                out.push(19);
                WireVector::new(eye).inscribe(out);
                WireVector::new(direction).inscribe(out);
                out.push(coat.code());
            }
            WorldFact::RigUndocked { craft, mast_world } => {
                out.push(20);
                craft.inscribe(out);
                WireVector::new(mast_world).inscribe(out);
            }
            WorldFact::CraftDockedOnRig { craft, rig_origin } => {
                out.push(21);
                craft.inscribe(out);
                WireVector::new(rig_origin).inscribe(out);
            }
            WorldFact::SignInscribed { probe, anchor, ref inscription } => {
                out.push(22);
                WireVector::new(probe).inscribe(out);
                anchor.inscribe(out);
                inscription.inscribe(out);
            }
            WorldFact::FrameWelded { eye, direction } => {
                out.push(23);
                WireVector::new(eye).inscribe(out);
                WireVector::new(direction).inscribe(out);
            }
            WorldFact::HullDamaged { eye, direction } => {
                out.push(24);
                WireVector::new(eye).inscribe(out);
                WireVector::new(direction).inscribe(out);
            }
        }
    }
}
