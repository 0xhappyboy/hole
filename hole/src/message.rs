use crate::{HoleError, HoleResult};
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Message {
    Register { id: String },
    PeerInfo { id: String, addr: SocketAddr },
    Wait,
    Punch,
    PunchAck,
    Data(Vec<u8>),
    Ping,
    Pong,
}
impl Message {
    pub fn to_bytes(&self) -> HoleResult<Vec<u8>> {
        serde_json::to_vec(self).map_err(HoleError::from)
    }
    pub fn from_bytes(data: &[u8]) -> HoleResult<Self> {
        serde_json::from_slice(data).map_err(HoleError::from)
    }
}
