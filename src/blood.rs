use zed_extension_api::{self as zed, settings::LspSettings, LanguageServerId, Result, Worktree};

struct BloodExtension;

impl zed::Extension for BloodExtension {
    fn new() -> Self {
        Self
    }

    fn language_server_command(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &Worktree,
    ) -> Result<zed::Command> {
        let binary_settings =
            LspSettings::for_worktree(language_server_id.as_ref(), worktree)?.binary;
        let (configured_path, configured_args) = match binary_settings {
            Some(binary) => (binary.path, binary.arguments),
            None => (None, None),
        };
        let shell_env = worktree.shell_env();

        let command = configured_path
            .or_else(|| worktree.which("blood"))
            .or_else(|| default_install_path(&shell_env))
            .ok_or("`blood` not found. Install it from https://blood-lang.org or set `lsp.blood.binary.path`.")?;

        Ok(zed::Command {
            command,
            args: configured_args.unwrap_or_else(|| vec!["lsp".into()]),
            env: shell_env,
        })
    }
}

/// The official installer puts `blood` here but leaves PATH to the user.
/// The extension sandbox cannot check that the file exists; if it does not,
/// Zed reports the failed launch with this path.
fn default_install_path(shell_env: &[(String, String)]) -> Option<String> {
    let (_, home) = shell_env.iter().find(|(name, _)| name == "HOME")?;
    Some(format!("{home}/.blood/bin/blood"))
}

zed::register_extension!(BloodExtension);
