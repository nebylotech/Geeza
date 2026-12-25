// Built-in Telegram MTProto-over-WebSocket proxy.
// Adapted from tg-ws-proxy (Flowseal, MIT) and tg-ws-proxy-rs (valnesfjord, MIT).

use crate::i18n::AppMessage;
use aes::cipher::{KeyIvInit, StreamCipher};
use aes::Aes256;
use ctr::Ctr128BE;
use futures_util::{SinkExt, StreamExt};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::watch;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::http::HeaderValue;
use tokio_tungstenite::tungstenite::Message;
use uuid::Uuid;

type Aes256Ctr = Ctr128BE<Aes256>;

pub const DEFAULT_PORT: u16 = 1443;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TgProxyStatus {
    pub running: bool,
    pub port: u16,
    pub secret: String,
    pub link: String,
}

pub fn generate_secret() -> String {
    let bytes = *Uuid::new_v4().as_bytes();
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn decode_secret_hex(secret: &str) -> Option<[u8; 16]> {
    let clean = secret.trim().to_lowercase();
    let hex = clean
        .strip_prefix("dd")
        .or_else(|| clean.strip_prefix("ee"))
        .unwrap_or(&clean);
    if hex.len() < 32 {
        return None;
    }
    let mut out = [0u8; 16];
    for i in 0..16 {
        out[i] = u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).ok()?;
    }
    Some(out)
}

pub fn build_tg_link(port: u16, secret: &str) -> String {
    format!("tg://proxy?server=127.0.0.1&port={port}&secret={secret}")
}

pub struct TgProxyManager {
    shutdown_tx: Option<watch::Sender<bool>>,
    port: u16,
    secret: String,
}

impl TgProxyManager {
    pub fn new() -> Self {
        Self {
            shutdown_tx: None,
            port: DEFAULT_PORT,
            secret: String::new(),
        }
    }

    pub fn is_running(&self) -> bool {
        self.shutdown_tx.is_some()
    }

    pub fn status(&self, fallback_port: u16, fallback_secret: &str) -> TgProxyStatus {
        let port = if self.is_running() {
            self.port
        } else {
            fallback_port
        };
        let secret = if self.is_running() {
            self.secret.clone()
        } else {
            fallback_secret.to_string()
        };
        TgProxyStatus {
            running: self.is_running(),
            port,
            link: build_tg_link(port, &secret),
            secret,
        }
    }

    pub async fn start(&mut self, port: u16, secret_hex: String) -> Result<TgProxyStatus, AppMessage> {
        self.stop();

        let secret = decode_secret_hex(&secret_hex)
            .ok_or_else(|| AppMessage::new("err.tgProxyInvalidSecret"))?;
        let listener = TcpListener::bind(("127.0.0.1", port))
            .await
            .map_err(|e| AppMessage::new("err.tgProxyBind").with("port", port as u64).detail(e.to_string()))?;

        let (tx, rx) = watch::channel(false);
        self.shutdown_tx = Some(tx);
        self.port = port;
        self.secret = secret_hex.clone();

        tokio::spawn(async move {
            accept_loop(listener, secret, rx).await;
        });

        Ok(self.status(port, &secret_hex))
    }

    pub fn stop(&mut self) {
        if let Some(tx) = self.shutdown_tx.take() {
            let _ = tx.send(true);
        }
    }
}

async fn accept_loop(listener: TcpListener, secret: [u8; 16], mut shutdown: watch::Receiver<bool>) {
    loop {
        tokio::select! {
            _ = shutdown.changed() => {
                if *shutdown.borrow() {
                    break;
                }
            }
            accepted = listener.accept() => {
                let Ok((socket, _)) = accepted else {
                    continue;
                };
                let _ = socket.set_nodelay(true);
                let mut conn_rx = shutdown.clone();
                tokio::spawn(async move {
                    tokio::select! {
                        _ = conn_rx.changed() => {}
                        _ = handle_client(socket, secret) => {}
                    }
                });
            }
        }
    }
}

