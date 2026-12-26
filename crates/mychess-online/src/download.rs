//! Downloading one file over HTTPS, and SHA-256 (spec M9-4, engine download).
//!
//! Used to fetch a program the user asked for. The caller decides what is
//! trusted: this module only moves bytes, tells the progress, stops on
//! request and refuses what is too big. The bytes are written to the file
//! the caller names (a temporary, never the final one); the check against a
//! known SHA-256 is the caller's, **before** the file is used.
//!
//! Privacy: the request carries only a generic `User-Agent` (`MyChess`), no
//! cookies, no account, no path, no machine name.

use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;
use std::time::Duration;

use reqwest::redirect::Policy;
use ring::digest;

use crate::client::install_crypto_provider;

/// Longest wait for the connection.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(15);
/// Longest silence of the server while the body flows.
const STALL_TIMEOUT: Duration = Duration::from_secs(30);
/// Redirects followed (GitHub sends releases to another host).
const MAX_REDIRECTS: usize = 5;
/// The only name the program gives itself on the network.
const USER_AGENT: &str = "MyChess";

/// Why a download did not finish. The file is removed in every case.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum DownloadError {
    /// The URL is not `https` (plain `http` only to the local machine).
    #[error("the address is not secure (https is required)")]
    InsecureUrl,
    /// The network failed (no connection, interrupted, timed out).
    #[error("network error: {0}")]
    Network(String),
    /// The server answered something other than success.
    #[error("the server answered {0}")]
    Status(u16),
    /// The body is bigger than allowed (or than the server announced).
    #[error("the file is larger than expected")]
    TooLarge,
    /// The caller asked to stop.
    #[error("cancelled")]
    Cancelled,
    /// The destination could not be written.
    #[error("cannot write the file: {0:?}")]
    Io(std::io::ErrorKind),
}

fn is_loopback(url: &reqwest::Url) -> bool {
    let Some(host) = url.host_str() else {
        return false;
    };
    let bare = host.trim_start_matches('[').trim_end_matches(']');
    bare == "localhost"
        || bare
            .parse::<std::net::IpAddr>()
            .is_ok_and(|ip| ip.is_loopback())
}

fn allowed(url: &reqwest::Url) -> bool {
    url.scheme() == "https" || (url.scheme() == "http" && is_loopback(url))
}

/// Downloads `url` into the new file `dest` (it must not exist).
///
/// - `max_bytes`: the body may not be larger (also checked against
///   `Content-Length`).
/// - `on_progress(done, total)`: called after each chunk; `total` is the
///   announced length when there is one.
/// - `cancelled()`: polled between chunks.
///
/// Redirects are followed only to `https` (or the local machine). Returns the
/// number of bytes written. On any error `dest` is deleted.
///
/// # Errors
/// See [`DownloadError`].
pub async fn download_file(
    url: &str,
    dest: &Path,
    max_bytes: u64,
    mut on_progress: impl FnMut(u64, Option<u64>) + Send,
    cancelled: impl Fn() -> bool + Send,
) -> Result<u64, DownloadError> {
    run(url, dest, max_bytes, &mut on_progress, &cancelled).await
}

async fn run(
    url: &str,
    dest: &Path,
    max_bytes: u64,
    on_progress: &mut (impl FnMut(u64, Option<u64>) + Send),
    cancelled: &(impl Fn() -> bool + Send),
) -> Result<u64, DownloadError> {
    let parsed = reqwest::Url::parse(url).map_err(|_| DownloadError::InsecureUrl)?;
    if !allowed(&parsed) {
        return Err(DownloadError::InsecureUrl);
    }
    install_crypto_provider();
    let policy = Policy::custom(|attempt| {
        if attempt.previous().len() >= MAX_REDIRECTS || !allowed(attempt.url()) {
            attempt.stop()
        } else {
            attempt.follow()
        }
    });
    let client = reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .redirect(policy)
        .connect_timeout(CONNECT_TIMEOUT)
        .build()
        .map_err(|_| DownloadError::Network("cannot start the network client".to_owned()))?;
    let response = client
        .get(parsed)
        .send()
        .await
        .map_err(|e| DownloadError::Network(describe(&e)))?;
    let status = response.status();
    if !status.is_success() {
        return Err(DownloadError::Status(status.as_u16()));
    }
    let total = response.content_length();
    if total.is_some_and(|t| t > max_bytes) {
        return Err(DownloadError::TooLarge);
    }
    // Failing to create the file must not delete what is already there.
    let file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(dest)
        .map_err(|e| DownloadError::Io(e.kind()))?;
    let result = copy_body(response, file, total, max_bytes, on_progress, cancelled).await;
    if result.is_err() {
        drop(std::fs::remove_file(dest));
    }
    result
}

