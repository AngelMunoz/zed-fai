//! Zed extension for the Fai programming language.
//!
//! Launches `fai lsp --project <worktree-root>` over stdio, forwards
//! `initializationOptions` (`examples`), and formats completion and symbol
//! labels. Tree-sitter grammar support is bundled provisionally in `grammar/`
//! until an official `tree-sitter-fai` grammar lands in Fai itself.

use zed_extension_api::{
    self as zed, serde_json::Value, settings::LspSettings, LanguageServerInstallationStatus,
};

mod config;
mod labels;

struct FaiExtension;

impl zed::Extension for FaiExtension {
    fn new() -> Self {
        Self
    }

    fn language_server_command(
        &mut self,
        language_server_id: &zed::LanguageServerId,
        worktree: &zed::Worktree,
    ) -> zed::Result<zed::Command> {
        let lsp_settings = LspSettings::for_worktree(language_server_id.as_ref(), worktree).ok();
        let binary = lsp_settings.as_ref().and_then(|s| s.binary.as_ref());
        let launch = config::extract_launch_config(
            binary.and_then(|b| b.path.clone()),
            binary.and_then(|b| b.arguments.clone()),
            binary
                .and_then(|b| b.env.as_ref())
                .map(|m| m.iter().map(|(k, v)| (k.clone(), v.clone())).collect()),
            lsp_settings.as_ref().and_then(|s| s.settings.as_ref()),
        );

        let command = match launch.binary_path {
            Some(path) => path,
            None => match worktree.which("fai") {
                Some(path) => path,
                None => {
                    let message = "fai executable not found on PATH; install Fai (or set lsp.fai-lsp.binary.path in Zed settings)".to_string();
                    zed::set_language_server_installation_status(
                        language_server_id,
                        &LanguageServerInstallationStatus::Failed(message.clone()),
                    );
                    return Err(message);
                }
            },
        };

        zed::set_language_server_installation_status(
            language_server_id,
            &LanguageServerInstallationStatus::None,
        );

        let args = config::build_lsp_args(&worktree.root_path(), launch.flags, &launch.extra_args);
        let env = config::merge_env(worktree.shell_env(), launch.env);

        Ok(zed::Command { command, args, env })
    }

    fn language_server_initialization_options(
        &mut self,
        language_server_id: &zed::LanguageServerId,
        worktree: &zed::Worktree,
    ) -> zed::Result<Option<Value>> {
        let lsp_settings = LspSettings::for_worktree(language_server_id.as_ref(), worktree).ok();
        let init_options = lsp_settings
            .as_ref()
            .and_then(|s| s.initialization_options.clone());
        let settings = lsp_settings.as_ref().and_then(|s| s.settings.as_ref());

        Ok(Some(config::build_initialization_options(
            init_options,
            settings,
        )))
    }

    fn label_for_completion(
        &self,
        _language_server_id: &zed::LanguageServerId,
        completion: zed::lsp::Completion,
    ) -> Option<zed::CodeLabel> {
        labels::completion_label(&completion)
    }

    fn label_for_symbol(
        &self,
        _language_server_id: &zed::LanguageServerId,
        symbol: zed::lsp::Symbol,
    ) -> Option<zed::CodeLabel> {
        labels::symbol_label(&symbol)
    }
}

zed::register_extension!(FaiExtension);
