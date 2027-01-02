//! Everything the UI can call. The contract is `ui/src/lib/ipc.ts`.
//!
//! All commands are `async`, so they run beside the main thread and a slow one
//! never freezes a window. A new command also has to be listed in `build.rs`.

pub mod backup;
pub mod board;
pub mod calendar;
pub mod clipboard;
pub mod desktop;
pub mod discreet;
pub mod downloads;
pub mod files;
pub mod games;
pub mod guests;
pub mod island;
pub mod items;
pub mod looks;
pub mod maintenance;
pub mod pictures;
pub mod quick;
pub mod recorder;
pub mod report;
pub mod screenshot;
pub mod screentext;
pub mod settings;
pub mod shell;
pub mod snippets;
pub mod system;
pub mod update;
pub mod workspaces;

use std::io::Read;
use std::path::Path;

use tauri::ipc::Invoke;
use tauri::WebviewWindow;

use crate::error::{AppError, Result};
use crate::windows::{is_shot, HUB};

pub fn handler() -> impl Fn(Invoke) -> bool + Send + Sync + 'static {
    tauri::generate_handler![
        settings::get_settings,
        settings::patch_settings,
        settings::reset_settings,
        settings::get_env,
        settings::hotkeys_pause,
        settings::hotkeys_taken,
        settings::restore_list,
        settings::restore_all,
        looks::list_looks,
        looks::apply_look,
        looks::undo_look,
        looks::save_look,
        looks::delete_look,
        looks::export_look,
        looks::import_look,
        items::items_list,
        items::items_save,
        items::items_delete,
        items::shelf_add,
        items::shelf_open,
        items::shelf_reveal,
        items::shelf_drag,
        clipboard::clip_list,
        clipboard::copy_secret,
        clipboard::clip_copy,
        clipboard::clip_paste,
        clipboard::clip_pin,
        clipboard::clip_delete,
        clipboard::clip_clear,
        clipboard::clip_image,
        desktop::windows_list,
        desktop::window_activate,
        desktop::window_minimize,
        desktop::window_close,
        desktop::apps_list,
        desktop::app_launch,
        desktop::app_icon,
        desktop::desktop_items,
        desktop::recycle_bin_open,
        desktop::set_hit_regions,
        desktop::companion_place,
        desktop::companion_go,
        desktop::companion_carry,
        desktop::companion_do,
        desktop::companion_nap,
        desktop::companion_front,
        desktop::rewards_state,
        desktop::dock_resize,
        desktop::focus_window,
        desktop::set_edit_mode,
        system::audio_state,
        system::audio_set_master,
        system::audio_set_session,
        system::media_state,
        system::media_control,
        system::stats_get,
        system::focus_state,
        system::focus_start,
        system::focus_toggle,
        system::focus_skip,
        system::focus_stop,
        system::guard_dismiss,
        system::blocker_state,
        system::blocker_apply,
        system::turbo_state,
        system::turbo_set,
        maintenance::cleanup_scan,
        maintenance::cleanup_run,
        maintenance::disk_scan,
        maintenance::disk_cancel,
        maintenance::disk_node,
        maintenance::apps_installed,
        maintenance::app_uninstall,
        recorder::rec_begin,
        recorder::rec_chunk,
        recorder::rec_end,
        recorder::open_recorder,
        shell::messages_open,
        shell::messages_unread,
        shell::pick_file,
        shell::file_url,
        shell::open_url,
        shell::reveal_path,
        shell::open_hub,
        shell::hub_stays,
        shell::flyout_toggle,
        shell::flyout_hide,
        island::media_seek,
        island::mic_set,
        island::call_state,
        island::call_mute,
        quick::quick_state,
        quick::radio_set,
        quick::brightness_set,
        quick::power_action,
        quick::taskbar_peek,
        quick::open_windows_settings,
        quick::notifications_state,
        quick::notifications_request,
        quick::notifications_clear,
        files::files_search,
        files::files_state,
        files::files_rescan,
        files::file_open,
        board::board_list,
        board::board_load,
        board::board_save,
        board::board_delete,
        board::board_inbox,
        board::board_image_add,
        board::board_image_url,
        board::board_image_save,
        board::board_image_copy,
        board::board_export,
        pictures::board_image_cutout,
        pictures::board_image_enlarge,
        pictures::web_open,
        downloads::dl_tools,
        downloads::dl_install,
        downloads::dl_probe,
        downloads::dl_start,
        downloads::dl_cancel,
        downloads::dl_list,
        downloads::dl_clear,
        games::games_state,
        games::games_programs,
        games::games_forget,
        games::beside_state,
        games::beside_show,
        workspaces::workspaces_list,
        workspaces::workspace_capture,
        workspaces::workspace_save,
        workspaces::workspace_confirm,
        workspaces::workspace_remove,
        workspaces::workspace_start,
        workspaces::workspace_undo,
        workspaces::workspace_state,
        calendar::calendar_list,
        calendar::calendar_add,
        calendar::calendar_update,
        calendar::calendar_remove,
        calendar::calendar_refresh,
        calendar::calendar_events,
        calendar::appointment_join,
        guests::list_guests,
        guests::open_guest,
        guests::install_guest,
        guests::reload_guest,
        guests::remove_guest,
        guests::export_guest,
        guests::guest_preview,
        guests::guest_data,
        guests::save_guest_data,
        guests::guest_stopped,
        discreet::discreet_state,
        discreet::discreet_set,
        discreet::discreet_preview,
        screentext::screen_text,
        screentext::screen_text_languages,
        screentext::screen_text_last,
        screentext::screen_text_copy,
        screenshot::screenshot,
        screenshot::shot_open,
        screenshot::shot_copy,
        screenshot::shot_save,
        screenshot::shot_unsaved,
        snippets::snippet_clipboard,
        snippets::snippet_paste,
        snippets::snippets_export,
        snippets::snippets_import,
        backup::backup_state,
        backup::backup_create,
        backup::backup_open,
        backup::backup_import,
        backup::backup_close,
        backup::backup_cancel,
        backup::backup_undo,
        backup::backup_undo_delete,
        update::update_state,
        update::update_check,
        update::update_install,
        report::report_build,
        report::report_save,
        report::ui_error,
        shell::quit,
    ]
}

