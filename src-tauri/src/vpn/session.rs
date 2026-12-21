use crate::i18n::AppMessage;
use crate::models::VpnTraffic;
use serde::Deserialize;
use serde_json::{json, Value};
use std::time::Duration;
use uuid::Uuid;

#[derive(Clone)]
pub struct VpnController {
    address: String,
    secret: String,
    client: reqwest::Client,
}

impl VpnController {
    pub fn new() -> Result<Self, AppMessage> {
        let listener = std::net::TcpListener::bind("127.0.0.1:0")
            .map_err(|e| AppMessage::new("err.vpnController").detail(e.to_string()))?;
        let address = listener
            .local_addr()
            .map_err(|e| AppMessage::new("err.vpnController").detail(e.to_string()))?
            .to_string();
        let client = reqwest::Client::builder()
            .no_proxy()
            .connect_timeout(Duration::from_secs(2))
            .timeout(Duration::from_secs(6))
            .build()
            .map_err(|e| AppMessage::new("err.httpClient").detail(e.to_string()))?;
        Ok(Self {
            address,
            secret: Uuid::new_v4().to_string(),
            client,
        })
    }

    pub fn config(&self) -> Value {
        json!({ "external_controller": self.address, "secret": self.secret })
    }

    pub fn same_instance(&self, other: &Self) -> bool {
        self.secret == other.secret
    }

    pub async fn check_outbound(&self) -> bool {
        self.probe_delay("proxy").await.is_some()
    }

    pub async fn probe_delay(&self, tag: &str) -> Option<u64> {

        for url in [
            "https://www.gstatic.com/generate_204",
            "https://cp.cloudflare.com/generate_204",
        ] {
            if let Some(delay) = self.probe_url(tag, url).await {
                return Some(delay);
            }
        }
        None
    }

    async fn probe_url(&self, tag: &str, url: &str) -> Option<u64> {
        self.client
            .get(format!("http://{}/proxies/{tag}/delay", self.address))
            .bearer_auth(&self.secret)
            .query(&[("url", url), ("timeout", "4000")])
            .send()
            .await
            .ok()?
            .error_for_status()
            .ok()?
            .json::<Value>()
            .await
            .ok()?
            .get("delay")?
            .as_u64()
    }

    pub async fn ready(&self) -> bool {
        self.client
            .get(format!("http://{}/version", self.address))
            .bearer_auth(&self.secret)
            .timeout(Duration::from_millis(500))
            .send()
            .await
            .is_ok_and(|response| response.status().is_success())
    }

    pub async fn traffic(&self) -> Option<VpnTraffic> {
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct Totals {
            download_total: u64,
            upload_total: u64,
        }
        let bytes = self
            .client
            .get(format!("http://{}/connections", self.address))
            .bearer_auth(&self.secret)
            .timeout(Duration::from_secs(2))
            .send()
            .await
            .ok()?
            .error_for_status()
            .ok()?
            .bytes()
            .await
            .ok()?;
        let totals: Totals = serde_json::from_slice(&bytes).ok()?;
        Some(VpnTraffic {
            downloaded_bytes: totals.download_total,
            uploaded_bytes: totals.upload_total,
        })
    }
}

#[derive(Default)]
pub struct TrafficMeter {
    controller: Option<VpnController>,
    completed: VpnTraffic,
    current: VpnTraffic,
}

impl TrafficMeter {
    pub fn controller(&self) -> Option<VpnController> {
        self.controller.clone()
    }

    pub fn attach(&mut self, controller: VpnController) {
        self.controller = Some(controller);
        self.current = VpnTraffic::default();
    }

    pub fn detach(&mut self) {
        self.completed = self.total();
        self.current = VpnTraffic::default();
        self.controller = None;
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn total(&self) -> VpnTraffic {
        VpnTraffic {
            downloaded_bytes: self
                .completed
                .downloaded_bytes
                .saturating_add(self.current.downloaded_bytes),
            uploaded_bytes: self
                .completed
                .uploaded_bytes
                .saturating_add(self.current.uploaded_bytes),
        }
    }

    pub fn is_current(&self, controller: &VpnController) -> bool {
        self.controller
            .as_ref()
            .is_some_and(|active| active.same_instance(controller))
    }

    pub fn record(&mut self, controller: &VpnController, sample: VpnTraffic) -> Option<VpnTraffic> {
        if !self.is_current(controller) {
            return None;
        }
        self.current.downloaded_bytes = self.current.downloaded_bytes.max(sample.downloaded_bytes);
        self.current.uploaded_bytes = self.current.uploaded_bytes.max(sample.uploaded_bytes);
        Some(self.total())
    }
}
