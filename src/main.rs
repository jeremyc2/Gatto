#![deny(unsafe_op_in_unsafe_fn)]
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
mod add_from_clipboard;
mod annotation;
mod app;
mod application_menu;
mod compression;
mod custom_url;
#[cfg(not(windows))]
mod desktop;
#[cfg(windows)]
#[path = "desktop/windows.rs"]
mod desktop;
mod diagnostics;
mod github;
mod global_shortcut;
mod image_composer;
mod image_preview;
#[cfg(target_os = "macos")]
mod installer_cleanup;
mod log_viewer;
mod menu_bar;
mod model;
mod open_request;
#[cfg(all(test, target_os = "macos"))]
mod performance;
mod projects;
mod rooftops;
mod rooftops_score;
#[cfg(test)]
mod schema_tests;
mod settings;
mod theme;
mod updater;
mod vector_path;
mod video;
mod window_limits;

use std::{cell::RefCell, rc::Rc};

use window_limits::set_dock_visible;

use gpui_kit::{
    AnyWindowHandle, App, AppContext as _, Entity, Focusable as _, WindowBounds, WindowOptions, px,
    size,
};

use crate::{
    app::UploaderApp,
    custom_url::CustomUrlAction,
    diagnostics::Diagnostics,
    global_shortcut::GlobalShortcutController,
    menu_bar::{MenuAction, MenuBarController},
};

