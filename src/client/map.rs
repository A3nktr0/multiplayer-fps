use bevy::{color::palettes::tailwind, prelude::*, render::view::RenderLayers};
use bevy_rapier3d::prelude::*;
use serde::{Deserialize, Serialize};

use super::{
    player::Player,
    render::{DEFAULT_RENDER_LAYER, VIEW_MODEL_RENDER_LAYER},
    ClientId, Enemy, PlayersConnected,
};

#[derive(Debug, Component)]
pub struct WorldModelCamera;

#[derive(Component)]
pub struct Wall {
    pub ccd_enabled: bool,
}

#[derive(Component)]
pub struct Floor;

#[derive(Resource, Serialize, Deserialize)]
pub struct GameMapData {
    pub walls: Vec<(f32, f32)>,
    pub floor: (f32, f32),
    pub rows: usize,
    pub cols: usize,
}

#[derive(Resource)]
pub struct MapUpdateStatus(pub bool);
#[derive(Resource)]
pub struct MiniMapUpdateStatus(pub bool);

#[derive(Component)]
pub struct PlayerMarker;

#[derive(Component)]
pub struct EnemyMarker {
    pub id: u64,
}

pub fn render_map_if_updated(
    commands: Commands,
    meshes: ResMut<Assets<Mesh>>,
    materials: ResMut<Assets<StandardMaterial>>,
    map_data: Res<GameMapData>,
    mut map_data_updated: ResMut<MapUpdateStatus>,
) {
    if map_data_updated.0 {
        render_map(commands, meshes, materials, map_data);
        map_data_updated.0 = false;
    }
}

pub fn render_map(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    map_data: Res<GameMapData>,
) {
    let wall = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    let material = materials.add(Color::WHITE);

    let wall_instances = map_data
        .walls
        .iter()
        .map(|(x, y)| Transform::from_xyz(*x as f32, 0.5, *y as f32))
        .collect::<Vec<_>>();

    commands.spawn_batch(wall_instances.into_iter().map(move |transform| {
        (
            MaterialMeshBundle {
                mesh: wall.clone(),
                material: material.clone(),
                transform,
                ..default()
            },
            Collider::cuboid(0.5, 0.5, 0.5),
            RigidBody::Fixed,
            Wall { ccd_enabled: true },
            Ccd::enabled(),
        )
    }));

    let floor = meshes.add(Plane3d::new(Vec3::Y, Vec2::new(17.0, 17.0)));
    let material = materials.add(Color::WHITE);

    commands
        .spawn((
            MaterialMeshBundle {
                mesh: floor,
                material: material.clone(),
                transform: Transform::from_xyz(map_data.floor.0, 0.0, map_data.floor.1),
                ..default()
            },
            Collider::cuboid(16.0, 0.0, 32.0),
            RigidBody::Fixed,
        ))
        .insert(Floor);
}

pub fn spawn_lights(mut commands: Commands) {
    // Define the coordinates for the two extremities of the maze
    let extremity_1 = (0.0, 8.0);
    let extremity_2 = (16.0, 8.0);

    // Spawn a light at the first extremity
    commands.spawn((
        PointLightBundle {
            point_light: PointLight {
                color: Color::from(tailwind::PURPLE_500),
                shadows_enabled: true,
                ..default()
            },
            transform: Transform::from_xyz(extremity_1.0, 6.0, extremity_1.1),
            ..default()
        },
        RenderLayers::from_layers(&[DEFAULT_RENDER_LAYER, VIEW_MODEL_RENDER_LAYER]),
    ));

    // Spawn a light at the second extremity
    commands.spawn((
        PointLightBundle {
            point_light: PointLight {
                color: Color::from(tailwind::CYAN_500),
                shadows_enabled: true,
                ..default()
            },
            transform: Transform::from_xyz(extremity_2.0, 6.0, extremity_2.1),
            ..default()
        },
        RenderLayers::from_layers(&[DEFAULT_RENDER_LAYER, VIEW_MODEL_RENDER_LAYER]),
    ));
}