/// Runs work that takes long or waits for Windows on a thread meant for it.
pub async fn blocking<T: Send + 'static>(work: impl FnOnce() -> Result<T> + Send + 'static) -> Result<T> {
    tauri::async_runtime::spawn_blocking(work)
        .await
        .map_err(|e| AppError::msg(format!("the task was stopped: {e}")))?
}

pub fn data_url(mime: &str, bytes: &[u8]) -> String {
    use base64::Engine;
    format!("data:{mime};base64,{}", base64::engine::general_purpose::STANDARD.encode(bytes))
}

/// Reads one byte more than allowed at most, so a huge file is refused without loading it.
pub fn read_limited(path: &Path, limit: usize) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    std::fs::File::open(path)?.take(limit as u64 + 1).read_to_end(&mut bytes)?;
    Ok(bytes)
}

/// Refuses a command in every window but the hub, the only place to change calendars, workspaces, widgets
/// from other people and backups.
pub fn only_hub(window: &WebviewWindow) -> Result<()> {
    only_in(window, &[HUB])
}

/// Refuses a command in every window but these.
pub fn only_in(window: &WebviewWindow, labels: &[&str]) -> Result<()> {
    only_if(labels.contains(&window.label()))
}

/// Refuses a command in every window but the ones to edit a screenshot. Each one only reaches its own picture.
pub fn only_shot(window: &WebviewWindow) -> Result<()> {
    only_if(is_shot(window.label()))
}

fn only_if(may: bool) -> Result<()> {
    if may {
        Ok(())
    } else {
        Err(AppError::msg("this only works in the main window"))
    }
}
