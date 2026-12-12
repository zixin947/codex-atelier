//! Read-only credential observations. Never refresh, migrate, or discover a Keychain namespace.
use super::{native_catalog, Context, DiagnosticItem};
use atelier_maintenance_core::catalog::{credentials, state::RelayStateDocument};
use base64::Engine;
use serde_json::Value;
use std::path::Path;

fn item(id: &str, status: &str, label: impl Into<String>, detail: impl Into<String>) -> DiagnosticItem {
    DiagnosticItem {
        id: id.into(),
        group: "auth".into(),
        status: status.into(),
        label: label.into(),
        detail: detail.into(),
        fixable: false,
    }
}

/// API key inventory helpers stay out of the report (excluded from repair scope); their
/// label still follows the status.
fn key_item(status: &str, detail: impl Into<String>) -> DiagnosticItem {
    let label = match status {
        "error" => "API 密钥缺失或读取失败",
        "warning" => "API 密钥来源尚未确认",
        _ => "API 密钥完整",
    };
    item("api_key_integrity", status, label, detail)
}

/// What the original saw when it opened `$CODEX_HOME/auth.json`.
pub(super) enum AuthFile<'a> {
    Missing,
    Unreadable,
    Invalid,
    Parsed(&'a Value),
}

/// run_diagnostics_with_mode @0x10037e464 C:3940-4332. Every branch, including the order of
/// the skip branches and the minute/hour/day arithmetic, follows the decompile. The token is
/// only decoded, never refreshed or sent anywhere.
pub(super) fn token_expiry(auth: AuthFile<'_>, router_on: bool, now_seconds: i64) -> DiagnosticItem {
    let make = |s, l: String, d: &str| item("auth_token_expiry", s, l, d);
    let skip = |l: &str| make("ok", l.into(), "");
    if router_on {
        return skip("路由不探测或刷新 OpenAI Token，登录交给 ChatGPT");
    }
    let auth = match auth {
        AuthFile::Missing => return skip("Token 过期检测（无 auth.json，跳过）"),
        AuthFile::Unreadable => return skip("Token 过期检测（无法读取，跳过）"),
        AuthFile::Invalid => return skip("Token 过期检测（JSON 损坏，跳过）"),
        AuthFile::Parsed(v) => v,
    };
    if auth["auth_mode"] == "apikey" {
        return skip("Token 过期检测（API Key 模式，不适用）");
    }
    let Some(token) = auth
        .pointer("/tokens/access_token")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
    else {
        return make("error", "access_token 为空".into(), "无法检测过期状态，需要重新登录");
    };
    let refresh = auth
        .pointer("/tokens/refresh_token")
        .and_then(Value::as_str)
        .is_some_and(|s| !s.is_empty());
    let expiry = token
        .split('.')
        .nth(1)
        .and_then(|s| base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(s).ok())
        .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
        .and_then(|v| v["exp"].as_i64());
    let Some(expiry) = expiry else {
        return make(
            "warning",
            "无法解析 access_token 过期时间".into(),
            "token 格式异常，无法提取 exp claim",
        );
    };
    let remaining = expiry.saturating_sub(now_seconds);
    if remaining < 1 {
        if !refresh {
            return make("error", "access_token 已过期且无 refresh_token".into(), "需要重新登录 ChatGPT");
        }
        return item(
            "auth_token_expiry",
            "error",
            "access_token 已过期",
            format!(
                "已过期 {} 分钟。有 refresh_token，请在账号管理页刷新或切换账号自动续期",
                remaining.saturating_neg() / 60
            ),
        );
    }
    if remaining < 3600 {
        return make(
            "warning",
            format!("access_token 将在 {} 分钟后过期", remaining / 60),
            if refresh {
                "有 refresh_token，账号管理页刷新或切换账号即可自动续期"
            } else {
                "无 refresh_token，过期后需重新登录"
            },
        );
    }
    let hours = remaining / 3600;
    let label = if remaining < 86400 {
        format!("access_token 有效（剩余 {hours} 小时）")
    } else {
        format!("access_token 有效（剩余 {} 天 {} 小时）", remaining / 86400, hours % 24)
    };
    make("ok", label, "")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum KeyObservation {
    Present,
    Missing,
    Failed,
    Unknown,
}

fn key_summary(
    observations: impl IntoIterator<Item = KeyObservation>,
    source: &str,
) -> DiagnosticItem {
    let (mut total, mut missing, mut failed, mut unknown) = (0, 0, 0, 0);
    for observation in observations {
        total += 1;
        match observation {
            KeyObservation::Present => {}
            KeyObservation::Missing => missing += 1,
            KeyObservation::Failed => failed += 1,
            KeyObservation::Unknown => unknown += 1,
        }
    }
    key_item(if missing + failed > 0 { "error" } else if unknown > 0 { "warning" } else { "ok" },
        format!("{source}：检查 {total} 项，缺少 {missing} 项，读取失败 {failed} 项，来源未授权/未确认 {unknown} 项；仅检查、不迁移、不刷新、不联网、不显示密钥"))
}

/// Explicit read-only lookup injection. Production never supplies an implicit native Keychain.
/// Legacy lookup must preserve the core storage order without calling get_api_key (which writes).
pub(super) fn native_keys(
    state: &RelayStateDocument,
    root: &Path,
    mut legacy: impl FnMut(&str) -> KeyObservation,
) -> DiagnosticItem {
    let result = credentials::validate_credentials(state)
        .and_then(|_| credentials::provider_credentials(state));
    let Ok(providers) = result else {
        return key_item(
            "warning",
            "原生凭据引用或状态schema无效；未猜测存储来源或访问钥匙串",
        );
    };
    key_summary(
        providers
            .iter()
            .filter(|p| p.api_key_stored)
            .map(|p| match &p.credential {
                credentials::RelayCredential::None => KeyObservation::Missing,
                credentials::RelayCredential::Legacy => legacy(&p.id),
                credentials::RelayCredential::Revision { id } => {
                    match credentials::read_credential_revision(root, &p.id, id) {
                        Ok(key) if !key.is_empty() => KeyObservation::Present,
                        Ok(_) => KeyObservation::Missing,
                        Err(_) => KeyObservation::Failed,
                    }
                }
            }),
        "Native RelayState",
    )
}

/// Only callers holding explicit source authorization may supply this store/backend.
/// The production inspector deliberately does not construct one for native legacy Keychain.
#[cfg_attr(not(test), allow(dead_code))]
pub(super) fn observe_authorized_legacy<K: credentials::LegacyKeychain>(
    store: &mut credentials::CredentialStore<K>,
    id: &str,
) -> KeyObservation {
    match store.observe_api_key(id) {
        Ok(Some(key)) if !key.is_empty() => KeyObservation::Present,
        Ok(_) => KeyObservation::Missing,
        Err(_) => KeyObservation::Failed,
    }
}

fn gateway_keys(ctx: &Context, catalog_path: &Path) -> DiagnosticItem {
    use crate::gateway::types::{Catalog, Credential, ProfileKind};
    let catalog = super::read_bounded(catalog_path, super::inspect::LIMIT)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Catalog>(&bytes).ok());
    let Some(catalog) = catalog.filter(|c| !c.host_id.is_empty() && c.profiles.len() <= 64) else {
        return key_item(
            "warning",
            "Atelier Gateway 目录缺失或无效；未套用原生schema默认值",
        );
    };
    key_summary(
        catalog
            .profiles
            .iter()
            .filter(|p| p.enabled && p.kind == ProfileKind::ApiKey)
            .map(|p| {
                if uuid::Uuid::parse_str(&p.id).is_err() {
                    return KeyObservation::Failed;
                }
                let path = ctx
                    .app_root
                    .join("gateway/credentials")
                    .join(format!("{}.json", p.id));
                match super::read_bounded(&path, 256 * 1024)
                    .ok()
                    .and_then(|bytes| serde_json::from_slice::<Credential>(&bytes).ok())
                {
                    Some(c) if c.api_key.as_deref().is_some_and(|k| !k.trim().is_empty()) => {
                        KeyObservation::Present
                    }
                    Some(_) => KeyObservation::Missing,
                    None => KeyObservation::Failed,
                }
            }),
        "Atelier Gateway",
    )
}

