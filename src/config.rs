//! Pure configuration helpers for `fai lsp` launch, environment merging, and
//! initialization options.

use zed_extension_api::serde_json::{Map, Value};

/// Boolean `fai` global flags accepted by `fai lsp`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ProjectFlags {
    /// `--no-local`: ignore personal `fai.local.toml` overrides.
    pub no_local: bool,
    /// `--locked`: require a valid lock graph without changing selections.
    pub locked: bool,
    /// `--offline`: use only cached source content and metadata.
    pub offline: bool,
    /// `--frozen`: combine locked and offline operation.
    pub frozen: bool,
    /// `--no-vendor`: bypass the configured vendor tree.
    pub no_vendor: bool,
}

impl ProjectFlags {
    fn to_cli_args(self) -> Vec<&'static str> {
        let mut args = Vec::new();
        if self.no_local {
            args.push("--no-local");
        }
        if self.locked {
            args.push("--locked");
        }
        if self.offline {
            args.push("--offline");
        }
        if self.frozen {
            args.push("--frozen");
        }
        if self.no_vendor {
            args.push("--no-vendor");
        }
        args
    }
}

/// Resolved `fai lsp` launch configuration extracted from Zed's `LspSettings`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LaunchConfig {
    /// Explicit binary path override, if configured by the user.
    pub binary_path: Option<String>,
    /// Global project policy flags from `lsp.fai-lsp.settings`.
    pub flags: ProjectFlags,
    /// Extra arguments from `lsp.fai-lsp.binary.arguments` and `settings.extra_args`.
    pub extra_args: Vec<String>,
    /// Environment overrides from `lsp.fai-lsp.binary.env`.
    pub env: Vec<(String, String)>,
}

/// Builds the argument list for `fai lsp`.
///
/// `fai lsp` is single-root and reads its workspace from `--project <root>`
/// rather than LSP `rootUri`, so the worktree root is always supplied unless
/// the user explicitly passed `--project` or `-C` in `extra_args`.
pub fn build_lsp_args(root_path: &str, flags: ProjectFlags, extra_args: &[String]) -> Vec<String> {
    let mut args = vec!["lsp".to_string()];

    let has_explicit_project = extra_args.iter().any(|arg| {
        arg == "--project"
            || arg.starts_with("--project=")
            || arg == "-C"
            || arg.starts_with("-C=")
    });
    if !has_explicit_project && !root_path.is_empty() {
        args.push("--project".to_string());
        args.push(root_path.to_string());
    }

    for flag in flags.to_cli_args() {
        if !extra_args.iter().any(|a| a == flag) {
            args.push(flag.to_string());
        }
    }

    args.extend(extra_args.iter().cloned());
    args
}

/// Overlays user environment variables onto the worktree shell environment,
/// replacing matching keys in place and appending new keys deterministically.
pub fn merge_env(
    mut base: Vec<(String, String)>,
    overrides: Vec<(String, String)>,
) -> Vec<(String, String)> {
    for (key, value) in overrides {
        if let Some((_, existing)) = base.iter_mut().find(|(k, _)| k == &key) {
            *existing = value;
        } else {
            base.push((key, value));
        }
    }
    base
}

fn bool_setting(settings_obj: Option<&Map<String, Value>>, key: &str) -> bool {
    settings_obj
        .and_then(|obj| obj.get(key))
        .and_then(Value::as_bool)
        .unwrap_or(false)
}

/// Extracts custom binary path, project flags, extra args, and env overrides
/// from `lsp.fai-lsp.binary` and `lsp.fai-lsp.settings`.
pub fn extract_launch_config(
    binary_path_setting: Option<String>,
    binary_args_setting: Option<Vec<String>>,
    binary_env_setting: Option<Vec<(String, String)>>,
    settings: Option<&Value>,
) -> LaunchConfig {
    let settings_obj = settings.and_then(Value::as_object);

    let binary_path = binary_path_setting
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .or_else(|| {
            settings_obj
                .and_then(|obj| obj.get("binary_path"))
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(String::from)
        });

    let flags = ProjectFlags {
        no_local: bool_setting(settings_obj, "no_local"),
        locked: bool_setting(settings_obj, "locked"),
        offline: bool_setting(settings_obj, "offline"),
        frozen: bool_setting(settings_obj, "frozen"),
        no_vendor: bool_setting(settings_obj, "no_vendor"),
    };

    let mut extra_args = binary_args_setting.unwrap_or_default();
    if let Some(arr) = settings_obj
        .and_then(|obj| obj.get("extra_args"))
        .and_then(Value::as_array)
    {
        for item in arr {
            if let Some(arg) = item.as_str() {
                extra_args.push(arg.to_string());
            }
        }
    }

    LaunchConfig {
        binary_path,
        flags,
        extra_args,
        env: binary_env_setting.unwrap_or_default(),
    }
}

