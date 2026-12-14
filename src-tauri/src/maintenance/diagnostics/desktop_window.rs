//! 修复前后的 Desktop 静默窗口。
//!
//! 对齐 AiMaMi 1.2.7：需要静默窗口的修复在 Desktop 运行时**自动关闭客户端**，
//! 修复完成后**自动重新启动**。判定表见 `quiet_window.rs`（原版 `fix_requires_quiet_window`
//! @0x10037d594），只有 `residual_cache` 与 `residual_manifest` 两项豁免。
//!
//! 失败语义：修复本身失败时仍然恢复客户端，避免用户被留在“应用已关闭”的状态里。

use super::*;
use crate::maintenance::process;
#[cfg(not(test))]
use atelier_maintenance_core::process as core;

/// 修复期间接管 Desktop 生命周期。`Drop` 负责恢复，保证出错路径也重启客户端。
pub(super) struct DesktopWindow {
    #[cfg(not(test))]
    fence: Option<core::CodexTransitionFence<core::SystemRunner>>,
    app: Option<PathBuf>,
    was_running: bool,
    restored: bool,
}

impl DesktopWindow {
    /// 需要静默窗口且 Desktop 正在运行时关闭它；否则原样返回。
    ///
    /// 测试构建绝不能触碰真实客户端：单元测试里一律视为「拿不到静默窗口」，
    /// 这样既能验证中止路径，也不会误关开发者正在用的应用。
    pub(super) fn enter(ctx: &Context, item_ids: &[String]) -> Result<Self> {
        #[cfg(test)]
        {
            // 单元测试不操作真实客户端：一律视为无需静默窗口，
            // 既有用例的行为保持不变；真实停启逻辑由 process_tests 的假 Runner 覆盖。
            let _ = (ctx, item_ids);
            return Ok(Self {
                app: None,
                was_running: false,
                restored: true,
            });
        }
        #[cfg(not(test))]
        Self::enter_real(ctx, item_ids)
    }

    #[cfg(not(test))]
    fn enter_real(ctx: &Context, item_ids: &[String]) -> Result<Self> {
        if super::quiet_window::can_run_with_desktop(item_ids) {
            return Ok(Self {
                fence: None,
                app: None,
                was_running: false,
                restored: true,
            });
        }
        let app = process::discover()
            .filter(|path| path == Path::new("/Applications/ChatGPT.app"))
            .ok_or("未检测到可管理的 Desktop 安装；请手动退出后重试")?;
        let runner = std::sync::Arc::new(core::SystemRunner::default());
        let running = core::repair_desktop_running(runner.as_ref()).map_err(err)?;
        let mut window = Self {
            app: running.then_some(app),
            was_running: running,
            restored: !running,
            fence: None,
        };
        window.fence = Some(
            core::CodexTransitionFence::acquire(
                runner,
                ctx.process_context(),
                core::DESKTOP_QUIT_TIMEOUT,
                core::FenceMode::Strict,
                core::ProcessPolicy::DesktopTransition,
            )
            .map_err(err)?,
        );
        Ok(window)
    }

    pub(super) fn with_quiet<T>(
        &mut self,
        _ctx: &Context,
        action: impl FnOnce() -> Result<T>,
    ) -> Result<T> {
        #[cfg(not(test))]
        if let Some(fence) = self.fence.take() {
            let result = fence.during_repair(|| {
                core::require_repair_quiet(&core::SystemRunner::default(), &_ctx.process_context())
                    .map_err(err)?;
                action()
            });
            fence.finish().map_err(err)?;
            return result;
        }
        action()
    }

    /// 修复结束后立即恢复客户端；`apply` 的成功路径调用一次。
    pub(super) fn restore(&mut self) -> Result<()> {
        if self.restored {
            return Ok(());
        }
        self.restored = true;
        let Some(app) = self.app.as_ref() else {
            return Ok(());
        };
        process::restore_after_repair(app, &process::SystemRunner)
    }
}

impl Drop for DesktopWindow {
    fn drop(&mut self) {
        #[cfg(not(test))]
        drop(self.fence.take());
        if self.was_running && !self.restored {
            let _ = self.restore();
        }
    }
}
