//! Estado agregado do JourneyMap Lite: waypoints, mapa de superfície, polígonos e ticks.

use std::collections::BTreeMap;

use crate::geom::DimPos;
use crate::map::MapGrid;
use crate::waypoint::{Waypoint, WaypointError, WaypointStore};
use crate::webmap::{DataPlayerPayload, PolygonFeature, StatusPayload};

#[derive(Clone, Debug)]
pub struct JourneyMapWorld {
    pub world_name: String,
    pub tick: u64,
    pub waypoints: WaypointStore,
    pub grid: MapGrid,
    pub polygons: Vec<PolygonFeature>,
    pub players: BTreeMap<String, DataPlayerPayload>,
}

impl Default for JourneyMapWorld {
    fn default() -> Self {
        Self::new("horizon")
    }
}

impl JourneyMapWorld {
    #[must_use]
    pub fn new(world_name: impl Into<String>) -> Self {
        Self {
            world_name: world_name.into(),
            tick: 0,
            waypoints: WaypointStore::default(),
            grid: MapGrid::new(),
            polygons: Vec::new(),
            players: BTreeMap::new(),
        }
    }

    pub fn advance_tick(&mut self) {
        self.tick += 1;
    }

    pub fn update_player(
        &mut self,
        name: impl Into<String>,
        pos: DimPos,
        biome: impl Into<String>,
        yaw: f32,
    ) {
        let name = name.into();
        self.players.insert(
            name.clone(),
            DataPlayerPayload {
                name,
                pos,
                biome: biome.into(),
                yaw,
            },
        );
    }

    pub fn add_waypoint(
        &mut self,
        name: impl Into<String>,
        pos: DimPos,
        color: impl Into<String>,
    ) -> Result<&Waypoint, WaypointError> {
        self.waypoints.add(name, pos, color, self.tick)
    }

    pub fn record_death(&mut self, pos: DimPos) -> &Waypoint {
        self.waypoints.record_death(pos, self.tick)
    }

    #[must_use]
    pub fn render_minimap_for(&self, center: &DimPos, radius: i32) -> Vec<String> {
        let wp_coords: Vec<(i32, i32)> = self
            .waypoints
            .in_dimension(&center.dimension)
            .into_iter()
            .filter(|w| w.enabled)
            .map(|w| (w.pos.x, w.pos.z))
            .collect();
        self.grid
            .render_ascii(&center.dimension, center.x, center.z, radius, &wp_coords)
    }

    #[must_use]
    pub fn status_payload(&self) -> StatusPayload {
        StatusPayload {
            ready: true,
            mod_id: "journeymap_lite".to_string(),
            version: "0.1.0".to_string(),
            world_name: self.world_name.clone(),
            mc_version: "26.3".to_string(),
            explored_samples: self.grid.total_samples(),
            waypoint_count: self.waypoints.len(),
        }
    }

    pub fn to_status_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(&self.status_payload())
    }

    pub fn to_waypoints_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self.waypoints.all())
    }
}