/// Builds the JSON payload sent as LSP `initializationOptions`.
///
/// `fai lsp` reads `examples` (boolean, default `true`) at startup. Explicit
/// `initialization_options` take precedence over `settings.examples`.
pub fn build_initialization_options(
    user_init_options: Option<Value>,
    settings: Option<&Value>,
) -> Value {
    let mut map = Map::new();
    map.insert("examples".to_string(), Value::Bool(true));

    if let Some(examples) = settings
        .and_then(Value::as_object)
        .and_then(|obj| obj.get("examples"))
        .and_then(Value::as_bool)
    {
        map.insert("examples".to_string(), Value::Bool(examples));
    }

    if let Some(Value::Object(init_obj)) = user_init_options {
        for (k, v) in init_obj {
            map.insert(k, v);
        }
    }

    Value::Object(map)
}

#[cfg(test)]
mod tests {
    use super::*;
    use zed_extension_api::serde_json::json;

    #[test]
    fn default_args_include_project_root() {
        assert_eq!(
            build_lsp_args("/workspace/app", ProjectFlags::default(), &[]),
            vec!["lsp", "--project", "/workspace/app"]
        );
    }

    #[test]
    fn explicit_project_override_is_not_duplicated() {
        assert_eq!(
            build_lsp_args(
                "/workspace/app",
                ProjectFlags::default(),
                &["--project".to_string(), "/other".to_string()]
            ),
            vec!["lsp", "--project", "/other"]
        );
        assert_eq!(
            build_lsp_args(
                "/workspace/app",
                ProjectFlags::default(),
                &["-C=/other".to_string()]
            ),
            vec!["lsp", "-C=/other"]
        );
    }

    #[test]
    fn project_flags_are_forwarded_and_deduplicated() {
        let flags = ProjectFlags {
            no_local: true,
            offline: true,
            ..Default::default()
        };
        assert_eq!(
            build_lsp_args("/workspace/app", flags, &["--offline".to_string()]),
            vec![
                "lsp",
                "--project",
                "/workspace/app",
                "--no-local",
                "--offline",
            ]
        );
    }

    #[test]
    fn merge_env_replaces_existing_and_appends_new() {
        let base = vec![
            ("PATH".to_string(), "/usr/bin".to_string()),
            ("FAI_TOOLCHAIN".to_string(), "0.1.0".to_string()),
        ];
        let overrides = vec![
            ("FAI_TOOLCHAIN".to_string(), "0.2.0".to_string()),
            ("FAI_CACHE_DIR".to_string(), "/tmp/fai".to_string()),
        ];
        assert_eq!(
            merge_env(base, overrides),
            vec![
                ("PATH".to_string(), "/usr/bin".to_string()),
                ("FAI_TOOLCHAIN".to_string(), "0.2.0".to_string()),
                ("FAI_CACHE_DIR".to_string(), "/tmp/fai".to_string()),
            ]
        );
    }

    #[test]
    fn init_options_defaults_examples_true() {
        assert_eq!(
            build_initialization_options(None, None),
            json!({ "examples": true })
        );
    }

    #[test]
    fn init_options_respects_settings_and_explicit_override() {
        let settings = json!({ "examples": false, "binary_path": "/bin/fai" });
        assert_eq!(
            build_initialization_options(None, Some(&settings)),
            json!({ "examples": false })
        );
        assert_eq!(
            build_initialization_options(Some(json!({ "examples": true })), Some(&settings)),
            json!({ "examples": true })
        );
    }

    #[test]
    fn launch_config_prefers_binary_path_and_extracts_flags() {
        let settings = json!({
            "binary_path": "/from/settings/fai",
            "no_local": true,
            "frozen": true,
            "extra_args": ["--verbose"]
        });
        let cfg = extract_launch_config(
            Some("  /from/binary/fai  ".to_string()),
            Some(vec!["--offline".to_string()]),
            None,
            Some(&settings),
        );
        assert_eq!(cfg.binary_path.as_deref(), Some("/from/binary/fai"));
        assert!(cfg.flags.no_local);
        assert!(cfg.flags.frozen);
        assert!(!cfg.flags.locked);
        assert_eq!(cfg.extra_args, vec!["--offline", "--verbose"]);
    }
}
