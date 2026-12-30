//! The HTTP client the shared modules ask for. A phone's proxy and VPN are the system's
//! business, so there's no proxy setting here: only what the desktop's `proxy.rs` does
//! besides it (one client, its timeouts, the stop at Google's bot check).

use std::sync::OnceLock;
use std::time::Duration;

use tokio::net::TcpStream;

pub const CONNECT: Duration = Duration::from_secs(15);

pub struct Setting;

impl Setting {
    pub fn resolve(&self) -> Option<url::Url> {
        None
    }
}

pub fn active() -> &'static Setting {
    &Setting
}

pub fn in_use() -> bool {
    false
}

pub fn apply(b: reqwest::ClientBuilder) -> reqwest::ClientBuilder {
    b
}

/// Google's "unusual traffic" page (see the desktop's `proxy::BotCheck`).
#[derive(Debug)]
pub struct BotCheck;

impl std::fmt::Display for BotCheck {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(crate::tr!("backend-bot-check"))
    }
}

impl std::error::Error for BotCheck {}

fn is_bot_check(u: &url::Url) -> bool {
    let host = u.host_str().unwrap_or_default();
    (host == "google.com" || host.ends_with(".google.com")) && (u.path() == "/sorry" || u.path().starts_with("/sorry/"))
}

pub fn hit_bot_check(e: &(dyn std::error::Error + 'static)) -> bool {
    std::iter::successors(Some(e), |e| e.source()).any(|e| e.is::<BotCheck>())
}

pub fn http() -> reqwest::Client {
    static HTTP: OnceLock<reqwest::Client> = OnceLock::new();
    HTTP.get_or_init(|| {
        reqwest::Client::builder()
            .connect_timeout(CONNECT)
            .pool_idle_timeout(Duration::from_secs(30))
            .read_timeout(Duration::from_secs(30))
            .redirect(reqwest::redirect::Policy::custom(|a| if is_bot_check(a.url()) { a.error(BotCheck) } else { reqwest::redirect::Policy::default().redirect(a) }))
            .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/140.0 Safari/537.36")
            .build()
            .unwrap_or_default()
    })
    .clone()
}

pub fn can_switch_exit() -> bool {
    false
}

pub async fn new_circuit(_: impl AsyncFn(&reqwest::Client) -> bool) -> bool {
    false
}

pub async fn connect(host: &str, port: u16) -> anyhow::Result<TcpStream> {
    Ok(TcpStream::connect((host, port)).await?)
}
