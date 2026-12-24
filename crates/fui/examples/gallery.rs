//! Widget gallery in one window.

#[path = "common/gallery.rs"]
mod gallery;

use fui::{Locale, Options};

fn main() -> Result<(), fui::Error> {
    let options = Options::new("FUI Gallery")
        .size(1040, 720)
        .min_size(360, 320)
        .locale(Locale::zh_cn());
    fui::run(options, gallery::Gallery::new())
}
