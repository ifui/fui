//! 输入控件与字段两个区块的分发。
use super::support::*;
use super::*;

impl Catalog {
    pub(super) fn inputs(&mut self, ui: &mut Ui<'_>) {
        group(ui, "Inputs and controls");
        self.controls(ui);
        self.fields(ui);
    }
}
