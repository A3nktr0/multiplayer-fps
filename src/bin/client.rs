use bevy::{
    color::palettes::tailwind,
    dev_tools::fps_overlay::{FpsOverlayConfig, FpsOverlayPlugin},
    prelude::*,
    utils::HashMap,
    window::{WindowLevel, WindowResolution},
};
use bevy_rapier3d::{
    plugin::{NoUserData, RapierConfiguration, RapierContext, RapierPhysicsPlugin, TimestepMode},
    prelude::{ActiveEvents, Ccd, Collider, RigidBody, Velocity},
};
use bevy_renet::{transport::NetcodeClientPlugin, RenetClientPlugin};

use multiplayer_fps_retry::client::{
    bullet::{
        bullet_enemy_collision, bullet_floor_collision, bullet_wall_collision, Bullet, BulletState,
    },
    enemy::spawn_enemy,
    map::{
        render_map_if_updated, render_minimap_if_updated, spawn_lights, update_minimap_positions,
        GameMapData, MapUpdateStatus, MiniMapUpdateStatus,
    },
    network::{check_host_resolution, setup_network_client},
    player::{handle_mouse_click, move_player, spawn_view_model, Player},
    render::{
        display_death_message, display_win_message, spawn_text, toggle_cursor,
        DeathMessageDisplayed, WinMessageDisplayed,
    },
    BulletData, ClientId, DeadPlayers, Enemy, LocalPlayer, PlayerData, PlayersConnected,
};
use renet::{transport::NetcodeClientTransport, DefaultChannel, RenetClient};

fn main() {
    App::new()
        .add_plugins((ClientPlugin, RapierPhysicsPlugin::<NoUserData>::default()))
        .add_plugins((FpsOverlayPlugin {
            config: FpsOverlayConfig {
                text_config: TextStyle {
                    // Here we define size of our overlay
                    font_size: 20.0,
                    // We can also change color of the overlay
                    color: Color::srgb(0.0, 1.0, 0.0),
                    // If we want, we can use a custom font
                    font: default(),
                },
            },
        },))
        .run();
}

fn set_physics_params(mut rapier_context: ResMut<RapierContext>) {
    rapier_context.integration_parameters.max_ccd_substeps = 50;
}

#[derive(States, Default, Debug, Hash, Eq, PartialEq, Clone)]
pub enum AppState {
    #[default]
    InGame,
    DeathScreen,
    WinScreen,
}

#[derive(Component)]
pub struct ClientPlugin;

impl Plugin for ClientPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((RenetClientPlugin, NetcodeClientPlugin));

        if let Some((client, client_id, transport)) = setup_network_client() {
            app.insert_resource(client);
            app.insert_resource(client_id);
            app.insert_resource(transport);
            app.insert_resource(LocalPlayer(client_id, 5));

            app.insert_resource(RapierConfiguration {
                timestep_mode: TimestepMode::Fixed {
                    dt: 1.0 / 60.0, // Fixed timestep
                    substeps: 8,    // Increase the number of substeps
                },
                gravity: Vec3::new(0.0, -9.81, 0.0),
                physics_pipeline_active: true,
                query_pipeline_active: true,
                scaled_shape_subdivision: 2,
                force_update_from_transform_changes: true,
            });

            app.insert_resource(PlayersConnected(HashMap::new()));
            app.insert_resource(GameMapData {
                walls: Vec::new(),
                floor: (0.0, 0.0),
                rows: 0,
                cols: 0,
            });
            app.insert_resource(MapUpdateStatus(false));
            app.insert_resource(MiniMapUpdateStatus(false));
            app.insert_resource(DeathMessageDisplayed(false));
            app.insert_resource(WinMessageDisplayed(false));
            app.insert_resource(BulletState::default());

            app.insert_resource(DeadPlayers::default());

            app.add_plugins(DefaultPlugins.set(WindowPlugin {
                primary_window: Some(Window {
                    title: "Multiplayer FPS".to_string(),
                    resolution: WindowResolution::new(800., 600.),
                    window_level: WindowLevel::AlwaysOnTop,
                    ..Default::default()
                }),
                ..Default::default()
            }));

            app.init_state::<AppState>();

            app.add_systems(
                Startup,
                (
                    set_physics_params,
                    spawn_view_model,
                    spawn_lights,
                    spawn_text,
                )
                    .chain(),
            );

            app.add_systems(
                Update,
                (
                    handle_connection,
                    toggle_cursor,
                    render_map_if_updated.run_if(in_state(AppState::InGame)),
                    render_minimap_if_updated.run_if(in_state(AppState::InGame)),
                    update_minimap_positions,
                    move_player.run_if(in_state(AppState::InGame)),
                    handle_mouse_click.run_if(in_state(AppState::InGame)),
                    bullet_floor_collision,
                    bullet_wall_collision,
                    bullet_enemy_collision.run_if(in_state(AppState::InGame)),
                    display_death_message.run_if(in_state(AppState::DeathScreen)),
                    display_win_message.run_if(in_state(AppState::WinScreen)),
                ),
            );
        } else {
            return;
        }
    }
}

