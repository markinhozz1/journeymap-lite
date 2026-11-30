//! Payloads JSON compatíveis com as rotas do JourneyMap WebMap (`1.0.13`):
//! `/status`, `/data/world`, `/data/player`, `/data/waypoints`, `/polygons` e `/tiles`.

use serde::{Deserialize, Serialize};

use crate::geom::DimPos;

/// Resposta de `/status`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StatusPayload {
    pub ready: bool,
    pub mod_id: String,
    pub version: String,
    pub world_name: String,
    pub mc_version: String,
    pub explored_samples: usize,
    pub waypoint_count: usize,
}

/// Resposta de `/data/world`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DataWorldPayload {
    pub dimension: String,
    pub time: i64,
    pub world_border_radius: f64,
}

/// Resposta de `/data/player`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DataPlayerPayload {
    pub name: String,
    pub pos: DimPos,
    pub biome: String,
    pub yaw: f32,
}

/// Polígono de região/área para `/polygons`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PolygonFeature {
    pub id: String,
    pub label: String,
    pub dimension: String,
    pub color: String,
    pub points: Vec<(i32, i32)>,
}

/// Chave de tile para `/tiles/{dimension}/{zoom}/{rx}/{rz}.png`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TileKey {
    pub zoom: u8,
    pub region_x: i32,
    pub region_z: i32,
}

impl TileKey {
    #[must_use]
    pub fn from_pos(pos: &DimPos, zoom: u8) -> Self {
        let (region_x, region_z) = pos.region_coords();
        Self {
            zoom,
            region_x,
            region_z,
        }
    }

    #[must_use]
    pub fn route_path(self, dimension: &str) -> String {
        let dim = dimension.replace(':', "_");
        format!("/tiles/{dim}/{}/{}/{}.png", self.zoom, self.region_x, self.region_z)
    }
}
