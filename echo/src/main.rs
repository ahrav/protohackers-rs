use std::{env, net::SocketAddr};
use tokio::io::{self, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream, UdpSocket};

#[tokio::main(flavor = "multi_thread")]
async fn main() -> io::Result<()> {
    let port = env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(5050);
    let addr = format!("0.0.0.0:{port}").parse::<SocketAddr>().unwrap();

    println!("Starting echo server on TCP/UDP {}", addr);

    let tcp = run_tcp(addr);
    let upd = run_udp(addr);
    tokio::try_join!(tcp, upd)?;

    Ok(())
}

async fn run_tcp(addr: SocketAddr) -> io::Result<()> {
    let listener = TcpListener::bind(addr).await?;
    println!("TCP echo listening on {}", addr);

    let handle_tcp = async |stream: TcpStream| -> io::Result<()> {
        stream.set_nodelay(true)?;

        let (mut rd, mut wr) = stream.into_split();

        tokio::io::copy(&mut rd, &mut wr).await?;
        wr.shutdown().await
    };

    loop {
        let (stream, peer) = listener.accept().await?;
        tokio::spawn(async move {
            if let Err(e) = handle_tcp(stream).await {
                eprintln!("TCP {} error: {}", peer, e);
            }
        });
    }
}

async fn run_udp(addr: SocketAddr) -> io::Result<()> {
    let sock = UdpSocket::bind(addr).await?;
    println!("UDP echo listening on {}", addr);

    // Max UDP payload is 65507 bytes; buffer 65535 to be safe.
    let mut buf = vec![0u8; 65535];
    loop {
        let (n, peer) = sock.recv_from(&mut buf).await?;
        if let Err(e) = sock.send_to(&buf[..n], &peer).await {
            eprintln!("UDP {} error: {}", peer, e);
        }
    }
}
