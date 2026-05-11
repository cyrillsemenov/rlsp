use zed_extension_api::{
    self as zed, Architecture, DownloadedFileType, GithubReleaseOptions, LanguageServerId, Os,
    Result, Worktree,
};

struct RlspYamlExtension;

impl zed::Extension for RlspYamlExtension {
    fn new() -> Self {
        Self
    }

    fn language_server_command(
        &mut self,
        _language_server_id: &LanguageServerId,
        worktree: &Worktree,
    ) -> Result<zed::Command> {
        if let Some(path) = worktree.which("rlsp-yaml") {
            return Ok(zed::Command {
                command: path,
                args: vec![],
                env: vec![],
            });
        }

        let (os, arch) = zed::current_platform();
        let target = platform_target(os, arch)?;

        let release = zed::latest_github_release(
            "chdalski/rlsp",
            GithubReleaseOptions {
                require_assets: true,
                pre_release: false,
            },
        )?;

        let version = &release.version;
        let (asset_name, file_type, binary_name) = if matches!(os, Os::Windows) {
            (
                format!("rlsp-yaml-{target}.zip"),
                DownloadedFileType::Zip,
                "rlsp-yaml.exe",
            )
        } else {
            (
                format!("rlsp-yaml-{target}.tar.gz"),
                DownloadedFileType::GzipTar,
                "rlsp-yaml",
            )
        };

        let asset = release
            .assets
            .iter()
            .find(|a| a.name == asset_name)
            .ok_or_else(|| format!("no asset '{asset_name}' in release {version}"))?;

        let install_dir = format!("rlsp-yaml-{version}");
        zed::download_file(&asset.download_url, &install_dir, file_type)
            .map_err(|e| format!("failed to download {asset_name}: {e}"))?;

        let binary_path = format!("{install_dir}/{binary_name}");
        zed::make_file_executable(&binary_path)
            .map_err(|e| format!("failed to make {binary_name} executable: {e}"))?;

        Ok(zed::Command {
            command: binary_path,
            args: vec![],
            env: vec![],
        })
    }

    fn language_server_initialization_options(
        &mut self,
        _language_server_id: &LanguageServerId,
        _worktree: &Worktree,
    ) -> Result<Option<serde_json::Value>> {
        Ok(Some(serde_json::json!({
            "customTags": [],
            "keyOrdering": false,
            "kubernetesVersion": "master",
            "schemaStore": true,
            "formatValidation": true,
            "formatPrintWidth": 80,
            "formatSingleQuote": false,
            "formatPreserveQuotes": false,
            "formatBracketSpacing": true,
            "httpProxy": "",
            "colorDecorators": true,
            "schemas": {},
            "yamlVersion": "1.2",
            "validate": true,
            "flowStyle": "warning",
            "formatEnforceBlockStyle": false,
            "duplicateKeys": "error",
            "formatRemoveDuplicateKeys": false,
            "formatIndentSequences": true
        })))
    }
}

fn platform_target(os: Os, arch: Architecture) -> Result<&'static str> {
    match (os, arch) {
        (Os::Linux, Architecture::X8664) => Ok("x86_64-unknown-linux-gnu"),
        (Os::Linux, Architecture::Aarch64) => Ok("aarch64-unknown-linux-gnu"),
        (Os::Mac, Architecture::X8664) => Ok("x86_64-apple-darwin"),
        (Os::Mac, Architecture::Aarch64) => Ok("aarch64-apple-darwin"),
        (Os::Windows, Architecture::X8664) => Ok("x86_64-pc-windows-msvc"),
        _ => Err(format!(
            "rlsp-yaml: unsupported platform ({os:?}, {arch:?})"
        )),
    }
}

zed::register_extension!(RlspYamlExtension);
