use glam::Vec3;
use crate::frame::SurfaceFrame;

/// Cardinal heading along which a directional slope rises.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WedgeHeading {
    North,
    South,
    East,
    West,
}

impl WedgeHeading {
    pub const fn code(self) -> u8 {
        match self {
            Self::North => 0,
            Self::South => 1,
            Self::East => 2,
            Self::West => 3,
        }
    }

    pub const fn from_code(code: u8) -> Self {
        match code % 4 {
            0 => Self::North,
            1 => Self::South,
            2 => Self::East,
            _ => Self::West,
        }
    }

    pub const fn rotated_ccw(self) -> Self {
        match self {
            Self::East => Self::North,
            Self::North => Self::West,
            Self::West => Self::South,
            Self::South => Self::East,
        }
    }

    pub const fn corner(self) -> CornerHeading {
        match self {
            Self::North => CornerHeading::NorthEast,
            Self::East => CornerHeading::SouthEast,
            Self::South => CornerHeading::SouthWest,
            Self::West => CornerHeading::NorthWest,
        }
    }

    pub fn forward_vector(self, frame: &SurfaceFrame) -> Vec3 {
        match self {
            Self::North => frame.bitangent(),
            Self::South => -frame.bitangent(),
            Self::East => frame.tangent(),
            Self::West => -frame.tangent(),
        }
    }

    pub fn elevation_at(&self, u: f32, v: f32) -> f32 {
        match self {
            Self::North => v,
            Self::South => 1.0 - v,
            Self::East => u,
            Self::West => 1.0 - u,
        }
    }

    pub fn corner_heights(&self) -> (f32, f32, f32, f32) {
        match self {
            Self::North => (0.0, 0.0, 0.5, 0.5),
            Self::South => (0.5, 0.5, 0.0, 0.0),
            Self::East => (0.0, 0.5, 0.5, 0.0),
            Self::West => (0.5, 0.0, 0.0, 0.5),
        }
    }

    pub fn slope_normal(&self, frame: &SurfaceFrame) -> Vec3 {
        match self {
            Self::North => (frame.normal() - frame.bitangent()).normalize(),
            Self::South => (frame.normal() + frame.bitangent()).normalize(),
            Self::East => (frame.normal() - frame.tangent()).normalize(),
            Self::West => (frame.normal() + frame.tangent()).normalize(),
        }
    }

    pub const fn lateral_index(self, u: i32, v: i32) -> i32 {
        match self {
            Self::East => v,
            Self::West => -v,
            Self::North => -u,
            Self::South => u,
        }
    }
}

/// Cardinal diagonal heading defining corner orientation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CornerHeading {
    NorthEast,
    NorthWest,
    SouthEast,
    SouthWest,
}

impl CornerHeading {
    pub const fn rotated_ccw(self) -> Self {
        match self {
            Self::NorthEast => Self::NorthWest,
            Self::NorthWest => Self::SouthWest,
            Self::SouthWest => Self::SouthEast,
            Self::SouthEast => Self::NorthEast,
        }
    }

    pub fn ridge_elevation(&self, u: f32, v: f32) -> f32 {
        match self {
            Self::NorthEast => (u + v - 1.0).max(0.0),
            Self::NorthWest => (v - u).max(0.0),
            Self::SouthEast => (u - v).max(0.0),
            Self::SouthWest => (1.0 - u - v).max(0.0),
        }
    }

    pub fn valley_elevation(&self, u: f32, v: f32) -> f32 {
        match self {
            Self::NorthEast => u.max(v),
            Self::NorthWest => (1.0 - u).max(v),
            Self::SouthEast => (1.0 - u).max(1.0 - v),
            Self::SouthWest => u.max(1.0 - v),
        }
    }

    pub fn slope_elevation(&self, u: f32, v: f32) -> f32 {
        match self {
            Self::NorthEast => (u + v) * 0.25,
            Self::NorthWest => (1.0 - u + v) * 0.25,
            Self::SouthEast => (u + 1.0 - v) * 0.25,
            Self::SouthWest => (2.0 - u - v) * 0.25,
        }
    }

    pub fn corner_heights(&self) -> (f32, f32, f32, f32) {
        match self {
            Self::NorthEast => (0.0, 0.25, 0.5, 0.25),
            Self::NorthWest => (0.25, 0.0, 0.25, 0.5),
            Self::SouthEast => (0.25, 0.5, 0.25, 0.0),
            Self::SouthWest => (0.5, 0.25, 0.0, 0.25),
        }
    }

    /// Unit 45° outward normal pointing away from the solid inner corner along the bevel face.
    pub fn outward_diagonal(self, frame: &SurfaceFrame) -> Vec3 {
        let sum = match self {
            Self::NorthEast => -(frame.tangent() + frame.bitangent()),
            Self::NorthWest => frame.tangent() - frame.bitangent(),
            Self::SouthEast => frame.bitangent() - frame.tangent(),
            Self::SouthWest => frame.tangent() + frame.bitangent(),
        };
        sum.normalize_or_zero()
    }
}
