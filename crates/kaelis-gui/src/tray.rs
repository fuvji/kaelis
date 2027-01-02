//! Native tray icon and event bridge. The receiver blocks while idle, so it
//! does not poll while the launcher is hidden.
//!
//! The menu stays three actions and one separator: Show / Minimize, Play, and
//! Quit. Anything longer turns a tray back into a second application window,
//! and every extra item is a string the shell has to lay out and an id the
//! event thread has to compare on every click.

use crate::GuiEvent;
use eframe::egui;
use tokio::sync::mpsc::UnboundedSender;
use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

struct TrayController {
    _icon: TrayIcon,
}

impl TrayController {
    fn install(context: egui::Context, events: UnboundedSender<GuiEvent>) -> Result<Self, String> {
        // Windows paints this menu itself, so ask the theme layer for dark
        // menus before the first one exists.
        crate::platform::enable_dark_menus();

        let menu = Menu::new();
        let show = MenuItem::new("Show / Minimize", true, None);
        let launch = MenuItem::new("Play last instance", true, None);
        let quit = MenuItem::new("Quit", true, None);
        let separator = PredefinedMenuItem::separator();
        menu.append_items(&[&show, &launch, &separator, &quit])
            .map_err(|error| error.to_string())?;

        let show_id = show.id().clone();
        let launch_id = launch.id().clone();
        let quit_id = quit.id().clone();
        let receiver = MenuEvent::receiver().clone();
        let click_events = events.clone();
        let click_context = context.clone();
        std::thread::Builder::new()
            .name("kaelis-tray-events".to_owned())
            .spawn(move || {
                while let Ok(event) = receiver.recv() {
                    let action = if event.id == show_id {
                        // Decide from the live window state before waking it:
                        // waking marks the window shown, and asking afterwards
                        // would always choose the wrong direction.
                        Some(if crate::platform::window_is_shown() {
                            TrayAction::Hide
                        } else {
                            TrayAction::Show
                        })
                    } else if event.id == launch_id {
                        Some(TrayAction::LaunchLast)
                    } else if event.id == quit_id {
                        Some(TrayAction::Quit)
                    } else {
                        None
                    };
                    if let Some(action) = action {
                        // A hidden window paints no frame, so it would never
                        // process a queued event. Restoring actions wake the
                        // native window first; minimising only needs the
                        // event loop to run one frame on the visible window.
                        if !matches!(action, TrayAction::Hide) {
                            crate::platform::wake(&context);
                        }
                        let _ = events.send(GuiEvent::Tray(action));
                        context.request_repaint();
                    }
                }
            })
            .map_err(|error| error.to_string())?;

        // A tray icon is also a button, and every other tray application makes
        // it toggle: show while hidden, hide while shown. Decide from the live
        // native window state before waking anything; waking marks the window
        // shown and would always pick the wrong direction.
        std::thread::Builder::new()
            .name("kaelis-tray-click".to_owned())
            .spawn(move || {
                let receiver = TrayIconEvent::receiver().clone();
                while let Ok(event) = receiver.recv() {
                    let clicked = matches!(
                        event,
                        TrayIconEvent::DoubleClick { .. }
                            | TrayIconEvent::Click {
                                button: MouseButton::Left,
                                button_state: MouseButtonState::Up,
                                ..
                            }
                    );
                    if clicked {
                        let action = if crate::platform::window_is_shown() {
                            TrayAction::Hide
                        } else {
                            TrayAction::Show
                        };
                        if !matches!(action, TrayAction::Hide) {
                            crate::platform::wake(&click_context);
                        }
                        let _ = click_events.send(GuiEvent::Tray(action));
                        click_context.request_repaint();
                    }
                }
            })
            .map_err(|error| error.to_string())?;

        let icon = brand_icon().map_err(|error| error.to_string())?;
        let tray = TrayIconBuilder::new()
            .with_tooltip(format!(
                "Kaelis {} — click to show or hide",
                env!("CARGO_PKG_VERSION")
            ))
            .with_icon(icon)
            .with_menu(Box::new(menu))
            // Left click is the direct gesture; the menu stays on right click.
            // Without this, Windows turns a left click into the menu and the
            // icon never emits a Click event at all.
            .with_menu_on_left_click(false)
            .build()
            .map_err(|error| error.to_string())?;
        Ok(Self { _icon: tray })
    }
}

