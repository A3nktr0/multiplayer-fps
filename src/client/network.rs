use std::{
    io::{self, Write},
    net::{IpAddr, Ipv4Addr, SocketAddr, UdpSocket},
    time::{Duration, SystemTime},
};

use bevy::prelude::ResMut;
use renet::{
    transport::{ClientAuthentication, NetcodeClientTransport},
    ConnectionConfig, RenetClient,
};

use super::ClientId;

pub fn set_connection() -> Result<(String, String), String> {
    println!("Enter IP address: ");
    io::stdout().flush().unwrap();
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();

    let (ip, port) = if let Some(index) = input.find(':') {
        let (left, right) = input.split_at(index);
        (left.trim(), right[1..].trim())
    } else {
        (input.trim(), "8080")
    };

    // Validate IP address
    if ip.parse::<std::net::IpAddr>().is_err() {
        return Err("Invalid IP address.".to_string());
    }
    // Validate port number
    if port.parse::<u16>().is_err() || port != "8080" {
        return Err("Invalid port number.".to_string());
    }

    println!("Enter your name: ");
    io::stdout().flush().unwrap();
    let mut name = String::new();
    io::stdin().read_line(&mut name).unwrap();
    let name = name.trim();

    // Validate Name
    if name.is_empty() {
        return Err("Name cannot be empty.".to_string());
    }

    Ok((ip.to_string(), port.to_string()))
}

pub fn check_host_resolution(
    mut client: &mut ResMut<RenetClient>,
    transport: &mut ResMut<NetcodeClientTransport>,
    delta_time: Duration,
) {
    let since: SystemTime = SystemTime::now();
    while !client.is_connected() {
        transport.update(delta_time, &mut client).unwrap();
        if since.elapsed().unwrap() >= Duration::from_secs(5) {
            eprintln!("Can't connect to host");
            std::process::exit(68)
        }
        std::thread::sleep(Duration::from_millis(500));
    }
}

pub fn setup_network_client() -> Option<(RenetClient, ClientId, NetcodeClientTransport)> {
    let (ip, port) = match set_connection() {
        Ok((ip, port)) => (ip, port),
        Err(err) => {
            println!("{}", err);
            return None;
        }
    };

    let client = RenetClient::new(ConnectionConfig::default());

    // Setup transport layer
    let server_addr = SocketAddr::new(
        IpAddr::V4(ip.parse::<Ipv4Addr>().unwrap()),
        port.parse::<u16>().unwrap(),
    );

    let socket = UdpSocket::bind("0.0.0.0:0").unwrap();
    let current_time = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap();
    let authentication = ClientAuthentication::Unsecure {
        server_addr,
        client_id: current_time.as_secs() as u64,
        user_data: None,
        protocol_id: 0,
    };

    let transport = NetcodeClientTransport::new(current_time, authentication, socket).unwrap();

    Some((client, ClientId(current_time.as_secs()), transport))
}
