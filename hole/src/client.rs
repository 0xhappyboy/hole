use crate::punch::HolePuncher;
use crate::{HoleError, HoleResult, Message, UdpTransport};
use std::net::SocketAddr;
use tracing::info;
const PEER_UDP_BIND_LOCAL: &str = "0.0.0.0:0";
pub struct Peer {
    transport: UdpTransport,
    id: String,
    server_addr: SocketAddr,
    peer_addr: Option<SocketAddr>,
}
impl Peer {
    pub async fn connect(server_addr: &str, id: &str) -> HoleResult<Self> {
        let transport = UdpTransport::bind(PEER_UDP_BIND_LOCAL).await?;
        let server: SocketAddr = server_addr.parse().map_err(|_| HoleError::InvalidAddress(server_addr.to_string()))?;
        let mut peer = Self { transport, id: id.to_string(), server_addr: server, peer_addr: None };
        peer.register().await?;
        Ok(peer)
    }
    pub fn from_transport(transport: UdpTransport, id: String, server_addr: SocketAddr, peer_addr: Option<SocketAddr>) -> Self {
        Self { transport, id, server_addr, peer_addr }
    }
    pub fn transport(&self) -> &UdpTransport {
        &self.transport
    }
    pub fn id(&self) -> &str {
        &self.id
    }
    pub fn server_addr(&self) -> SocketAddr {
        self.server_addr
    }
    pub fn peer_addr(&self) -> Option<SocketAddr> {
        self.peer_addr
    }
    async fn register(&mut self) -> HoleResult<()> {
        let msg = Message::Register { id: self.id.clone() };
        self.transport.send_to(&msg.to_bytes()?, self.server_addr).await?;
        info!("Registered with server as {}", self.id);
        Ok(())
    }
    pub async fn wait_for_peer(&mut self) -> HoleResult<SocketAddr> {
        let mut buf = vec![0u8; 65536];
        loop {
            let (n, addr) = self.transport.recv_from(&mut buf).await?;
            let msg = match Message::from_bytes(&buf[..n]) {
                Ok(m) => m,
                Err(_) => continue,
            };
            match msg {
                Message::PeerInfo { id, addr: peer_addr } => {
                    info!("Found peer {} at {}", id, peer_addr);
                    self.peer_addr = Some(peer_addr);
                    return Ok(peer_addr);
                }
                Message::Wait => {
                    info!("Waiting for peer...");
                    tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
                    self.register().await?;
                }
                _ => {}
            }
        }
    }
    pub async fn punch(&self, peer_addr: SocketAddr) -> HoleResult<()> {
        let puncher = HolePuncher::new(&self.transport);
        puncher.punch(peer_addr).await
    }
    pub async fn send_to(&self, data: &[u8], addr: SocketAddr) -> HoleResult<()> {
        let msg = Message::Data(data.to_vec());
        self.transport.send_to(&msg.to_bytes()?, addr).await
    }
    pub async fn recv(&self) -> HoleResult<(Vec<u8>, SocketAddr)> {
        let mut buf = vec![0u8; 65536];
        let (n, addr) = self.transport.recv_from(&mut buf).await?;
        match Message::from_bytes(&buf[..n])? {
            Message::Data(data) => Ok((data, addr)),
            _ => Err(HoleError::InvalidMessage("Expected data".to_string())),
        }
    }
}
