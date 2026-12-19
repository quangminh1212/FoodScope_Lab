//! Limits that stop one client, or a burst of traffic, from exhausting the server: a time limit per
//! request, a size limit on request bodies, a cap on simultaneous TCP connections, and two deadlines
//! on each connection (idle time and total age).
//!
//! The request limits are tower-http layers. The connection cap wraps the listener, so a client
//! past the cap waits in the kernel accept backlog instead of being given a socket.
//!
//! The connection deadlines matter because a slot is held until the connection closes. A keep-alive
//! connection that goes quiet, or a client that never sends a request, would otherwise hold its slot
//! forever: 256 such connections would shut out every other client. axum does not arm hyper's
//! header-read timer, so the deadlines are enforced here, on the I/O the connection performs.

use std::future::Future;
use std::io::{self, IoSlice};
use std::net::SocketAddr;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll};
use std::time::Duration;

use axum::http::StatusCode;
use axum::serve::Listener;
use axum::Router;
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{OwnedSemaphorePermit, Semaphore};
use tokio::time::Sleep;
use tower_http::limit::RequestBodyLimitLayer;
use tower_http::timeout::TimeoutLayer;

/// Limits applied to every request and to every connection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// Longest a handler may run before the request is answered with 503.
    pub timeout: Duration,
    /// Largest request body accepted; bigger bodies get 413. No route reads a body.
    pub max_body_bytes: usize,
    /// Most TCP connections served at the same time.
    pub max_connections: usize,
    /// Longest a connection may go without a byte read or written before the server closes it.
    /// Longer than `timeout`, so a request that is still being handled is never cut off by it.
    pub idle_timeout: Duration,
    /// Longest a connection may stay open in total, however busy. Stops a client that trickles
    /// bytes to keep its slot.
    pub max_connection_age: Duration,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            timeout: Duration::from_secs(10),
            max_body_bytes: 1024,
            max_connections: 256,
            idle_timeout: Duration::from_secs(15),
            max_connection_age: Duration::from_secs(60),
        }
    }
}

/// Applies the request time limit and the body size limit to every route and fallback.
pub fn apply_request_limits(router: Router, limits: &Limits) -> Router {
    router
        .layer(RequestBodyLimitLayer::new(limits.max_body_bytes))
        .layer(TimeoutLayer::with_status_code(
            StatusCode::SERVICE_UNAVAILABLE,
            limits.timeout,
        ))
}

/// Accepts at most `limits.max_connections` connections at once. Each accepted connection holds one
/// slot until it is closed; the accept loop waits for a free slot before it takes the next
/// connection. Every connection also closes on its own idle and age deadlines.
pub struct LimitedListener {
    inner: TcpListener,
    slots: Arc<Semaphore>,
    idle_timeout: Duration,
    max_age: Duration,
}

impl LimitedListener {
    pub fn new(inner: TcpListener, limits: &Limits) -> Self {
        Self {
            inner,
            slots: Arc::new(Semaphore::new(limits.max_connections)),
            idle_timeout: limits.idle_timeout,
            max_age: limits.max_connection_age,
        }
    }
}

/// A connection that keeps its slot for as long as it lives. It fails with `TimedOut` once it has
/// been idle for `idle_timeout` or has lived for `max_age`, which makes hyper close it.
pub struct LimitedStream {
    stream: TcpStream,
    _slot: OwnedSemaphorePermit,
    idle_timeout: Duration,
    idle: Pin<Box<Sleep>>,
    expires: Pin<Box<Sleep>>,
}

impl LimitedStream {
    /// Fails once the idle or the age deadline has passed. Polling the two sleeps also registers
    /// the task to wake when either one fires, so a connection that waits is woken on time.
    fn check_deadlines(&mut self, cx: &mut Context<'_>) -> io::Result<()> {
        let expired =
            self.expires.as_mut().poll(cx).is_ready() || self.idle.as_mut().poll(cx).is_ready();
        if expired {
            Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "connection closed by the server: idle or past its age limit",
            ))
        } else {
            Ok(())
        }
    }

    /// Records activity: the connection is idle again only after `idle_timeout` from now.
    fn touch(&mut self) {
        self.idle
            .as_mut()
            .reset(tokio::time::Instant::now() + self.idle_timeout);
    }
}

impl AsyncRead for LimitedStream {
    fn poll_read(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        let this = self.get_mut();
        if let Err(e) = this.check_deadlines(cx) {
            return Poll::Ready(Err(e));
        }
        let before = buf.filled().len();
        let poll = Pin::new(&mut this.stream).poll_read(cx, buf);
        if matches!(poll, Poll::Ready(Ok(()))) && buf.filled().len() > before {
            this.touch();
        }
        poll
    }
}

impl AsyncWrite for LimitedStream {
    fn poll_write(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        let this = self.get_mut();
        if let Err(e) = this.check_deadlines(cx) {
            return Poll::Ready(Err(e));
        }
        let poll = Pin::new(&mut this.stream).poll_write(cx, buf);
        if matches!(poll, Poll::Ready(Ok(n)) if n > 0) {
            this.touch();
        }
        poll
    }

