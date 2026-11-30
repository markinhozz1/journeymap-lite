//! Camada WASM do JourneyMap Lite para o Horizon `f1bb66f`.
//!
//! As regras de mapa, waypoints, pontos de morte e payloads WebMap ficam em
//! `journeymap-lite-core`. Aqui registramos o bloco `waypoint_beacon`, o item
//! `atlas`, os comandos `/jm ...`, o listener de morte (`player_died`) e a
//! amostragem periódica de superfície no `server_tick`.

use journeymap_lite_core::{DimPos, JourneyMapWorld, WaypointKind};
use mod_api::{
    BlockEntityPart, BlockEntityTickReply, BlockPart, BlocksEvent, Command, CommandArgumentValue,
    Flow, Hooks, InteractionResult, ItemsEvent, PlayerDiedEvent, RegisterCommandsEvent, Registrar,
    RegistrationContext, RenderShape, RunModCommandEvent, ServerHost, ServerTickEvent,
    ServerTickPhase, Tag, Text, UseItemOnEvent, UseWithoutItemEvent,
};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

#[derive(Default)]
struct Mod;

struct WaypointMarker;

static TICKS: AtomicU64 = AtomicU64::new(0);
static WORLD: Mutex<Option<JourneyMapWorld>> = Mutex::new(None);

fn with_world<R>(f: impl FnOnce(&mut JourneyMapWorld) -> R) -> R {
    let mut guard = WORLD.lock().unwrap_or_else(|poison| poison.into_inner());
    let world = guard.get_or_insert_with(|| JourneyMapWorld::new("horizon"));
    f(world)
}

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn blocks(&self, _: &RegistrationContext, event: &mut BlocksEvent<'_>) {
        let mut beacon = mod_api::Block::new("waypoint_beacon", "minecraft:beacon");
        beacon.properties.hardness = Some(1.0);
        beacon.properties.render_shape = Some(RenderShape::Model);
        beacon.properties.occludes = Some(false);
        event.blocks.push(beacon);
    }

    fn items(&self, _: &RegistrationContext, event: &mut ItemsEvent<'_>) {
        event
            .items
            .push(mod_api::Item::new("atlas", "minecraft:filled_map"));
    }

    fn register(&self, registrar: &mut dyn Registrar, _: &RegistrationContext) {
        let kind = registrar
            .block_entity_type("waypoint")
            .blocks(&["waypoint_beacon"])
            .build();
        registrar
            .block_entity_part(&kind, WaypointMarker)
            .expect("block entity do waypoint_beacon");
    }

    fn register_commands(
        &self,
        _: &mut dyn ServerHost,
        event: &mut RegisterCommandsEvent<'_>,
    ) {
        event.commands.push(Command::new("jm status"));
        event.commands.push(Command::new("jm map"));
        event.commands.push(Command::new("jm wp list"));
        event.commands.push(Command::new("jm wp add <name:word>"));
        event.commands.push(Command::new("jm wp remove <name:word>"));
        event.commands.push(Command::new("jm wp tp <name:word>"));
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        let path = event.command.literals.as_slice();
        if path.first().map(String::as_str) != Some("jm") {
            return Flow::Continue;
        }
        let sub = path.get(1).map(String::as_str).unwrap_or("");
        let dim = event
            .command
            .dimension
            .id(host)
            .unwrap_or_else(|| "minecraft:overworld".to_string());
        let pos = event.command.position;
        let here = DimPos::new(
            pos[0].floor() as i32,
            pos[1].floor() as i32,
            pos[2].floor() as i32,
            dim,
        );

        match sub {
            "status" => {
                let status = with_world(|w| w.status_payload());
                let _ = host.commands().feedback(Text::literal(format!(
                    "JourneyMap Lite v{}: {} waypoints, {} amostras exploradas",
                    status.version, status.waypoint_count, status.explored_samples
                )));
                Flow::Cancel
            }
            "map" => {
                let lines = with_world(|w| w.render_minimap_for(&here, 5));
                let _ = host
                    .commands()
                    .feedback(Text::literal(format!("--- Mapa ({}) ---", here)));
                for line in lines {
                    let _ = host.commands().feedback(Text::literal(line));
                }
                Flow::Cancel
            }
            "wp" => handle_wp_command(host, path, &event.command, here),
            _ => Flow::Continue,
        }
    }

    fn player_died(&self, host: &mut dyn ServerHost, event: &mut PlayerDiedEvent<'_>) {
        let Some(player) = host.player(event.player) else {
            return;
        };
        let Some(loc) = player.last_death_location(host) else {
            return;
        };
        let dim = loc.dimension().to_string();
        let p = loc.pos();
        let pos = DimPos::new(p.x, p.y, p.z, dim);
        let msg = with_world(|w| {
            let wp = w.record_death(pos.clone());
            format!("JourneyMap: ponto de morte salvo: {} em {}", wp.name, wp.pos)
        });
        let _ = player.tell(host, Text::literal(msg));
    }

    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        if !matches!(event.phase, ServerTickPhase::ServerTickEnd { .. }) {
            return;
        }
        let ticks = TICKS.fetch_add(1, Ordering::Relaxed) + 1;
        with_world(|w| w.advance_tick());

        if ticks % 20 == 0 {
            sample_online_players(host);
        }
        if ticks % 200 == 0 {
            let _ = host
                .messages()
                .broadcast(Text::literal(format!("journeymap_lite: {ticks} server ticks")));
        }
    }
}

