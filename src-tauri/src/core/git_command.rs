use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::process::Command;

pub(super) fn git_command() -> Command {
    #[allow(unused_mut)]
    let mut cmd = Command::new(resolve_git_executable());
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW
    }
    #[cfg(target_os = "linux")]
    if std::env::var_os("APPDIR").is_some() {
        cmd.env_remove("LD_LIBRARY_PATH");
    }
    cmd
}

fn resolve_git_executable() -> OsString {
    resolve_git_executable_with(
        std::env::var_os("PATH").as_deref(),
        &platform_fallback_candidates(),
    )
}

fn resolve_git_executable_with(
    path_env: Option<&OsStr>,
    fallback_candidates: &[PathBuf],
) -> OsString {
    if let Some(path_env) = path_env {
        for dir in std::env::split_paths(path_env) {
            if dir.as_os_str().is_empty() {
                continue;
            }
            for bin_name in path_binary_names() {
                let candidate = dir.join(bin_name);
                if is_executable_file(&candidate) {
                    return candidate.into_os_string();
                }
            }
        }
    }

    for candidate in fallback_candidates {
        if is_executable_file(candidate) {
            return candidate.clone().into_os_string();
        }
    }

    OsString::from("git")
}

#[cfg(target_os = "windows")]
fn path_binary_names() -> &'static [&'static str] {
    &["git.exe", "git.cmd", "git.bat"]
}

#[cfg(not(target_os = "windows"))]
fn path_binary_names() -> &'static [&'static str] {
    &["git"]
}

fn is_executable_file(path: &Path) -> bool {
    let Ok(meta) = std::fs::metadata(path) else {
        return false;
    };
    if !meta.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if meta.permissions().mode() & 0o111 == 0 {
            return false;
        }
    }
    true
}

#[cfg(target_os = "windows")]
fn platform_fallback_candidates() -> Vec<PathBuf> {
    let local_app_data = std::env::var_os("LOCALAPPDATA")
        .or_else(|| dirs::data_local_dir().map(PathBuf::into_os_string));
    windows_fallback_candidates(
        std::env::var_os("ProgramFiles").as_deref(),
        std::env::var_os("ProgramFiles(x86)").as_deref(),
        local_app_data.as_deref(),
        std::env::var_os("ProgramW6432").as_deref(),
    )
}

#[cfg(not(target_os = "windows"))]
fn platform_fallback_candidates() -> Vec<PathBuf> {
    unix_fallback_candidates()
}

#[allow(dead_code)]
fn windows_fallback_candidates(
    program_files: Option<&OsStr>,
    program_files_x86: Option<&OsStr>,
    local_app_data: Option<&OsStr>,
    program_w6432: Option<&OsStr>,
) -> Vec<PathBuf> {
    let mut candidates = Vec::new();
    let mut push_unique = |path: PathBuf| {
        if !candidates.contains(&path) {
            candidates.push(path);
        }
    };

    let pf = program_files
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\Program Files"));
    push_unique(pf.join("Git").join("cmd").join("git.exe"));

    if let Some(w64) = program_w6432.filter(|s| !s.is_empty()) {
        push_unique(PathBuf::from(w64).join("Git").join("cmd").join("git.exe"));
    }

    let pf_x86 = program_files_x86
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\Program Files (x86)"));
    push_unique(pf_x86.join("Git").join("cmd").join("git.exe"));

    if let Some(local) = local_app_data.filter(|s| !s.is_empty()) {
        push_unique(
            PathBuf::from(local)
                .join("Programs")
                .join("Git")
                .join("cmd")
                .join("git.exe"),
        );
    }

    candidates
}

#[allow(dead_code)]
fn unix_fallback_candidates() -> Vec<PathBuf> {
    vec![
        PathBuf::from("/opt/homebrew/bin/git"),
        PathBuf::from("/usr/local/bin/git"),
        PathBuf::from("/usr/bin/git"),
    ]
}

#[cfg(all(test, target_os = "linux"))]
mod command_environment_tests {
    use super::git_command;
    use std::os::unix::fs::PermissionsExt;
    use std::process::Command;

