//! Pure configuration helpers for `fai lsp` launch and initialization options.

use zed_extension_api::serde_json::{Map, Value};

/// Resolved `fai lsp` launch configuration extracted from Zed's `LspSettings`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LaunchConfig {
    /// Explicit binary path override, if configured by the user.
    pub binary_path: Option<String>,
    /// Extra arguments appended after `lsp --project <root>`.
    pub extra_args: Vec<String>,
    /// Environment variables from `lsp.fai-lsp.binary.env`.
    pub env: Vec<(String, String)>,
}

/// Builds the argument list for `fai lsp`.
///
/// `fai lsp` is single-root and reads its workspace from `--project <root>`
/// rather than LSP `rootUri`, so the worktree root is always supplied unless
/// the user explicitly passed `--project` or `-C` in `extra_args`.
pub fn build_lsp_args(root_path: &str, extra_args: &[String]) -> Vec<String> {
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
    args.extend(extra_args.iter().cloned());
    args
}

/// Extracts custom binary path and extra args from `lsp.fai-lsp.settings` and
/// `lsp.fai-lsp.binary`.
pub fn extract_launch_config(
    binary_path_setting: Option<String>,
    binary_args_setting: Option<Vec<String>>,
    binary_env_setting: Option<Vec<(String, String)>>,
    settings: Option<&Value>,
) -> LaunchConfig {
    let settings_obj = settings.and_then(Value::as_object);

    let binary_path = binary_path_setting
        .filter(|s| !s.trim().is_empty())
        .or_else(|| {
            settings_obj
                .and_then(|obj| obj.get("binary_path"))
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(String::from)
        });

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
        extra_args,
        env: binary_env_setting.unwrap_or_default(),
    }
}

/// Builds the JSON payload sent as LSP `initializationOptions`.
///
/// `fai lsp` currently reads `examples` (boolean, default `true`) at startup.
/// Explicit `initialization_options` take precedence over `settings.examples`.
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
            build_lsp_args("/workspace/app", &[]),
            vec!["lsp", "--project", "/workspace/app"]
        );
    }

    #[test]
    fn explicit_project_override_is_not_duplicated() {
        assert_eq!(
            build_lsp_args(
                "/workspace/app",
                &["--project".to_string(), "/other".to_string()]
            ),
            vec!["lsp", "--project", "/other"]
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
    fn launch_config_prefers_binary_path_over_settings_path() {
        let settings = json!({
            "binary_path": "/from/settings/fai",
            "extra_args": ["--no-local"]
        });
        let cfg = extract_launch_config(
            Some("/from/binary/fai".to_string()),
            Some(vec!["--offline".to_string()]),
            None,
            Some(&settings),
        );
        assert_eq!(cfg.binary_path.as_deref(), Some("/from/binary/fai"));
        assert_eq!(cfg.extra_args, vec!["--offline", "--no-local"]);
    }
}
