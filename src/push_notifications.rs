//! Push notification management for mobile platforms.
//!
//! Delegates gateway types and preferences to the [`inflow`] shared library.
//! This module adds Robrix-specific app ID constants, file persistence,
//! and pusher registration wrappers.

use std::io::Write;
use std::path::PathBuf;

use makepad_widgets::{error, log};
use matrix_sdk::Client;

use crate::app_data_dir;

// Re-export shared types from inflow so the rest of Robrix can use them.
pub use inflow::{
    PushGatewayType, PushPreferences,
    DEFAULT_BUGLE_GATEWAY_URL, DEFAULT_SYGNAL_GATEWAY_URL,
};

// ── Robrix-specific constants ────────────────────────────────────────────

/// Standard Android app ID for FCM-based push (via Sygnal).
pub const APP_ID_ANDROID: &str = "app.robrix.android";
/// iOS app ID for APNs-based push.
pub const APP_ID_IOS: &str = "app.robrix.ios";
/// Domestic Android app ID for China push providers (via Bugle/JPush).
pub const APP_ID_ANDROID_DOMESTIC: &str = "app.robrix.android.cn";

/// Display name sent to the push gateway.
pub const PUSHER_APP_DISPLAY_NAME: &str = "Robrix";
/// Device display name.
pub const PUSHER_DEVICE_DISPLAY_NAME: &str = "Robrix Mobile";

const PUSH_PREFS_FILE: &str = "push_preferences.json";

// ── Persistence ──────────────────────────────────────────────────────────

fn prefs_path() -> PathBuf {
    app_data_dir().join(PUSH_PREFS_FILE)
}

/// Save push notification preferences to disk.
pub fn save_push_preferences(prefs: &PushPreferences) -> anyhow::Result<()> {
    let file = std::fs::File::create(prefs_path())?;
    let mut writer = std::io::BufWriter::new(file);
    serde_json::to_writer(&mut writer, prefs)?;
    writer.flush()?;
    log!("Push preferences saved.");
    Ok(())
}

/// Load push notification preferences from disk.
pub fn load_push_preferences() -> PushPreferences {
    let path = prefs_path();
    match std::fs::read(&path) {
        Ok(bytes) => serde_json::from_slice(&bytes).unwrap_or_default(),
        Err(_) => PushPreferences::default(),
    }
}

// ── Pusher registration ──────────────────────────────────────────────────

/// Register a pusher with the Matrix homeserver.
pub async fn register_pusher(
    client: &Client,
    token: &str,
    platform: &str,
    prefs: &PushPreferences,
) -> anyhow::Result<()> {
    use matrix_sdk::ruma::api::client::push::{PusherIds, PusherInit, PusherKind};
    use matrix_sdk::ruma::push::HttpPusherData;

    let app_id = match platform {
        "ios" => APP_ID_IOS,
        _ => prefs.gateway_type.resolve_android_app_id(APP_ID_ANDROID, APP_ID_ANDROID_DOMESTIC),
    };

    let pusher_ids = PusherIds::new(token.to_owned(), app_id.to_owned());
    let http_data = HttpPusherData::new(prefs.gateway_url.clone());
    let pusher_init = PusherInit {
        ids: pusher_ids,
        kind: PusherKind::Http(http_data),
        app_display_name: PUSHER_APP_DISPLAY_NAME.to_owned(),
        device_display_name: PUSHER_DEVICE_DISPLAY_NAME.to_owned(),
        profile_tag: None,
        lang: "en".to_owned(),
    };

    client.pusher().set(pusher_init.into()).await?;
    log!("Pusher registered for {platform} via {} gateway", prefs.gateway_type.display_name());
    Ok(())
}

/// Unregister the pusher from the Matrix homeserver.
pub async fn unregister_pusher(
    client: &Client,
    token: &str,
    platform: &str,
    prefs: &PushPreferences,
) -> anyhow::Result<()> {
    use matrix_sdk::ruma::api::client::push::PusherIds;

    let app_id = match platform {
        "ios" => APP_ID_IOS,
        _ => prefs.gateway_type.resolve_android_app_id(APP_ID_ANDROID, APP_ID_ANDROID_DOMESTIC),
    };

    let pusher_ids = PusherIds::new(token.to_owned(), app_id.to_owned());
    client.pusher().delete(pusher_ids).await?;
    log!("Pusher unregistered for {platform}");
    Ok(())
}