fn main() {
    #[cfg(not(windows))]
    let login_launch = std::env::args_os()
        .skip(1)
        .any(|argument| argument == settings::LOGIN_ARGUMENT);
    #[cfg(windows)]
    let arguments: Vec<_> = std::env::args_os().skip(1).collect();
    #[cfg(windows)]
    let login_launch = arguments == [settings::LOGIN_ARGUMENT];
    #[cfg(windows)]
    let (windows_sender, windows_events) = async_channel::bounded(64);
    #[cfg(windows)]
    let _desktop = match desktop::Desktop::start(&arguments, windows_sender) {
        Ok(Some(desktop)) => desktop,
        Ok(None) => return,
        Err(error) => {
            desktop::launch_error(&error);
            return;
        }
    };
    let application = gpui_kit::application()
        .with_assets(gpui_kit::assets::AllAssets)
        .with_quit_mode(gpui_kit::QuitMode::Default);
    let main_window = Rc::new(RefCell::new(None::<MainWindow>));
    let reopen_main = main_window.clone();
    application.on_reopen(move |cx| {
        let controller = reopen_main.borrow().clone();
        if let Some(controller) = controller {
            controller.reopen(cx);
        }
    });
    let (open_sender, open_events) = async_channel::unbounded();
    application.on_open_urls(move |urls| {
        let _ = open_sender.try_send(urls);
    });

    application.run(move |cx| {
        cx.set_app_identity("com.jeremy-chandler.gatto", "Gatto");
        gpui_kit::init(cx);
        theme::force_dark_appearance();
        theme::apply_dark_theme(cx);
        app::init_keybindings(cx);
        image_preview::init_keybindings(cx);
        application_menu::init(cx);
        set_dock_visible(!login_launch);
        let diagnostics = Diagnostics::new();
        #[cfg(not(windows))]
        if let Err(error) = desktop::install_file_service() {
            diagnostics.error(format!("Could not install the Finder service: {error:#}"));
        }
        diagnostics.info(if login_launch {
            "Started in the background at login."
        } else {
            "Application started."
        });
        #[cfg(not(windows))]
        if let Err(error) = settings::AppSettings::refresh_start_at_login() {
            diagnostics.error(format!("Could not refresh Start at login: {error:#}"));
        }
        let startup_settings = settings::AppSettings::load().unwrap_or_else(|error| {
            diagnostics.error(format!("Could not load startup preferences: {error:#}"));
            settings::AppSettings::default()
        });
        theme::set_ui_font_size(startup_settings.ui_font_size, cx);
        let mut recent = startup_settings.project_directory().and_then(|directory| crate::projects::project_folders(&directory)).unwrap_or_default().into_iter().filter_map(|path| crate::projects::summary(&path).ok().map(|summary| (path, summary))).collect::<Vec<_>>();
        recent.sort_by_key(|(_, summary)| std::cmp::Reverse(summary.metadata.updated_at));
        application_menu::set_recent_projects(recent.into_iter().map(|(path, summary)| (summary.title, path)), cx);
        let menu_bar_controller = MenuBarController::default();
        let shortcut_menu = menu_bar_controller.clone();
        let shortcut_diagnostics = diagnostics.clone();
        let global_shortcut_controller = GlobalShortcutController::new(move |shortcut| {
            if let Err(error) = shortcut_menu.set_add_from_clipboard_shortcut(shortcut) {
                shortcut_diagnostics.error(format!("Could not refresh menu shortcuts: {error:#}"));
            }
        });
        let shortcut_events = match global_shortcut_controller.install() {
            Ok(events) => Some(events),
            Err(error) => {
                diagnostics.error(format!("Global shortcut setup failed: {error}"));
                None
            }
        };

        if startup_settings.global_add_from_clipboard_shortcut_enabled
            && startup_settings.add_from_clipboard_available()
            && let Err(error) = global_shortcut_controller
                .set_shortcut(startup_settings.global_add_from_clipboard_shortcut.as_deref())
        {
            diagnostics.error(format!(
                "Could not restore the global Add from Clipboard shortcut: {error:#}"
            ));
        }

        let controller = MainWindow::new(
            diagnostics.clone(),
            menu_bar_controller.clone(),
            global_shortcut_controller.clone(),
        );
        let update_main = controller.clone();
        cx.on_action(move |_: &application_menu::InstallUpdate, cx| {
            let main = update_main.clone();
            let generation = updater::Updater::shared(cx).read(cx).generation();
            cx.defer(move |cx| {
                if updater::Updater::shared(cx).read(cx).generation() == generation {
                    perform_action(MenuAction::Update, &main, cx);
                }
            });
        });
        #[cfg(not(windows))]
        let check_main = controller.clone();
        #[cfg(not(windows))]
        cx.on_action(move |_: &application_menu::CheckForUpdates, cx| {
            let main = check_main.clone();
            cx.defer(move |cx| {
                if !updater::Updater::shared(cx).read(cx).check_for_updates() {
                    main.show_with(cx, |_, window, cx| {
                        drop(window.prompt(
                            gpui_kit::PromptLevel::Info,
                            "Update checking is unavailable",
                            Some("Use a packaged release of Gatto with its bundled updater. If this is a packaged release, see Application logs for details."),
                            &["OK"],
                            cx,
                        ));
                    });
                }
            });
        });
        #[cfg(windows)]
        {
            let clipboard_main = controller.clone();
            cx.on_action(move |_: &application_menu::AddFromClipboard, cx| {
                let main = clipboard_main.clone();
                cx.defer(move |cx| perform_action(MenuAction::AddFromClipboard, &main, cx));
            });
        }
        #[cfg(windows)]
        {
            let about_main = controller.clone();
            cx.on_action(move |_: &application_menu::OpenAbout, cx| {
                let main = about_main.clone();
                cx.defer(move |cx| {
                    main.show_with(cx, |_, window, cx| {
                        application_menu::show_about_windows(window, cx);
                    });
                });
            });
        }
        let preferences_main = controller.clone();
        cx.on_action(move |_: &application_menu::OpenPreferences, cx| {
            // Keyboard dispatch can still borrow the focused window.
            let main = preferences_main.clone();
            cx.defer(move |cx| perform_action(MenuAction::Settings, &main, cx));
        });
        let recent_main = controller.clone();
        cx.on_action(move |action: &application_menu::OpenRecentProject, cx| {
            let main = recent_main.clone();
            let path = action.path.clone();
            cx.defer(move |cx| {
                main.show_with(cx, move |this, window, cx| {
                    this.request_workspace(Some(path), window, cx);
                });
            });
        });
        // Component toasts remain in-app. This handler serves Gatto's windowless
        // clipboard notifications without activating or creating a window.
        let notification_main = controller.clone();
        cx.on_system_notification_response(move |response, cx| {
            if let Some(item) = add_from_clipboard::SavedClipboardItem::from_notification(&response) {
                let service = notification_main.0.borrow().add_from_clipboard.clone();
                let saved = notification_main.0.borrow().current.as_ref()
                    .and_then(|(_, view)| view.read(cx).add_from_clipboard_upload_barrier(&item));
                service.upload_saved(item, cx, saved, notification_main.clipboard_store());
            }
        });
        #[cfg(not(windows))]
        controller.start(login_launch, cx);
        #[cfg(windows)]
        {
            let activation_main = controller.clone();
            cx.spawn(async move |cx| {
                while let Ok(requests) = windows_events.recv().await {
                    cx.update(|cx| {
                        for request in requests {
                            handle_open_request(request, &activation_main, cx);
                        }
                    });
                }
            }).detach();
            if arguments.is_empty() {
                controller.start(false, cx);
            }
        }
        let composition_main = controller.clone();
        cx.on_action(move |_: &application_menu::CreateComposition, cx| {
            let main = composition_main.clone();
            cx.defer(move |cx| main.show_composer(None, cx));
        });
        *main_window.borrow_mut() = Some(controller.clone());
        let open_main = controller.clone();
        cx.spawn(async move |cx| {
            while let Ok(urls) = open_events.recv().await {
                cx.update(|cx| {
                    for request in open_request::OpenRequest::from_urls(urls) {
                        handle_open_request(request, &open_main, cx);
                    }
                });
            }
        })
        .detach();

        if let Some(shortcut_events) = shortcut_events {
            let shortcut_main = controller.clone();
            let shortcut_controller = global_shortcut_controller.clone();
            cx.spawn(async move |cx| {
                while let Ok(id) = shortcut_events.recv().await {
                    if shortcut_controller.is_registered_event(id) {
                        cx.update(|cx| perform_action(MenuAction::AddFromClipboard, &shortcut_main, cx));
                    }
                }
            })
            .detach();
        }

        let add_from_clipboard_enabled = startup_settings.add_from_clipboard_available();
        let (menu_bar, menu_events) = match menu_bar::MenuBar::install(
            add_from_clipboard_enabled,
            global_shortcut_controller.registered_shortcut().as_deref(),
        ) {
            Ok(menu_bar) => menu_bar,
            Err(error) => {
                diagnostics.error(format!("Desktop menu setup failed: {error}"));
                if !login_launch || cfg!(windows) {
                    controller.show_with(cx, move |this, window, cx| {
                        this.report_menu_bar_error(
                            format!("Desktop menu setup failed: {error}"),
                            window,
                            cx,
                        );
                    });
                }
                return;
            }
        };
        menu_bar_controller.attach(menu_bar);
        #[cfg(windows)]
        cx.set_quit_mode(gpui_kit::QuitMode::Explicit);
        updater::Updater::start(cx, diagnostics.clone(), menu_bar_controller.clone(), startup_settings.release_channel);
        #[cfg(target_os = "macos")]
        installer_cleanup::start(diagnostics.clone());

        cx.spawn(async move |cx| {
            // Keep the native status item alive for the entire application lifetime.
            while let Ok(event) = menu_events.recv().await {
                let Some(action) = menu_bar_controller.action_for(&event) else {
                    continue;
                };
                cx.update(|cx| perform_action(action, &controller, cx));
            }
        })
        .detach();
    });
}