fn handle_connection(
    mut commands: Commands,
    mut client: ResMut<RenetClient>,
    local_player: ResMut<LocalPlayer>,
    mut transport: ResMut<NetcodeClientTransport>,
    mut players: ResMut<PlayersConnected>,
    mut map: ResMut<GameMapData>,
    mut map_data_updated: ResMut<MapUpdateStatus>,
    mut minimap_updated: ResMut<MiniMapUpdateStatus>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut param_set: ParamSet<(
        Query<(Entity, &mut Enemy, &mut Transform)>,
        Query<(Entity, &Player, &mut Transform)>,
    )>,
    mut dead_players: ResMut<DeadPlayers>,
    mut app_state: ResMut<NextState<AppState>>,
) {
    let delta_time = std::time::Duration::from_millis(16);
    transport
        .update(delta_time, &mut client)
        .unwrap_or_else(|_e| {});

    check_host_resolution(&mut client, &mut transport, delta_time);

    if client.is_connected() {
        let bullet_mesh = meshes.add(Sphere::new(0.05));
        let bullet_material = materials.add(Color::from(tailwind::RED_500));
        while let Some(message) = client.receive_message(DefaultChannel::ReliableOrdered) {
            match bincode::deserialize::<(String, Vec<u8>)>(&message) {
                Ok((msg_type, data)) => {
                    match msg_type.as_str() {
                        "PLAYERS" => {
                            let new_players =
                                bincode::deserialize::<PlayersConnected>(&data).unwrap();

                            // Update players list
                            players.0.retain(|key, _| new_players.0.contains_key(key));
                            // Despawn enemy entities that are no longer in the new players list
                            for (entity, enemy, _) in param_set.p0().iter() {
                                if !new_players.0.contains_key(&enemy.id) {
                                    commands.entity(entity).despawn();
                                }
                            }

                            for (client_id, player_data) in new_players.0 {
                                if !players.0.contains_key(&client_id)
                                    && client_id != local_player.0
                                {
                                    players.0.insert(client_id, player_data.clone());

                                    // // Spawn new enemy entity
                                    spawn_enemy(
                                        &mut commands,
                                        &mut meshes,
                                        &mut materials,
                                        &player_data,
                                        client_id,
                                    );
                                }

                                if client_id == local_player.0 {
                                    // init local player position with position from server
                                    if let Some((_, _, mut transform)) =
                                        param_set.p1().iter_mut().next()
                                    {
                                        transform.translation = player_data.position;
                                    }
                                }
                            }
                            minimap_updated.0 = true;
                        }

                        "POS" => {
                            if let Ok(player_data) = bincode::deserialize::<PlayerData>(&data) {
                                // Update enemy position
                                for (_, mut enemy, mut transform) in param_set.p0().iter_mut() {
                                    if enemy.id == ClientId(player_data.id) {
                                        if player_data.position != enemy.prev_position {
                                            enemy.position = player_data.position;
                                            transform.translation = player_data.position;
                                            enemy.prev_position = transform.translation;
                                        }
                                        enemy.health = player_data.health;
                                    }
                                }
                            } else {
                                eprintln!("Failed to deserialize player data");
                            }
                        }

                        "MAP" => {
                            if let Ok(map_data) = bincode::deserialize::<GameMapData>(&data) {
                                map.walls = map_data.walls;
                                map.floor = map_data.floor;
                                map.rows = map_data.rows;
                                map.cols = map_data.cols;
                                map_data_updated.0 = true;
                                minimap_updated.0 = true;
                            } else {
                                eprintln!("Failed to deserialize map data");
                            }
                        }

                        "BULLET" => {
                            if let Ok(bullet_data) = bincode::deserialize::<BulletData>(&data) {
                                commands
                                    .spawn((
                                        Bullet,
                                        Velocity::linear(bullet_data.direction * 10.0), // Set Velocity component
                                        SpatialBundle {
                                            transform: Transform::from_translation(
                                                // bullet_initial_position,
                                                bullet_data.position,
                                            ),
                                            ..default()
                                        },
                                        RigidBody::Dynamic,
                                        Collider::ball(0.025),
                                        ActiveEvents::COLLISION_EVENTS,
                                        Ccd::enabled(),
                                    ))
                                    .with_children(|parent| {
                                        parent.spawn(PbrBundle {
                                            mesh: bullet_mesh.clone(),
                                            material: bullet_material.clone(),
                                            ..default()
                                        });
                                    })
                                    .insert(Ccd::enabled());
                            } else {
                                eprintln!("Failed to deserialize bullet data");
                            }
                        }
                        "STATE" => {
                            if let Ok(players_state) =
                                bincode::deserialize::<HashMap<u64, u32>>(&data)
                            {
                                for (client_id, health) in players_state {
                                    if health == 0 {
                                        if client_id == local_player.0 .0 {
                                            app_state.set(AppState::DeathScreen);
                                            for (entity, _, _) in param_set.p1().iter() {
                                                commands
                                                    .entity(entity)
                                                    .remove::<RigidBody>()
                                                    .remove::<Collider>();
                                            }
                                        }
                                        dead_players.0.insert(ClientId(client_id));
                                    } else {
                                        if let Some(player_data) =
                                            players.0.get_mut(&ClientId(client_id))
                                        {
                                            player_data.health = health;
                                        }
                                    }
                                }

                                // Despawn enemy entity if health is zero
                                for (entity, enemy, _) in param_set.p0().iter() {
                                    if dead_players.0.contains(&enemy.id) {
                                        commands
                                            .entity(entity)
                                            .remove::<RigidBody>()
                                            .remove::<Collider>();

                                        commands.entity(entity).despawn();
                                    }
                                }

                                // check if local player is the only one alive
                                if dead_players.0.len() == players.0.len()
                                    && !dead_players.0.contains(&local_player.0)
                                {
                                    app_state.set(AppState::WinScreen);
                                }
                            } else {
                                eprintln!("Failed to deserialize players state");
                            }
                        }

                        _ => {
                            eprintln!("Unknown message type received");
                        }
                    }
                }
                Err(e) => {
                    eprintln!("Failed to deserialize message: {e}");
                }
            }
        }
    }

    let _ = transport.send_packets(&mut client);
    std::thread::sleep(delta_time);
}
