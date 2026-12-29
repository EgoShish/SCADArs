use anyhow::Context;
use tokio::{task::{JoinHandle, JoinSet}};
use tokio_util::sync::CancellationToken;

use crate::module::{Module, ModuleContext};
use crate::profile_kind::ProfileKind;

pub struct Profile {
    pub kind: ProfileKind,
    modules: Vec<Box<dyn Module>>,
}

/// Что корень хранит про запущенный профиль.
pub struct ProfileHandle {
    pub kind: ProfileKind,
    pub cancel: CancellationToken,
    pub join: JoinHandle<anyhow::Result<()>>,
}

impl Profile {
    pub fn new(kind: ProfileKind, modules: Vec<Box<dyn Module>>) -> Self {
        Self { kind, modules }
    }

    pub fn spawn(self) -> ProfileHandle {
        let cancel = CancellationToken::new();
        let ctx = ModuleContext { cancel: cancel.clone() };
        let kind = self.kind;
        let join = tokio::spawn(self.run(ctx));
        ProfileHandle { kind, cancel, join }
    }

    async fn run(self, ctx: ModuleContext) -> anyhow::Result<()> {
        let mut set = JoinSet::new();

        for module in self.modules {
            let name = module.name();
            let ctx = ctx.clone();
            set.spawn(async move { (name, module.run(ctx).await) });
        }

        let mut first_err: Option<anyhow::Error> = None;

        // Профиль работает, пока работают его модули.
        while let Some(joined) = set.join_next().await {
            // Если любой модуль завершился, останавливаем остальные.
            ctx.cancel.cancel();

            let outcome = match joined {
                Ok((name, res)) => res.with_context(|| format!("module `{name}` failed")),
                Err(join_err) => Err(anyhow::Error::from(join_err)), // паника или abort
            };

            if let Err(e) = outcome {
                first_err.get_or_insert(e);
            }
        }

        match first_err {
            Some(e) => Err(e),
            None => Ok(()),
        }
    }
}