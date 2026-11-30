//! Coordenadas dimensionais, chunks, regiões 512x512 e rumo.

use serde::{Deserialize, Serialize};
use std::fmt;

use crate::{CHUNK_SIZE_BLOCKS, REGION_SIZE_BLOCKS};

/// Direção cardeal/intercardeal no plano XZ do Minecraft (-Z = Norte, +X = Leste).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Bearing {
    North,
    NorthEast,
    East,
    SouthEast,
    South,
    SouthWest,
    West,
    NorthWest,
}

impl Bearing {
    #[must_use]
    pub fn short(self) -> &'static str {
        match self {
            Self::North => "N",
            Self::NorthEast => "NE",
            Self::East => "L",
            Self::SouthEast => "SE",
            Self::South => "S",
            Self::SouthWest => "SO",
            Self::West => "O",
            Self::NorthWest => "NO",
        }
    }
}

impl fmt::Display for Bearing {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.short())
    }
}

/// Posição de bloco associada a uma dimensão (`minecraft:overworld`, etc.).
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct DimPos {
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub dimension: String,
}

impl DimPos {
    #[must_use]
    pub fn new(x: i32, y: i32, z: i32, dimension: impl Into<String>) -> Self {
        Self {
            x,
            y,
            z,
            dimension: dimension.into(),
        }
    }

    #[must_use]
    pub fn overworld(x: i32, y: i32, z: i32) -> Self {
        Self::new(x, y, z, "minecraft:overworld")
    }

    /// Coordenada de chunk `(cx, cz)` usando divisão inteira para baixo (`floor_div`).
    #[must_use]
    pub fn chunk_coords(&self) -> (i32, i32) {
        (
            self.x.div_euclid(CHUNK_SIZE_BLOCKS),
            self.z.div_euclid(CHUNK_SIZE_BLOCKS),
        )
    }

    /// Coordenada de região JourneyMap `(rx, rz)` (512x512 blocos).
    #[must_use]
    pub fn region_coords(&self) -> (i32, i32) {
        (
            self.x.div_euclid(REGION_SIZE_BLOCKS),
            self.z.div_euclid(REGION_SIZE_BLOCKS),
        )
    }

    /// Distância horizontal (XZ) até outro ponto.
    #[must_use]
    pub fn horizontal_distance(&self, other: &Self) -> f64 {
        let dx = f64::from(other.x - self.x);
        let dz = f64::from(other.z - self.z);
        (dx * dx + dz * dz).sqrt()
    }

    /// Distância 3D até outro ponto.
    #[must_use]
    pub fn distance_3d(&self, other: &Self) -> f64 {
        let dx = f64::from(other.x - self.x);
        let dy = f64::from(other.y - self.y);
        let dz = f64::from(other.z - self.z);
        (dx * dx + dy * dy + dz * dz).sqrt()
    }

    /// Rumo cardeal/intercardeal de `self` até `target` no plano XZ.
    #[must_use]
    pub fn bearing_to(&self, target: &Self) -> Bearing {
        let dx = f64::from(target.x - self.x);
        let dz = f64::from(target.z - self.z);
        if dx == 0.0 && dz == 0.0 {
            return Bearing::North;
        }
        // Em Minecraft: -Z é Norte (0 rad), +X é Leste (+pi/2), +Z é Sul (pi), -X é Oeste (-pi/2).
        let angle = dx.atan2(-dz).to_degrees();
        let normalized = (angle + 360.0) % 360.0;
        let sector = ((normalized + 22.5) / 45.0).floor() as usize % 8;
        match sector {
            0 => Bearing::North,
            1 => Bearing::NorthEast,
            2 => Bearing::East,
            3 => Bearing::SouthEast,
            4 => Bearing::South,
            5 => Bearing::SouthWest,
            6 => Bearing::West,
            _ => Bearing::NorthWest,
        }
    }
}

impl fmt::Display for DimPos {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {}, {}) [{}]", self.x, self.y, self.z, self.dimension)
    }
}
