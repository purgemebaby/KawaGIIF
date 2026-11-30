/* App entry point. Registers plugins, states and commands, creates the windows at startup and decides what closing and quitting do. */
mod audio;
mod commands;
mod config;
mod discord;
mod error;
mod library;
mod media_compress;
mod media_probe;
mod media_thumbs;
mod meme_path;
mod memeboard;
#[cfg(windows)]
mod native;
mod system_stats;
mod template;
mod tray;
mod updater;
mod window_manager;

use tauri::{AppHandle, Emitter, EventTarget, Manager, RunEvent, WebviewWindow, WindowEvent};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

use library::LibraryState;
use system_stats::SysState;
use template::EditorState;
use updater::UpdateState;

/* Personal Note for me:
- tauri::RunEvent: app-wide events of the event loop (e.g. about to exit). WindowEvent is per window (e.g. X clicked).
- tauri_plugin_global_shortcut: shortcuts that work even when the app has no focus.
    - Shortcut / Modifiers / Code: a key combination, its Ctrl/Alt/Shift part and its key.
    - GlobalShortcutExt: trait that adds `.global_shortcut()` to register them.
*/



/** The X button hides to the tray. With unsaved editor changes it emits `close-requested` instead so React can ask. */
fn handle_control_close(control: &WebviewWindow) {
    let pending_edit: bool = control.state::<EditorState>().lock().has_unsaved_edits();
    if pending_edit {
        let _ = control.emit_to(EventTarget::webview_window(window_manager::CONTROL_LABEL), "close-requested", ());
    } else {
        window_manager::hide_control(control.app_handle());
    }
}

