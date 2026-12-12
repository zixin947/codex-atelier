use super::*;
use credentials::{CredentialNamespace, CredentialStore, LegacyKeychain};
use serde_json::json;
use std::{collections::BTreeMap, fs, io, path::PathBuf};
struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Self {
        let root =
            std::env::temp_dir().join(format!("atelier-credential-check-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&root).unwrap();
        Self(root)
    }
    fn ctx(&self) -> Context {
        Context {
            home: self.0.join("codex"),
            app_root: self.0.join("app"),
            desktop_running: false,
            runtime: None,
            proxy_handle: None,
            official_catalog: None,
            working_directory: Some(self.0.clone()),
            sqlite_home_env: None,
        }
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn token(exp: Value, refresh: bool) -> Value {
    let payload = base64::engine::general_purpose::URL_SAFE_NO_PAD
        .encode(serde_json::to_vec(&json!({"exp":exp})).unwrap());
    json!({"tokens":{"access_token":format!("e30.{payload}.synthetic-secret"),"refresh_token":if refresh {"synthetic-refresh"} else {""}}})
}
fn parsed(auth: &Value, router_on: bool, now: i64) -> DiagnosticItem {
    token_expiry(AuthFile::Parsed(auth), router_on, now)
}
#[test]
fn token_thresholds_refresh_and_output_redaction_are_native_equivalent() {
    // run_diagnostics_with_mode C:3940-4332.
    for refresh in [false, true] {
        for (remaining, expected, label) in [
            (-61, "error", if refresh { "access_token 已过期" } else { "access_token 已过期且无 refresh_token" }),
            (0, "error", if refresh { "access_token 已过期" } else { "access_token 已过期且无 refresh_token" }),
            (1, "warning", "access_token 将在 0 分钟后过期"),
            (3599, "warning", "access_token 将在 59 分钟后过期"),
            (3600, "ok", "access_token 有效（剩余 1 小时）"),
            (86399, "ok", "access_token 有效（剩余 23 小时）"),
            (90000, "ok", "access_token 有效（剩余 1 天 1 小时）"),
        ] {
            let auth = token(json!(100000 + remaining), refresh);
            let check = parsed(&auth, false, 100000);
            assert_eq!(check.status, expected, "remaining={remaining}, refresh={refresh}");
            assert_eq!(check.label, label, "remaining={remaining}, refresh={refresh}");
            assert!(!check.fixable);
            let output = serde_json::to_string(&check).unwrap();
            assert!(!output.contains("synthetic-secret") && !output.contains("synthetic-refresh"));
        }
    }
    let expired = parsed(&token(json!(100000 - 125), true), false, 100000);
    assert_eq!(
        expired.detail,
        "已过期 2 分钟。有 refresh_token，请在账号管理页刷新或切换账号自动续期"
    );
    assert_eq!(
        parsed(&token(json!(100000 + 120), false), false, 100000).detail,
        "无 refresh_token，过期后需重新登录"
    );
}
#[test]
fn missing_malformed_and_skip_branches_follow_the_original_order() {
    for auth in [json!({}), json!({"tokens":{"access_token":""}})] {
        let check = parsed(&auth, false, 1);
        assert_eq!((check.status.as_str(), check.label.as_str()), ("error", "access_token 为空"));
    }
    for auth in [
        json!({"tokens":{"access_token":"invalid"}}),
        token(json!("not-a-timestamp"), false),
        token(json!(null), false),
    ] {
        let check = parsed(&auth, false, 1);
        assert_eq!(
            (check.status.as_str(), check.label.as_str()),
            ("warning", "无法解析 access_token 过期时间")
        );
    }
    let label = |a: AuthFile<'_>, on: bool| {
        let c = token_expiry(a, on, 1);
        assert_eq!(c.status, "ok");
        c.label
    };
    assert_eq!(label(AuthFile::Missing, false), "Token 过期检测（无 auth.json，跳过）");
    assert_eq!(label(AuthFile::Unreadable, false), "Token 过期检测（无法读取，跳过）");
    assert_eq!(label(AuthFile::Invalid, false), "Token 过期检测（JSON 损坏，跳过）");
    assert_eq!(
        label(AuthFile::Parsed(&json!({"auth_mode":"apikey"})), false),
        "Token 过期检测（API Key 模式，不适用）"
    );
    // Router-on precedes every file branch.
    assert_eq!(label(AuthFile::Invalid, true), "路由不探测或刷新 OpenAI Token，登录交给 ChatGPT");
    assert_eq!(label(AuthFile::Parsed(&json!({})), true), "路由不探测或刷新 OpenAI Token，登录交给 ChatGPT");
}
#[derive(Default)]
struct FakeKeychain {
    values: BTreeMap<String, Vec<u8>>,
    reads: usize,
    deletes: usize,
    fail: bool,
}
impl LegacyKeychain for FakeKeychain {
    fn get(&mut self, service: &str, id: &str) -> io::Result<Option<Vec<u8>>> {
        assert_eq!(service, "synthetic-only");
        self.reads += 1;
        if self.fail {
            Err(io::Error::other("synthetic failure"))
        } else {
            Ok(self.values.get(id).cloned())
        }
    }
    fn delete(&mut self, _: &str, _: &str) -> io::Result<()> {
        self.deletes += 1;
        panic!("observation must not delete")
    }
}
fn store(root: &Path, keychain: FakeKeychain) -> CredentialStore<FakeKeychain> {
    CredentialStore::new(
        root.to_owned(),
        CredentialNamespace {
            legacy_service: "synthetic-only".into(),
            obfuscation_domain: "synthetic-domain".into(),
            hostname: "synthetic-host".into(),
            username: "synthetic-user".into(),
        },
        keychain,
    )
}
fn state(providers: Value) -> RelayStateDocument {
    let mut value = RelayStateDocument::native_default().as_value().clone();
    value["providers"] = providers;
    RelayStateDocument::from_json(&serde_json::to_vec(&value).unwrap()).unwrap()
}
#[test]
fn authorized_fake_keychain_observation_never_migrates_and_empty_file_is_a_barrier() {
    let f = Fixture::new();
    let mut fake = FakeKeychain::default();
    fake.values
        .insert("relay-a".into(), b"synthetic-keychain-key".to_vec());
    let mut store = store(&f.0, fake);
    assert_eq!(
        observe_authorized_legacy(&mut store, "relay-a"),
        KeyObservation::Present
    );
    assert!(!f.0.join("keys").exists());
    assert_eq!(store.keychain.reads, 1);
    fs::create_dir(f.0.join("keys")).unwrap();
    fs::write(f.0.join("keys/relay-a"), b"").unwrap();
    assert_eq!(
        observe_authorized_legacy(&mut store, "relay-a"),
        KeyObservation::Missing
    );
    assert_eq!(store.keychain.reads, 1);
    assert_eq!(store.keychain.deletes, 0);
    store.keychain.fail = true;
    assert_eq!(
        observe_authorized_legacy(&mut store, "relay-b"),
        KeyObservation::Failed
    );
    assert!(!f.0.join("keys/relay-b").exists());
}
#[test]
fn authorized_legacy_obfuscation_is_read_through_core_without_writing() {
    use sha2::{Digest, Sha256};
    let f = Fixture::new();
    let key = b"synthetic-legacy-obfuscated-key";
    let mask = Sha256::digest(b"synthetic-domain::synthetic-host::synthetic-user");
    let encoded = base64::engine::general_purpose::STANDARD.encode(
        key.iter()
            .enumerate()
            .map(|(i, b)| b ^ mask[i % 32])
            .collect::<Vec<_>>(),
    );
    let bytes = serde_json::to_vec(&json!({"relay-a":encoded})).unwrap();
    fs::write(f.0.join("secrets.json"), &bytes).unwrap();
    let mut store = store(&f.0, FakeKeychain::default());
    assert_eq!(
        observe_authorized_legacy(&mut store, "relay-a"),
        KeyObservation::Present
    );
    assert_eq!(fs::read(f.0.join("secrets.json")).unwrap(), bytes);
    assert!(!f.0.join("keys").exists());
    assert_eq!(store.keychain.reads, 0);
}
#[test]
fn native_revision_reads_real_ownership_and_flags_without_legacy_fallback() {
    let f = Fixture::new();
    let prepared =
        credentials::prepare_credential_revision(&f.0, "relay-a", "synthetic-revision-key")
            .unwrap();
    let reference = serde_json::to_value(prepared.reference()).unwrap();
    let state = state(json!([
        {"id":"relay-a","apiKeyStored":true,"credential":reference},
        {"id":"relay-unused","apiKeyStored":false},
    ]));
    let before = fs::read(prepared.path()).unwrap();
    let check = native_keys(&state, &f.0, |_| panic!("revision must not read legacy"));
    assert_eq!(check.status, "ok");
    assert_eq!(fs::read(prepared.path()).unwrap(), before);
    fs::remove_file(prepared.path()).unwrap();
    assert_eq!(
        native_keys(&state, &f.0, |_| panic!("no fallback")).status,
        "error"
    );
}
#[test]
fn native_legacy_is_unknown_without_authorization_and_bad_references_do_not_pass() {
    let f = Fixture::new();
    let s = state(json!([{"id":"relay-a","apiKeyStored":true}]));
    assert_eq!(
        native_keys(&s, &f.0, |_| KeyObservation::Unknown).status,
        "warning"
    );
    assert_eq!(
        native_keys(&s, &f.0, |_| KeyObservation::Missing).status,
        "error"
    );
    assert_eq!(
        native_keys(&s, &f.0, |_| KeyObservation::Failed).status,
        "error"
    );
    assert_eq!(
        native_keys(&s, &f.0, |_| KeyObservation::Present).status,
        "ok"
    );
    let mut invalid = RelayStateDocument::native_default().as_value().clone();
    invalid["providers"] =
        json!([{"id":"relay-a","apiKeyStored":true,"credential":{"kind":"none"}}]);
    assert!(RelayStateDocument::from_json(&serde_json::to_vec(&invalid).unwrap()).is_err());
}
#[test]
fn excluded_key_inventory_is_not_inspected_or_reported() {
    use crate::gateway::types::{Catalog, Credential, Profile, ProfileKind, Settings};
    let f = Fixture::new();
    let ctx = f.ctx();
    fs::create_dir_all(&ctx.home).unwrap();
    fs::write(ctx.config(), "").unwrap();
    fs::create_dir_all(ctx.app_root.join("gateway/credentials")).unwrap();
    let id = uuid::Uuid::new_v4().to_string();
    let p = Profile {
        id: id.clone(),
        kind: ProfileKind::ApiKey,
        name: "synthetic".into(),
        email: None,
        enabled: true,
        priority: 1,
        base_url: "http://synthetic.invalid".into(),
        auth_status: "ready".into(),
        models: vec![],
        cooldown_until: None,
        last_error: None,
        requests: 0,
        input_tokens: 0,
        output_tokens: 0,
        created_at: 0,
    };
    let catalog = Catalog {
        revision: "synthetic".into(),
        host_id: "synthetic".into(),
        profiles: vec![p],
        settings: Settings::default(),
    };
    let path = ctx.app_root.join("gateway/catalog.json");
    fs::write(&path, serde_json::to_vec(&catalog).unwrap()).unwrap();
    let secret = ctx
        .app_root
        .join("gateway/credentials")
        .join(format!("{id}.json"));
    let bytes = serde_json::to_vec(&Credential {
        api_key: Some("synthetic-gateway-key".into()),
        ..Default::default()
    })
    .unwrap();
    fs::write(&secret, &bytes).unwrap();
    let checks = inspect(&ctx, &toml::Value::Table(Default::default()), 10000);
    assert_eq!(checks[0].status, "ok");
    assert_eq!(checks.len(), 1);
    assert_eq!(checks[0].id, "auth_token_expiry");
    assert_eq!(fs::read(&secret).unwrap(), bytes);
    fs::create_dir_all(ctx.home.join("codexmate/relay")).unwrap();
    let native = state(json!([{"id":"relay-a","apiKeyStored":true}]));
    fs::write(
        native_catalog::native_state_path(&ctx.home),
        serde_json::to_vec(native.as_value()).unwrap(),
    )
    .unwrap();
    assert_eq!(
        inspect(&ctx, &toml::Value::Table(Default::default()), 10000).iter().any(|i| i.id == "api_key_integrity"),
        false
    );
    assert!(!ctx.home.join("codexmate/relay/keys").exists());
    fs::write(native_catalog::native_state_path(&ctx.home), b"invalid").unwrap();
    assert_eq!(
        inspect(&ctx, &toml::Value::Table(Default::default()), 10000).iter().any(|i| i.id == "api_key_integrity"),
        false
    );
    assert!(!serde_json::to_string(&checks)
        .unwrap()
        .contains("synthetic-gateway-key"));
}
