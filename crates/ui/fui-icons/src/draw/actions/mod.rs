//! 「Actions」分类：图标较多，按原表顺序分成两份，控制单文件长度。

mod first;
mod second;

use super::Drawing;
use crate::names::IconName as I;

pub(super) const fn draw(name: I, s: &mut Drawing) {
    match name {
        I::Check
        | I::Checklist
        | I::Close
        | I::Copy
        | I::Download
        | I::Edit
        | I::ExternalLink
        | I::Eye
        | I::EyeOff
        | I::Filter
        | I::Minus
        | I::More
        | I::Plus
        | I::Search
        | I::Trash
        | I::Upload
        | I::Bookmark
        | I::ClearResults
        | I::DownloadLine
        | I::Gear
        | I::Link
        | I::Locate
        | I::Pin
        | I::PinOff => first::draw(name, s),
        I::Replace
        | I::ReplaceAll
        | I::Settings
        | I::UploadLine
        | I::Archive
        | I::Clipboard
        | I::ClipboardCheck
        | I::GripHorizontal
        | I::GripVertical
        | I::LogIn
        | I::LogOut
        | I::MinusCircle
        | I::PlusCircle
        | I::Power
        | I::Printer
        | I::Save
        | I::Scissors
        | I::Send
        | I::Share
        | I::Unlink
        | I::ZoomIn
        | I::ZoomOut => second::draw(name, s),
        _ => panic!("Actions 分类的分派表与图标定义不一致"),
    }
}