fn sha256_with_secret(key: &[u8], secret: &[u8; 16]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(key);
    hasher.update(secret);
    let digest = hasher.finalize();
    let mut out = [0u8; 32];
    out.copy_from_slice(digest.as_slice());
    out
}

fn build_relay_init(proto_tag: [u8; 4], dc_id: i16) -> ([u8; 64], Aes256Ctr, Aes256Ctr) {
    let mut init = [0u8; 64];
    loop {
        for chunk in init.chunks_mut(16) {
            chunk.copy_from_slice(Uuid::new_v4().as_bytes());
        }
        if init[0] == 0xef {
            continue;
        }
        let head = &init[0..4];
        if head == b"HEAD"
            || head == b"POST"
            || head == b"GET "
            || head == b"OPTI"
            || head == [0xee, 0xee, 0xee, 0xee]
            || head == [0xdd, 0xdd, 0xdd, 0xdd]
            || head == [0x16, 0x03, 0x01, 0x02]
        {
            continue;
        }
        if init[4..8] == [0, 0, 0, 0] {
            continue;
        }
        break;
    }

    init[56..60].copy_from_slice(&proto_tag);
    init[60..62].copy_from_slice(&dc_id.to_le_bytes());

    let tx_key: [u8; 32] = init[8..40].try_into().unwrap();
    let tx_iv: [u8; 16] = init[40..56].try_into().unwrap();

    let mut rev = [0u8; 48];
    rev.copy_from_slice(&init[8..56]);
    rev.reverse();
    let rx_key: [u8; 32] = rev[0..32].try_into().unwrap();
    let rx_iv: [u8; 16] = rev[32..48].try_into().unwrap();

    let mut tx_cipher = Aes256Ctr::new(&tx_key.into(), &tx_iv.into());
    let rx_cipher = Aes256Ctr::new(&rx_key.into(), &rx_iv.into());

    let mut enc_copy = init;
    tx_cipher.apply_keystream(&mut enc_copy);
    init[56..64].copy_from_slice(&enc_copy[56..64]);

    (init, tx_cipher, rx_cipher)
}

fn dc_ws_urls(dc_id: i16) -> Vec<String> {
    let dc = dc_id.unsigned_abs().clamp(1, 5);
    if dc_id < 0 {
        vec![
            format!("wss://kws{dc}-1.web.telegram.org/apiws"),
            format!("wss://zws{dc}-1.web.telegram.org/apiws"),
            format!("wss://kws{dc}.web.telegram.org/apiws"),
            format!("wss://zws{dc}.web.telegram.org/apiws"),
        ]
    } else {
        vec![
            format!("wss://kws{dc}.web.telegram.org/apiws"),
            format!("wss://zws{dc}.web.telegram.org/apiws"),
            format!("wss://kws{dc}-1.web.telegram.org/apiws"),
            format!("wss://zws{dc}-1.web.telegram.org/apiws"),
        ]
    }
}

fn dc_tcp_addrs(dc_id: i16) -> &'static [&'static str] {
    match dc_id.unsigned_abs() {
        1 => &["149.154.175.50:443", "149.154.175.53:443"],
        2 => &["149.154.167.51:443", "149.154.167.50:443", "149.154.167.41:443"],
        3 => &["149.154.175.100:443"],
        4 => &["149.154.167.220:443", "149.154.167.91:443", "149.154.167.92:443"],
        5 => &["91.108.56.130:443", "91.108.56.100:443"],
        _ => &["149.154.167.51:443", "149.154.167.220:443"],
    }
}

const IO_TIMEOUT: Duration = Duration::from_secs(20);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
const BUF_SIZE: usize = 64 * 1024;

