//! System-tray icon and menu. Kept thin: it builds the tray, drains the global
//! event channels, and reports user intent back as [`TrayCommand`] values.

use std::cell::Cell;

use tray_icon::menu::{Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

use crate::AppResult;
use crate::i18n::Language;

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
    open_item: MenuItem,
    pause_item: MenuItem,
    allow_item: MenuItem,
    quit_item: MenuItem,
    open_id: MenuId,
    pause_id: MenuId,
    allow_id: MenuId,
    quit_id: MenuId,
    /// Current language, so `set_paused` picks the right wording and
    /// `set_language` can relabel every item live.
    lang: Cell<Language>,
    paused: Cell<bool>,
}

impl Tray {
    pub(crate) fn new(icon: Icon, tooltip: &str, lang: Language) -> AppResult<Self> {
        let s = lang.strings();
        let open = MenuItem::new(s.tray_open, true, None);
        let pause = MenuItem::new(s.tray_pause, true, None);
        let allow = MenuItem::new(s.tray_allow, true, None);
        let quit = MenuItem::new(s.tray_quit, true, None);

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
            open_item: open,
            pause_item: pause,
            allow_item: allow,
            quit_item: quit,
            lang: Cell::new(lang),
            paused: Cell::new(false),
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
        self.paused.set(paused);
        let s = self.lang.get().strings();
        self.pause_item
            .set_text(if paused { s.tray_resume } else { s.tray_pause });
    }

    /// Relabels every menu entry for a new language.
    pub(crate) fn set_language(&self, lang: Language) {
        self.lang.set(lang);
        let s = lang.strings();
        self.open_item.set_text(s.tray_open);
        self.allow_item.set_text(s.tray_allow);
        self.quit_item.set_text(s.tray_quit);
        self.pause_item.set_text(if self.paused.get() {
            s.tray_resume
        } else {
            s.tray_pause
        });
    }
}
