//! A TCP proxy in front of the live server that a test can take away and
//! bring back (#66), since the shared server can't be stopped under the
//! other tests. It counts the connects it sees, and how many it holds at
//! once, so a test can see neverlight-pgtop's attempts while the server's away.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::watch;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Forward to the server.
    Up,
    /// The server's away: hold each connect a moment, then close it, as a
    /// server that's slow to refuse would.
    Down,
    /// Forward, but drop `options` from the startup packet: a pooler that
    /// loses neverlight-pgtop's limits. Needs `sslmode=disable` (the packet in the
    /// clear).
    StripOptions,
    /// Take the connection and never answer.
    Hang,
}

pub struct Flaky {
    pub port: u16,
    mode: Arc<Mutex<Mode>>,
    cut: watch::Sender<u64>,
    accepted: Arc<AtomicUsize>,
    open: Arc<AtomicUsize>,
    most_open_while_down: Arc<AtomicUsize>,
}

impl Flaky {
    /// Listening on a port of its own, forwarding to the live server.
    pub async fn start(upstream: u16) -> Flaky {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let port = listener.local_addr().expect("addr").port();
        let flaky = Flaky {
            port,
            mode: Arc::new(Mutex::new(Mode::Up)),
            cut: watch::channel(0).0,
            accepted: Arc::default(),
            open: Arc::default(),
            most_open_while_down: Arc::default(),
        };
        let (mode, cut) = (flaky.mode.clone(), flaky.cut.clone());
        let (accepted, open, most) = (
            flaky.accepted.clone(),
            flaky.open.clone(),
            flaky.most_open_while_down.clone(),
        );
        tokio::spawn(async move {
            while let Ok((client, _)) = listener.accept().await {
                accepted.fetch_add(1, Ordering::SeqCst);
                let mode = *mode.lock().unwrap_or_else(PoisonError::into_inner);
                let now_open = open.fetch_add(1, Ordering::SeqCst) + 1;
                if mode == Mode::Down {
                    most.fetch_max(now_open, Ordering::SeqCst);
                }
                let (open, cut) = (open.clone(), cut.subscribe());
                tokio::spawn(async move {
                    let _ = serve(client, upstream, mode, cut).await;
                    open.fetch_sub(1, Ordering::SeqCst);
                });
            }
        });
        flaky
    }

    /// Close every connection open through it, then behave as `mode`.
    pub fn cut(&self, mode: Mode) {
        self.set(mode);
        self.cut.send_modify(|n| *n += 1);
    }

    /// Behave as `mode` for new connections.
    pub fn set(&self, mode: Mode) {
        *self.mode.lock().unwrap_or_else(PoisonError::into_inner) = mode;
    }

    /// Connects seen so far.
    pub fn accepted(&self) -> usize {
        self.accepted.load(Ordering::SeqCst)
    }

    /// The most connects held at once while down.
    pub fn most_open_while_down(&self) -> usize {
        self.most_open_while_down.load(Ordering::SeqCst)
    }
}

async fn serve(
    mut client: TcpStream,
    upstream: u16,
    mode: Mode,
    mut cut: watch::Receiver<u64>,
) -> std::io::Result<()> {
    match mode {
        Mode::Down => {
            tokio::time::sleep(Duration::from_millis(200)).await;
            return Ok(());
        }
        Mode::Hang => {
            let _ = cut.changed().await;
            return Ok(());
        }
        Mode::Up | Mode::StripOptions => {}
    }
    let mut server = TcpStream::connect(("127.0.0.1", upstream)).await?;
    if mode == Mode::StripOptions {
        let startup = read_message(&mut client).await?;
        server.write_all(&without_options(&startup)).await?;
    }
    tokio::select! {
        _ = tokio::io::copy_bidirectional(&mut client, &mut server) => {}
        _ = cut.changed() => {}
    }
    Ok(())
}

/// A startup-phase message: its length (itself included), then the rest.
async fn read_message(stream: &mut TcpStream) -> std::io::Result<Vec<u8>> {
    let mut len = [0; 4];
    stream.read_exact(&mut len).await?;
    let mut message = len.to_vec();
    message.resize(u32::from_be_bytes(len) as usize, 0);
    stream.read_exact(&mut message[4..]).await?;
    Ok(message)
}

/// The startup packet without its `options` parameter: the protocol
/// version, then `name\0value\0` pairs, then a `\0`.
fn without_options(startup: &[u8]) -> Vec<u8> {
    let mut fields = startup[8..].split(|b| *b == 0);
    let mut body = startup[4..8].to_vec();
    while let (Some(name), Some(value)) = (fields.next(), fields.next()) {
        if name.is_empty() {
            break;
        }
        if name != b"options" {
            for part in [name, value] {
                body.extend_from_slice(part);
                body.push(0);
            }
        }
    }
    body.push(0);
    let mut message = ((body.len() + 4) as u32).to_be_bytes().to_vec();
    message.extend(body);
    message
}
