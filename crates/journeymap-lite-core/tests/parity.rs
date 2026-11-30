use journeymap_lite_core::{
    Bearing, DimPos, JourneyMapWorld, TileKey, WaypointError, WaypointKind,
};

#[test]
fn chunk_and_region_coords_use_floor_division() {
    let pos = DimPos::overworld(-1, 64, -513);
    assert_eq!(pos.chunk_coords(), (-1, -33));
    assert_eq!(pos.region_coords(), (-1, -2));

    let origin = DimPos::overworld(0, 64, 0);
    assert_eq!(origin.chunk_coords(), (0, 0));
    assert_eq!(origin.region_coords(), (0, 0));
}

#[test]
fn bearings_match_minecraft_axes() {
    let origin = DimPos::overworld(0, 64, 0);
    assert_eq!(origin.bearing_to(&DimPos::overworld(0, 64, -10)), Bearing::North);
    assert_eq!(origin.bearing_to(&DimPos::overworld(10, 64, 0)), Bearing::East);
    assert_eq!(origin.bearing_to(&DimPos::overworld(0, 64, 10)), Bearing::South);
    assert_eq!(origin.bearing_to(&DimPos::overworld(-10, 64, 0)), Bearing::West);
    assert_eq!(origin.bearing_to(&DimPos::overworld(10, 64, -10)), Bearing::NorthEast);
}

#[test]
fn waypoint_crud_and_case_insensitive_lookup() {
    let mut world = JourneyMapWorld::new("teste");
    world.advance_tick();
    world
        .add_waypoint("Base", DimPos::overworld(100, 64, -50), "#00FF88")
        .expect("deve criar waypoint");

    let dup = world.add_waypoint("base", DimPos::overworld(0, 64, 0), "#FFFFFF");
    assert_eq!(dup, Err(WaypointError::DuplicateName("base".to_string())));

    assert!(world.waypoints.find("BASE").is_some());
    world.waypoints.set_enabled("Base", false).expect("desabilita");
    assert!(!world.waypoints.find("base").unwrap().enabled);

    let removed = world.waypoints.remove("BASE").expect("remove");
    assert_eq!(removed.name, "Base");
    assert!(world.waypoints.is_empty());
}

#[test]
fn deathpoints_are_recorded_and_trimmed_to_limit() {
    let mut world = JourneyMapWorld::new("teste");
    for i in 0..12 {
        world.advance_tick();
        let wp = world.record_death(DimPos::overworld(i * 10, 64, 0));
        assert_eq!(wp.kind, WaypointKind::Death);
    }
    assert_eq!(world.waypoints.len(), 10);
    // Os dois primeiros pontos de morte devem ter sido removidos.
    assert_eq!(world.waypoints.all()[0].pos.x, 20);
}

#[test]
fn minimap_renders_player_waypoints_and_terrain() {
    let mut world = JourneyMapWorld::new("teste");
    world
        .add_waypoint("Mina", DimPos::overworld(1, 64, 0), "#FFAA00")
        .unwrap();
    world
        .grid
        .record_sample("minecraft:overworld", -1, 0, 64, "minecraft:water", "minecraft:river");
    world
        .grid
        .record_sample("minecraft:overworld", 0, 1, 65, "minecraft:grass_block", "minecraft:plains");

    let center = DimPos::overworld(0, 64, 0);
    let rows = world.render_minimap_for(&center, 1);
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[1], "~@*");
    assert_eq!(rows[2], " . ");
}

#[test]
fn webmap_payloads_match_expected_json_contract() {
    let mut world = JourneyMapWorld::new("mundo-horizon");
    world
        .add_waypoint("Spawn", DimPos::overworld(0, 70, 0), "#33AAFF")
        .unwrap();
    world
        .grid
        .record_sample("minecraft:overworld", 0, 0, 70, "minecraft:grass_block", "minecraft:plains");

    let status_json = world.to_status_json().expect("serializa status");
    assert!(status_json.contains("\"ready\": true"));
    assert!(status_json.contains("\"waypoint_count\": 1"));
    assert!(status_json.contains("\"explored_samples\": 1"));

    let tile = TileKey::from_pos(&DimPos::overworld(600, 64, -10), 0);
    assert_eq!(tile.route_path("minecraft:overworld"), "/tiles/minecraft_overworld/0/1/-1.png");
}
