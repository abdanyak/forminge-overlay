#[cfg_attr(not(windows), allow(dead_code))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayAction {
    Show,
    UnlockPip,
    OpenLogs,
    Quit,
}

#[cfg(windows)]
pub struct DesktopTray {
    _tray: tray_icon::TrayIcon,
    show_id: tray_icon::menu::MenuId,
    unlock_pip_id: tray_icon::menu::MenuId,
    logs_id: tray_icon::menu::MenuId,
    quit_id: tray_icon::menu::MenuId,
}

#[cfg(windows)]
impl DesktopTray {
    pub fn new(icon_rgba: Vec<u8>, width: u32, height: u32) -> Option<Self> {
        use tray_icon::menu::{Menu, MenuItem};
        use tray_icon::{Icon, TrayIconBuilder};

        let icon = Icon::from_rgba(icon_rgba, width, height).ok()?;
        let show_item = MenuItem::new("Show Dashboard", true, None);
        let unlock_pip_item = MenuItem::new("Unlock PiP Log", true, None);
        let logs_item = MenuItem::new("Open Logs Folder", true, None);
        let quit_item = MenuItem::new("Quit Forminge Overlay", true, None);
        let show_id = show_item.id().clone();
        let unlock_pip_id = unlock_pip_item.id().clone();
        let logs_id = logs_item.id().clone();
        let quit_id = quit_item.id().clone();

        let menu = Menu::new();
        let _ = menu.append(&show_item);
        let _ = menu.append(&unlock_pip_item);
        let _ = menu.append(&logs_item);
        let _ = menu.append(&quit_item);

        let tray = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip("Forminge Overlay")
            .with_icon(icon)
            .build()
            .ok()?;

        Some(Self {
            _tray: tray,
            show_id,
            unlock_pip_id,
            logs_id,
            quit_id,
        })
    }

    pub fn poll(&self) -> Vec<TrayAction> {
        use tray_icon::menu::MenuEvent;
        use tray_icon::{MouseButton, MouseButtonState, TrayIconEvent};
        let mut actions = Vec::new();
        while let Ok(ev) = MenuEvent::receiver().try_recv() {
            if ev.id == self.show_id {
                actions.push(TrayAction::Show);
            } else if ev.id == self.unlock_pip_id {
                actions.push(TrayAction::UnlockPip);
            } else if ev.id == self.logs_id {
                actions.push(TrayAction::OpenLogs);
            } else if ev.id == self.quit_id {
                actions.push(TrayAction::Quit);
            }
        }
        while let Ok(ev) = TrayIconEvent::receiver().try_recv() {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = ev
            {
                actions.push(TrayAction::Show);
            }
        }
        actions
    }
}

#[cfg(not(windows))]
pub struct DesktopTray;

#[cfg(not(windows))]
impl DesktopTray {
    pub fn new(_icon_rgba: Vec<u8>, _width: u32, _height: u32) -> Option<Self> {
        None
    }

    pub fn poll(&self) -> Vec<TrayAction> {
        Vec::new()
    }
}
