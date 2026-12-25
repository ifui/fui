//! Every built-in icon in a searchable grid; clicking one copies its name.

#[path = "common/icons.rs"]
mod icons;

use fui::Options;

fn main() -> Result<(), fui::Error> {
    let options = Options::new("FUI Icons").size(880, 640).min_size(360, 320);
    fui::run(options, icons::Icons::new())
}
