use bevy::{prelude::*, utils::{HashMap, HashSet}};
use serde::{Deserialize, Serialize};

pub mod render;
pub mod player;
pub mod map;
pub mod bullet;
pub mod enemy;
pub mod network;


#[derive(Resource, Serialize, Deserialize, Hash, PartialEq, Eq, Debug, Clone, Copy)]
#[serde(transparent)]
pub struct ClientId(pub u64);

#[derive(Resource)]
pub struct LocalPlayer(pub ClientId, pub u32);

#[derive(Resource, Serialize, Deserialize)]
pub struct PlayersConnected(pub HashMap<ClientId, PlayerData>);

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PlayerData {
    pub id: u64,
    pub position: Vec3,
    pub health: u32,
}

#[derive(Debug, Component)]
pub struct Enemy {
    pub id: ClientId,
    pub prev_position: Vec3,
    pub position: Vec3,
    pub health: u32,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct BulletData {
    pub id: u64,
    pub position: Vec3,
    pub direction: Dir3,
}

#[derive(Resource, Default)]
pub struct DeadPlayers(pub HashSet<ClientId>);