fn handle_open_request(request: open_request::OpenRequest, main: &MainWindow, cx: &mut App) {
    use open_request::OpenRequest;
    match request {
        OpenRequest::Action(action) => perform_action(action.into(), main, cx),
        #[cfg(windows)]
        OpenRequest::Reopen => main.reopen(cx),
        request => {
            main.show_with(cx, move |this, window, cx| match request {
                OpenRequest::Files(paths) => this.stage_opened_files(paths, window, cx),
                OpenRequest::Invalid(error) => this.report_open_error(error, window, cx),
                OpenRequest::Action(_) => unreachable!(),
                #[cfg(windows)]
                OpenRequest::Reopen => unreachable!(),
            });
        }
    }
}

impl From<CustomUrlAction> for MenuAction {
    fn from(action: CustomUrlAction) -> Self {
        match action {
            CustomUrlAction::Open => Self::Open,
            CustomUrlAction::AddFromClipboard => Self::AddFromClipboard,
            CustomUrlAction::AppPreferences => Self::Settings,
            CustomUrlAction::SideBySideComparison => Self::CreateComposition,
        }
    }
}

#[derive(Clone)]
struct MainWindow(Rc<RefCell<MainWindowState>>);

type MainView = (AnyWindowHandle, Entity<UploaderApp>);
type MainAction = Box<dyn FnOnce(Option<MainView>, &mut App)>;

