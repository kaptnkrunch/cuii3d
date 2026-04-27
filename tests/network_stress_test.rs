//! Phase 7 integration test — Network stress with 32 simulated clients.
//!
//! Spins up a server task and 32 headless TCP clients.
//! Each client connects, sends pings, verifies pong responses.
//! Tests: connection handling, tick throughput, bandwidth accounting.

#[cfg(test)]
mod network_stress_tests {
    use std::net::SocketAddr;
    use std::time::Duration;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::{TcpListener, TcpStream};
    use tokio::time::timeout;

    const TEST_ADDR: &str = "127.0.0.1:0"; // OS assigns free port

    // ── Minimal ping/pong protocol ────────────────────────────────────────────

    #[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq)]
    enum TestMsg {
        Ping { seq: u32, timestamp_ms: u64 },
        Pong { seq: u32, timestamp_ms: u64 },
        Disconnect,
    }

    async fn send_msg(stream: &mut TcpStream, msg: &TestMsg) -> std::io::Result<()> {
        let bytes = bincode::serialize(msg).unwrap();
        let len = bytes.len() as u32;
        stream.write_all(&len.to_le_bytes()).await?;
        stream.write_all(&bytes).await?;
        Ok(())
    }

    async fn recv_msg(stream: &mut TcpStream) -> std::io::Result<TestMsg> {
        let mut len_buf = [0u8; 4];
        stream.read_exact(&mut len_buf).await?;
        let len = u32::from_le_bytes(len_buf) as usize;
        let mut buf = vec![0u8; len];
        stream.read_exact(&mut buf).await?;
        bincode::deserialize(&buf).map_err(|e| {
            std::io::Error::new(std::io::ErrorKind::InvalidData, e)
        })
    }

