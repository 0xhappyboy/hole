use crate::{HoleResult, Message, UdpTransport};
use std::collections::HashMap;
use std::net::SocketAddr;
use tracing::{info, warn};
pub struct PunchServer {
    transport: UdpTransport,
    clients: HashMap<String, SocketAddr>,
}
impl PunchServer {
    pub async fn bind(addr: &str) -> HoleResult<Self> {
        let transport = UdpTransport::bind(addr).await?;
        info!("Hole punch server listening on {}", addr);
        Ok(Self { transport, clients: HashMap::new() })
    }
    pub async fn run(mut self) -> HoleResult<()> {
        let mut buf = vec![0u8; 65536];
        loop {
            let (n, addr) = self.transport.recv_from(&mut buf).await?;
            let msg = match Message::from_bytes(&buf[..n]) {
                Ok(m) => m,
                Err(e) => {
                    warn!("Invalid message from {}: {}", addr, e);
                    continue;
                }
            };
            match msg {
                Message::Register { id } => {
                    self.handle_register(id, addr).await?;
                }
                _ => {
                    warn!("Unexpected message from {}: {:?}", addr, msg);
                }
            }
        }
    }
    pub fn transport(&self) -> &UdpTransport {
        &self.transport
    }
    pub fn clients(&self) -> &HashMap<String, SocketAddr> {
        &self.clients
    }
    async fn handle_register(&mut self, id: String, addr: SocketAddr) -> HoleResult<()> {
        info!("Client registered: {} at {}", id, addr);
        if let Some(peer_addr) = self.clients.get(&id).copied() {
            let msg_a = Message::PeerInfo { id: id.clone(), addr: peer_addr };
            let msg_b = Message::PeerInfo { id: id.clone(), addr };
            self.transport.send_to(&msg_a.to_bytes()?, addr).await?;
            self.transport.send_to(&msg_b.to_bytes()?, peer_addr).await?;
            info!("Exchanged addresses for {}", id);
            self.clients.remove(&id);
        } else {
            self.clients.insert(id.clone(), addr);
            self.transport.send_to(&Message::Wait.to_bytes()?, addr).await?;
        }
        Ok(())
    }
}