struct MainWindowState {
    pending_actions: Vec<MainAction>,
    opening_composer: bool,
    current: Option<MainView>,
    composer: Option<(AnyWindowHandle, Entity<image_composer::ImageComposer>)>,
    diagnostics: Diagnostics,
    menu_bar: MenuBarController,
    shortcut: GlobalShortcutController,
    add_from_clipboard: add_from_clipboard::AddFromClipboard,
}

impl MainWindow {
    fn new(
        diagnostics: Diagnostics,
        menu_bar: MenuBarController,
        shortcut: GlobalShortcutController,
    ) -> Self {
        Self(Rc::new(RefCell::new(MainWindowState {
            pending_actions: Vec::new(),
            opening_composer: false,
            current: None,
            composer: None,
            add_from_clipboard: add_from_clipboard::AddFromClipboard::new(
                diagnostics.clone(),
                menu_bar.add_from_clipboard_busy_flag(),
            ),
            diagnostics,
            menu_bar,
            shortcut,
        })))
    }

    fn clipboard_store(&self) -> add_from_clipboard::Store {
        let controller = self.clone();
        Rc::new(move |upload, cx| {
            let controller = controller.clone();
            cx.spawn(async move |cx| {
                // A window opened during Add from Clipboard defers its initial load.
                // Existing workspace transitions finish before we choose its writer.
                loop {
                    let waiting = cx.update(|cx| {
                        let state = controller.0.borrow();
                        !state.pending_actions.is_empty()
                            || state.current.as_ref().is_some_and(|(_, view)| {
                                view.read(cx).add_from_clipboard_waiting_for_workspace()
                            })
                    });
                    if !waiting {
                        break;
                    }
                    cx.background_executor()
                        .timer(std::time::Duration::from_millis(10))
                        .await;
                }
                let task = cx.update(|cx| {
                    let current = controller.0.borrow().current.clone();
                    if let Some((handle, view)) = current {
                        handle.update(cx, |_, window, cx| {
                            view.update(cx, |view, cx| {
                                view.store_add_from_clipboard(upload, window, cx)
                            })
                        })
                    } else {
                        Ok(cx.background_spawn(async move { upload.persist() }))
                    }
                })?;
                task.await
            })
        })
    }

    fn clipboard_save_barrier(
        &self,
        cx: &App,
    ) -> Option<async_channel::Receiver<Result<(), String>>> {
        self.0
            .borrow()
            .current
            .as_ref()
            .and_then(|(_, view)| view.read(cx).add_from_clipboard_save_barrier())
    }

    fn start(&self, login_launch: bool, cx: &mut App) {
        if !login_launch {
            self.show(cx);
        }
    }

    fn is_presented(&self, cx: &mut App) -> bool {
        let state = self.0.borrow();
        if !state.pending_actions.is_empty() {
            return true;
        }
        let current = state.current.clone();
        drop(state);
        current.is_some_and(|(handle, _)| {
            handle
                .update(cx, |_, window, _| window_limits::is_presented(window))
                .unwrap_or(false)
        })
    }