/** Every real exit ends here. Unsaved edits are discarded since no dialog can be shown while shutting down. */
fn handle_exit(app: &AppHandle) {
    app.state::<EditorState>().lock().discard_changes();
    memeboard::flush_counts(app);
    window_manager::stop_watching_foreground_changes();
    window_manager::hide_all_overlay_slots(app);
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // global on purpose: a click-through overlay never gets keyboard focus, so a local Escape can't reach it.
    // AltGr counts as Ctrl+Alt on Windows, so AltGr+Esc fires it too
    let release_shortcut: Shortcut = Shortcut::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::Escape);

    tauri::Builder::default()
        // first plugin on purpose: a second launch (autostart already running) only brings the window back
        .plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            // a Stream Deck button fires a meme through a second launch: no window for that
            if !memeboard::fire_from_args(app, &args) { window_manager::show_control(app); }
        }))
        .manage(EditorState::default())
        .manage(LibraryState::default())
        .manage(SysState::default())
        .manage(UpdateState::default())
        .manage(audio::AudioState::start())
        .manage(memeboard::MemeboardState::default())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_autostart::init(tauri_plugin_autostart::MacosLauncher::LaunchAgent, None))
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                // the meme hotkeys go through the keyboard hook (memeboard::start_hotkeys); only the app's own is here
                .with_handler(move |app, shortcut, event| {
                    if *shortcut == release_shortcut && event.state == ShortcutState::Pressed {
                        template::toggle_click_through_release(app);
                    }
                })
                .build(),
        )
        .invoke_handler(tauri::generate_handler![
            commands::hide_control_window,
            audio::list_audio_outputs,
            audio::set_audio_output,
            audio::set_meme_volume,
            memeboard::list_memes,
            memeboard::new_meme,
            memeboard::check_hotkey,
            memeboard::pause_meme_hotkeys,
            memeboard::save_meme,
            memeboard::delete_meme,
            memeboard::set_stop_hotkey,
            memeboard::fire_meme,
            memeboard::stop_all_memes,
            memeboard::set_meme_max_concurrent,
            memeboard::meme_stage_idle,
            memeboard::save_preset,
            memeboard::delete_preset,
            meme_path::simplify_meme_path,
            discord::discord_status,
            discord::discord_login,
            discord::discord_logout,
            discord::discord_set_sharing,
            discord::discord_set_permission,
            discord::discord_answer_request,
            discord::discord_request_join,
            discord::discord_fire_remote,
            discord::discord_leave,
            window_manager::list_monitors,
            commands::set_overlay_rect,
            commands::get_config,
            commands::set_launch_on_startup,
            commands::set_start_minimized_to_tray,
            commands::set_confirm_media_delete,
            commands::set_nav_animations,
            commands::set_show_mascot,
            commands::set_language,
            commands::set_overlay_pool_size,
            commands::open_data_folder,
            commands::set_loading_indicator,
            commands::reset_loading_indicator,
            commands::get_loading_indicator,
            commands::list_system_fonts,
            commands::set_ui_font,
            commands::set_font_scale,
            commands::set_ui_zoom,
            library::import_media,
            library::find_reimports,
            library::rename_media,
            library::list_media,
            library::update_media_tags,
            library::update_tags_many,
            library::list_all_tags,
            library::rename_tag,
            library::delete_tag,
            library::delete_media,
            library::get_media_path,
            media_thumbs::get_media_dirs,
            media_thumbs::save_video_thumb,
            library::get_file_sizes,
            system_stats::get_system_stats,
            #[cfg(debug_assertions)]
            system_stats::debug_memory_breakdown,
            template::load_template,
            template::show_boot_overlays,
            template::get_working_template,
            template::has_unsaved_changes,
            template::list_placed_items,
            template::save_template,
            template::discard_template_changes,
            template::set_edit_mode,
            template::select_overlay,
            template::get_placed_media,
            template::get_slot_info,
            template::get_editor_status,
            template::set_item_opacity,
            template::set_item_chroma_key,
            template::set_item_sticker,
            template::set_item_playback_rate,
            template::set_item_rotation,
            template::rotate_overlay,
            template::set_overlay_shape,
            template::reset_placed_media,
            template::spawn_placed_media,
            template::count_placed_media,
            template::remove_placed_media,
            template::nudge_overlay,
            template::fit_overlay_to_media,
            template::kill_all_overlays,
            template::overlay_idle,
            updater::get_available_update,
            updater::install_update,
        ])
        .setup(move |app| {
            #[cfg(debug_assertions)]
            system_stats::log_environment();

            let handle: &AppHandle = app.handle();
            let control: WebviewWindow = window_manager::create_control_window(handle)?;
            window_manager::create_overlay_pool(handle)?;
            window_manager::create_meme_stage(handle)?;

            let control_for_close: WebviewWindow = control.clone();
            let app_for_events: AppHandle = handle.clone();
            control.on_window_event(move |event| match event {
                WindowEvent::CloseRequested { api, .. } => {
                    api.prevent_close();
                    handle_control_close(&control_for_close);
                }
                // dragged onto another monitor (a TV, say): it may now be bigger than that screen
                WindowEvent::Moved(_) => window_manager::fit_control_to_monitor(&control_for_close),
                // minimize/restore (a resize) and focus changes decide whether editing is live
                WindowEvent::Resized(_) | WindowEvent::Focused(_) => template::refresh_edit_activity_soon(&app_for_events),
                _ => {}
            });

            #[cfg(debug_assertions)]
            control.open_devtools();

            template::load_saved_template_on_boot(&handle.state::<EditorState>());
            library::thumbnail_library_on_boot(&handle.state::<LibraryState>());
            app.global_shortcut().register(release_shortcut)?;
            memeboard::start_hotkeys(handle);
            memeboard::sync_hotkeys(handle);
            memeboard::fire_from_args(handle, &std::env::args().collect::<Vec<_>>());
            // after the memeboard: friends' fires go through it. Without the SDK DLL this only reports "unavailable"
            app.manage(discord::start(handle));
            tray::setup(handle)?;
            window_manager::spawn_topmost_keeper(handle);
            window_manager::watch_foreground_changes(handle);
            updater::check_in_background(handle);

            // no visible loading screen in the tray, so the overlays come up right away
            if config::load().start_minimized_to_tray {
                window_manager::hide_control(handle);
                template::show_saved_overlays(handle);
            } else {
                let _ = control.show();
                template::spawn_boot_fallback(handle);
            }
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("Failed to build the Tauri application")
        .run(|app, event| {
            if let RunEvent::ExitRequested { .. } = event {
                handle_exit(app);
            }
        });
}
