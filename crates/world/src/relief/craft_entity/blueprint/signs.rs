use crate::block::{BlockMedium, GridCell, WallDisplayMesh};
use crate::{SignAnchor, SignInscription, WallDisplayBoard};
use super::super::super::vehicle_assembly::VehiclePart;
use super::super::identity::CraftIdentity;
use super::super::pose::CraftPose;
use super::CraftBlueprint;

const MAX_BLUEPRINT_PARTS: usize = 512;
const SIGNS_MAGIC: u8 = 0x53;
const MAX_BLUEPRINT_SIGNS: usize = 64;

/// Stateful read-only projection of a `CraftBlueprint`'s shipboard wall displays (`1` private field).
struct BlueprintSigns<'a> {
    blueprint: &'a CraftBlueprint,
}

impl<'a> BlueprintSigns<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn of(blueprint: &'a CraftBlueprint) -> Self {
        Self { blueprint }
    }

    fn lookup(&self, local: (i32, i32, i32)) -> SignInscription {
        self.blueprint
            .signs()
            .iter()
            .find(|(k, _)| *k == local)
            .map(|(_, ins)| ins.clone())
            .unwrap_or_else(SignInscription::blank)
    }

    fn collect_boards(&self, pose: CraftPose, out: &mut Vec<WallDisplayBoard>) {
        if !self.blueprint.parts().iter().any(|p| p.block_medium() == BlockMedium::WallDisplay) {
            return;
        }
        let car_frame = pose.surface_frame();
        let shift = pose.origin() - car_frame.point_at(0.25, 0.25, 0.0);
        let lift = self.blueprint.wheel_ground_lift();
        for part in self.blueprint.parts() {
            if part.block_medium() != BlockMedium::WallDisplay {
                continue;
            }
            let ((cu, cv), floor_elev, heading) = part.seat_slot();
            let cell = GridCell::new(cu, cv);
            let (cx, cy) = cell.center();
            let world_center = shift + car_frame.point_at(cx, cy, floor_elev + lift + 0.25);
            let key = SignAnchor::quantize(pose.local_point_of(world_center));
            let screen = WallDisplayMesh::new(heading)
                .screen_at(cell, floor_elev + lift, &car_frame)
                .shifted(shift);
            out.push(WallDisplayBoard::new(screen, self.lookup(key)));
        }
    }

    fn inscribe_wire(&self, out: &mut Vec<u8>) {
        self.blueprint.identity().inscribe(out);
        let count = self.blueprint.parts().len().min(MAX_BLUEPRINT_PARTS);
        out.extend_from_slice(&(count as u16).to_le_bytes());
        for part in self.blueprint.parts().iter().take(count) {
            part.inscribe(out);
        }
        let signs = self.blueprint.signs();
        if signs.is_empty() {
            return;
        }
        out.push(SIGNS_MAGIC);
        let sign_count = signs.len().min(MAX_BLUEPRINT_SIGNS);
        out.extend_from_slice(&(sign_count as u16).to_le_bytes());
        for ((x, y, z), ins) in signs.iter().take(sign_count) {
            out.extend_from_slice(&x.to_le_bytes());
            out.extend_from_slice(&y.to_le_bytes());
            out.extend_from_slice(&z.to_le_bytes());
            ins.inscribe(out);
        }
    }
}

/// Stateful mutable ledger applying display text updates on a blueprint's sign list (`1` private field).
struct BlueprintSignLedger<'a> {
    entries: &'a mut Vec<((i32, i32, i32), SignInscription)>,
}

impl<'a> BlueprintSignLedger<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    fn new(entries: &'a mut Vec<((i32, i32, i32), SignInscription)>) -> Self {
        Self { entries }
    }

    fn upsert(self, local: (i32, i32, i32), inscription: SignInscription) {
        if let Some(slot) = self.entries.iter_mut().find(|(k, _)| *k == local) {
            if inscription.vacant() {
                self.entries.retain(|(k, _)| *k != local);
            } else {
                slot.1 = inscription;
            }
            return;
        }
        if !inscription.vacant() && self.entries.len() < MAX_BLUEPRINT_SIGNS {
            self.entries.push((local, inscription));
        }
    }
}

/// Stateful wire slice decoding a binary `CraftBlueprint` with optional trailing sign records (`1` private field).
struct BlueprintWire<'a> {
    bytes: &'a [u8],
}

impl<'a> BlueprintWire<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(bytes: &'a [u8]) -> Self {
        Self { bytes }
    }

    fn decode_signs(&self, offset: usize) -> (Vec<((i32, i32, i32), SignInscription)>, usize) {
        let slice = &self.bytes[offset..];
        if slice.len() < 3 || slice[0] != SIGNS_MAGIC {
            return (Vec::new(), 0);
        }
        let count = u16::from_le_bytes([slice[1], slice[2]]) as usize;
        if count > MAX_BLUEPRINT_SIGNS {
            return (Vec::new(), 0);
        }
        let mut cursor = 3usize;
        let mut signs = Vec::with_capacity(count);
        for _ in 0..count {
            if slice.len() < cursor + 12 {
                return (Vec::new(), 0);
            }
            let x = i32::from_le_bytes(slice[cursor..cursor + 4].try_into().unwrap());
            let y = i32::from_le_bytes(slice[cursor + 4..cursor + 8].try_into().unwrap());
            let z = i32::from_le_bytes(slice[cursor + 8..cursor + 12].try_into().unwrap());
            cursor += 12;
            let Some((ins, used)) = SignInscription::decode(&slice[cursor..]) else {
                return (Vec::new(), 0);
            };
            cursor += used;
            signs.push(((x, y, z), ins));
        }
        (signs, cursor)
    }

    fn decode(&self) -> Option<(CraftBlueprint, usize)> {
        if self.bytes.len() < 10 {
            return None;
        }
        let (identity, _) = CraftIdentity::decode(&self.bytes[0..8])?;
        let count = u16::from_le_bytes(self.bytes[8..10].try_into().ok()?) as usize;
        if count == 0 || count > MAX_BLUEPRINT_PARTS {
            return None;
        }
        let mut cursor = 10;
        let mut parts = Vec::with_capacity(count);
        for _ in 0..count {
            let (part, used) = VehiclePart::decode(&self.bytes[cursor..])?;
            parts.push(part);
            cursor += used;
        }
        let (signs, sign_bytes) = self.decode_signs(cursor);
        cursor += sign_bytes;
        Some((CraftBlueprint::new(identity, parts).with_signs(signs), cursor))
    }
}

impl CraftBlueprint {
    pub fn inscribe_sign(&mut self, local: (i32, i32, i32), inscription: SignInscription) {
        BlueprintSignLedger::new(&mut self.signs).upsert(local, inscription);
    }

    pub fn sign_at(&self, local: (i32, i32, i32)) -> SignInscription {
        BlueprintSigns::of(self).lookup(local)
    }

    pub fn collect_wall_displays(&self, pose: CraftPose, out: &mut Vec<WallDisplayBoard>) {
        BlueprintSigns::of(self).collect_boards(pose, out);
    }

    pub fn inscribe(&self, out: &mut Vec<u8>) {
        BlueprintSigns::of(self).inscribe_wire(out);
    }

    pub fn decode(bytes: &[u8]) -> Option<(Self, usize)> {
        BlueprintWire::new(bytes).decode()
    }
}
