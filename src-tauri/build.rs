use std::path::Path;
use std::process::Command;
use std::{env, fs};

use sha2::{Digest, Sha256};

/// Every command the UI may call. Listing them here makes Tauri deny everything
/// that no capability allows, so remote pages such as WhatsApp reach none of them.
const COMMANDS: &[&str] = &[
    "get_settings",
    "patch_settings",
    "reset_settings",
    "get_env",
    "list_looks",
    "apply_look",
    "undo_look",
    "save_look",
    "delete_look",
    "export_look",
    "import_look",
    "items_list",
    "items_save",
    "items_delete",
    "clip_list",
    "copy_secret",
    "clip_copy",
    "clip_paste",
    "clip_pin",
    "clip_delete",
    "clip_clear",
    "clip_image",
    "shelf_add",
    "shelf_open",
    "shelf_reveal",
    "shelf_drag",
    "windows_list",
    "window_activate",
    "window_minimize",
    "window_close",
    "apps_list",
    "app_launch",
    "app_icon",
    "desktop_items",
    "recycle_bin_open",
    "audio_state",
    "audio_set_master",
    "audio_set_session",
    "media_state",
    "media_control",
    "stats_get",
    "focus_state",
    "focus_start",
    "focus_toggle",
    "focus_skip",
    "focus_stop",
    "guard_dismiss",
    "blocker_state",
    "blocker_apply",
    "turbo_state",
    "turbo_set",
    "cleanup_scan",
    "cleanup_run",
    "disk_scan",
    "disk_cancel",
    "disk_node",
    "apps_installed",
    "app_uninstall",
    "messages_open",
    "messages_unread",
    "rec_begin",
    "rec_chunk",
    "rec_end",
    "pick_file",
    "file_url",
    "open_url",
    "reveal_path",
    "open_hub",
    "hub_stays",
    "flyout_toggle",
    "flyout_hide",
    "open_recorder",
    "set_hit_regions",
    "companion_place",
    "companion_go",
    "companion_carry",
    "companion_do",
    "companion_nap",
    "companion_front",
    "rewards_state",
    "dock_resize",
    "focus_window",
    "set_edit_mode",
    "hotkeys_pause",
    "hotkeys_taken",
    "restore_list",
    "restore_all",
    "media_seek",
    "mic_set",
    "call_state",
    "call_mute",
    "quick_state",
    "radio_set",
    "brightness_set",
    "power_action",
    "taskbar_peek",
    "open_windows_settings",
    "notifications_state",
    "notifications_request",
    "notifications_clear",
    "files_search",
    "files_state",
    "files_rescan",
    "file_open",
    "board_list",
    "board_load",
    "board_save",
    "board_delete",
    "board_inbox",
    "board_image_add",
    "board_image_url",
    "board_image_save",
    "board_image_copy",
    "board_image_cutout",
    "board_image_enlarge",
    "board_export",
    "web_open",
    "dl_tools",
    "dl_install",
    "dl_probe",
    "dl_start",
    "dl_cancel",
    "dl_list",
    "dl_clear",
    "list_guests",
    "open_guest",
    "install_guest",
    "reload_guest",
    "remove_guest",
    "export_guest",
    "guest_preview",
    "guest_data",
    "save_guest_data",
    "guest_stopped",
    "update_state",
    "update_check",
    "update_install",
    "report_build",
    "report_save",
    "ui_error",
    "backup_state",
    "backup_create",
    "backup_open",
    "backup_import",
    "backup_close",
    "backup_cancel",
    "backup_undo",
    "backup_undo_delete",
    "discreet_state",
    "discreet_set",
    "discreet_preview",
    "screen_text",
    "screen_text_languages",
    "screen_text_last",
    "screen_text_copy",
    "screenshot",
    "shot_open",
    "shot_copy",
    "shot_save",
    "shot_unsaved",
    "snippet_clipboard",
    "snippet_paste",
    "snippets_export",
    "snippets_import",
    "calendar_list",
    "calendar_add",
    "calendar_update",
    "calendar_remove",
    "calendar_refresh",
    "calendar_events",
    "appointment_join",
    "games_state",
    "games_programs",
    "games_forget",
    "beside_state",
    "beside_show",
    "workspaces_list",
    "workspace_capture",
    "workspace_save",
    "workspace_confirm",
    "workspace_remove",
    "workspace_start",
    "workspace_undo",
    "workspace_state",
    "quit",
];

