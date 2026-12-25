//! 图标几何绘制：把枚举值展开成 `Shape` 笔画，并按分类分文件维护。

use super::names::IconName;

mod account;
mod actions;
mod arrows;
mod commerce;
mod communication;
mod design;
mod development;
mod devices;
mod drawing;
mod files;
mod layout;
mod media;
mod nature;
mod places;
mod status;
mod symbols;
mod text;
mod time;

pub(crate) use drawing::Drawing;

/// 由一个图标名分派到所属分类的绘制函数。
pub(super) const fn draw(name: IconName, s: &mut Drawing) {
    match name {
        IconName::Calendar
        | IconName::Clock
        | IconName::History
        | IconName::AlarmClock
        | IconName::CalendarCheck
        | IconName::Hourglass
        | IconName::Timer => time::draw(name, s),
        IconName::Error
        | IconName::Help
        | IconName::Info
        | IconName::Success
        | IconName::Warning
        | IconName::Alert
        | IconName::InfoLetter
        | IconName::Ban
        | IconName::Loader => status::draw(name, s),
        IconName::List
        | IconName::Bold
        | IconName::Callout
        | IconName::Details
        | IconName::Divider
        | IconName::Font
        | IconName::Format
        | IconName::Heading1
        | IconName::Heading2
        | IconName::Heading3
        | IconName::Highlight
        | IconName::InlineMath
        | IconName::Italic
        | IconName::ListOrdered
        | IconName::Markdown
        | IconName::Quote
        | IconName::Sigma
        | IconName::SquareCheck
        | IconName::Strikethrough
        | IconName::Table
        | IconName::TableOfContents
        | IconName::Text
        | IconName::WholeWord
        | IconName::AlignCenter
        | IconName::AlignJustify
        | IconName::AlignLeft
        | IconName::AlignRight
        | IconName::Indent
        | IconName::Outdent
        | IconName::Type
        | IconName::Underline => text::draw(name, s),
        IconName::Cherry
        | IconName::AngleBrackets
        | IconName::Braces
        | IconName::Brackets
        | IconName::Cloud
        | IconName::Code
        | IconName::Commit
        | IconName::Containers
        | IconName::Cube
        | IconName::Diagram
        | IconName::GitBranch
        | IconName::GitCommit
        | IconName::GitCompare
        | IconName::GitFork
        | IconName::GitMerge
        | IconName::GitPullRequest
        | IconName::Flask
        | IconName::Hammer
        | IconName::KeyValue
        | IconName::Prompt
        | IconName::Regex
        | IconName::SymbolField
        | IconName::Tag
        | IconName::Worktree
        | IconName::Bug
        | IconName::Package
        | IconName::Rocket
        | IconName::Wrench => development::draw(name, s),
        IconName::Check
        | IconName::Checklist
        | IconName::Close
        | IconName::Copy
        | IconName::Download
        | IconName::Edit
        | IconName::ExternalLink
        | IconName::Eye
        | IconName::EyeOff
        | IconName::Filter
        | IconName::Minus
        | IconName::More
        | IconName::Plus
        | IconName::Search
        | IconName::Trash
        | IconName::Upload
        | IconName::Bookmark
        | IconName::ClearResults
        | IconName::DownloadLine
        | IconName::Gear
        | IconName::Link
        | IconName::Locate
        | IconName::Pin
        | IconName::PinOff
        | IconName::Replace
        | IconName::ReplaceAll
        | IconName::Settings
        | IconName::UploadLine
        | IconName::Archive
        | IconName::Clipboard
        | IconName::ClipboardCheck
        | IconName::GripHorizontal
        | IconName::GripVertical
        | IconName::LogIn
        | IconName::LogOut
        | IconName::MinusCircle
        | IconName::PlusCircle
        | IconName::Power
        | IconName::Printer
        | IconName::Save
        | IconName::Scissors
        | IconName::Send
        | IconName::Share
        | IconName::Unlink
        | IconName::ZoomIn
        | IconName::ZoomOut => actions::draw(name, s),
        IconName::ArrowUp
        | IconName::ArrowDown
        | IconName::ArrowLeft
        | IconName::ArrowRight
        | IconName::ChevronUp
        | IconName::ChevronDown
        | IconName::ChevronLeft
        | IconName::ChevronRight
        | IconName::Redo
        | IconName::Refresh
        | IconName::Sort
        | IconName::Undo
        | IconName::ArrowDownLeft
        | IconName::ArrowUpRight
        | IconName::ChevronUpDown
        | IconName::ChevronsLeft
        | IconName::ChevronsRight
        | IconName::CollapseAll
        | IconName::CollapseDown
        | IconName::CollapseLeft
        | IconName::CollapseRight
        | IconName::CollapseUp
        | IconName::Expand
        | IconName::ExpandAll
        | IconName::ReturnKey
        | IconName::Rollback
        | IconName::Shrink
        | IconName::Sync
        | IconName::ArrowLeftRight
        | IconName::Move
        | IconName::Repeat
        | IconName::RotateCcw
        | IconName::Shuffle => arrows::draw(name, s),
        IconName::Heart
        | IconName::Star
        | IconName::Award
        | IconName::Coffee
        | IconName::Asterisk
        | IconName::AtSign
        | IconName::Circle
        | IconName::Hash
        | IconName::Infinity
        | IconName::Lightbulb
        | IconName::Percent
        | IconName::Smile
        | IconName::ThumbsDown
        | IconName::ThumbsUp
        | IconName::Triangle => symbols::draw(name, s),
        IconName::Database
        | IconName::Keyboard
        | IconName::Plug
        | IconName::Server
        | IconName::Terminal
        | IconName::Battery
        | IconName::BatteryLow
        | IconName::Bluetooth
        | IconName::Cpu
        | IconName::HardDrive
        | IconName::Laptop
        | IconName::Monitor
        | IconName::Mouse
        | IconName::Smartphone
        | IconName::Tablet
        | IconName::Usb
        | IconName::Wifi
        | IconName::WifiOff => devices::draw(name, s),
        IconName::Bell
        | IconName::Mail
        | IconName::BellOff
        | IconName::Inbox
        | IconName::MessageCircle
        | IconName::MessageSquare
        | IconName::Paperclip
        | IconName::Phone
        | IconName::Rss => communication::draw(name, s),
        IconName::Brush
        | IconName::Crop
        | IconName::Eraser
        | IconName::Layers
        | IconName::Palette
        | IconName::PenTool
        | IconName::Pipette => design::draw(name, s),
        IconName::Home
        | IconName::Globe
        | IconName::Building
        | IconName::Compass
        | IconName::Flag
        | IconName::Map
        | IconName::MapPin
        | IconName::Navigation => places::draw(name, s),
        IconName::Pause
        | IconName::Play
        | IconName::Image
        | IconName::MusicNote
        | IconName::PlaySquare
        | IconName::Stop
        | IconName::Camera
        | IconName::FastForward
        | IconName::Film
        | IconName::Headphones
        | IconName::Mic
        | IconName::MicOff
        | IconName::Music
        | IconName::Rewind
        | IconName::SkipBack
        | IconName::SkipForward
        | IconName::Video
        | IconName::Volume
        | IconName::VolumeHigh
        | IconName::VolumeOff => media::draw(name, s),
        IconName::Menu
        | IconName::Card
        | IconName::Compare
        | IconName::FloatingWindow
        | IconName::ListTree
        | IconName::Modules
        | IconName::PanelBottom
        | IconName::PanelBottomCollapsed
        | IconName::PanelBottomToEditor
        | IconName::PanelRight
        | IconName::PanelRightCollapsed
        | IconName::PanelRightToEditor
        | IconName::Sidebar
        | IconName::SidebarCollapsed
        | IconName::SingleColumn
        | IconName::SplitView
        | IconName::WindowMaximize
        | IconName::WindowRestore => layout::draw(name, s),
        IconName::Moon
        | IconName::Sun
        | IconName::Contrast
        | IconName::Sparkle
        | IconName::CloudRain
        | IconName::Droplet
        | IconName::Flame
        | IconName::Leaf
        | IconName::Snowflake
        | IconName::Umbrella
        | IconName::Zap => nature::draw(name, s),
        IconName::CreditCard
        | IconName::DollarSign
        | IconName::Gift
        | IconName::Receipt
        | IconName::ShoppingBag
        | IconName::ShoppingCart
        | IconName::Truck
        | IconName::Wallet => commerce::draw(name, s),
        IconName::File
        | IconName::Folder
        | IconName::FileArchive
        | IconName::FileAudio
        | IconName::FileBinary
        | IconName::FileCode
        | IconName::FileConfig
        | IconName::FileData
        | IconName::FileDocker
        | IconName::FileFont
        | IconName::FileGit
        | IconName::FileImage
        | IconName::FileInfo
        | IconName::FileJson
        | IconName::FileKey
        | IconName::FileLicense
        | IconName::FileLock
        | IconName::FileMarkdown
        | IconName::FileOpen
        | IconName::FilePackage
        | IconName::FilePlus
        | IconName::FileDiff
        | IconName::FileSearch
        | IconName::FileTest
        | IconName::FileShell
        | IconName::FileText
        | IconName::FileVideo
        | IconName::Files
        | IconName::FolderOpen
        | IconName::FolderPlus
        | IconName::Folders
        | IconName::IgnoredFiles
        | IconName::Symlink
        | IconName::Zipper => files::draw(name, s),
        IconName::Lock
        | IconName::Unlock
        | IconName::User
        | IconName::Key
        | IconName::LockKeyhole
        | IconName::Shield
        | IconName::ShieldCheck
        | IconName::UserCheck
        | IconName::UserMinus
        | IconName::UserPlus
        | IconName::Users => account::draw(name, s),
    }
}
