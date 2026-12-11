use glam::Vec3;

const CHANNEL_COUNT: u8 = 8;

/// Polymorphic wireless signal command applied to a switchable voxel block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SignalCommand {
    Toggle,
    Switch(bool),
    HatchStage(u8),
}

/// Wireless Space-Age phosphor radio channel pairing a `SignalButton` with switchable targets (`1` field).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RadioChannel {
    code: u8,
}

impl RadioChannel {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn from_code(code: u8) -> Self {
        Self { code: code % CHANNEL_COUNT }
    }

    pub const fn code(self) -> u8 {
        self.code
    }

    pub const fn next(self) -> Self {
        Self::from_code((self.code + 1) % CHANNEL_COUNT)
    }

    /// Distinct high-contrast phosphor RGB hue for this radio channel.
    pub const fn color(self) -> Vec3 {
        match self.code {
            0 => Vec3::new(0.16, 0.94, 0.98), // CH-01 Cyan
            1 => Vec3::new(0.99, 0.68, 0.14), // CH-02 Amber
            2 => Vec3::new(0.20, 0.98, 0.56), // CH-03 Emerald
            3 => Vec3::new(0.96, 0.28, 0.78), // CH-04 Magenta
            4 => Vec3::new(0.32, 0.62, 1.00), // CH-05 Cobalt
            5 => Vec3::new(1.00, 0.40, 0.26), // CH-06 Coral
            6 => Vec3::new(0.72, 0.98, 0.22), // CH-07 Lime
            _ => Vec3::new(0.72, 0.42, 1.00), // CH-08 Violet
        }
    }

    pub const fn label(self) -> &'static str {
        match self.code {
            0 => "CH-01",
            1 => "CH-02",
            2 => "CH-03",
            3 => "CH-04",
            4 => "CH-05",
            5 => "CH-06",
            6 => "CH-07",
            _ => "CH-08",
        }
    }

    /// Distinct polygon symmetry for this channel's floating telemetry glyph.
    pub const fn glyph_sides(self) -> usize {
        match self.code % 4 {
            0 => 4, // Diamond
            1 => 3, // Delta
            2 => 6, // Hexagon
            _ => 8, // Octagon
        }
    }
}