fn main() {
    println!("cargo:rerun-if-changed=windows/app.manifest");
    // The app starts the helper only when it has this checksum. Empty outside of Windows.
    println!("cargo:rustc-env=NOBLE_HOSTS_SHA256={}", build_helper());
    let windows = tauri_build::WindowsAttributes::new().app_manifest(include_str!("windows/app.manifest"));
    let commands = tauri_build::AppManifest::new().commands(COMMANDS);
    let attributes = tauri_build::Attributes::new().app_manifest(commands).windows_attributes(windows);
    if let Err(error) = tauri_build::try_build(attributes) {
        panic!("{error:#}");
    }
}

/// Where the installer takes the helper from, see `tauri.windows.conf.json`.
const HELPER: &str = "gen/helper/nobledesktop-hosts.exe";

/// Builds the helper of the site blocker, puts it where the installer takes it from, and returns its
/// SHA-256. A certificate for the setup would have to sign it here, before its checksum is made.
fn build_helper() -> String {
    for source in [
        "../crates/noble-hosts",
        "../crates/noble-core/src/hosts.rs",
        "../Cargo.toml",
        "../Cargo.lock",
    ] {
        println!("cargo:rerun-if-changed={source}");
    }
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return String::new();
    }
    let triple = env::var("TARGET").expect("cargo sets TARGET");
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    // Debug and release builds of the app share this folder, so both get the same file.
    let target = workspace.join("target/hosts-helper");
    let mut cargo = Command::new(env::var_os("CARGO").expect("cargo sets CARGO"));
    cargo
        .args(["build", "--release", "--locked", "-p", "noble-hosts", "--bin", "nobledesktop-hosts"])
        .args(["--target", &triple])
        .arg("--target-dir")
        .arg(&target)
        .current_dir(&workspace)
        // Cargo locks this folder. With the one of the app, both would wait for each other.
        .env("CARGO_BUILD_BUILD_DIR", &target)
        // The program must not need files that Windows does not have, and as few DLLs as possible.
        .env(
            "CARGO_ENCODED_RUSTFLAGS",
            "-Ctarget-feature=+crt-static\x1f--cfg=windows_slim_errors",
        )
        .env("CARGO_PROFILE_RELEASE_PANIC", "abort")
        .env("CARGO_PROFILE_RELEASE_OPT_LEVEL", "s");
    // Left over from the build around this one, for example from clippy.
    for name in [
        "RUSTC_WORKSPACE_WRAPPER",
        "RUSTC_WRAPPER",
        "RUSTFLAGS",
        "CARGO_TARGET_DIR",
        "CARGO_BUILD_TARGET_DIR",
    ] {
        cargo.env_remove(name);
    }
    let status = cargo.status().expect("cargo cannot be started");
    assert!(status.success(), "the helper of the site blocker cannot be built");

    let built = target.join(&triple).join("release/nobledesktop-hosts.exe");
    let program = fs::read(&built).unwrap_or_else(|error| panic!("{}: {error}", built.display()));
    // An unchanged file keeps its time, otherwise the next build would start all over.
    if fs::read(HELPER).ok().as_ref() != Some(&program) {
        fs::create_dir_all("gen/helper")
            .and_then(|()| fs::write(HELPER, &program))
            .expect("gen/helper cannot be written");
    }
    Sha256::digest(&program).iter().map(|byte| format!("{byte:02x}")).collect()
}
