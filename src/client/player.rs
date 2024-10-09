use std::f32::consts::FRAC_PI_2;

// use crate::client::bullet::Bullet;
use crate::client::{map::WorldModelCamera, PlayerData};
use bevy::{
    color::palettes::tailwind, input::mouse::MouseMotion, pbr::NotShadowCaster, prelude::*,
    render::view::RenderLayers,
};
use bevy_rapier3d::prelude::*;
use renet::{DefaultChannel, RenetClient};

use super::{
    bullet::{throw_bullet, Bullet, BulletState},
    render::VIEW_MODEL_RENDER_LAYER,
    ClientId, DeadPlayers, LocalPlayer,
};

// Player movement speed.
const MOVE_SPEED: f32 = 2.0;

#[derive(Debug, Component)]
pub struct Player {
    pub position: Vec3,
}

#[derive(Debug, Component)]
pub struct Weapon;

pub fn spawn_view_model(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let weapon = meshes.add(Cuboid::new(0.1, 0.1, 0.5));
    let weapon_material = materials.add(Color::from(tailwind::TEAL_200));

    let sight = meshes.add(Cuboid::new(0.05, 0.05, 0.05));
    let sight_material = materials.add(Color::from(tailwind::TEAL_200));

    commands
        .spawn((
            Player {
                position: Vec3::new(0.0, 1.0, 0.0),
            },
            SpatialBundle { ..default() },
            RigidBody::Dynamic,
            Collider::cuboid(0.25, 0.25, 0.25),
            LockedAxes::ROTATION_LOCKED,
            Restitution::coefficient(0.0),
        ))
        .insert(Velocity {
            linvel: Vec3::ZERO,
            angvel: Vec3::ZERO,
        })
        .with_children(|parent| {
            parent.spawn((
                WorldModelCamera,
                Camera3dBundle {
                    projection: PerspectiveProjection {
                        fov: 90.0_f32.to_radians(),
                        ..default()
                    }
                    .into(),
                    transform: Transform::from_xyz(0.0, 0.2, 0.0),
                    ..default()
                },
            ));

            // Spawn view model camera.
            parent.spawn((
                Camera3dBundle {
                    camera: Camera {
                        // Bump the order to render on top of the world model.
                        order: 1,
                        ..default()
                    },
                    projection: PerspectiveProjection {
                        fov: 70.0_f32.to_radians(),
                        ..default()
                    }
                    .into(),
                    ..default()
                },
                // Only render objects belonging to the view model.
                RenderLayers::layer(VIEW_MODEL_RENDER_LAYER),
            ));

            // Spawn the player's right weapon.
            parent
                .spawn((
                    MaterialMeshBundle {
                        mesh: weapon,
                        material: weapon_material,
                        transform: Transform::from_xyz(0.2, -0.1, -0.25),
                        ..default()
                    },
                    // Ensure the weapon is only rendered by the view model camera.
                    RenderLayers::layer(VIEW_MODEL_RENDER_LAYER),
                    // The weapon is free-floating, so shadows would look weird.
                    NotShadowCaster,
                ))
                .insert(Weapon)
                .with_children(|parent| {
                    parent
                        .spawn((
                            MaterialMeshBundle {
                                mesh: sight,
                                material: sight_material,
                                transform: Transform::from_xyz(0.1, 0.05, -0.5),
                                ..default()
                            },
                            // Ensure the weapon is only rendered by the view model camera.
                            RenderLayers::layer(VIEW_MODEL_RENDER_LAYER),
                            // The weapon is free-floating, so shadows would look weird.
                            NotShadowCaster,
                        ))
                        .insert(Bullet);
                });
        });
}

pub fn move_player(
    mut client: ResMut<RenetClient>,
    client_id: Res<ClientId>,
    local_player: ResMut<LocalPlayer>,
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut mouse_motion: EventReader<MouseMotion>,
    mut player_query: Query<(&mut Transform, &mut Player, &mut Velocity)>,
    dead_players: Res<DeadPlayers>,
) {
    if dead_players.0.contains(&local_player.0) {
        return;
    }
    const ANGLE_EPSILON: f32 = 0.1;
    let (mut transform, mut player, mut velocity) = player_query.single_mut();
    // for motion in mouse_motion.read() {
    //     let yaw = -motion.delta.x * 0.006;
    //     let pitch = -motion.delta.y * 0.005;
    //     transform.rotate_y(yaw);
    //     transform.rotate_local_x(pitch);
    // }
    for motion in mouse_motion.read() {
        let yaw = -motion.delta.x * 0.006;
        let pitch = -motion.delta.y * 0.005;
        transform.rotate_y(yaw);
        // transform.rotate_local_x(pitch);
        let (current_yaw, mut current_pitch, current_roll) =
            transform.rotation.to_euler(EulerRot::YXZ);
        current_pitch =
            (current_pitch + pitch).clamp(-FRAC_PI_2 + ANGLE_EPSILON, FRAC_PI_2 - ANGLE_EPSILON);
        transform.rotation =
            Quat::from_euler(EulerRot::YXZ, current_yaw, current_pitch, current_roll);
    }

    let mut direction = Vec3::ZERO;

    if keyboard_input.pressed(KeyCode::KeyS) {
        direction += *transform.local_z();
    }
    if keyboard_input.pressed(KeyCode::KeyW) {
        direction -= *transform.local_z();
    }
    if keyboard_input.pressed(KeyCode::KeyA) {
        direction -= *transform.local_x();
    }
    if keyboard_input.pressed(KeyCode::KeyD) {
        direction += *transform.local_x();
    }

    if direction.length_squared() > 0.0 {
        velocity.linvel = direction.normalize() * MOVE_SPEED;
    } else {
        velocity.linvel = Vec3::ZERO;
    }

    let mut new_translation = transform.translation;
    new_translation.y = 0.5;
    transform.translation = new_translation;

    if player.position != transform.translation {
        player.position = transform.translation;

        let updated_player_position = PlayerData {
            id: client_id.0,
            position: player.position,
            health: local_player.1,
        };

        let serialized_position = bincode::serialize(&updated_player_position).unwrap();
        // let serialized_position = bincode::serialize(&player.position).unwrap();

        client.send_message(
            DefaultChannel::ReliableOrdered,
            bincode::serialize(&("POS", &serialized_position)).unwrap(),
        );
    }
}

// Handle mouse click and use throw_bullet function when click event
pub fn handle_mouse_click(
    mouse_button_input: Res<ButtonInput<MouseButton>>,
    player_query: Query<&Transform, With<Player>>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    client: ResMut<RenetClient>,
    client_id: Res<ClientId>,
    local_player: ResMut<LocalPlayer>,
    dead_players: Res<DeadPlayers>,
    bullet_state: ResMut<BulletState>,
) {
    if dead_players.0.contains(&local_player.0) {
        return;
    }
    if mouse_button_input.just_pressed(MouseButton::Left) {
        // println!("Mouse left button clicked");
        throw_bullet(
            &player_query,
            &mut commands,
            &mut meshes,
            &mut materials,
            client,
            client_id,
            bullet_state,
        );
    }
}
