use bevy::{
    math::{Dir3, Vec3},
    utils::{hashbrown::HashMap, HashSet},
};
use bevy_renet::renet::{
    transport::{ServerAuthentication, ServerConfig},
    ConnectionConfig, RenetServer, ServerEvent,
};

use multiplayer_fps_retry::{client::PlayerData, server::map::generate_map};
use renet::{transport::NetcodeServerTransport, ClientId, DefaultChannel};
use serde::{Deserialize, Serialize};
use std::{
    net::{IpAddr, Ipv4Addr, SocketAddr, UdpSocket},
    time::{Duration, SystemTime},
};

use rand::seq::IteratorRandom;

#[derive(Serialize, Deserialize, Debug)]
struct BulletData {
    id: u64,
    position: Vec3,
    direction: Dir3,
}

fn main() {
    let mut server = RenetServer::new(ConnectionConfig::default());
    let mut connected_clients: HashMap<ClientId, PlayerData> = HashMap::new();

    // Setup transport layer
    const SERVER_ADDR: SocketAddr = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)), 8080);
    let socket: UdpSocket = UdpSocket::bind(SERVER_ADDR).unwrap();
    let server_config = ServerConfig {
        current_time: SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap(),
        max_clients: 10,
        protocol_id: 0,
        public_addresses: vec![SERVER_ADDR],
        authentication: ServerAuthentication::Unsecure,
    };
    let mut transport = NetcodeServerTransport::new(server_config, socket).unwrap();

    // Set of connected clients
    let mut num_clients = 0;

    // Generate map
    let map_data = generate_map();
    let serialized_map = bincode::serialize(&map_data).unwrap();

    // get free position in the maze
    let free_positions = map_data.get_free_positions();

    let mut players_state: HashMap<u64, u32> = HashMap::new();

    println!("Server started on: {:?}", SERVER_ADDR);

    // Your gameplay loop
    loop {
        let delta_time = Duration::from_millis(16);
        // Receive new messages and update clients
        server.update(delta_time);
        let _ = transport.update(delta_time, &mut server);

        // Check for client connections/disconnections
        while let Some(event) = server.get_event() {
            match event {
                ServerEvent::ClientConnected { client_id } => {
                    println!("Client {client_id} connected");

                    // Select a random free position for the new client
                    let position = free_positions
                        .iter()
                        .filter(|&pos| {
                            !connected_clients
                                .values()
                                .any(|data| data.position == Vec3::new(pos.0, 0.5, pos.1))
                        })
                        .choose(&mut rand::thread_rng())
                        .unwrap();
                    let position_vec3 = Vec3::new(position.0, 0.5, position.1);

                    connected_clients.insert(
                        client_id,
                        PlayerData {
                            id: client_id.raw(),
                            position: position_vec3,
                            health: 5,
                        },
                    );

                    players_state.insert(client_id.raw(), 5);

                    // Send map data to new client
                    let map_message = bincode::serialize(&("MAP", &serialized_map)).unwrap();
                    server.send_message(client_id, DefaultChannel::ReliableOrdered, map_message);
                }
                ServerEvent::ClientDisconnected { client_id, reason } => {
                    println!("Client {client_id} disconnected: {reason}");
                    connected_clients.remove(&client_id);
                }
            }
        }

        // check if players list has been updated
        if num_clients != connected_clients.len() {
            num_clients = connected_clients.len();

            // Send updated player list to all clients
            let serialized_connected_clients = bincode::serialize(&connected_clients).unwrap();
            let players_message =
                bincode::serialize(&("PLAYERS", serialized_connected_clients)).unwrap();
            server.broadcast_message(DefaultChannel::ReliableOrdered, players_message);
            println!("Players connected: {:?}", connected_clients.len());
        }

      // Receive message from clients
let mut processed_messages: HashSet<String> = HashSet::new();

for (&client_id, _) in &connected_clients {
    while let Some(message) = server.receive_message(client_id, DefaultChannel::ReliableOrdered) {
        match bincode::deserialize::<(String, Vec<u8>)>(&message) {
            Ok((msg_type, data)) => {
                if processed_messages.contains(&msg_type) {
                    continue;
                }

                match msg_type.as_str() {
                    "POS" => {
                        if let Ok(player_data) = bincode::deserialize::<PlayerData>(&data) {
                            // Broadcast player id and new position to all clients
                            let updated_player_data = PlayerData {
                                id: player_data.id,
                                position: player_data.position,
                                health: player_data.health,
                            };

                            let serialized_player_data = bincode::serialize(&updated_player_data).unwrap();
                            let player_message = bincode::serialize(&("POS", &serialized_player_data)).unwrap();

                            server.broadcast_message(DefaultChannel::ReliableOrdered, player_message);
                            processed_messages.insert(msg_type.clone());
                        } else {
                            eprintln!("Error deserializing player data");
                        }
                    }

                    "BULLET" => {
                        if let Ok(bullet_data) = bincode::deserialize::<BulletData>(&data) {
                            // Broadcast bullet data to all clients
                            let serialized_bullet = bincode::serialize(&bullet_data).unwrap();
                            let bullet_message = bincode::serialize(&("BULLET", &serialized_bullet)).unwrap();
                            server.broadcast_message(DefaultChannel::ReliableOrdered, bullet_message);
                            processed_messages.insert(msg_type.clone());
                        }
                    }

                    "HIT" => {
                        if let Ok(hit_data) = bincode::deserialize::<HitData>(&data) {
                            if let Some(target) = players_state.get_mut(&hit_data.target_id) {
                                *target = target.saturating_sub(1);
                                if *target == 0 {
                                    println!("Player {:?} is dead", hit_data.target_id);
                                }
                            }

                            let serialized_state = bincode::serialize(&players_state).unwrap();
                            let state_message = bincode::serialize(&("STATE", &serialized_state)).unwrap();

                            server.broadcast_message(DefaultChannel::ReliableOrdered, state_message);
                            processed_messages.insert(msg_type.clone());
                        }
                    }

                    _ => {
                        eprintln!("Unknown message type received");
                    }
                }
            }
            Err(e) => {
                eprintln!("Error deserializing message: {:?}", e);
            }
        }
    }
}

        // Send packets to clients using the transport layer
        transport.send_packets(&mut server);

        std::thread::sleep(delta_time); // Running at 60Hz
    }
}

#[derive(Serialize, Deserialize, Debug)]
pub struct HitData {
    target_id: u64,
    source_id: u64,
}
