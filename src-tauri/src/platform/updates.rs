//! Updates exist only in builds that were given a verified endpoint and public key.
//! Without both, no plugin is registered and no request can be made.

use limitloom_core::application::contract::{AppErrorCode, UpdateStatus};
use tauri::{AppHandle, Url, Wry};
use tauri_plugin_updater::{Update, UpdaterExt};

struct Channel {
    endpoint: &'static str,
    public_key: &'static str,
}

fn channel() -> Option<Channel> {
    Some(Channel {
        endpoint: option_env!("LIMITLOOM_UPDATE_ENDPOINT").filter(|url| !url.is_empty())?,
        public_key: option_env!("LIMITLOOM_UPDATE_PUBLIC_KEY").filter(|key| !key.is_empty())?,
    })
}

pub fn is_configured() -> bool {
    channel().is_some()
}

pub fn register(builder: tauri::Builder<Wry>) -> tauri::Builder<Wry> {
    match channel() {
        Some(channel) => builder.plugin(
            tauri_plugin_updater::Builder::new()
                .pubkey(channel.public_key)
                .build(),
        ),
        None => builder,
    }
}

async fn find(app: &AppHandle) -> Result<Option<Update>, AppErrorCode> {
    let channel = channel().ok_or(AppErrorCode::UpdatesNotConfigured)?;
    let endpoint = Url::parse(channel.endpoint).map_err(|_| AppErrorCode::UpdatesNotConfigured)?;
    app.updater_builder()
        .pubkey(channel.public_key)
        .endpoints(vec![endpoint])
        .and_then(|builder| builder.build())
        .map_err(|_| AppErrorCode::UpdatesNotConfigured)?
        .check()
        .await
        .map_err(|_| AppErrorCode::UpdateFailed)
}

pub async fn check(app: &AppHandle) -> Result<UpdateStatus, AppErrorCode> {
    if !is_configured() {
        return Ok(UpdateStatus::NotConfigured);
    }
    Ok(match find(app).await? {
        Some(_) => UpdateStatus::Available,
        None => UpdateStatus::UpToDate,
    })
}

/// The signature is verified before anything is executed. A failure leaves the
/// installed version untouched.
pub async fn install(app: &AppHandle) -> Result<(), AppErrorCode> {
    let update = find(app).await?.ok_or(AppErrorCode::UpdateFailed)?;
    update
        .download_and_install(|_, _| {}, || {})
        .await
        .map_err(|_| AppErrorCode::UpdateFailed)
}
