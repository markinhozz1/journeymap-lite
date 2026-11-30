//! Grade de superfície explorada e renderização de minimapa em texto.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

use crate::CHUNK_SIZE_BLOCKS;

/// Amostra da superfície em uma coluna `(x, z)` de uma dimensão.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SurfaceSample {
    pub x: i32,
    pub z: i32,
    pub y: i32,
    pub block_id: String,
    pub biome_id: String,
    pub color_rgb: u32,
}

/// Mapa esparso de colunas exploradas por dimensão.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MapGrid {
    dimensions: BTreeMap<String, BTreeMap<(i32, i32), SurfaceSample>>,
}

impl MapGrid {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn record_sample(
        &mut self,
        dimension: impl Into<String>,
        x: i32,
        z: i32,
        y: i32,
        block_id: impl Into<String>,
        biome_id: impl Into<String>,
    ) {
        let block_id = block_id.into();
        let color_rgb = rgb_for_block(&block_id);
        let dim = self.dimensions.entry(dimension.into()).or_default();
        dim.insert(
            (x, z),
            SurfaceSample {
                x,
                z,
                y,
                block_id,
                biome_id: biome_id.into(),
                color_rgb,
            },
        );
    }

    #[must_use]
    pub fn get(&self, dimension: &str, x: i32, z: i32) -> Option<&SurfaceSample> {
        self.dimensions.get(dimension)?.get(&(x, z))
    }

    #[must_use]
    pub fn sample_count(&self, dimension: &str) -> usize {
        self.dimensions.get(dimension).map_or(0, BTreeMap::len)
    }

    #[must_use]
    pub fn total_samples(&self) -> usize {
        self.dimensions.values().map(BTreeMap::len).sum()
    }

    #[must_use]
    pub fn explored_chunks(&self, dimension: &str) -> usize {
        let Some(cols) = self.dimensions.get(dimension) else {
            return 0;
        };
        let chunks: BTreeSet<(i32, i32)> = cols
            .keys()
            .map(|(x, z)| (x.div_euclid(CHUNK_SIZE_BLOCKS), z.div_euclid(CHUNK_SIZE_BLOCKS)))
            .collect();
        chunks.len()
    }

    /// Renderiza um minimapa ASCII quadrado (`(2*radius + 1) x (2*radius + 1)`)
    /// centrado em `(center_x, center_z)`, marcando o jogador com `@` e
    /// waypoints próximos com `*`.
    #[must_use]
    pub fn render_ascii(
        &self,
        dimension: &str,
        center_x: i32,
        center_z: i32,
        radius: i32,
        waypoint_coords: &[(i32, i32)],
    ) -> Vec<String> {
        let radius = radius.clamp(1, 16);
        let cols = self.dimensions.get(dimension);
        let mut lines = Vec::with_capacity((radius * 2 + 1) as usize);
        for dz in -radius..=radius {
            let mut row = String::with_capacity((radius * 2 + 1) as usize);
            let z = center_z + dz;
            for dx in -radius..=radius {
                let x = center_x + dx;
                if dx == 0 && dz == 0 {
                    row.push('@');
                } else if waypoint_coords.contains(&(x, z)) {
                    row.push('*');
                } else if let Some(sample) = cols.and_then(|map| map.get(&(x, z))) {
                    row.push(glyph_for_block(&sample.block_id));
                } else {
                    row.push(' ');
                }
            }
            lines.push(row);
        }
        lines
    }
}

/// Cor RGB aproximada (0xRRGGBB) para renderização de tiles do mapa.
#[must_use]
pub fn rgb_for_block(block_id: &str) -> u32 {
    let name = block_id.rsplit(':').next().unwrap_or(block_id);
    if name.contains("water") {
        0x3F76E4
    } else if name.contains("lava") {
        0xCF5B13
    } else if name.contains("grass_block") || name.contains("moss") {
        0x7FB238
    } else if name.contains("leaves") || name.contains("vine") {
        0x488228
    } else if name.contains("sand") {
        0xDBD3A0
    } else if name.contains("snow") || name.contains("ice") {
        0xF0F4F8
    } else if name.contains("wood") || name.contains("log") || name.contains("planks") {
        0x8F7748
    } else if name.contains("netherrack") || name.contains("crimson") {
        0x702020
    } else if name.contains("end_stone") {
        0xDFDF9E
    } else if name.contains("stone") || name.contains("deepslate") || name.contains("ore") {
        0x707070
    } else {
        0x999999
    }
}

/// Caractere de minimapa em chat para cada tipo de bloco de superfície.
#[must_use]
pub fn glyph_for_block(block_id: &str) -> char {
    let name = block_id.rsplit(':').next().unwrap_or(block_id);
    if name.contains("water") {
        '~'
    } else if name.contains("lava") {
        '!'
    } else if name.contains("grass") {
        '.'
    } else if name.contains("leaves") || name.contains("log") {
        'T'
    } else if name.contains("sand") {
        ':'
    } else if name.contains("snow") || name.contains("ice") {
        '+'
    } else if name.contains("stone") || name.contains("deepslate") {
        '#'
    } else {
        'o'
    }
}
