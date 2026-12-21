mod config;
mod downloader;
mod parser;
mod ping;
pub(crate) mod routing;
pub(crate) mod session;
mod subscription;

pub use config::generate_sing_box_config;
pub fn validate_profile(profile: &crate::models::VpnProfile) -> Result<(), crate::i18n::AppMessage> {
    config::build_sing_box_outbound(profile).map(|_| ())
}
pub fn profile_identity(profile: &crate::models::VpnProfile) -> String {
    config::build_sing_box_outbound(profile).ok()
        .and_then(|value| serde_json::to_string(&value).ok())
        .unwrap_or_else(|| profile.raw_uri.split('#').next().unwrap_or(&profile.raw_uri).to_string())
}
pub use downloader::download_sing_box;
pub use parser::parse_subscription_body;
pub use ping::http_get_ping_profiles;
pub use subscription::fetch_subscription;