    fn poll_write_vectored(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        bufs: &[IoSlice<'_>],
    ) -> Poll<io::Result<usize>> {
        let this = self.get_mut();
        if let Err(e) = this.check_deadlines(cx) {
            return Poll::Ready(Err(e));
        }
        let poll = Pin::new(&mut this.stream).poll_write_vectored(cx, bufs);
        if matches!(poll, Poll::Ready(Ok(n)) if n > 0) {
            this.touch();
        }
        poll
    }

    fn is_write_vectored(&self) -> bool {
        self.stream.is_write_vectored()
    }

    fn poll_flush(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        let this = self.get_mut();
        if let Err(e) = this.check_deadlines(cx) {
            return Poll::Ready(Err(e));
        }
        Pin::new(&mut this.stream).poll_flush(cx)
    }

    /// Closing is always allowed: it is how the server ends a connection that hit a deadline.
    fn poll_shutdown(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.get_mut().stream).poll_shutdown(cx)
    }
}

impl Listener for LimitedListener {
    type Io = LimitedStream;
    type Addr = SocketAddr;

    async fn accept(&mut self) -> (LimitedStream, SocketAddr) {
        loop {
            let slot = match Arc::clone(&self.slots).acquire_owned().await {
                Ok(slot) => slot,
                // The semaphore is never closed. Parking here keeps the path panic-free.
                Err(_) => std::future::pending().await,
            };
            match self.inner.accept().await {
                Ok((stream, addr)) => {
                    let conn = LimitedStream {
                        stream,
                        _slot: slot,
                        idle_timeout: self.idle_timeout,
                        idle: Box::pin(tokio::time::sleep(self.idle_timeout)),
                        expires: Box::pin(tokio::time::sleep(self.max_age)),
                    };
                    return (conn, addr);
                }
                // A connection that died during accept is skipped at once. Anything else (for
                // example EMFILE) backs off, as axum's own listener does, before retrying.
                Err(e) => {
                    if !matches!(
                        e.kind(),
                        io::ErrorKind::ConnectionAborted | io::ErrorKind::ConnectionReset
                    ) {
                        tokio::time::sleep(Duration::from_secs(1)).await;
                    }
                }
            }
        }
    }

    fn local_addr(&self) -> io::Result<SocketAddr> {
        self.inner.local_addr()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    fn limits(idle_ms: u64, age_ms: u64, max: usize) -> Limits {
        Limits {
            idle_timeout: Duration::from_millis(idle_ms),
            max_connection_age: Duration::from_millis(age_ms),
            max_connections: max,
            ..Limits::default()
        }
    }

    async fn bound(limits: &Limits) -> (LimitedListener, SocketAddr) {
        let inner = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let addr = inner.local_addr().expect("local addr");
        (LimitedListener::new(inner, limits), addr)
    }

    #[test]
    fn defaults_close_idle_connections_after_the_handler_timeout() {
        let d = Limits::default();
        assert!(
            d.idle_timeout > d.timeout,
            "a handled request is not cut off"
        );
        assert!(d.max_connection_age > d.idle_timeout);
    }

    #[tokio::test]
    async fn idle_connection_is_closed_and_frees_its_slot() {
        let (mut listener, addr) = bound(&limits(200, 5_000, 1)).await;
        let _quiet = tokio::net::TcpStream::connect(addr).await.expect("connect");
        let (mut server, _) = listener.accept().await;

        // The only slot is taken, so a second connection is not accepted yet.
        let _waiting = tokio::net::TcpStream::connect(addr).await.expect("connect");
        let blocked = tokio::time::timeout(Duration::from_millis(100), listener.accept()).await;
        assert!(blocked.is_err(), "accept waits while the slot is held");

        // Nothing is sent, so the idle deadline closes the connection with TimedOut.
        let mut buf = [0u8; 8];
        let read = tokio::time::timeout(Duration::from_secs(3), server.read(&mut buf))
            .await
            .expect("idle connection closed in time");
        assert_eq!(
            read.expect_err("idle read fails").kind(),
            io::ErrorKind::TimedOut
        );

        drop(server);
        let next = tokio::time::timeout(Duration::from_secs(3), listener.accept()).await;
        assert!(next.is_ok(), "the freed slot takes the waiting connection");
    }

    #[tokio::test]
    async fn activity_resets_the_idle_deadline_but_the_age_limit_still_applies() {
        let (mut listener, addr) = bound(&limits(300, 1_200, 4)).await;
        let mut client = tokio::net::TcpStream::connect(addr).await.expect("connect");
        let (mut server, _) = listener.accept().await;
        let started = tokio::time::Instant::now();
        // One byte every 100 ms: each byte read counts as activity, so the 300 ms idle limit does
        // not fire, and only the 1.2 s age limit can close the connection.
        let writer = tokio::spawn(async move {
            while client.write_all(b"x").await.is_ok() {
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
        });
        let mut buf = [0u8; 64];
        let err = loop {
            match tokio::time::timeout(Duration::from_secs(5), server.read(&mut buf)).await {
                Ok(Ok(0)) => panic!("the client did not close"),
                Ok(Ok(_)) => continue,
                Ok(Err(e)) => break e,
                Err(_) => panic!("the connection outlived its age limit"),
            }
        };
        writer.abort();
        assert_eq!(err.kind(), io::ErrorKind::TimedOut);
        assert!(
            started.elapsed() >= Duration::from_millis(900),
            "closed by the age limit, not by the idle limit: {:?}",
            started.elapsed()
        );
    }
}