async fn handle_client(mut client: TcpStream, secret: [u8; 16]) {
    let mut init = [0u8; 64];
    if tokio::time::timeout(Duration::from_secs(10), client.read_exact(&mut init))
        .await
        .is_err()
    {
        return;
    }

    let rx_key = sha256_with_secret(&init[8..40], &secret);
    let rx_iv: [u8; 16] = init[40..56].try_into().unwrap();

    let mut rev = [0u8; 48];
    rev.copy_from_slice(&init[8..56]);
    rev.reverse();
    let tx_key = sha256_with_secret(&rev[0..32], &secret);
    let tx_iv: [u8; 16] = rev[32..48].try_into().unwrap();

    let mut client_rx = Aes256Ctr::new(&rx_key.into(), &rx_iv.into());
    let mut client_tx = Aes256Ctr::new(&tx_key.into(), &tx_iv.into());

    let mut dec = init;
    client_rx.apply_keystream(&mut dec);

    let proto_tag: [u8; 4] = dec[56..60].try_into().unwrap();
    if proto_tag != [0xef, 0xef, 0xef, 0xef]
        && proto_tag != [0xee, 0xee, 0xee, 0xee]
        && proto_tag != [0xdd, 0xdd, 0xdd, 0xdd]
    {
        return;
    }

    let dc_id = i16::from_le_bytes([dec[60], dec[61]]);
    let (mut cli_rx, mut cli_tx) = client.split();
    let mut buf = vec![0u8; BUF_SIZE];

    // Buffer the first client chunk once so we can safely retry another WS/TCP
    // endpoint if the first WS drops right after handshake (common for media DCs).
    let mut pending_first_plain: Option<Vec<u8>> = None;
    let first_read = tokio::time::timeout(Duration::from_secs(3), cli_rx.read(&mut buf)).await;
    if let Ok(Ok(n)) = first_read {
        if n == 0 {
            return;
        }
        let mut first = buf[..n].to_vec();
        client_rx.apply_keystream(&mut first);
        pending_first_plain = Some(first);
    }

    // Try WebSocket endpoints first (kws / zws, media-aware ordering).
    for url in dc_ws_urls(dc_id) {
        let Ok(mut req) = url.as_str().into_client_request() else {
            continue;
        };
        req.headers_mut()
            .insert("Sec-WebSocket-Protocol", HeaderValue::from_static("binary"));
        req.headers_mut()
            .insert("Origin", HeaderValue::from_static("https://web.telegram.org"));

        let Ok(Ok((ws, _))) =
            tokio::time::timeout(CONNECT_TIMEOUT, tokio_tungstenite::connect_async(req)).await
        else {
            crate::storage::append_log_line(
                "tg-proxy",
                "warn",
                &format!("dc={dc_id} ws connect failed: {url}"),
            );
            continue;
        };

        let (relay_init, mut relay_tx, mut relay_rx) = build_relay_init(proto_tag, dc_id);
        let (mut ws_tx, mut ws_rx) = ws.split();

        if tokio::time::timeout(
            IO_TIMEOUT,
            ws_tx.send(Message::Binary(relay_init.to_vec().into())),
        )
        .await
        .is_err()
        {
            continue;
        }

        if let Some(ref plain) = pending_first_plain {
            let mut enc = plain.clone();
            relay_tx.apply_keystream(&mut enc);
            if tokio::time::timeout(IO_TIMEOUT, ws_tx.send(Message::Binary(enc.into())))
                .await
                .is_err()
            {
                continue;
            }
        }

        // Wait briefly for the first server response; if the WS immediately closes
        // without replying, fall through to the next WS endpoint / TCP fallback.
        let first_srv = tokio::time::timeout(Duration::from_secs(4), async {
            while let Some(msg) = ws_rx.next().await {
                match msg {
                    Ok(Message::Binary(data)) => return Some(data),
                    Ok(Message::Ping(_)) | Ok(Message::Pong(_)) => continue,
                    _ => return None,
                }
            }
            None
        })
        .await;

        match first_srv {
            Ok(Some(data)) => {
                let mut chunk = data.to_vec();
                relay_rx.apply_keystream(&mut chunk);
                client_tx.apply_keystream(&mut chunk);
                if tokio::time::timeout(IO_TIMEOUT, cli_tx.write_all(&chunk))
                    .await
                    .is_err()
                {
                    let _ = ws_tx.close().await;
                    return;
                }
            }
            Ok(None) => {
                crate::storage::append_log_line(
                    "tg-proxy",
                    "warn",
                    &format!("dc={dc_id} ws closed before first reply: {url}"),
                );
                let _ = ws_tx.close().await;
                continue;
            }
            Err(_) => {
                if pending_first_plain.is_some() {
                    crate::storage::append_log_line(
                        "tg-proxy",
                        "warn",
                        &format!("dc={dc_id} ws first reply timeout: {url}"),
                    );
                    let _ = ws_tx.close().await;
                    continue;
                }
            }
        }

        loop {
            tokio::select! {
                n = cli_rx.read(&mut buf) => {
                    match n {
                        Ok(0) | Err(_) => break,
                        Ok(read) => {
                            let mut chunk = buf[..read].to_vec();
                            client_rx.apply_keystream(&mut chunk);
                            relay_tx.apply_keystream(&mut chunk);
                            if tokio::time::timeout(IO_TIMEOUT, ws_tx.send(Message::Binary(chunk.into())))
                                .await
                                .is_err()
                            {
                                break;
                            }
                        }
                    }
                }
                msg = ws_rx.next() => {
                    match msg {
                        Some(Ok(Message::Binary(data))) => {
                            let mut chunk = data.to_vec();
                            relay_rx.apply_keystream(&mut chunk);
                            client_tx.apply_keystream(&mut chunk);
                            if tokio::time::timeout(IO_TIMEOUT, cli_tx.write_all(&chunk))
                                .await
                                .is_err()
                            {
                                break;
                            }
                        }
                        Some(Ok(Message::Ping(_))) | Some(Ok(Message::Pong(_))) => continue,
                        _ => break,
                    }
                }
            }
        }
        let _ = ws_tx.close().await;
        return;
    }

    // Fallback to direct TCP DC connections.
    crate::storage::append_log_line(
        "tg-proxy",
        "info",
        &format!("dc={dc_id} falling back to direct TCP"),
    );
    for addr in dc_tcp_addrs(dc_id) {
        let Ok(Ok(mut upstream)) =
            tokio::time::timeout(CONNECT_TIMEOUT, TcpStream::connect(*addr)).await
        else {
            continue;
        };
        let _ = upstream.set_nodelay(true);
        let (relay_init, mut relay_tx, mut relay_rx) = build_relay_init(proto_tag, dc_id);

        if tokio::time::timeout(IO_TIMEOUT, upstream.write_all(&relay_init))
            .await
            .is_err()
        {
            continue;
        }
        if let Some(ref plain) = pending_first_plain {
            let mut enc = plain.clone();
            relay_tx.apply_keystream(&mut enc);
            if tokio::time::timeout(IO_TIMEOUT, upstream.write_all(&enc))
                .await
                .is_err()
            {
                continue;
            }
        }

        let (mut up_rx, mut up_tx) = upstream.split();
        let mut ubuf = vec![0u8; BUF_SIZE];

        loop {
            tokio::select! {
                n = cli_rx.read(&mut buf) => {
                    match n {
                        Ok(0) | Err(_) => break,
                        Ok(read) => {
                            let data = &mut buf[..read];
                            client_rx.apply_keystream(data);
                            relay_tx.apply_keystream(data);
                            if tokio::time::timeout(IO_TIMEOUT, up_tx.write_all(data))
                                .await
                                .is_err()
                            {
                                break;
                            }
                        }
                    }
                }
                n = up_rx.read(&mut ubuf) => {
                    match n {
                        Ok(0) | Err(_) => break,
                        Ok(read) => {
                            let data = &mut ubuf[..read];
                            relay_rx.apply_keystream(data);
                            client_tx.apply_keystream(data);
                            if tokio::time::timeout(IO_TIMEOUT, cli_tx.write_all(data))
                                .await
                                .is_err()
                            {
                                break;
                            }
                        }
                    }
                }
            }
        }
        return;
    }
}

