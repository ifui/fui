//! Widget catalog, one widget per row.

#[path = "common/catalog.rs"]
mod catalog;

use fui::{Locale, Options};

fn main() -> Result<(), fui::Error> {
    let options = Options::new("FUI Catalog")
        .size(900, 760)
        .min_size(480, 320)
        .locale(Locale::zh_cn());
    fui::run(options, catalog::Catalog::new())
}
