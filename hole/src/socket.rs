use crate::HoleResult;
use std::net::SocketAddr;
use tokio::net::UdpSocket;
pub struct UdpTransport {
    socket: UdpSocket,
}
impl UdpTransport {
    pub async fn bind(addr: &str) -> HoleResult<Self> {
        let socket = UdpSocket::bind(addr).await?;
        Ok(Self { socket })
    }
    pub async fn send_to(&self, data: &[u8], addr: SocketAddr) -> HoleResult<()> {
        self.socket.send_to(data, addr).await?;
        Ok(())
    }
    pub async fn recv_from(&self, buf: &mut [u8]) -> HoleResult<(usize, SocketAddr)> {
        let (n, addr) = self.socket.recv_from(buf).await?;
        Ok((n, addr))
    }
    pub fn local_addr(&self) -> HoleResult<SocketAddr> {
        let addr = self.socket.local_addr()?;
        if addr.ip().is_unspecified() { Ok(SocketAddr::new("127.0.0.1".parse().unwrap(), addr.port())) } else { Ok(addr) }
    }
    pub async fn connect(&self, addr: SocketAddr) -> HoleResult<()> {
        self.socket.connect(addr).await?;
        Ok(())
    }
    pub async fn send(&self, data: &[u8]) -> HoleResult<()> {
        self.socket.send(data).await?;
        Ok(())
    }
    pub async fn recv(&self, buf: &mut [u8]) -> HoleResult<usize> {
        let n = self.socket.recv(buf).await?;
        Ok(n)
    }
}
