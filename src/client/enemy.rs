use bevy::{color::palettes::tailwind, prelude::*};
use bevy_rapier3d::prelude::{Collider, GravityScale, LockedAxes, Restitution, RigidBody};

use super::{ClientId, Enemy, PlayerData};

pub fn spawn_enemy(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    player_data: &PlayerData,
    client_id: ClientId,
) {
    // Spawn new enemy entity
    commands.spawn((
        PbrBundle {
            mesh: meshes.add(Cuboid::new(0.5, 0.5, 0.5)),
            material: materials.add(Color::from(tailwind::BLUE_500)),
            transform: Transform::from_translation(player_data.position),
            ..Default::default()
        },
        RigidBody::Dynamic,
        Collider::cuboid(0.25, 0.25, 0.25),
        LockedAxes::TRANSLATION_LOCKED | LockedAxes::ROTATION_LOCKED,
        Restitution::coefficient(0.0),
        GravityScale(0.0),
        Enemy {
            id: client_id,
            prev_position: player_data.position,
            position: player_data.position,
            health: player_data.health,
        },
    ));
}