async fn copy_body(
    mut response: reqwest::Response,
    mut file: std::fs::File,
    total: Option<u64>,
    max_bytes: u64,
    on_progress: &mut (impl FnMut(u64, Option<u64>) + Send),
    cancelled: &(impl Fn() -> bool + Send),
) -> Result<u64, DownloadError> {
    let mut done: u64 = 0;
    on_progress(0, total);
    loop {
        if cancelled() {
            return Err(DownloadError::Cancelled);
        }
        let chunk = tokio::time::timeout(STALL_TIMEOUT, response.chunk())
            .await
            .map_err(|_| DownloadError::Network("timed out".to_owned()))?
            .map_err(|e| DownloadError::Network(describe(&e)))?;
        let Some(chunk) = chunk else { break };
        done += chunk.len() as u64;
        if done > max_bytes {
            return Err(DownloadError::TooLarge);
        }
        file.write_all(&chunk)
            .map_err(|e| DownloadError::Io(e.kind()))?;
        on_progress(done, total);
    }
    file.flush().map_err(|e| DownloadError::Io(e.kind()))?;
    if total.is_some_and(|t| t != done) {
        return Err(DownloadError::Network("the file is incomplete".to_owned()));
    }
    Ok(done)
}

fn describe(e: &reqwest::Error) -> String {
    if e.is_connect() {
        "connection failed".to_owned()
    } else if e.is_timeout() {
        "timed out".to_owned()
    } else if e.is_body() || e.is_decode() {
        "stream interrupted".to_owned()
    } else {
        "request failed".to_owned()
    }
}

/// An incremental SHA-256.
pub struct Sha256(digest::Context);

impl Sha256 {
    /// A new hasher.
    #[must_use]
    pub fn new() -> Sha256 {
        Sha256(digest::Context::new(&digest::SHA256))
    }

    /// Adds bytes.
    pub fn update(&mut self, bytes: &[u8]) {
        self.0.update(bytes);
    }

    /// The digest as 64 lowercase hex digits.
    #[must_use]
    pub fn finish_hex(self) -> String {
        const HEX: &[u8; 16] = b"0123456789abcdef";
        let mut out = String::with_capacity(64);
        for byte in self.0.finish().as_ref() {
            out.push(char::from(HEX[usize::from(byte >> 4)]));
            out.push(char::from(HEX[usize::from(byte & 15)]));
        }
        out
    }
}

impl Default for Sha256 {
    fn default() -> Sha256 {
        Sha256::new()
    }
}

