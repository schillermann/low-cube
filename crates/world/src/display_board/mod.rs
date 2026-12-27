mod terminal;

use glam::Vec3;
use crate::relief::{CockpitScreen, CraftIdentity};
pub use self::terminal::{
    BeamOptics, ClampReadout, CraneBeam, CraneMetrics, CraneTerminal, DeskFocus, DeskReadout,
    DisplayQuery,
};

pub const MAX_SIGN_CHARS: usize = 120;
pub const MAX_SIGN_LINES: usize = 5;

/// Expressive optical color palette for player wall displays (`Cyan`, `Amber`, `Emerald`, `Crimson`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DisplayTone {
    Cyan,
    Amber,
    Emerald,
    Crimson,
}

impl DisplayTone {
    pub const fn code(self) -> u8 {
        match self {
            Self::Cyan => 0,
            Self::Amber => 1,
            Self::Emerald => 2,
            Self::Crimson => 3,
        }
    }

    pub const fn from_code(code: u8) -> Self {
        match code & 3 {
            1 => Self::Amber,
            2 => Self::Emerald,
            3 => Self::Crimson,
            _ => Self::Cyan,
        }
    }

    pub const fn next(self) -> Self {
        Self::from_code(self.code().wrapping_add(1))
    }

    pub const fn title(self) -> &'static str {
        match self {
            Self::Cyan => "CYAN",
            Self::Amber => "AMBER",
            Self::Emerald => "EMERALD",
            Self::Crimson => "ALERT RED",
        }
    }

    /// Returns `(accent_bezel, screen_well, text_ink)` RGB tones matching the shipboard optical palette.
    pub const fn palette(self) -> (Vec3, Vec3, Vec3) {
        match self {
            Self::Cyan => (
                Vec3::new(0.24, 0.88, 1.00),
                Vec3::new(0.024, 0.088, 0.145),
                Vec3::new(0.84, 0.97, 1.00),
            ),
            Self::Amber => (
                Vec3::new(1.00, 0.72, 0.20),
                Vec3::new(0.145, 0.084, 0.020),
                Vec3::new(1.00, 0.88, 0.56),
            ),
            Self::Emerald => (
                Vec3::new(0.24, 0.96, 0.58),
                Vec3::new(0.020, 0.125, 0.070),
                Vec3::new(0.76, 1.00, 0.86),
            ),
            Self::Crimson => (
                Vec3::new(1.00, 0.28, 0.32),
                Vec3::new(0.165, 0.028, 0.042),
                Vec3::new(1.00, 0.72, 0.74),
            ),
        }
    }
}

/// Sanitized player-authored digital display text and optical color theme (`2` private fields).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignInscription {
    text: String,
    tone: DisplayTone,
}

impl SignInscription {
    /// Primary constructor doing nothing except assigning pre-sanitized arguments to fields.
    pub const fn from_parts(text: String, tone: DisplayTone) -> Self {
        Self { text, tone }
    }

    /// Secondary constructor sanitizing raw player input to bounded lines and printable glyph characters.
    pub fn sanitized(raw: &str, tone: DisplayTone) -> Self {
        let mut out = String::new();
        let mut lines = 1usize;
        let mut count = 0usize;
        for ch in raw.chars() {
            if count >= MAX_SIGN_CHARS {
                break;
            }
            if ch == '\r' {
                continue;
            }
            if ch == '\n' {
                if lines < MAX_SIGN_LINES {
                    out.push('\n');
                    lines += 1;
                    count += 1;
                }
                continue;
            }
            if Self::printable(ch) {
                out.push(ch);
                count += 1;
            }
        }
        Self::from_parts(out, tone)
    }

    pub const fn blank() -> Self {
        Self::from_parts(String::new(), DisplayTone::Cyan)
    }

    pub fn printable(ch: char) -> bool {
        (ch.is_ascii() && (ch as u32) >= 0x20 && (ch as u32) <= 0x7E)
            || matches!(
                ch,
                'Ä' | 'Ö' | 'Ü' | 'ä' | 'ö' | 'ü' | 'ß' | '°' | '±' | '×' | '÷' | 'µ' | '§'
            )
    }

    pub fn present<T>(&self, f: impl FnOnce(&str, DisplayTone) -> T) -> T {
        f(&self.text, self.tone)
    }