fn ensure_secret(config: &mut crate::models::AppConfig) -> (u16, String, bool) {
    let mut changed = false;
    if config.tg_proxy_port == 0 {
        config.tg_proxy_port = DEFAULT_PORT;
        changed = true;
    }
    if decode_secret_hex(&config.tg_proxy_secret).is_none() {
        config.tg_proxy_secret = generate_secret();
        changed = true;
    }
    (config.tg_proxy_port, config.tg_proxy_secret.clone(), changed)
}

#[tauri::command]
pub async fn get_tg_proxy_status(
    state: tauri::State<'_, std::sync::Arc<crate::orchestrator::AppState>>,
) -> Result<TgProxyStatus, AppMessage> {
    let (port, secret, changed) = {
        let mut cfg = state.config.lock().unwrap();
        let res = ensure_secret(&mut cfg);
        if res.2 {
            let _ = crate::storage::save_config(&cfg);
        }
        res
    };
    let _ = changed;
    Ok(state.tg_proxy.lock().await.status(port, &secret))
}

#[tauri::command]
pub async fn set_tg_proxy_enabled(
    app: tauri::AppHandle,
    state: tauri::State<'_, std::sync::Arc<crate::orchestrator::AppState>>,
    enabled: bool,
) -> Result<TgProxyStatus, AppMessage> {
    let (port, secret) = {
        let mut cfg = state.config.lock().unwrap();
        let (port, secret, _) = ensure_secret(&mut cfg);
        cfg.tg_proxy_enabled = enabled;
        crate::storage::save_config(&cfg)?;
        (port, secret)
    };

    let status = if enabled {
        let st = state.tg_proxy.lock().await.start(port, secret).await?;
        state.push_log(
            Some(&app),
            "tg-proxy",
            "success",
            AppMessage::new("log.tgProxyStarted").with("port", st.port as u64),
        );
        st
    } else {
        let mut mgr = state.tg_proxy.lock().await;
        mgr.stop();
        state.push_log(Some(&app), "tg-proxy", "info", AppMessage::new("log.tgProxyStopped"));
        mgr.status(port, &secret)
    };
    Ok(status)
}

