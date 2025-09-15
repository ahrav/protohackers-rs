use serde::Deserialize;
use serde_json::Number;
use std::{env, u64};
use tokio::{
    io::{self, AsyncBufReadExt, AsyncWriteExt, BufReader, BufWriter},
    net::{TcpListener, TcpStream},
};

#[derive(Deserialize)]
struct Req {
    method: String,
    number: Number,
}

#[tokio::main]
async fn main() -> io::Result<()> {
    let port = env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(5050);

    let listener = TcpListener::bind(("0.0.0.0", port)).await?;
    loop {
        let (socket, _) = listener.accept().await?;
        tokio::spawn(async move {
            if let Err(e) = handle_conn(socket).await {
                eprintln!("conn error: {e}");
            }
        });
    }
}

async fn handle_conn(sock: TcpStream) -> io::Result<()> {
    let (rd, wr) = sock.into_split();
    let mut rd = BufReader::new(rd);
    let mut wr = BufWriter::new(wr);
    let mut line = Vec::with_capacity(256);

    loop {
        line.clear();
        let n = rd.read_until(b'\n', &mut line).await?;
        if n == 0 {
            return Ok(());
        }

        if line.last() == Some(&b'\n') {
            line.pop();
        }
        if line.last() == Some(&b'\r') {
            line.pop();
        }

        let req: Req = match serde_json::from_slice::<Req>(&line) {
            Ok(r) if r.method == "isPrime" => r,
            _ => {
                wr.write_all(b"{}\n").await?;
                return Ok(());
            }
        };

        let maybe_n = number_as_u64(&req.number);
        let is_prime = maybe_n.map_or(false, is_prime);

        let response: &[u8] = if is_prime {
            b"{\"method\":\"isPrime\",\"prime\":true}\n"
        } else {
            b"{\"method\":\"isPrime\",\"prime\":false}\n"
        };
        wr.write_all(response).await?;
        wr.flush().await?;
    }
}

fn number_as_u64(n: &Number) -> Option<u64> {
    if let Some(u) = n.as_u64() {
        return Some(u);
    }
    if let Some(i) = n.as_i64() {
        return (i >= 0).then_some(i as u64);
    }

    n.as_f64().filter(|f| f.is_finite()).and_then(|f| {
        if f.fract() == 0.0 && f >= 0.0 && f <= u64::MAX as f64 {
            Some(f as u64)
        } else {
            None
        }
    })
}

fn is_prime(n: u64) -> bool {
    if n <= 1 {
        return false;
    }
    if n <= 3 {
        return true;
    }
    if n % 2 == 0 || n % 3 == 0 {
        return false;
    }

    let limit = (n as f64).sqrt() as u64;
    let mut i = 5;
    while i <= limit {
        if n % i == 0 || n % (i + 2) == 0 {
            return false;
        }
        i += 6;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_small_primes() {
        assert!(is_prime(2));
        assert!(is_prime(3));
        assert!(is_prime(5));
        assert!(is_prime(7));
        assert!(is_prime(11));
    }

    #[test]
    fn test_non_primes() {
        assert!(!is_prime(0));
        assert!(!is_prime(1));
        assert!(!is_prime(4));
        assert!(!is_prime(9));
        assert!(!is_prime(100));
    }
}