    #[test]
    fn git_child_environment() {
        let temp = tempfile::tempdir().unwrap();
        let git = temp.path().join("git");
        std::fs::write(&git, r#"#!/bin/sh
if [ "$EXPECT_LIBRARY_PATH" = absent ]; then
    [ "${LD_LIBRARY_PATH+x}" != x ] || { echo 'LD_LIBRARY_PATH unexpectedly inherited' >&2; exit 1; }
else
    [ "$LD_LIBRARY_PATH" = '/nonexistent/skills-manager-test:custom path' ] || exit 2
fi
[ "$HTTPS_PROXY" = 'http://proxy.invalid:8080' ] || exit 3
[ "$GIT_ASKPASS" = '/sentinel/askpass' ] || exit 4
[ "$GIT_CONFIG_COUNT" = 1 ] || exit 5
[ "$GIT_CONFIG_KEY_0" = 'credential.helper' ] || exit 6
[ "$GIT_CONFIG_VALUE_0" = '/sentinel/credential-helper' ] || exit 7
[ "$PATH" = "$EXPECTED_PATH" ] || exit 8
"#).unwrap();
        std::fs::set_permissions(&git, std::fs::Permissions::from_mode(0o755)).unwrap();
        let path = std::env::join_paths(std::iter::once(temp.path().to_path_buf()).chain(
            std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()),
        ))
        .unwrap();
        for (appdir, appimage, library_path) in [
            (Some("/appdir"), None, true),
            (None, None, true),
            (None, Some("/app.AppImage"), true),
            (Some("/appdir"), None, false),
            (Some(""), None, true),
        ] {
            let mut child = Command::new(std::env::current_exe().unwrap());
            child
                .args([
                    "--exact",
                    concat!(module_path!(), "::git_environment_probe")
                        .split_once("::")
                        .unwrap()
                        .1,
                    "--nocapture",
                ])
                .env("SKILLS_MANAGER_GIT_ENV_PROBE", "1")
                .env("PATH", &path)
                .env("EXPECTED_PATH", &path)
                .env("HTTPS_PROXY", "http://proxy.invalid:8080")
                .env("GIT_ASKPASS", "/sentinel/askpass")
                .env("GIT_CONFIG_COUNT", "1")
                .env("GIT_CONFIG_KEY_0", "credential.helper")
                .env("GIT_CONFIG_VALUE_0", "/sentinel/credential-helper")
                .env(
                    "EXPECT_LIBRARY_PATH",
                    if appdir.is_some() || !library_path {
                        "absent"
                    } else {
                        "present"
                    },
                );
            for (key, value) in [
                ("APPDIR", appdir),
                ("APPIMAGE", appimage),
                (
                    "LD_LIBRARY_PATH",
                    library_path.then_some("/nonexistent/skills-manager-test:custom path"),
                ),
            ] {
                match value {
                    Some(value) => {
                        child.env(key, value);
                    }
                    None => {
                        child.env_remove(key);
                    }
                }
            }
            let output = child.output().unwrap();
            assert!(
                output.status.success(),
                "APPDIR={appdir:?}, APPIMAGE={appimage:?}, library_path={library_path}: {}{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            );
        }
    }

    #[test]
    fn git_environment_probe() {
        if std::env::var_os("SKILLS_MANAGER_GIT_ENV_PROBE").is_none() {
            return;
        }
        let parent_library_path = std::env::var_os("LD_LIBRARY_PATH");
        let output = git_command().output().unwrap();
        assert_eq!(std::env::var_os("LD_LIBRARY_PATH"), parent_library_path);
        assert!(
            output.status.success(),
            "Git child failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

#[cfg(test)]
mod path_resolution_tests {
    use super::*;

    fn write_dummy_git(dir: &Path, name: &str) -> PathBuf {
        std::fs::create_dir_all(dir).unwrap();
        let bin = dir.join(name);
        std::fs::write(&bin, "stub").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        bin
    }

    #[test]
    fn resolve_prefers_path_over_fallback_candidates() {
        let tmp = tempfile::tempdir().unwrap();
        let path_dir = tmp.path().join("path_bin");
        let fallback_dir = tmp.path().join("fallback_bin");
        let bin_name = path_binary_names()[0];
        let in_path = write_dummy_git(&path_dir, bin_name);
        let fallback = write_dummy_git(&fallback_dir, bin_name);

        let joined_path = std::env::join_paths([&path_dir]).unwrap();
        let resolved = resolve_git_executable_with(Some(&joined_path), &[fallback]);
        assert_eq!(resolved, in_path.into_os_string());
    }

    #[test]
    fn resolve_falls_back_when_path_is_empty_or_missing_git() {
        let tmp = tempfile::tempdir().unwrap();
        let empty_path_dir = tmp.path().join("no_git_here");
        std::fs::create_dir_all(&empty_path_dir).unwrap();
        let fallback_a = tmp.path().join("missing").join(path_binary_names()[0]);
        let fallback_b = write_dummy_git(&tmp.path().join("fallback_b"), path_binary_names()[0]);

        let joined_path = std::env::join_paths([&empty_path_dir]).unwrap();
        let resolved = resolve_git_executable_with(
            Some(&joined_path),
            &[fallback_a.clone(), fallback_b.clone()],
        );
        assert_eq!(resolved, fallback_b.clone().into_os_string());

        let resolved_none_path = resolve_git_executable_with(None, &[fallback_a, fallback_b.clone()]);
        assert_eq!(resolved_none_path, fallback_b.into_os_string());
    }

    #[test]
    fn resolve_defaults_to_bare_git_when_no_candidate_exists() {
        let tmp = tempfile::tempdir().unwrap();
        let missing = tmp.path().join("nonexistent").join("git");
        let resolved = resolve_git_executable_with(Some(OsStr::new("")), &[missing]);
        assert_eq!(resolved, OsString::from("git"));
    }

    #[cfg(unix)]
    #[test]
    fn resolve_ignores_non_executable_git_on_path() {
        use std::os::unix::fs::PermissionsExt;
        let tmp = tempfile::tempdir().unwrap();
        let path_dir = tmp.path().join("path_bin");
        std::fs::create_dir_all(&path_dir).unwrap();
        let non_exec = path_dir.join("git");
        std::fs::write(&non_exec, "not executable").unwrap();
        std::fs::set_permissions(&non_exec, std::fs::Permissions::from_mode(0o644)).unwrap();

        let fallback = write_dummy_git(&tmp.path().join("fallback"), "git");
        let joined_path = std::env::join_paths([&path_dir]).unwrap();
        let resolved = resolve_git_executable_with(Some(&joined_path), &[fallback.clone()]);
        assert_eq!(resolved, fallback.into_os_string());
    }

    #[test]
    fn windows_fallback_candidates_include_standard_locations_in_order() {
        let candidates = windows_fallback_candidates(
            Some(OsStr::new(r"D:\Programs")),
            Some(OsStr::new(r"D:\Programs (x86)")),
            Some(OsStr::new(r"C:\Users\alice\AppData\Local")),
            Some(OsStr::new(r"D:\Programs")),
        );
        assert_eq!(
            candidates,
            vec![
                PathBuf::from(r"D:\Programs").join("Git").join("cmd").join("git.exe"),
                PathBuf::from(r"D:\Programs (x86)").join("Git").join("cmd").join("git.exe"),
                PathBuf::from(r"C:\Users\alice\AppData\Local")
                    .join("Programs")
                    .join("Git")
                    .join("cmd")
                    .join("git.exe"),
            ]
        );
    }

    #[test]
    fn unix_fallback_candidates_follow_homebrew_local_system_order() {
        assert_eq!(
            unix_fallback_candidates(),
            vec![
                PathBuf::from("/opt/homebrew/bin/git"),
                PathBuf::from("/usr/local/bin/git"),
                PathBuf::from("/usr/bin/git"),
            ]
        );
    }

    #[test]
    fn git_command_can_execute_version_check() {
        let out = git_command().arg("--version").output().unwrap();
        assert!(out.status.success());
    }
}
