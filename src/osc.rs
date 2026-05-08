use std::net::UdpSocket;

use rosc::{OscMessage, OscPacket, OscType, encoder};

pub const VRCHAT_OSC_IP: &str = "127.0.0.1";
pub const VRCHAT_OSC_PORT: u16 = 9000;
pub const OSC_CHATBOX_INPUT: &str = "/chatbox/input";

pub fn send_osc(text: &str, ip: &str, port: u16, make_sound: bool) -> Result<(), String> {
    let addr = format!("{}:{}", ip, port);
    let socket = UdpSocket::bind("0.0.0.0:0").map_err(|e| format!("Bind failed: {e}"))?;
    socket
        .connect(&addr)
        .map_err(|e| format!("Cannot reach {addr}: {e}"))?;
    let pkt = OscPacket::Message(OscMessage {
        addr: OSC_CHATBOX_INPUT.to_string(),
        args: vec![
            OscType::String(text.to_string()),
            OscType::Bool(true),
            OscType::Bool(make_sound),
        ],
    });
    let bytes = encoder::encode(&pkt).map_err(|e| format!("Encode: {e}"))?;
    socket.send(&bytes).map_err(|e| format!("Send: {e}"))?;
    Ok(())
}