    fn show_composer(&self, source: Option<crate::model::StagedAttachment>, cx: &mut App) {
        let current = self.0.borrow().current.clone();
        let has_owner = if let Some((_, view)) = current {
            view.read(cx).has_import_setup()
        } else {
            match settings::AppSettings::load() {
                Ok(settings) => settings.owner.is_some(),
                Err(error) => {
                    self.show_with(cx, move |view, window, cx| {
                        view.report_open_error(error.to_string(), window, cx)
                    });
                    return;
                }
            }
        };
        if !has_owner {
            self.show_with(cx, |view, window, cx| {
                view.require_import_setup(window, cx);
            });
            return;
        }
        set_dock_visible(true);
        cx.activate(true);
        if self.0.borrow().opening_composer {
            return;
        }
        let existing = self.0.borrow().composer.clone();
        if let Some((handle, view)) = existing
            && handle
                .update(cx, |_, window, cx| {
                    if let Some(source) = source.clone() {
                        view.update(cx, |view, cx| view.convert(source, cx));
                        window.resize(size(
                            px(image_composer::WINDOW_WIDTH),
                            px(image_composer::CONVERSION_WINDOW_HEIGHT),
                        ));
                    }
                    if !window_limits::is_presented(window) {
                        window.focus(&view.read(cx).focus_handle(cx), cx);
                    }
                    window.activate_window();
                })
                .is_ok()
        {
            return;
        }
        let controller = self.clone();
        let height = if source.is_some() {
            image_composer::CONVERSION_WINDOW_HEIGHT
        } else {
            image_composer::WINDOW_HEIGHT
        };
        let result = crate::theme::open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(gpui_kit::Bounds::centered(
                    None,
                    size(px(image_composer::WINDOW_WIDTH), px(height)),
                    cx,
                ))),
                window_min_size: Some(size(px(image_composer::WINDOW_WIDTH), px(height))),
                ..Default::default()
            },
            cx,
            move |window, cx| {
                window.set_window_title(&format!("{} — Gatto", image_composer::TITLE));
                let view = cx.new(|cx| {
                    let mut view = image_composer::ImageComposer::new(window, cx);
                    if let Some(source) = source {
                        view.convert(source, cx);
                    }
                    view
                });
                let close_view = view.downgrade();
                window.on_window_should_close(cx, move |window, cx| {
                    if close_view
                        .update(cx, |view, cx| view.should_close(window, cx))
                        .is_ok_and(|approved| !approved)
                    {
                        return false;
                    }
                    let closed = window_limits::close(window);
                    if closed {
                        controller.0.borrow_mut().composer = None;
                    }
                    closed
                });
                window.focus(&view.read(cx).focus_handle(cx), cx);
                view
            },
        );
        self.0.borrow_mut().opening_composer = true;
        let main = self.clone();
        cx.spawn(async move |cx| {
            let result = result.await;
            cx.update(|cx| {
                main.0.borrow_mut().opening_composer = false;
                match result {
                    Ok((handle, view)) => main.attach_composer(handle, view, cx),
                    Err(error) => main
                        .0
                        .borrow()
                        .diagnostics
                        .error(format!("Could not open the image composer: {error}")),
                }
            });
        })
        .detach();
    }

    fn attach_composer(
        &self,
        handle: AnyWindowHandle,
        view: Entity<image_composer::ImageComposer>,
        cx: &mut App,
    ) {
        let controller = self.clone();
        cx.subscribe(
            &view,
            move |view, event: &image_composer::ComparisonRequested, cx| {
                let main_was_open = controller.is_presented(cx);
                let images = event.0.clone();
                let replace_id = event.1;
                let view = view.clone();
                controller.when_presented(cx, move |main, cx| {
                    let apply = |(main_handle, main_view): MainView| {
                        main_handle.update(cx, |_, window, cx| {
                            main_view.update(cx, |main, cx| {
                                if let Some(id) = replace_id {
                                    main.replace_with_comparison(images, id, window, cx)
                                } else if main_was_open {
                                    main.begin_comparison(images, window, cx)
                                } else {
                                    main.stage_comparison_in_scratchpad(images, window, cx)
                                }
                            })
                        }).ok()
                    };
                    let result = main.and_then(apply).unwrap_or(Err(
                        "Could not open the main window. Remove an image and add it again to retry.",
                    ));
                    let _ = handle.update(cx, |_, window, cx| {
                        view.update(cx, |view, cx| view.requested(result, window, cx));
                        if result.is_err() {
                            window.activate_window();
                        }
                    });
                });
            },
        )
        .detach();
        self.0.borrow_mut().composer = Some((handle, view));
    }

    fn show(&self, cx: &mut App) {
        self.when_presented(cx, |_, _| {});
    }

    fn show_with(
        &self,
        cx: &mut App,
        action: impl FnOnce(
            &mut UploaderApp,
            &mut gpui_kit::Window,
            &mut gpui_kit::Context<UploaderApp>,
        ) + 'static,
    ) {
        self.when_presented(cx, move |main, cx| {
            let Some((handle, view)) = main else {
                return;
            };
            let _ = handle.update(cx, |_, window, cx| {
                view.update(cx, |app, cx| action(app, window, cx));
            });
        });
    }

    fn when_presented(
        &self,
        cx: &mut App,
        action: impl FnOnce(Option<MainView>, &mut App) + 'static,
    ) {
        set_dock_visible(true);
        cx.activate(true);
        let current = self.0.borrow().current.clone();
        if let Some((handle, view)) = current
            && cx.windows().contains(&handle)
        {
            let _ = handle.update(cx, |_, window, _| window.activate_window());
            action(Some((handle, view)), cx);
            return;
        }
        {
            let mut state = self.0.borrow_mut();
            // Launch events can arrive together before GPUI returns the first handle.
            state.pending_actions.push(Box::new(action));
            if state.pending_actions.len() > 1 {
                return;
            }
        }
        let (diagnostics, menu_bar, shortcut) = {
            let state = self.0.borrow();
            (
                state.diagnostics.clone(),
                state.menu_bar.clone(),
                state.shortcut.clone(),
            )
        };
        let controller = self.clone();
        let minimum_size = size(app::MINIMUM_WINDOW_WIDTH, px(600.));
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::centered(
                None,
                size(app::default_window_width(cx), minimum_size.height),
                cx,
            )),
            window_min_size: Some(minimum_size),
            ..app::uploader_window_options()
        };
        let result = crate::theme::open_window(options, cx, move |window, cx| {
            window_limits::set_maximum_content_size(window, 1100., 1040.);
            let view = cx.new(|cx| UploaderApp::new(window, diagnostics, menu_bar, shortcut, cx));
            let close_view = view.downgrade();
            window.on_window_should_close(cx, move |window, cx| {
                let can_close = close_view
                    .update(cx, |this, cx| this.prepare_to_close(window, cx))
                    .unwrap_or(true);
                if !can_close {
                    return false;
                }
                gpui_kit::component::WindowExt::close_dialog(window, cx);
                let should_close = window_limits::close(window);
                if should_close {
                    controller.0.borrow_mut().current = None;
                }
                should_close
            });
            window.focus(&view.read(cx).focus_handle(cx), cx);
            view
        });
        let main = self.clone();
        cx.spawn(async move |cx| {
            let result = result.await;
            cx.update(|cx| {
                let actions = std::mem::take(&mut main.0.borrow_mut().pending_actions);
                let current = match result {
                    Ok((handle, view)) => {
                        main.attach_main(handle, &view, cx);
                        Some((handle, view))
                    }
                    Err(error) => {
                        main.0
                            .borrow()
                            .diagnostics
                            .error(format!("Could not open the Gatto window: {error}"));
                        None
                    }
                };
                for action in actions {
                    action(current.clone(), cx);
                }
            });
        })
        .detach();
    }

    fn attach_main(&self, handle: AnyWindowHandle, view: &Entity<UploaderApp>, cx: &mut App) {
        let composer_controller = self.clone();
        cx.subscribe(
            view,
            move |_, event: &app::ConvertAttachmentRequested, cx| {
                composer_controller.show_composer(Some(event.0.clone()), cx);
            },
        )
        .detach();
        let reset_controller = self.clone();
        cx.subscribe(view, move |_, _: &app::AppReset, cx| {
            let reset_controller = reset_controller.clone();
            cx.defer(move |cx| {
                let composer = reset_controller.0.borrow().composer.clone();
                if let Some((handle, view)) = composer {
                    let _ = handle.update(cx, |_, window, cx| {
                        view.update(cx, |composer, cx| composer.reset(cx));
                        window_limits::request_close(window, cx);
                    });
                }
            });
        })
        .detach();
        self.0.borrow_mut().current = Some((handle, view.clone()));
    }

    fn reopen(&self, cx: &mut App) {
        let presented: Vec<_> = cx
            .windows()
            .into_iter()
            .filter(|handle| {
                handle
                    .update(cx, |_, window, _| window_limits::is_presented(window))
                    .unwrap_or(false)
            })
            .collect();
        if !presented.is_empty() {
            set_dock_visible(true);
            cx.activate(true);
            let target = cx
                .active_window()
                .filter(|handle| presented.contains(handle))
                .unwrap_or(presented[0]);
            let _ = target.update(cx, |_, window, _| window.activate_window());
            return;
        }
        self.show_with(cx, move |this, window, cx| this.show_main_page(window, cx));
    }
}

