//! Значок в системном трее и его контекстное меню.

use tray_icon::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

pub const MENU_OPEN: &str = "open";
pub const MENU_AUTOSTART: &str = "autostart";
pub const MENU_QUIT: &str = "quit";

pub struct Tray {
    pub icon: TrayIcon,
    /// Пункт «Автозагрузка» с галочкой — синхронизируется с настройками.
    pub autostart_item: CheckMenuItem,
}

pub fn build(autostart: bool) -> Result<Tray, String> {
    let open = MenuItem::with_id(MENU_OPEN, "Открыть RGHub", true, None);
    let sep1 = PredefinedMenuItem::separator();
    let autostart_item =
        CheckMenuItem::with_id(MENU_AUTOSTART, "Автозагрузка", true, autostart, None);
    let sep2 = PredefinedMenuItem::separator();
    let quit = MenuItem::with_id(MENU_QUIT, "Выход", true, None);
    let menu = Menu::with_items(&[&open, &sep1, &autostart_item, &sep2, &quit])
        .map_err(|e| format!("меню трея: {e}"))?;
    let icon = Icon::from_rgba(crate::win::app_icon_rgba(32), 32, 32)
        .map_err(|e| format!("иконка трея: {e}"))?;
    let tray = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_icon(icon)
        .with_tooltip("RGHub — настройки мыши Logitech")
        .with_menu_on_left_click(false)
        .build()
        .map_err(|e| format!("значок в трее: {e}"))?;
    Ok(Tray {
        icon: tray,
        autostart_item,
    })
}

impl Tray {
    /// Убирает значок из трея (перед выходом, чтобы не оставался «призрак»).
    pub fn remove(&self) {
        let _ = self.icon.set_visible(false);
    }
}
