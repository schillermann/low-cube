use crate::block::{BlockMedium, BlockMold};
use crate::celestial::BodyId;
use crate::relief::{CraftBlueprint, CraftIdentity, CraftPose, ExposedStratum};
use crate::tree::SurfaceFind;
use crate::wire_vector::WireSlice;
use super::WorldFact;

/// Binary slice parser reconstructing a `WorldFact` and its consumed byte span (`1` field).
pub(super) struct FactBytes<'a> {
    bytes: &'a [u8],
}

impl<'a> FactBytes<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(bytes: &'a [u8]) -> Self {
        Self { bytes }
    }

    pub(super) fn decode(&self) -> Option<(WorldFact, usize)> {
        let bytes = self.bytes;
        let tag = *bytes.first()?;
        match tag {
            1 if bytes.len() >= 26 => Some((
                WorldFact::Loosened {
                    eye: WireSlice::new(&bytes[1..13]).vec3()?,
                    direction: WireSlice::new(&bytes[13..25]).vec3()?,
                    stage: bytes[25],
                },
                26,
            )),
            2 if bytes.len() >= 25 => Some((
                WorldFact::Harvested {
                    eye: WireSlice::new(&bytes[1..13]).vec3()?,
                    direction: WireSlice::new(&bytes[13..25]).vec3()?,
                },
                25,
            )),
            3 if bytes.len() >= 15 => {
                let face = bytes[1];
                let u = i32::from_le_bytes(bytes[2..6].try_into().ok()?);
                let v = i32::from_le_bytes(bytes[6..10].try_into().ok()?);
                let step = i32::from_le_bytes(bytes[10..14].try_into().ok()?);
                let med = BlockMedium::from_code(bytes[14]);
                Some((WorldFact::StratumDisclosed { face, stratum: ExposedStratum::new((u, v, step), med) }, 15))
            }
            4 if bytes.len() >= 40 => Some((
                WorldFact::MoldPlaced {
                    eye: WireSlice::new(&bytes[1..13]).vec3()?,
                    direction: WireSlice::new(&bytes[13..25]).vec3()?,
                    avatar_pos: WireSlice::new(&bytes[25..37]).vec3()?,
                    mold: BlockMold::from_chronicle_bytes([bytes[37], bytes[38], bytes[39]]),
                },
                40,
            )),
            5 if bytes.len() >= 25 => Some((
                WorldFact::TimberStruck {
                    eye: WireSlice::new(&bytes[1..13]).vec3()?,
                    direction: WireSlice::new(&bytes[13..25]).vec3()?,
                },
                25,
            )),
            6 if bytes.len() >= 25 => Some((
                WorldFact::Foraged {
                    eye: WireSlice::new(&bytes[1..13]).vec3()?,
                    direction: WireSlice::new(&bytes[13..25]).vec3()?,
                },
                25,
            )),
            7 if bytes.len() >= 30 => Some((
                WorldFact::RigAdjusted {
                    eye: WireSlice::new(&bytes[1..13]).vec3()?,
                    direction: WireSlice::new(&bytes[13..25]).vec3()?,
                    delta_steps: i32::from_le_bytes(bytes[25..29].try_into().ok()?),
                    rotate_quarter: bytes[29] != 0,
                },
                30,
            )),
            8 if bytes.len() >= 25 => Some((
                WorldFact::RigLowered {
                    eye: WireSlice::new(&bytes[1..13]).vec3()?,
                    direction: WireSlice::new(&bytes[13..25]).vec3()?,
                },
                25,
            )),
            9 if bytes.len() >= 26 => {
                let find = SurfaceFind::from_code(bytes[25]);
                find.gathered().then_some((
                    WorldFact::LitterCast {
                        eye: WireSlice::new(&bytes[1..13]).vec3()?,
                        direction: WireSlice::new(&bytes[13..25]).vec3()?,
                        find,
                    },
                    26,
                ))
            }
            10 if bytes.len() >= 11 => {
                let (blueprint, used) = CraftBlueprint::decode(&bytes[1..])?;
                Some((WorldFact::CraftCommissioned { blueprint }, 1 + used))
            }
            11 if bytes.len() >= 37 => {
                let (craft, _) = CraftIdentity::decode(&bytes[1..9])?;
                let pilot_slot = u32::from_le_bytes(bytes[9..13].try_into().ok()?);
                let eye = WireSlice::new(&bytes[13..25]).vec3()?;
                let direction = WireSlice::new(&bytes[25..37]).vec3()?;
                Some((WorldFact::HelmClaimed { craft, pilot_slot, eye, direction }, 37))
            }
            12 if bytes.len() >= 9 + CraftPose::WIRE_BYTES => {
                let (craft, _) = CraftIdentity::decode(&bytes[1..9])?;
                let (pose, _) = CraftPose::decode(&bytes[9..9 + CraftPose::WIRE_BYTES])?;
                Some((WorldFact::HelmReleased { craft, pose }, 9 + CraftPose::WIRE_BYTES))
            }
            13 if bytes.len() >= 35 => {
                let eye = WireSlice::new(&bytes[1..13]).vec3()?;
                let direction = WireSlice::new(&bytes[13..25]).vec3()?;
                let (blueprint, used) = CraftBlueprint::decode(&bytes[25..])?;
                Some((WorldFact::RigBlueprintBuilt { eye, direction, blueprint }, 25 + used))
            }
            14 if bytes.len() >= 4 => {
                let body = BodyId::new(u16::from_le_bytes([bytes[1], bytes[2]]));
                let (inner, used) = FactBytes::new(&bytes[3..]).decode()?;
                if matches!(inner, WorldFact::OffWorld { .. }) {
                    return None;
                }
                Some((WorldFact::OffWorld { body, fact: Box::new(inner) }, 3 + used))
            }
            15 if bytes.len() >= 24 => {
                let (snapshot, used) = super::SectorSnapshot::decode(&bytes[1..])?;
                Some((WorldFact::SectorSnapshot { snapshot }, 1 + used))
            }
            16 if bytes.len() >= 42 => {
                let spec = crate::ModuleSpec::from_wire_bytes([
                    bytes[37], bytes[38], bytes[39], bytes[40], bytes[41],
                ])?;
                Some((
                    WorldFact::ModulePlaced {
                        eye: WireSlice::new(&bytes[1..13]).vec3()?,
                        direction: WireSlice::new(&bytes[13..25]).vec3()?,
                        avatar_pos: WireSlice::new(&bytes[25..37]).vec3()?,
                        spec,
                    },
                    42,
                ))
            }
            17 if bytes.len() >= 25 => {
                let (delta, used) = super::BrickDelta::decode(&bytes[1..])?;
                Some((WorldFact::BrickDelta { delta }, 1 + used))
            }
            18 if bytes.len() >= 1 + super::GridBodyState::MIN_WIRE_BYTES => {
                let (state, used) = super::GridBodyState::decode(&bytes[1..])?;
                Some((WorldFact::GridBodyState { state }, 1 + used))
            }
            19 if bytes.len() >= 26 => Some((
                WorldFact::SurfaceCoated {
                    eye: WireSlice::new(&bytes[1..13]).vec3()?,
                    direction: WireSlice::new(&bytes[13..25]).vec3()?,
                    coat: crate::SurfaceCoat::from_code(bytes[25]),
                },
                26,
            )),
            20 if bytes.len() >= 21 => {
                let (craft, _) = CraftIdentity::decode(&bytes[1..9])?;
                let mast_world = WireSlice::new(&bytes[9..21]).vec3()?;
                Some((WorldFact::RigUndocked { craft, mast_world }, 21))
            }
            21 if bytes.len() >= 21 => {
                let (craft, _) = CraftIdentity::decode(&bytes[1..9])?;
                let rig_origin = WireSlice::new(&bytes[9..21]).vec3()?;
                Some((WorldFact::CraftDockedOnRig { craft, rig_origin }, 21))
            }
            22 if bytes.len() >= 29 => {
                let probe = WireSlice::new(&bytes[1..13]).vec3()?;
                let (anchor, a_used) = crate::SignAnchor::decode(&bytes[13..])?;
                let (inscription, i_used) = crate::SignInscription::decode(&bytes[13 + a_used..])?;
                Some((WorldFact::SignInscribed { probe, anchor, inscription }, 13 + a_used + i_used))
            }
            23 if bytes.len() >= 25 => Some((
                WorldFact::FrameWelded {
                    eye: WireSlice::new(&bytes[1..13]).vec3()?,
                    direction: WireSlice::new(&bytes[13..25]).vec3()?,
                },
                25,
            )),
            24 if bytes.len() >= 25 => Some((
                WorldFact::HullDamaged {
                    eye: WireSlice::new(&bytes[1..13]).vec3()?,
                    direction: WireSlice::new(&bytes[13..25]).vec3()?,
                },
                25,
            )),
            _ => None,
        }
    }
}
