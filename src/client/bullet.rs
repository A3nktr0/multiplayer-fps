use bevy::prelude::*;
use bevy_rapier3d::{prelude::*, rapier::prelude::ColliderHandle};
use renet::{DefaultChannel, RenetClient};
use serde::{Deserialize, Serialize};

use crate::client::BulletData;

use super::{
    map::{Floor, Wall},
    player::Player,
    ClientId, Enemy, LocalPlayer,
};

#[derive(Debug, Component)]
pub struct Bullet;

#[derive(Default, Resource)]
pub struct BulletState {
    pub active: bool,
}

#[derive(Debug, Component)]
pub struct WallHit;

#[derive(Debug, Component)]
pub struct FloorHit;

pub fn throw_bullet(
    player_query: &Query<&Transform, With<Player>>,
    _commands: &mut Commands,
    _meshes: &mut ResMut<Assets<Mesh>>,
    _materials: &mut ResMut<Assets<StandardMaterial>>,
    mut client: ResMut<RenetClient>,
    client_id: Res<ClientId>,
    mut bullet_state: ResMut<BulletState>,
) {
    if bullet_state.active {
        return;
    }

    // Define the offset for the bullet's initial position
    const BULLET_OFFSET: Vec3 = Vec3::new(0.25, 0.05, -0.5);
    let player_transform = player_query.single();

    let bullet_direction = player_transform.forward();

    let bullet_initial_position =
        player_transform.translation + player_transform.rotation * BULLET_OFFSET;

    // Send bullet data to the server
    let bullet_data = BulletData {
        id: client_id.0,
        position: bullet_initial_position,
        direction: bullet_direction,
    };

    let serialized_bullet = bincode::serialize(&bullet_data).unwrap();
    client.send_message(
        DefaultChannel::ReliableOrdered,
        bincode::serialize(&("BULLET", &serialized_bullet)).unwrap(),
    );

    bullet_state.active = true;
}

// collider handler component
#[derive(Component, Debug)]
pub struct ColliderHandleComponent(pub ColliderHandle);

use bevy::ecs::event::EventReader;

// collision detection between bullet and floor
pub fn bullet_floor_collision(
    mut commands: Commands,
    mut collision_events: EventReader<CollisionEvent>,
    bullet_query: Query<(Entity, &Transform), With<Bullet>>,
    floor_query: Query<Entity, With<Floor>>,
    rapier_context: Res<RapierContext>,
    mut bullet_state: ResMut<BulletState>,
) {
    // despawn bullet outside the maze
    bullet_query.iter().for_each(|bullet| {
        if bullet.1.translation.y <= -0.5 {
            commands.entity(bullet.0).despawn();
            bullet_state.active = false;
        }
    });

    for collision_event in collision_events.read() {
        match collision_event {
            CollisionEvent::Started(entity1, entity2, _) => {
                let bullet_entity = if bullet_query.get(*entity1).is_ok() {
                    Some(*entity1)
                } else if bullet_query.get(*entity2).is_ok() {
                    Some(*entity2)
                } else {
                    None
                };

                let floor_entity = if floor_query.get(*entity1).is_ok() {
                    Some(*entity1)
                } else if floor_query.get(*entity2).is_ok() {
                    Some(*entity2)
                } else {
                    None
                };

                if let (Some(bullet), Some(floor)) = (bullet_entity, floor_entity) {
                    if let Some(contact) = rapier_context.contact_pair(bullet, floor) {
                        if contact.has_any_active_contact() {
                            commands.entity(bullet).despawn();
                            bullet_state.active = false;
                        }
                    }
                }
            }
            _ => {}
        }
    }
}

// collision detection between bullet and wall
pub fn bullet_wall_collision(
    mut commands: Commands,
    mut collision_events: EventReader<CollisionEvent>,
    bullet_query: Query<Entity, With<Bullet>>,
    wall_query: Query<Entity, With<Wall>>,
    rapier_context: Res<RapierContext>,
    mut bullet_state: ResMut<BulletState>,
) {
    for collision_event in collision_events.read() {
        match collision_event {
            CollisionEvent::Started(entity1, entity2, _) => {
                let bullet_entity = if bullet_query.get(*entity1).is_ok() {
                    Some(*entity1)
                } else if bullet_query.get(*entity2).is_ok() {
                    Some(*entity2)
                } else {
                    None
                };

                let wall_entity = if wall_query.get(*entity1).is_ok() {
                    Some(*entity1)
                } else if wall_query.get(*entity2).is_ok() {
                    Some(*entity2)
                } else {
                    None
                };

                if let (Some(bullet), Some(floor)) = (bullet_entity, wall_entity) {
                    if let Some(contact) = rapier_context.contact_pair(bullet, floor) {
                        if contact.has_any_active_contact() {
                            commands.entity(bullet).despawn();
                            bullet_state.active = false;
                        }
                    }
                }
            }
            _ => {}
        }
    }
}

pub fn bullet_enemy_collision(
    mut _commands: Commands,
    mut collision_events: EventReader<CollisionEvent>,
    bullet_query: Query<Entity, With<Bullet>>,
    enemy_query: Query<(Entity, &Enemy), With<Enemy>>,
    rapier_context: Res<RapierContext>,
    mut client: ResMut<RenetClient>,
    local_player: Res<LocalPlayer>,
    mut bullet_state: ResMut<BulletState>,
) {
    for collision_event in collision_events.read() {
        match collision_event {
            CollisionEvent::Started(entity1, entity2, _) => {
                let bullet_entity = if bullet_query.get(*entity1).is_ok() {
                    Some(*entity1)
                } else if bullet_query.get(*entity2).is_ok() {
                    Some(*entity2)
                } else {
                    None
                };

                let enemy_entity = if enemy_query.get(*entity1).is_ok() {
                    Some(*entity1)
                } else if enemy_query.get(*entity2).is_ok() {
                    Some(*entity2)
                } else {
                    None
                };

                if let (Some(bullet), Some(enemy)) = (bullet_entity, enemy_entity) {
                    if let Some(contact) = rapier_context.contact_pair(bullet, enemy) {
                        if contact.has_any_active_contact() {
                            #[derive(Serialize, Deserialize, Debug)]
                            struct Msg {
                                pub target_id: u64,
                                pub source_id: u64,
                            }

                            let target_id = enemy_query.get(enemy).unwrap().1.id.0;

                            let msg = bincode::serialize(&Msg {
                                target_id,
                                source_id: local_player.0 .0,
                            })
                            .unwrap();
                            client.send_message(
                                DefaultChannel::ReliableOrdered,
                                bincode::serialize(&("HIT", &msg)).unwrap(),
                            );
                            bullet_state.active = false;
                        }
                    }
                }
            }
            _ => {}
        }
    }
}