/// The SHA-256 of a file, streaming.
///
/// # Errors
/// The I/O error of reading it.
pub fn sha256_file(path: &Path) -> std::io::Result<String> {
    use std::io::Read;
    let mut file = std::fs::File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 256 * 1024];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            return Ok(hasher.finish_hex());
        }
        hasher.update(&buf[..n]);
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    use super::*;

    /// Serves `response` (raw bytes) to the first connection, once.
    async fn serve(response: Vec<u8>) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let addr = listener.local_addr().expect("addr");
        tokio::spawn(async move {
            if let Ok((mut socket, _)) = listener.accept().await {
                let mut buf = vec![0u8; 4096];
                drop(socket.read(&mut buf).await);
                drop(socket.write_all(&response).await);
                drop(socket.shutdown().await);
            }
        });
        format!("http://{addr}/file")
    }

    fn ok(body: &[u8]) -> Vec<u8> {
        let mut out = format!(
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            body.len()
        )
        .into_bytes();
        out.extend_from_slice(body);
        out
    }

    #[test]
    fn sha256_matches_the_known_vectors() {
        let mut h = Sha256::new();
        h.update(b"ab");
        h.update(b"c");
        assert_eq!(
            h.finish_hex(),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        let tmp = tempfile::tempdir().expect("tempdir");
        let path = tmp.path().join("empty");
        std::fs::write(&path, b"").expect("write");
        assert_eq!(
            sha256_file(&path).expect("hash"),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }

    #[tokio::test]
    async fn downloads_reports_progress_and_hashes() {
        let body = vec![7u8; 100_000];
        let url = serve(ok(&body)).await;
        let tmp = tempfile::tempdir().expect("tempdir");
        let dest = tmp.path().join("got.bin");
        let last = Arc::new(AtomicU64::new(0));
        let seen = Arc::clone(&last);
        let n = download_file(
            &url,
            &dest,
            1 << 20,
            move |done, total| {
                assert_eq!(total, Some(100_000));
                seen.store(done, Ordering::SeqCst);
            },
            || false,
        )
        .await
        .expect("download");
        assert_eq!(n, 100_000);
        assert_eq!(last.load(Ordering::SeqCst), 100_000);
        assert_eq!(std::fs::read(&dest).expect("read"), body);
    }

    #[tokio::test]
    async fn refuses_plain_http_to_other_hosts_and_bad_urls() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let dest = tmp.path().join("x");
        for url in ["http://example.com/a", "ftp://example.com/a", "nonsense"] {
            let r = download_file(url, &dest, 10, |_, _| {}, || false).await;
            assert_eq!(r, Err(DownloadError::InsecureUrl), "{url}");
        }
        assert!(!dest.exists());
    }

    #[tokio::test]
    async fn an_error_status_and_a_too_big_file_leave_nothing_behind() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let dest = tmp.path().join("x");
        let url = serve(
            b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec(),
        )
        .await;
        assert_eq!(
            download_file(&url, &dest, 10, |_, _| {}, || false).await,
            Err(DownloadError::Status(404))
        );
        let url = serve(ok(&[0u8; 50])).await;
        assert_eq!(
            download_file(&url, &dest, 10, |_, _| {}, || false).await,
            Err(DownloadError::TooLarge)
        );
        // No Content-Length: the cap is enforced while reading.
        let url =
            serve(b"HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n0123456789ABCDEF".to_vec()).await;
        assert_eq!(
            download_file(&url, &dest, 10, |_, _| {}, || false).await,
            Err(DownloadError::TooLarge)
        );
        assert!(!dest.exists());
    }

    #[tokio::test]
    async fn a_truncated_body_is_an_error_and_the_file_is_deleted() {
        let mut response = ok(&[1u8; 100]);
        response.truncate(response.len() - 40);
        let url = serve(response).await;
        let tmp = tempfile::tempdir().expect("tempdir");
        let dest = tmp.path().join("x");
        let r = download_file(&url, &dest, 1000, |_, _| {}, || false).await;
        assert!(matches!(r, Err(DownloadError::Network(_))), "{r:?}");
        assert!(!dest.exists());
    }

    #[tokio::test]
    async fn cancelling_stops_and_deletes() {
        let url = serve(ok(&[1u8; 1000])).await;
        let tmp = tempfile::tempdir().expect("tempdir");
        let dest = tmp.path().join("x");
        let flag = Arc::new(AtomicBool::new(false));
        let on = Arc::clone(&flag);
        let r = download_file(
            &url,
            &dest,
            1 << 20,
            move |_, _| on.store(true, Ordering::SeqCst),
            move || flag.load(Ordering::SeqCst),
        )
        .await;
        assert_eq!(r, Err(DownloadError::Cancelled));
        assert!(!dest.exists());
    }

    #[tokio::test]
    async fn an_existing_destination_is_never_overwritten() {
        let url = serve(ok(b"new")).await;
        let tmp = tempfile::tempdir().expect("tempdir");
        let dest = tmp.path().join("x");
        std::fs::write(&dest, b"mine").expect("write");
        let r = download_file(&url, &dest, 100, |_, _| {}, || false).await;
        assert!(matches!(r, Err(DownloadError::Io(_))));
        assert_eq!(std::fs::read(&dest).expect("read"), b"mine", "left alone");
    }
}