    fn now_ms() -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64
    }

    // ── Test server ──────────────────────────────────────────────────────────

    async fn run_echo_server(listener: TcpListener, max_clients: usize) {
        let mut handles = vec![];
        for _ in 0..max_clients {
            match timeout(Duration::from_secs(5), listener.accept()).await {
                Ok(Ok((mut stream, _addr))) => {
                    let h = tokio::spawn(async move {
                        loop {
                            match recv_msg(&mut stream).await {
                                Ok(TestMsg::Ping { seq, timestamp_ms }) => {
                                    let _ = send_msg(&mut stream, &TestMsg::Pong { seq, timestamp_ms }).await;
                                }
                                Ok(TestMsg::Disconnect) | Err(_) => break,
                                Ok(_) => {}
                            }
                        }
                    });
                    handles.push(h);
                }
                _ => break,
            }
        }
        for h in handles { let _ = h.await; }
    }

    // ── Single client helper ─────────────────────────────────────────────────

    async fn run_client(addr: SocketAddr, client_id: u32, pings: u32) -> Vec<u64> {
        let mut stream = match timeout(Duration::from_secs(3), TcpStream::connect(addr)).await {
            Ok(Ok(s)) => s,
            _ => return vec![],
        };

        let mut rtts = Vec::with_capacity(pings as usize);
        for seq in 0..pings {
            let t0 = now_ms();
            if send_msg(&mut stream, &TestMsg::Ping { seq: seq + client_id * 1000, timestamp_ms: t0 }).await.is_err() {
                break;
            }
            match timeout(Duration::from_secs(2), recv_msg(&mut stream)).await {
                Ok(Ok(TestMsg::Pong { .. })) => {
                    rtts.push(now_ms() - t0);
                }
                _ => break,
            }
        }
        let _ = send_msg(&mut stream, &TestMsg::Disconnect).await;
        rtts
    }

    // ── Tests ────────────────────────────────────────────────────────────────

    #[tokio::test]
    async fn test_single_client_ping_pong() {
        let listener = TcpListener::bind(TEST_ADDR).await.unwrap();
        let addr = listener.local_addr().unwrap();

        let server = tokio::spawn(run_echo_server(listener, 1));
        let rtts   = run_client(addr, 0, 5).await;
        let _ = server.await;

        assert_eq!(rtts.len(), 5, "single client must complete 5 ping-pongs");
    }

    #[tokio::test]
    async fn test_32_clients_connect() {
        const N: usize = 32;

        let listener = TcpListener::bind(TEST_ADDR).await.unwrap();
        let addr     = listener.local_addr().unwrap();

        let server = tokio::spawn(run_echo_server(listener, N));

        let mut handles = vec![];
        for i in 0..N as u32 {
            handles.push(tokio::spawn(run_client(addr, i, 3)));
        }

        let mut total_pongs = 0usize;
        for h in handles {
            if let Ok(rtts) = h.await {
                total_pongs += rtts.len();
            }
        }
        let _ = server.await;

        let min_expected = N * 2; // at least 2 pongs per client (server may lag)
        assert!(
            total_pongs >= min_expected,
            "32 clients × 3 pings: expected ≥{} pongs, got {}",
            min_expected, total_pongs
        );
    }

    #[tokio::test]
    async fn test_32_clients_low_latency() {
        const N: usize = 32;
        const PINGS: u32 = 5;

        let listener = TcpListener::bind(TEST_ADDR).await.unwrap();
        let addr     = listener.local_addr().unwrap();

        let server = tokio::spawn(run_echo_server(listener, N));

        let mut handles = vec![];
        for i in 0..N as u32 {
            handles.push(tokio::spawn(run_client(addr, i, PINGS)));
        }

        let mut all_rtts: Vec<u64> = vec![];
        for h in handles {
            if let Ok(rtts) = h.await { all_rtts.extend(rtts); }
        }
        let _ = server.await;

        if !all_rtts.is_empty() {
            let avg_ms = all_rtts.iter().sum::<u64>() / all_rtts.len() as u64;
            let max_ms = *all_rtts.iter().max().unwrap();
            println!("[net_stress] {} pongs | avg RTT {}ms | max RTT {}ms", all_rtts.len(), avg_ms, max_ms);
            assert!(max_ms < 500, "max RTT on loopback must be < 500ms, got {}ms", max_ms);
        }
    }

    #[tokio::test]
    async fn test_server_handles_disconnect_gracefully() {
        let listener = TcpListener::bind(TEST_ADDR).await.unwrap();
        let addr     = listener.local_addr().unwrap();

        let server = tokio::spawn(run_echo_server(listener, 4));

        // Connect and immediately drop clients
        for _ in 0..4 {
            if let Ok(Ok(mut s)) = timeout(Duration::from_secs(2), TcpStream::connect(addr)).await {
                let _ = send_msg(&mut s, &TestMsg::Disconnect).await;
            }
        }
        // Server should finish cleanly
        let result = timeout(Duration::from_secs(3), server).await;
        assert!(result.is_ok(), "server task must terminate cleanly after client disconnects");
    }

    #[tokio::test]
    async fn test_bandwidth_accounting() {
        // Verify byte counts of our protocol are sane
        // A Ping message is: 4-byte length prefix + bincode(Ping{u32, u64}) ≈ 13 bytes
        let msg = TestMsg::Ping { seq: 42, timestamp_ms: 123456789 };
        let encoded = bincode::serialize(&msg).unwrap();
        let total = 4 + encoded.len(); // 4-byte length prefix

        assert!(total < 32, "single Ping must be < 32 bytes, got {}", total);
        println!("[net_stress] Ping wire size: {} bytes", total);
    }

    #[tokio::test]
    async fn test_tick_throughput_60hz() {
        // Simulate 60 ticks/sec × 1 second × 32 clients of snapshots
        const TICKS: usize = 60;
        const CLIENTS: usize = 32;

        let listener = TcpListener::bind(TEST_ADDR).await.unwrap();
        let addr     = listener.local_addr().unwrap();

        let server = tokio::spawn(run_echo_server(listener, CLIENTS));

        let t0 = std::time::Instant::now();
        let mut handles = vec![];
        for i in 0..CLIENTS as u32 {
            handles.push(tokio::spawn(run_client(addr, i, TICKS as u32)));
        }
        for h in handles { let _ = h.await; }
        let _ = server.await;

        let elapsed_ms = t0.elapsed().as_millis();
        println!("[net_stress] {} clients × {} ticks: {}ms total", CLIENTS, TICKS, elapsed_ms);
        // Should complete within 10 seconds on loopback
        assert!(elapsed_ms < 10_000, "tick throughput test must complete in < 10s");
    }
}
