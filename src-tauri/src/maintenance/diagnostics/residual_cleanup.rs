//! Residual paths and route gate supplied by DSH's 12-residual清理.md.
//! Planning reads only; backup, unlink, verification and rollback live in repair.rs.
use super::*;

#[derive(Clone, Copy)]
pub(super) enum Kind {
    Manifest,
    Cache,
}
impl Kind {
    pub const ALL: [Self; 2] = [Self::Manifest, Self::Cache];
    pub fn id(self) -> &'static str {
        match self {
            Self::Manifest => "residual_manifest",
            Self::Cache => "residual_cache",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Manifest => "无残留迁移 manifest",
            Self::Cache => "无残留 relay-state-cache",
        }
    }
    pub fn paths(self, ctx: &Context) -> [PathBuf; 2] {
        let upstream = ctx.home.join("codexmate/relay");
        let atelier = ctx.app_root.join("gateway");
        match self {
            Self::Manifest => [
                upstream.join("thread-router-migrations/current.json"),
                atelier.join("migration-manifest.json"),
            ],
            Self::Cache => [
                upstream.join("relay-state-cache.json"),
                atelier.join("relay-state-cache.json"),
            ],
        }
    }
    pub fn existing(self, ctx: &Context) -> Result<Vec<(PathBuf, Vec<u8>)>> {
        let mut files = vec![];
        for path in self.paths(ctx) {
            match std::fs::symlink_metadata(&path) {
                Ok(_) => files.push((path.clone(), read_bounded(&path, inspect::LIMIT)?)),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(_) => return Err("无法检查路由残留文件".into()),
            }
        }
        Ok(files)
    }
    pub fn can_delete(self, ctx: &Context, config: &toml::Value, path: &Path) -> Result<bool> {
        let [native, atelier] = self.paths(ctx);
        if path == native {
            return Ok(!super::route_mode::native(ctx)?.is_some_and(|m| m.enabled()));
        }
        if path == atelier {
            return Ok(!super::route_mode::atelier(ctx, config)?.enabled());
        }
        Err("该路径不属于已声明的路由残留文件".into())
    }
    pub fn repairable(
        self,
        ctx: &Context,
        config: &toml::Value,
    ) -> Result<Vec<(PathBuf, Vec<u8>)>> {
        self.existing(ctx)?
            .into_iter()
            .filter_map(|entry| match self.can_delete(ctx, config, &entry.0) {
                Ok(true) => Some(Ok(entry)),
                Ok(false) => None,
                Err(e) => Some(Err(e)),
            })
            .collect()
    }
}

/// run_diagnostics_with_mode @0x10037e464 C:3017-3345. The original has one path per kind
/// (`codexmate/relay/...`); Atelier also declares its gateway copy, so each existing path is
/// judged by the original rule against its own owner's route mode, and the most severe
/// verdict is reported (native first on ties).
/// - manifest: exists and owner route off → warning; owner route on → ok「存在（路由启用中，正常）」.
/// - cache: not gated by route mode. Unreadable → warning; broken JSON → ok; any
///   `entries[].model` starting with `aimami_relay_` outside the valid provider set → warning.
pub(super) fn diagnose(ctx: &Context, config: &toml::Value, config_ok: bool, kind: Kind) -> DiagnosticItem {
    type Verdict = (u8, &'static str, String, bool);
    let deletable = |path: &Path| config_ok && kind.can_delete(ctx, config, path).unwrap_or(false);
    let judge = |path: &Path| -> Option<Verdict> {
        if std::fs::symlink_metadata(path).is_err() {
            return None;
        }
        Some(match kind {
            Kind::Manifest => match kind.can_delete(ctx, config, path) {
                Ok(true) => (
                    1,
                    "路由已关闭但迁移 manifest 未归档",
                    "可能上次关闭中断，清理后不影响功能".into(),
                    config_ok,
                ),
                Ok(false) => (0, "迁移 manifest 存在（路由启用中，正常）", String::new(), false),
                // 红线适配：路由状态读不到时不推断为关闭（原版无此分支）。
                Err(e) => (1, "迁移 manifest 状态无法确认", e, false),
            },
            Kind::Cache => match std::fs::read_to_string(path) {
                Err(e) => (1, "relay-state-cache 文件无法读取", e.to_string(), deletable(path)),
                Ok(text) => match serde_json::from_str::<serde_json::Value>(&text) {
                    Err(_) => (0, "relay-state-cache 正常", String::new(), false),
                    Ok(value) => {
                        let managed = value["entries"]
                            .as_array()
                            .into_iter()
                            .flatten()
                            .filter_map(|e| e["model"].as_str())
                            .filter(|m| m.len() > 12 && m.starts_with("aimami_relay_"))
                            .map(str::to_owned)
                            .collect::<Vec<_>>();
                        if managed.is_empty() {
                            (0, "relay-state-cache 正常", String::new(), false)
                        } else {
                            match super::native_orphans::diagnostic_valid_provider_ids(ctx) {
                                Ok(valid) if managed.iter().all(|m| valid.contains(m)) => {
                                    (0, "relay-state-cache 正常", String::new(), false)
                                }
                                Ok(_) => (
                                    1,
                                    "relay-state-cache 引用了已删除的 provider",
                                    "清理后下次路由开关会重新缓存".into(),
                                    deletable(path),
                                ),
                                // 红线适配：有效 provider 集合读不到时不判为正常。
                                Err(e) => (1, "relay-state-cache 状态无法确认", e, false),
                            }
                        }
                    }
                },
            },
        })
    };
    let [native, atelier] = kind.paths(ctx);
    let verdicts = [judge(&native), judge(&atelier)].into_iter().flatten().collect::<Vec<_>>();
    let fixable = verdicts.iter().any(|v| v.0 > 0 && v.3);
    let (status, label, detail) = match verdicts.into_iter().reduce(|a, b| if b.0 > a.0 { b } else { a }) {
        None => ("ok", kind.label(), String::new()),
        Some((severity, label, detail, _)) => (if severity > 0 { "warning" } else { "ok" }, label, detail),
    };
    DiagnosticItem {
        id: kind.id().into(),
        group: "runtime".into(),
        status: status.into(),
        label: label.into(),
        detail,
        fixable,
    }
}

// Persisted native state and Atelier intent are authoritative. Runtime traffic
// remains a separate write-window check in the confirmed repair entry.
pub(super) fn route_enabled(ctx: &Context, c: &toml::Value) -> Result<bool> {
    Ok(super::route_mode::resolve(ctx, c)?.enabled())
}
