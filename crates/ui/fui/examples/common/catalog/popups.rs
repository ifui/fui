//! 浮层窗口与菜单两个区块的分发。
use super::support::*;
use super::*;

impl Catalog {
    pub(super) fn popups(&mut self, ui: &mut Ui<'_>) {
        group(ui, "Popups and menus");
        self.popup_windows(ui);
        self.menu_rows(ui);
    }
}