pub fn render_minimap_if_updated(
    commands: Commands,
    map_data: Res<GameMapData>,
    mut minimap_updated: ResMut<MiniMapUpdateStatus>,
    connected_players: Res<PlayersConnected>,
) {
    if minimap_updated.0 {
        // println!("Minimap update status: {:?}", minimap_updated.0);
        // println!("GameMapData before rendering minimap: {:?}", map_data.walls);
        println!("Connected players: {:?}", connected_players.0);
        render_minimap(commands, map_data, connected_players);
        minimap_updated.0 = false;
    }
}
pub fn render_minimap(
    mut commands: Commands,
    map_data: Res<GameMapData>,
    connected_players: Res<PlayersConnected>,
) {
    // println!("Rendering minimap with GameMapData: {:?}", map_data.walls);
    commands
        .spawn(NodeBundle {
            style: Style {
                position_type: PositionType::Absolute,
                bottom: Val::Px(10.0),
                left: Val::Px(10.0),
                width: Val::Px(105.0),
                height: Val::Px(105.0),
                ..Default::default()
            },
            background_color: Color::srgba(0.0, 0.0, 0.0, 0.3).into(),
            border_radius: BorderRadius::all(Val::Px(10.0)),
            ..Default::default()
        })
        .with_children(|container| {
            container
                .spawn(NodeBundle {
                    style: Style {
                        position_type: PositionType::Absolute,
                        top: Val::Px(10.0),
                        left: Val::Px(10.0),
                        ..Default::default()
                    },
                    ..Default::default()
                })
                .with_children(|map| {
                    for (x, y) in &map_data.walls {
                        map.spawn(NodeBundle {
                            style: Style {
                                position_type: PositionType::Absolute,
                                top: Val::Px(*y as f32 * 5.0),
                                left: Val::Px(*x as f32 * 5.0),
                                width: Val::Px(5.0),
                                height: Val::Px(5.0),
                                ..Default::default()
                            },
                            background_color: Color::WHITE.into(),
                            ..Default::default()
                        });
                    }
                    // Add player marker
                    map.spawn(NodeBundle {
                        style: Style {
                            position_type: PositionType::Absolute,
                            width: Val::Px(5.0),
                            height: Val::Px(5.0),
                            ..Default::default()
                        },
                        border_radius: BorderRadius::all(Val::Px(f32::MAX)),
                        background_color: Color::srgb(0.0, 1.0, 0.0).into(),
                        ..Default::default()
                    })
                    .insert(PlayerMarker);

                    // parse connected players and add markers
                    for (id, _) in &connected_players.0 {
                        println!("Enemy player id: {:?}", id);
                        map.spawn(NodeBundle {
                            style: Style {
                                position_type: PositionType::Absolute,
                                width: Val::Px(5.0),
                                height: Val::Px(5.0),
                                ..Default::default()
                            },
                            border_radius: BorderRadius::all(Val::Px(f32::MAX)),
                            background_color: Color::srgb(1.0, 0.0, 0.0).into(),
                            ..Default::default()
                        })
                        .insert(EnemyMarker { id: id.0 });
                    }
                });
        });
}

use bevy::ecs::system::ParamSet;

pub fn update_minimap_positions(
    mut param_set: ParamSet<(
        Query<(&mut Style, &PlayerMarker)>,
        Query<(&mut Style, &EnemyMarker)>,
    )>,
    player_query: Query<&Player>,
    enemy_query: Query<&Enemy>,
) {
    // Update player marker position
    let player = player_query.single();
    for (mut style, _) in param_set.p0().iter_mut() {
        style.left = Val::Px(player.position.x * 5.0);
        style.top = Val::Px(player.position.z * 5.0);
    }

    // Update enemy marker positions
    for (mut style, enemy_marker) in param_set.p1().iter_mut() {
        if let Some(enemy) = enemy_query
            .iter()
            .find(|e| e.id == ClientId(enemy_marker.id))
        {
            style.left = Val::Px(enemy.position.x * 5.0);
            style.top = Val::Px(enemy.position.z * 5.0);
        }
    }
}
