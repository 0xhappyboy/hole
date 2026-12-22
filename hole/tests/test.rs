#[cfg(test)]
mod tests {
    use crate::*;
    use hole::{HoleError, HolePuncher, Message, Peer, PunchServer, UdpTransport};
    use std::net::SocketAddr;
    use tokio::time::{Duration, sleep};
    #[test]
    fn test_message_register_serialize() {
        let msg = Message::Register { id: "test-room".to_string() };
        let bytes = msg.to_bytes().unwrap();
        let decoded = Message::from_bytes(&bytes).unwrap();
        assert!(matches!(decoded, Message::Register { id } if id == "test-room"));
    }
    #[test]
    fn test_message_peer_info_serialize() {
        let addr: SocketAddr = "127.0.0.1:8080".parse().unwrap();
        let msg = Message::PeerInfo { id: "peer1".to_string(), addr };
        let bytes = msg.to_bytes().unwrap();
        let decoded = Message::from_bytes(&bytes).unwrap();
        assert!(matches!(decoded, Message::PeerInfo { id, addr: a } if id == "peer1" && a == addr));
    }
    #[test]
    fn test_message_data_serialize() {
        let data = b"hello world".to_vec();
        let msg = Message::Data(data.clone());
        let bytes = msg.to_bytes().unwrap();
        let decoded = Message::from_bytes(&bytes).unwrap();
        assert!(matches!(decoded, Message::Data(d) if d == data));
    }
    #[test]
    fn test_message_punch_serialize() {
        let msg = Message::Punch;
        let bytes = msg.to_bytes().unwrap();
        let decoded = Message::from_bytes(&bytes).unwrap();
        assert!(matches!(decoded, Message::Punch));
    }
    #[test]
    fn test_message_punch_ack_serialize() {
        let msg = Message::PunchAck;
        let bytes = msg.to_bytes().unwrap();
        let decoded = Message::from_bytes(&bytes).unwrap();
        assert!(matches!(decoded, Message::PunchAck));
    }
    #[test]
    fn test_message_invalid_bytes() {
        let invalid = b"not a valid message";
        let result = Message::from_bytes(invalid);
        assert!(result.is_err());
    }
    #[test]
    fn test_hole_error_display() {
        let err = HoleError::PunchFailed;
        assert_eq!(format!("{}", err), "Hole punching failed");
        let err = HoleError::Timeout;
        assert_eq!(format!("{}", err), "Operation timeout");
        let err = HoleError::PeerNotFound;
        assert_eq!(format!("{}", err), "Peer not found");
    }
    #[test]
    fn test_hole_error_from_io() {
        let io_err = std::io::Error::new(std::io::ErrorKind::NotFound, "test");
        let err: HoleError = io_err.into();
        assert!(matches!(err, HoleError::Io(_)));
    }
    #[tokio::test]
    async fn test_udp_transport_bind() {
        let transport = UdpTransport::bind("0.0.0.0:0").await;
        assert!(transport.is_ok());
    }
    #[tokio::test]
    async fn test_udp_transport_send_recv() {
        let transport1 = UdpTransport::bind("0.0.0.0:0").await.unwrap();
        let transport2 = UdpTransport::bind("0.0.0.0:0").await.unwrap();
        let addr1 = transport1.local_addr().unwrap();
        let addr2 = transport2.local_addr().unwrap();
        // Send from 1 to 2
        transport1.send_to(b"hello", addr2).await.unwrap();
        let mut buf = vec![0u8; 1024];
        let (n, from) = transport2.recv_from(&mut buf).await.unwrap();
        assert_eq!(&buf[..n], b"hello");
        assert_eq!(from, addr1);
    }
    #[tokio::test]
    async fn test_udp_transport_local_addr() {
        let transport = UdpTransport::bind("127.0.0.1:0").await.unwrap();
        let addr = transport.local_addr().unwrap();
        assert_eq!(addr.ip().to_string(), "127.0.0.1");
    }
    #[tokio::test]
    async fn test_server_register_and_exchange() {
        // Start server
        let server = PunchServer::bind("127.0.0.1:0").await.unwrap();
        let server_addr = server.transport().local_addr().unwrap();
        tokio::spawn(async move {
            server.run().await.unwrap();
        });
        sleep(Duration::from_millis(100)).await;
        // Client A registers
        let mut peer_a = Peer::connect(&server_addr.to_string(), "room1").await.unwrap();
        // Client B registers
        let mut peer_b = Peer::connect(&server_addr.to_string(), "room1").await.unwrap();
        // Both should get peer info
        let peer_a_addr = peer_a.wait_for_peer().await.unwrap();
        let peer_b_addr = peer_b.wait_for_peer().await.unwrap();
        // Addresses should be different (different sockets)
        assert_ne!(peer_a_addr, peer_b_addr);
    }
    #[tokio::test]
    async fn test_hole_punch_local() {
        // Local hole punching should work without NAT
        let transport1 = UdpTransport::bind("127.0.0.1:0").await.unwrap();
        let transport2 = UdpTransport::bind("127.0.0.1:0").await.unwrap();
        let addr1 = transport1.local_addr().unwrap();
        let addr2 = transport2.local_addr().unwrap();
        // Spawn responder
        let responder = tokio::spawn(async move {
            let mut buf = vec![0u8; 1024];
            loop {
                let (n, from) = transport2.recv_from(&mut buf).await.unwrap();
                if let Ok(Message::Punch) = Message::from_bytes(&buf[..n]) {
                    transport2.send_to(&Message::PunchAck.to_bytes().unwrap(), from).await.unwrap();
                    break;
                }
            }
        });
        // Puncher
        let puncher = HolePuncher::new(&transport1);
        let result = puncher.punch(addr2).await;
        assert!(result.is_ok());
        responder.await.unwrap();
    }
    #[tokio::test]
    async fn test_peer_send_recv() {
        let transport1 = UdpTransport::bind("127.0.0.1:0").await.unwrap();
        let transport2 = UdpTransport::bind("127.0.0.1:0").await.unwrap();
        let addr1 = transport1.local_addr().unwrap();
        let addr2 = transport2.local_addr().unwrap();
        // Create peers manually for testing
        let peer1 = Peer::from_transport(transport1, "peer1".to_string(), addr1, Some(addr2));
        let peer2 = Peer::from_transport(transport2, "peer2".to_string(), addr2, Some(addr1));
        // Send from 1 to 2
        peer1.send_to(b"test data", addr2).await.unwrap();
        // Receive on 2
        let (data, from) = peer2.recv().await.unwrap();
        assert_eq!(data, b"test data");
        assert_eq!(from, addr1);
    }
    #[tokio::test]
    async fn test_multiple_clients_same_room() {
        let server = PunchServer::bind("127.0.0.1:0").await.unwrap();
        let server_addr = server.transport().local_addr().unwrap();
        tokio::spawn(async move {
            server.run().await.unwrap();
        });
        sleep(Duration::from_millis(100)).await;
        // First pair
        let mut a1 = Peer::connect(&server_addr.to_string(), "room1").await.unwrap();
        let mut b1 = Peer::connect(&server_addr.to_string(), "room1").await.unwrap();
        let addr_a1 = a1.wait_for_peer().await.unwrap();
        let addr_b1 = b1.wait_for_peer().await.unwrap();
        // Second pair
        let mut a2 = Peer::connect(&server_addr.to_string(), "room2").await.unwrap();
        let mut b2 = Peer::connect(&server_addr.to_string(), "room2").await.unwrap();
        let addr_a2 = a2.wait_for_peer().await.unwrap();
        let addr_b2 = b2.wait_for_peer().await.unwrap();
        // Different rooms should get different peers
        assert_ne!(addr_a1, addr_a2);
        assert_ne!(addr_b1, addr_b2);
    }
    #[tokio::test]
    async fn test_message_roundtrip_all_types() {
        let messages = vec![Message::Register { id: "test".to_string() }, Message::PeerInfo { id: "peer".to_string(), addr: "127.0.0.1:8080".parse().unwrap() }, Message::Wait, Message::Punch, Message::PunchAck, Message::Data(b"data".to_vec()), Message::Ping, Message::Pong];
        for msg in messages {
            let bytes = msg.to_bytes().unwrap();
            let decoded = Message::from_bytes(&bytes).unwrap();
            // Just verify no panic, detailed matching done in other tests
            drop(decoded);
        }
    }
}