/// Owns the tray icon wherever the platform wants it built.
///
/// Windows builds the icon and its menu on a dedicated thread that pumps its
/// own messages, so the first frame does not wait for the shell round trip.
/// The other targets build it on the calling thread: GTK and the macOS status
/// bar expect the UI thread.
pub(crate) struct TrayHost {
    #[cfg(windows)]
    available: std::sync::Arc<std::sync::atomic::AtomicBool>,
    #[cfg(windows)]
    stop: Option<(
        std::thread::JoinHandle<()>,
        std::sync::Arc<std::sync::atomic::AtomicU32>,
    )>,
    #[cfg(not(windows))]
    controller: Option<TrayController>,
}

impl TrayHost {
    pub(crate) fn start(context: egui::Context, events: UnboundedSender<GuiEvent>) -> Self {
        crate::platform::enable_dark_menus();
        #[cfg(windows)]
        {
            use std::sync::Arc;
            use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
            use windows_sys::Win32::System::Threading::GetCurrentThreadId;
            use windows_sys::Win32::UI::WindowsAndMessaging::{
                DispatchMessageW, GetMessageW, MSG, TranslateMessage,
            };

            let available = Arc::new(AtomicBool::new(false));
            let ready = Arc::clone(&available);
            let failure = events.clone();
            let spawn_failure = events.clone();
            let thread_id = Arc::new(AtomicU32::new(0));
            let id_slot = Arc::clone(&thread_id);
            let spawned = std::thread::Builder::new()
                .name("kaelis-tray-host".to_owned())
                .spawn(move || {
                    // SAFETY: no arguments; returns the id of this live thread.
                    id_slot.store(unsafe { GetCurrentThreadId() }, Ordering::Relaxed);
                    match TrayController::install(context, events) {
                        Ok(controller) => {
                            ready.store(true, Ordering::Relaxed);
                            // This thread owns the tray window, so it pumps the
                            // shell's messages: clicks, hover timers and the
                            // menu's modal loop all arrive here.
                            let mut message: MSG = unsafe { std::mem::zeroed() };
                            while unsafe { GetMessageW(&mut message, std::ptr::null_mut(), 0, 0) }
                                > 0
                            {
                                unsafe {
                                    TranslateMessage(&message);
                                    DispatchMessageW(&message);
                                }
                            }
                            drop(controller);
                        }
                        Err(_) => {
                            let _ = failure.send(GuiEvent::TrayUnavailable);
                        }
                    }
                });
            let stop = match spawned {
                Ok(join) => Some((join, thread_id)),
                Err(_) => {
                    let _ = spawn_failure.send(GuiEvent::TrayUnavailable);
                    None
                }
            };
            Self { available, stop }
        }
        #[cfg(not(windows))]
        {
            Self {
                controller: TrayController::install(context, events).ok(),
            }
        }
    }

    pub(crate) fn is_available(&self) -> bool {
        #[cfg(windows)]
        {
            self.available.load(std::sync::atomic::Ordering::Relaxed)
        }
        #[cfg(not(windows))]
        {
            self.controller.is_some()
        }
    }

    /// Take the icon out of the notification area before the process ends.
    fn shutdown(&mut self) {
        #[cfg(windows)]
        if let Some((join, thread_id)) = self.stop.take() {
            use std::sync::atomic::Ordering;
            use windows_sys::Win32::UI::WindowsAndMessaging::{PostThreadMessageW, WM_QUIT};
            let mut id = thread_id.load(Ordering::Relaxed);
            // The thread stores its id as its first statement; a quit posted a
            // moment before the message loop starts still ends it.
            for _ in 0..200 {
                if id != 0 {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(1));
                id = thread_id.load(Ordering::Relaxed);
            }
            if id != 0 {
                // SAFETY: posts a quit message to the tray thread's own queue.
                unsafe {
                    PostThreadMessageW(id, WM_QUIT, 0, 0);
                }
            }
            let _ = join.join();
        }
        #[cfg(not(windows))]
        {
            self.controller = None;
        }
    }
}

impl Drop for TrayHost {
    fn drop(&mut self) {
        self.shutdown();
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum TrayAction {
    /// Restore the window from the menu or the icon.
    Show,
    /// Hide a visible window to the tray.
    Hide,
    LaunchLast,
    Quit,
}

/// Same geometry as the window icon, so the tray and taskbar never show two
/// different logos.
fn brand_icon() -> Result<Icon, tray_icon::BadIcon> {
    let data = crate::mark::primary_icon(32);
    Icon::from_rgba(data.rgba, data.width, data.height)
}