pub(super) fn inspect(ctx: &Context, config: &toml::Value, now_seconds: i64) -> Vec<DiagnosticItem> {
    let path = ctx.home.join("auth.json");
    let parsed;
    let auth = if std::fs::symlink_metadata(&path).is_err() {
        AuthFile::Missing
    } else {
        match super::read_bounded(&path, 8 * 1024 * 1024) {
            Err(_) => AuthFile::Unreadable,
            Ok(bytes) => match serde_json::from_slice::<Value>(&bytes) {
                Err(_) => AuthFile::Invalid,
                Ok(v) => {
                    parsed = v;
                    AuthFile::Parsed(&parsed)
                }
            },
        }
    };
    let expiry = match super::route_mode::resolve(ctx, config) {
        Ok(mode) => token_expiry(auth, mode.enabled(), now_seconds),
        // 原版的路由开关读取不会失败；这里读不到就不猜适用性（红线 4）。
        Err(_) => item(
            "auth_token_expiry",
            "warning",
            "Token 过期检测无法确认路由模式",
            "路由模式无法确认，未猜测到期检查适用性",
        ),
    };
    // API key inventory is outside the maintenance repair scope.
    vec![expiry]
}

#[cfg(test)]
#[path = "credential_checks_tests.rs"]
mod tests;