fn handle_wp_command(
    host: &mut dyn ServerHost,
    path: &[String],
    invocation: &mod_api::CommandInvocation,
    here: DimPos,
) -> Flow {
    let action = path.get(2).map(String::as_str).unwrap_or("");
    let name_arg = invocation.argument("name").and_then(|v| match v {
        CommandArgumentValue::String(s) => Some(s.as_str()),
        _ => None,
    });

    match action {
        "list" => {
            let lines: Vec<String> = with_world(|w| {
                if w.waypoints.is_empty() {
                    return vec!["JourneyMap: nenhum waypoint salvo.".to_string()];
                }
                w.waypoints
                    .all()
                    .iter()
                    .map(|wp| {
                        let dist = here.horizontal_distance(&wp.pos).round() as i64;
                        let dir = here.bearing_to(&wp.pos);
                        let tag = if wp.kind == WaypointKind::Death {
                            "[Morte] "
                        } else {
                            ""
                        };
                        format!("{}{} -> {} ({}m {})", tag, wp.name, wp.pos, dist, dir)
                    })
                    .collect()
            });
            for line in lines {
                let _ = host.commands().feedback(Text::literal(line));
            }
            Flow::Cancel
        }
        "add" => {
            let Some(name) = name_arg else {
                return Flow::Continue;
            };
            let reply = with_world(|w| match w.add_waypoint(name, here.clone(), "#33AAFF") {
                Ok(wp) => format!("JourneyMap: waypoint '{}' criado em {}", wp.name, wp.pos),
                Err(err) => format!("JourneyMap: {err}"),
            });
            let _ = host.commands().feedback(Text::literal(reply));
            Flow::Cancel
        }
        "remove" => {
            let Some(name) = name_arg else {
                return Flow::Continue;
            };
            let reply = with_world(|w| match w.waypoints.remove(name) {
                Ok(wp) => format!("JourneyMap: waypoint '{}' removido.", wp.name),
                Err(err) => format!("JourneyMap: {err}"),
            });
            let _ = host.commands().feedback(Text::literal(reply));
            Flow::Cancel
        }
        "tp" => {
            let Some(name) = name_arg else {
                return Flow::Continue;
            };
            let target = with_world(|w| w.waypoints.find(name).cloned());
            let Some(wp) = target else {
                let _ = host
                    .commands()
                    .feedback(Text::literal(format!("JourneyMap: waypoint '{name}' não encontrado.")));
                return Flow::Cancel;
            };
            if let Some(player) = host.players().acting_player() {
                let name = player
                    .profile(host)
                    .map(|p| p.name)
                    .unwrap_or_else(|| "@s".to_string());
                let cmd = format!(
                    "execute in {} run tp {} {} {} {}",
                    wp.pos.dimension, name, wp.pos.x, wp.pos.y, wp.pos.z
                );
                let _ = host.commands().run_command(&cmd);
                let _ = host.commands().feedback(Text::literal(format!(
                    "JourneyMap: teleportado para '{}' {}",
                    wp.name, wp.pos
                )));
            }
            Flow::Cancel
        }
        _ => Flow::Continue,
    }
}

fn sample_online_players(host: &mut dyn ServerHost) {
    let levels = host.levels().list_levels();
    for level in levels {
        let Some(players) = level.online_players(host) else {
            continue;
        };
        let dim = level
            .dimension()
            .id(host)
            .unwrap_or_else(|| "minecraft:overworld".to_string());
        for player in players {
            let Some([bx, by, bz]) = player.entity().block_position(host) else {
                continue;
            };
            let block_id = level
                .block(host, [bx, by - 1, bz])
                .map(|b| b.id(host))
                .unwrap_or_else(|| "minecraft:air".to_string());
            let biome_id = level
                .biome_at(host, [bx, by, bz])
                .unwrap_or_else(|| "minecraft:plains".to_string());
            with_world(|w| {
                w.grid
                    .record_sample(dim.clone(), bx, bz, by - 1, block_id, biome_id);
            });
        }
    }
}

#[mod_api::horizon_part]
impl BlockPart for WaypointMarker {
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        mark_beacon_waypoint(host, event.click.pos)
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        mark_beacon_waypoint(host, event.click.pos)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for WaypointMarker {
    fn block_entity_ticks(
        &self,
        _: &dyn mod_api::Host,
        event: &mut mod_api::BlockEntityTicksEvent<'_>,
    ) {
        event.ticks = false;
    }

    fn block_entity_tick(
        &self,
        _: &mut dyn ServerHost,
        event: &mut mod_api::BlockEntityTickEvent<'_>,
    ) {
        *event.reply = BlockEntityTickReply::Unchanged;
    }
}

fn mark_beacon_waypoint(host: &mut dyn ServerHost, pos: [i32; 3]) -> Option<InteractionResult> {
    let level = host.level(host.dimension())?;
    let entity = host.block_entity(level, pos)?;
    let wp_name = format!("Beacon_{}_{}_{}", pos[0], pos[1], pos[2]);
    let dim_pos = DimPos::overworld(pos[0], pos[1] + 1, pos[2]);
    with_world(|w| {
        let _ = w.add_waypoint(&wp_name, dim_pos, "#FFD700");
    });
    let mut data = mod_api::Compound::new();
    data.insert("Waypoint".into(), Tag::String(wp_name.as_str().into()));
    let _ = entity.merge_data(host, data);
    host.block_entity_sync(pos);
    Some(InteractionResult::Success)
}
