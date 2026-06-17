//! System-tray icon and menu. Kept thin: it builds the tray, drains the global
//! event channels, and reports user intent back as [`TrayCommand`] values.

use tray_icon::menu::{Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

use crate::AppResult;

/// What the user asked for via the tray.
#[derive(Clone, Copy, Debug)]
pub(crate) enum TrayCommand {
    /// Left-click: show/hide the window.
    ToggleWindow,
    /// Menu: bring the window to the front.
    OpenWindow,
    /// Menu: toggle indefinite pause.
    TogglePause,
    /// Menu: grant a temporary "allow louder" window.
    AllowLouder,
    /// Menu: quit the app.
    Quit,
}

pub(crate) struct Tray {
    // Field order matters: the TrayIcon is dropped first so the icon is removed
    // before the menu items.
    _icon: TrayIcon,
    pause_item: MenuItem,
    open_id: MenuId,
    pause_id: MenuId,
    allow_id: MenuId,
    quit_id: MenuId,
}

impl Tray {
    pub(crate) fn new(icon: Icon, tooltip: &str) -> AppResult<Self> {
        let open = MenuItem::new("Open settings", true, None);
        let pause = MenuItem::new("Pause guarding", true, None);
        let allow = MenuItem::new("Allow louder for a while", true, None);
        let quit = MenuItem::new("Quit", true, None);

        let menu = Menu::new();
        menu.append(&open)?;
        menu.append(&PredefinedMenuItem::separator())?;
        menu.append(&pause)?;
        menu.append(&allow)?;
        menu.append(&PredefinedMenuItem::separator())?;
        menu.append(&quit)?;

        let tray = TrayIconBuilder::new()
            .with_tooltip(tooltip)
            .with_menu(Box::new(menu))
            .with_icon(icon)
            .build()?;

        Ok(Self {
            open_id: open.id().clone(),
            pause_id: pause.id().clone(),
            allow_id: allow.id().clone(),
            quit_id: quit.id().clone(),
            pause_item: pause,
            _icon: tray,
        })
    }

    /// Drains pending tray and menu events into commands.
    pub(crate) fn poll(&self) -> Vec<TrayCommand> {
        let mut commands = Vec::new();

        while let Ok(event) = TrayIconEvent::receiver().try_recv() {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                commands.push(TrayCommand::ToggleWindow);
            }
        }

        while let Ok(event) = MenuEvent::receiver().try_recv() {
            let id = event.id();
            if *id == self.open_id {
                commands.push(TrayCommand::OpenWindow);
            } else if *id == self.pause_id {
                commands.push(TrayCommand::TogglePause);
            } else if *id == self.allow_id {
                commands.push(TrayCommand::AllowLouder);
            } else if *id == self.quit_id {
                commands.push(TrayCommand::Quit);
            }
        }

        commands
    }

    /// Updates the pause menu entry to reflect whether guarding is paused.
    pub(crate) fn set_paused(&self, paused: bool) {
        self.pause_item.set_text(if paused {
            "Resume guarding"
        } else {
            "Pause guarding"
        });
    }
}