    pub fn vacant(&self) -> bool {
        self.text.trim().is_empty()
    }

    pub fn inscribe(&self, out: &mut Vec<u8>) {
        out.push(self.tone.code());
        let bytes = self.text.as_bytes();
        let len = bytes.len().min(u16::MAX as usize);
        out.extend_from_slice(&(len as u16).to_le_bytes());
        out.extend_from_slice(&bytes[..len]);
    }

    pub fn decode(bytes: &[u8]) -> Option<(Self, usize)> {
        if bytes.len() < 3 {
            return None;
        }
        let tone = DisplayTone::from_code(bytes[0]);
        let len = u16::from_le_bytes([bytes[1], bytes[2]]) as usize;
        if bytes.len() < 3 + len {
            return None;
        }
        let raw = std::str::from_utf8(&bytes[3..3 + len]).ok()?;
        Some((Self::sanitized(raw, tone), 3 + len))
    }
}

/// Persistent `0.5 m` block address anchoring a wall display either to planetary terrain or a ship hull.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SignAnchor {
    World((i32, i32, i32)),
    Vessel(CraftIdentity, (i32, i32, i32)),
}

impl SignAnchor {
    pub fn quantize(point: Vec3) -> (i32, i32, i32) {
        let q = |v: f32| (v * 2.0).round() as i32;
        (q(point.x), q(point.y), q(point.z))
    }

    pub fn from_world_point(point: Vec3) -> Self {
        Self::World(Self::quantize(point))
    }

    pub fn on_vessel(craft: CraftIdentity, local_point: Vec3) -> Self {
        Self::Vessel(craft, Self::quantize(local_point))
    }

    pub fn translated_by(self, shift: Vec3) -> Self {
        match self {
            Self::World((x, y, z)) => {
                let (dx, dy, dz) = Self::quantize(shift);
                Self::World((x + dx, y + dy, z + dz))
            }
            Self::Vessel(craft, local) => Self::Vessel(craft, local),
        }
    }

    pub fn inscribe(&self, out: &mut Vec<u8>) {
        match *self {
            Self::World((x, y, z)) => {
                out.push(0);
                out.extend_from_slice(&x.to_le_bytes());
                out.extend_from_slice(&y.to_le_bytes());
                out.extend_from_slice(&z.to_le_bytes());
            }
            Self::Vessel(craft, (x, y, z)) => {
                out.push(1);
                craft.inscribe(out);
                out.extend_from_slice(&x.to_le_bytes());
                out.extend_from_slice(&y.to_le_bytes());
                out.extend_from_slice(&z.to_le_bytes());
            }
        }
    }

    pub fn decode(bytes: &[u8]) -> Option<(Self, usize)> {
        let &tag = bytes.first()?;
        match tag {
            0 if bytes.len() >= 13 => {
                let x = i32::from_le_bytes(bytes[1..5].try_into().ok()?);
                let y = i32::from_le_bytes(bytes[5..9].try_into().ok()?);
                let z = i32::from_le_bytes(bytes[9..13].try_into().ok()?);
                Some((Self::World((x, y, z)), 13))
            }
            1 if bytes.len() >= 21 => {
                let (craft, _) = CraftIdentity::decode(&bytes[1..9])?;
                let x = i32::from_le_bytes(bytes[9..13].try_into().ok()?);
                let y = i32::from_le_bytes(bytes[13..17].try_into().ok()?);
                let z = i32::from_le_bytes(bytes[17..21].try_into().ok()?);
                Some((Self::Vessel(craft, (x, y, z)), 21))
            }
            _ => None,
        }
    }
}

/// Positioned 3D wall display quad paired with its active player inscription (`2` private fields).
#[derive(Clone, Debug, PartialEq)]
pub struct WallDisplayBoard {
    screen: CockpitScreen,
    inscription: SignInscription,
}

impl WallDisplayBoard {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(screen: CockpitScreen, inscription: SignInscription) -> Self {
        Self { screen, inscription }
    }

    pub fn transfer<T>(&self, f: impl FnOnce(CockpitScreen, &SignInscription) -> T) -> T {
        f(self.screen, &self.inscription)
    }

    pub fn shifted(self, delta: Vec3) -> Self {
        Self::new(self.screen.shifted(delta), self.inscription)
    }
}
