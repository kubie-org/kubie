use anyhow::Result;

use crate::cmd::meta::{KubieInfo, KubieInfoKind};
use crate::kubeconfig::{self, KubeConfig};
use crate::settings::Settings;
use crate::shell::prompt;
use crate::vars;

pub fn info(settings: &Settings, info: KubieInfo) -> Result<()> {
    vars::ensure_kubie_active()?;
    match info.kind {
        KubieInfoKind::Context => {
            let conf = kubeconfig::get_current_config()?;
            println!("{}", context(&conf));
        }
        KubieInfoKind::Namespace => {
            let conf = kubeconfig::get_current_config()?;
            println!("{}", namespace(&conf));
        }
        KubieInfoKind::Depth => {
            println!("{}", vars::get_depth());
        }
        KubieInfoKind::Prompt { shell } => {
            let conf = kubeconfig::get_current_config()?;
            let depth = vars::get_depth();
            let depth = (settings.prompt.show_depth && depth > 1).then_some(depth);
            println!("{}", prompt::render(context(&conf), namespace(&conf), depth, shell));
        }
    };

    Ok(())
}

fn context(conf: &KubeConfig) -> &str {
    conf.current_context.as_deref().unwrap_or("")
}

fn namespace(conf: &KubeConfig) -> &str {
    conf.contexts[0].context.namespace.as_deref().unwrap_or("default")
}