fn perform_action(action: MenuAction, main: &MainWindow, cx: &mut App) {
    match action {
        MenuAction::Open => {
            main.show(cx);
        }
        MenuAction::AddFromClipboard => {
            let service = main.0.borrow().add_from_clipboard.clone();
            service.start(cx, main.clipboard_save_barrier(cx), main.clipboard_store());
        }
        MenuAction::Settings => {
            main.show_with(cx, move |this, window, cx| {
                this.open_preferences(window, cx)
            });
        }
        MenuAction::CreateComposition => main.show_composer(None, cx),
        MenuAction::Update => {
            let add_from_clipboard_busy = main.0.borrow().add_from_clipboard.is_busy();
            main.show_with(cx, move |this, window, cx| {
                this.install_update(add_from_clipboard_busy, window, cx)
            });
        }
        #[cfg(windows)]
        MenuAction::CheckForUpdates => cx.dispatch_action(&application_menu::CheckForUpdates),
        #[cfg(windows)]
        MenuAction::About => cx.dispatch_action(&application_menu::OpenAbout),
        MenuAction::Quit => application_menu::request_quit(cx),
    }
}

#[cfg(test)]
mod startup_tests {
    use super::*;

    #[test]
    fn custom_urls_dispatch_matching_menu_actions() {
        for (url, expected) in [
            ("gatto://open", MenuAction::Open),
            ("gatto://add-from-clipboard", MenuAction::AddFromClipboard),
            ("gatto://app-preferences", MenuAction::Settings),
            (
                "gatto://side-by-side-comparison",
                MenuAction::CreateComposition,
            ),
        ] {
            assert_eq!(
                MenuAction::from(CustomUrlAction::parse(url).unwrap()),
                expected
            );
        }
    }

    #[gpui_kit::test]
    fn login_launch_does_not_create_a_main_window(cx: &mut gpui_kit::TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            let main = MainWindow::new(
                Diagnostics::new(),
                MenuBarController::default(),
                GlobalShortcutController::default(),
            );
            main.start(true, cx);
            assert!(
                cx.windows().is_empty(),
                "login must not create even a hidden window"
            );
            assert!(main.0.borrow().current.is_none());
        });
    }
}
