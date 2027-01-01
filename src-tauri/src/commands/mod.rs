//! Everything the UI can call. The contract is `ui/src/lib/ipc.ts`.
//!
//! All commands are `async`, so they run beside the main thread and a slow one
//! never freezes a window. A new command also has to be listed in `build.rs`.

pub mod board;
pub mod clipboard;
pub mod desktop;
pub mod downloads;
pub mod files;
pub mod island;
pub mod items;
pub mod looks;
pub mod maintenance;
pub mod pictures;
pub mod quick;
pub mod recorder;
pub mod settings;
pub mod shell;
pub mod system;

use tauri::ipc::Invoke;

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
        shell::quit,
    ]
}

/// Runs work that takes long or waits for Windows on a thread meant for it.
pub async fn blocking<T: Send + 'static>(work: impl FnOnce() -> crate::error::Result<T> + Send + 'static) -> crate::error::Result<T> {
    tauri::async_runtime::spawn_blocking(work)
        .await
        .map_err(|e| crate::error::AppError::msg(format!("the task was stopped: {e}")))?
}

pub fn data_url(mime: &str, bytes: &[u8]) -> String {
    use base64::Engine;
    format!("data:{mime};base64,{}", base64::engine::general_purpose::STANDARD.encode(bytes))
}