#[tauri::command]
pub fn open_tg_proxy_link(
    state: tauri::State<'_, std::sync::Arc<crate::orchestrator::AppState>>,
) -> Result<(), AppMessage> {
    let (port, secret) = {
        let mut cfg = state.config.lock().unwrap();
        let (port, secret, changed) = ensure_secret(&mut cfg);
        if changed {
            let _ = crate::storage::save_config(&cfg);
        }
        (port, secret)
    };
    let link = build_tg_link(port, &secret);
    #[cfg(windows)]
    {
        use std::ffi::OsStr;
        use std::os::windows::ffi::OsStrExt;
        use windows_sys::Win32::UI::Shell::ShellExecuteW;
        use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

        let verb: Vec<u16> = OsStr::new("open").encode_wide().chain(Some(0)).collect();
        let target: Vec<u16> = OsStr::new(&link).encode_wide().chain(Some(0)).collect();
        let res = unsafe {
            ShellExecuteW(
                std::ptr::null_mut(),
                verb.as_ptr(),
                target.as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                SW_SHOWNORMAL,
            )
        };
        if (res as isize) <= 32 {
            return Err(AppMessage::new("err.tgProxyOpenLink"));
        }
    }
    #[cfg(not(windows))]
    {
        let _ = link;
    }
    Ok(())
}
