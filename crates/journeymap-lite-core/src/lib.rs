//! Regras puras do JourneyMap Lite.
//!
//! Este crate não depende do Horizon nem do Minecraft. Ele modela coordenadas,
//! regiões 512x512, waypoints, pontos de morte, grade de superfície explorada,
//! minimapa em texto e payloads JSON compatíveis com as rotas do JourneyMap WebMap.

#![forbid(unsafe_code)]

mod geom;
mod map;
mod waypoint;
mod webmap;
mod world;

pub use geom::{Bearing, DimPos};
pub use map::{glyph_for_block, rgb_for_block, MapGrid, SurfaceSample};
pub use waypoint::{Waypoint, WaypointError, WaypointKind, WaypointStore};
pub use webmap::{
    DataPlayerPayload, DataWorldPayload, PolygonFeature, StatusPayload, TileKey,
};
pub use world::JourneyMapWorld;

/// Tamanho de uma região do JourneyMap em blocos (32x32 chunks = 512x512 blocos).
pub const REGION_SIZE_BLOCKS: i32 = 512;

/// Tamanho de um chunk em blocos.
pub const CHUNK_SIZE_BLOCKS: i32 = 16;

/// Quantidade máxima padrão de pontos de morte mantidos automaticamente.
pub const DEFAULT_MAX_DEATHPOINTS: usize = 10;
