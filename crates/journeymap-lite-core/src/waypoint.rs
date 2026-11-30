//! Gerenciamento de waypoints e pontos de morte.

use serde::{Deserialize, Serialize};
use std::fmt;

use crate::geom::DimPos;
use crate::DEFAULT_MAX_DEATHPOINTS;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WaypointKind {
    Normal,
    Death,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Waypoint {
    pub id: String,
    pub name: String,
    pub pos: DimPos,
    /// Cor RGB em hexadecimal (`#RRGGBB`).
    pub color: String,
    pub enabled: bool,
    pub kind: WaypointKind,
    pub created_tick: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WaypointError {
    EmptyName,
    DuplicateName(String),
    NotFound(String),
}

impl fmt::Display for WaypointError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyName => f.write_str("nome do waypoint não pode ser vazio"),
            Self::DuplicateName(name) => write!(f, "já existe um waypoint chamado `{name}`"),
            Self::NotFound(name) => write!(f, "waypoint `{name}` não encontrado"),
        }
    }
}

impl std::error::Error for WaypointError {}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WaypointStore {
    waypoints: Vec<Waypoint>,
    max_deathpoints: usize,
    next_seq: u64,
}

impl Default for WaypointStore {
    fn default() -> Self {
        Self::new(DEFAULT_MAX_DEATHPOINTS)
    }
}

impl WaypointStore {
    #[must_use]
    pub fn new(max_deathpoints: usize) -> Self {
        Self {
            waypoints: Vec::new(),
            max_deathpoints,
            next_seq: 1,
        }
    }

    pub fn add(
        &mut self,
        name: impl Into<String>,
        pos: DimPos,
        color: impl Into<String>,
        tick: u64,
    ) -> Result<&Waypoint, WaypointError> {
        let name = name.into().trim().to_string();
        if name.is_empty() {
            return Err(WaypointError::EmptyName);
        }
        if self.find(&name).is_some() {
            return Err(WaypointError::DuplicateName(name));
        }
        let id = format!("wp_{}", self.next_seq);
        self.next_seq += 1;
        self.waypoints.push(Waypoint {
            id,
            name,
            pos,
            color: color.into(),
            enabled: true,
            kind: WaypointKind::Normal,
            created_tick: tick,
        });
        Ok(self.waypoints.last().expect("acabamos de inserir"))
    }

    /// Cria um ponto de morte automático, respeitando o limite `max_deathpoints`.
    pub fn record_death(&mut self, pos: DimPos, tick: u64) -> &Waypoint {
        let seq = self.next_seq;
        self.next_seq += 1;
        let wp = Waypoint {
            id: format!("death_{seq}"),
            name: format!("Morte #{seq}"),
            pos,
            color: "#FF3333".to_string(),
            enabled: true,
            kind: WaypointKind::Death,
            created_tick: tick,
        };
        self.waypoints.push(wp);
        self.trim_deathpoints();
        self.waypoints.last().expect("acabamos de inserir")
    }

    fn trim_deathpoints(&mut self) {
        let mut death_count = self
            .waypoints
            .iter()
            .filter(|w| w.kind == WaypointKind::Death)
            .count();
        if death_count <= self.max_deathpoints {
            return;
        }
        self.waypoints.retain(|w| {
            if w.kind == WaypointKind::Death && death_count > self.max_deathpoints {
                death_count -= 1;
                false
            } else {
                true
            }
        });
    }

    pub fn remove(&mut self, name: &str) -> Result<Waypoint, WaypointError> {
        let key = name.trim();
        let idx = self
            .waypoints
            .iter()
            .position(|w| w.name.eq_ignore_ascii_case(key))
            .ok_or_else(|| WaypointError::NotFound(key.to_string()))?;
        Ok(self.waypoints.remove(idx))
    }

    pub fn set_enabled(&mut self, name: &str, enabled: bool) -> Result<(), WaypointError> {
        let wp = self
            .waypoints
            .iter_mut()
            .find(|w| w.name.eq_ignore_ascii_case(name.trim()))
            .ok_or_else(|| WaypointError::NotFound(name.trim().to_string()))?;
        wp.enabled = enabled;
        Ok(())
    }

    #[must_use]
    pub fn find(&self, name: &str) -> Option<&Waypoint> {
        let key = name.trim();
        self.waypoints
            .iter()
            .find(|w| w.name.eq_ignore_ascii_case(key))
    }

    #[must_use]
    pub fn all(&self) -> &[Waypoint] {
        &self.waypoints
    }

    #[must_use]
    pub fn in_dimension(&self, dimension: &str) -> Vec<&Waypoint> {
        self.waypoints
            .iter()
            .filter(|w| w.pos.dimension == dimension)
            .collect()
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.waypoints.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.waypoints.is_empty()
    }
}
