use crate::{HoleError, HoleResult, Message, UdpTransport};
use std::net::SocketAddr;
use std::time::Duration;
use tracing::info;
const PUBCHER_MESSAGE_BUFFER_SIZE: usize = 54436;
const PUBCHER_SLEEP_TIMEOUT_MS: u64 = 100;
const PUBCHER_TIMEOUT: u64 = 5;
pub struct HolePuncher<'a> {
    transport: &'a UdpTransport,
}
impl<'a> HolePuncher<'a> {
    pub fn new(transport: &'a UdpTransport) -> Self {
        Self { transport }
    }
    pub async fn punch(&self, peer_addr: SocketAddr) -> HoleResult<()> {
        info!("Starting hole punch to {}", peer_addr);
        for i in 0..5 {
            let msg = Message::Punch;
            self.transport.send_to(&msg.to_bytes()?, peer_addr).await?;
            info!("Sent punch packet {} to {}", i + 1, peer_addr);
            tokio::time::sleep(Duration::from_millis(PUBCHER_SLEEP_TIMEOUT_MS)).await;
        }
        let mut buf = vec![0u8; PUBCHER_MESSAGE_BUFFER_SIZE];
        let timeout = Duration::from_secs(PUBCHER_TIMEOUT);
        let result = tokio::time::timeout(timeout, async {
            loop {
                let (n, addr) = self.transport.recv_from(&mut buf).await?;
                if addr == peer_addr {
                    if let Ok(Message::PunchAck) = Message::from_bytes(&buf[..n]) {
                        return Ok(());
                    }
                }
            }
        })
        .await;
        match result {
            Ok(Ok(())) => {
                info!("Hole punch successful");
                Ok(())
            }
            Ok(Err(e)) => Err(e),
            Err(_) => {
                info!("Hole punch timeout");
                Err(HoleError::PunchFailed)
            }
        }
    }
    pub async fn respond_to_punch(&self, peer_addr: SocketAddr) -> HoleResult<()> {
        let msg = Message::PunchAck;
        self.transport.send_to(&msg.to_bytes()?, peer_addr).await?;
        info!("Responded to punch from {}", peer_addr);
        Ok(())
    }
}
