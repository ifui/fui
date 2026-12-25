//! 图标枚举、名称、关键词与分类；由宏从同一份清单生成。

use super::Category;

/// Declares the icons, each with its documentation, search keywords and category.
macro_rules! icons {
    ($($name:ident { $doc:literal, [$($keyword:literal),* $(,)?], $category:ident })*) => {
        /// The name of an icon.
        ///
        /// # Examples
        ///
        /// ```
        /// use fui_icons::IconName;
        ///
        /// let icon = IconName::Folder;
        /// assert_eq!(icon.name(), "Folder");
        /// assert!(icon.keywords().contains(&"directory"));
        /// ```
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        #[non_exhaustive]
        pub enum IconName {
            $(#[doc = $doc] $name,)*
        }

        impl IconName {
            /// All icons, in alphabetical order of their names.
            ///
            /// # Examples
            ///
            /// ```
            /// use fui_icons::IconName;
            ///
            /// assert!(IconName::ALL.contains(&IconName::Search));
            /// ```
            pub const ALL: &'static [IconName] = &[$(IconName::$name,)*];

            /// The icon's name, as written in code.
            ///
            /// # Examples
            ///
            /// ```
            /// use fui_icons::IconName;
            ///
            /// assert_eq!(IconName::ExternalLink.name(), "ExternalLink");
            /// ```
            pub const fn name(self) -> &'static str {
                match self {
                    $(IconName::$name => stringify!($name),)*
                }
            }

            /// The category the icon belongs to.
            ///
            /// # Examples
            ///
            /// ```
            /// use fui_icons::{Category, IconName};
            ///
            /// assert_eq!(IconName::Folder.category(), Category::Files);
            /// ```
            pub const fn category(self) -> Category {
                match self {
                    $(IconName::$name => Category::$category,)*
                }
            }

            /// English words that describe the icon, for search.
            ///
            /// # Examples
            ///
            /// ```
            /// use fui_icons::IconName;
            ///
            /// assert!(IconName::Trash.keywords().contains(&"delete"));
            /// ```
            pub const fn keywords(self) -> &'static [&'static str] {
                match self {
                    $(IconName::$name => &[$($keyword),*],)*
                }
            }
        }
    };
}

icons! {
    AlarmClock { "An alarm clock.", ["alarm", "clock", "reminder", "wake"], Time }
    Alert { "An exclamation mark in a circle: alert.", ["exclamation", "circle", "error", "attention"], Status }
    AlignCenter { "Lines centered: align center.", ["align", "center", "text", "paragraph"], Text }
    AlignJustify { "Lines of equal length: justify.", ["align", "justify", "text", "paragraph"], Text }
    AlignLeft { "Lines aligned to the left edge.", ["align", "left", "text", "paragraph"], Text }
    AlignRight { "Lines aligned to the right edge.", ["align", "right", "text", "paragraph"], Text }
    AngleBrackets { "Angle brackets without a slash: source code or markup.", ["angle", "brackets", "code", "markup"], Development }
    Archive { "A box with a lid: archive.", ["archive", "box", "store", "storage"], Actions }
    ArrowDown { "An arrow pointing down.", ["arrow", "down"], Arrows }
    ArrowDownLeft { "An arrow pointing down and left: pull.", ["arrow", "pull", "incoming", "diagonal"], Arrows }
    ArrowLeft { "An arrow pointing left.", ["arrow", "left", "back"], Arrows }
    ArrowLeftRight { "Two opposite arrows: swap left and right.", ["swap", "exchange", "horizontal", "transfer"], Arrows }
    ArrowRight { "An arrow pointing right.", ["arrow", "right", "forward"], Arrows }
    ArrowUp { "An arrow pointing up.", ["arrow", "up"], Arrows }
    ArrowUpRight { "An arrow pointing up and to the right: open, or push.", ["arrow", "diagonal", "external", "open", "push"], Arrows }
    Asterisk { "An asterisk.", ["asterisk", "star", "required", "wildcard"], Symbols }
    AtSign { "An at sign.", ["at", "mention", "email"], Symbols }
    Award { "A medal with two loose ribbons: an award, license or certificate.", ["award", "medal", "license", "certificate", "badge"], Symbols }
    Ban { "A circle with a slash: not allowed.", ["ban", "block", "forbidden", "disabled"], Status }
    Battery { "A battery: power.", ["battery", "power", "charge", "energy"], Devices }
    BatteryLow { "A nearly empty battery: low power.", ["battery", "low", "power", "charge"], Devices }
    Bell { "A bell: notifications.", ["notification", "alert"], Communication }
    BellOff { "A struck-through bell: notifications off.", ["notification", "mute", "silent", "off"], Communication }
    Bluetooth { "The Bluetooth rune: Bluetooth.", ["bluetooth", "wireless", "pairing"], Devices }
    Bold { "A bold letter B.", ["bold", "strong", "text", "format"], Text }
    Bookmark { "A ribbon with a notch: bookmark.", ["bookmark", "mark", "save"], Actions }
    Braces { "Curly braces: module.", ["braces", "module", "namespace", "object"], Development }
    Brackets { "Square brackets: section.", ["brackets", "section", "array", "config"], Development }
    Brush { "A paint brush.", ["brush", "paint", "art", "style"], Design }
    Bug { "A bug: a defect or debugging.", ["bug", "debug", "defect", "issue"], Development }
    Building { "An office building.", ["building", "office", "company", "organization"], Places }
    Calendar { "A calendar.", ["date"], Time }
    CalendarCheck { "A calendar with a check mark: a scheduled or done date.", ["calendar", "scheduled", "done", "event"], Time }
    Callout { "An i in a rounded square: a callout.", ["callout", "note", "info", "admonition"], Text }
    Camera { "A camera: photo.", ["camera", "photo", "picture", "capture"], Media }
    Card { "A card with a header: type.", ["card", "type", "class", "struct"], Layout }
    Check { "A check mark.", ["tick", "done"], Actions }
    Checklist { "Two check marks beside three lines: a checklist.", ["checklist", "list", "tasks", "changelist"], Actions }
    Cherry { "Two cherries on a branched stem with a leaf: cherry-pick.", ["cherry", "pick", "git", "fruit"], Development }
    ChevronDown { "A chevron pointing down.", ["chevron", "down", "expand"], Arrows }
    ChevronLeft { "A chevron pointing left.", ["chevron", "left", "previous"], Arrows }
    ChevronRight { "A chevron pointing right.", ["chevron", "right", "next"], Arrows }
    ChevronUp { "A chevron pointing up.", ["chevron", "up", "collapse"], Arrows }
    ChevronUpDown { "A chevron up above a chevron down: select.", ["chevron", "select", "dropdown", "popup"], Arrows }
    ChevronsLeft { "Two chevrons pointing left: take the other side.", ["chevrons", "left", "apply", "back"], Arrows }
    ChevronsRight { "Two chevrons pointing right: take this side.", ["chevrons", "right", "apply", "forward"], Arrows }
    Circle { "A circle.", ["circle", "shape", "round"], Symbols }
    ClearResults { "Lines of results with a cross: clear search results.", ["clear", "results", "search", "dismiss"], Actions }
    Clipboard { "A clipboard: paste.", ["clipboard", "paste", "board"], Actions }
    ClipboardCheck { "A clipboard with a check: copied or done.", ["clipboard", "copied", "done", "task"], Actions }
    Clock { "A clock.", ["time"], Time }
    Close { "A cross: close.", ["cross", "x", "dismiss"], Actions }
    Cloud { "A cloud: remote.", ["cloud", "remote", "online"], Development }
    CloudRain { "A cloud with rain.", ["rain", "weather", "cloud", "storm"], Nature }
    Code { "Angle brackets around a slash: code.", ["code", "source", "brackets", "editor"], Development }
    Coffee { "A tapered cup with two wisps of steam: coffee or a hot drink.", ["coffee", "cup", "tea", "steam", "break"], Symbols }
    CollapseAll { "Stacked cards: collapse all.", ["collapse", "fold", "stack", "cards"], Arrows }
    CollapseDown { "A chevron pointing down at a line: collapse downwards.", ["collapse", "panel", "down"], Arrows }
    CollapseLeft { "A chevron pointing left at a line: collapse to the left.", ["collapse", "panel", "left", "sidebar"], Arrows }
    CollapseRight { "A chevron pointing right at a line: collapse to the right.", ["collapse", "panel", "right", "sidebar"], Arrows }
    CollapseUp { "A chevron pointing up at a line: collapse upwards.", ["collapse", "panel", "up"], Arrows }
    Commit { "A node on a line: commit.", ["commit", "node", "git", "revision"], Development }
    Compare { "A box split into two columns: compare side by side.", ["compare", "diff", "side", "columns"], Layout }
    Compass { "A compass: explore.", ["explore", "direction", "navigation", "north"], Places }
    Containers { "Stacked containers on a hull: containers.", ["containers", "stack", "shipping", "deploy"], Development }
    Contrast { "A half-filled circle: appearance.", ["appearance", "theme", "contrast", "dark", "light"], Nature }
    Copy { "Copy.", ["duplicate", "clipboard"], Actions }
    Cpu { "A chip with pins: processor.", ["cpu", "processor", "chip", "hardware"], Devices }
    CreditCard { "A credit card: payment.", ["card", "payment", "pay", "bank"], Commerce }
    Crop { "Crop marks: crop an image.", ["crop", "trim", "cut", "image"], Design }
    Cube { "A cube: function.", ["cube", "function", "method", "box"], Development }
    Database { "A cylinder: database.", ["database", "cylinder", "storage", "data", "sql"], Devices }
    Details { "A chevron over indented lines: collapsible details.", ["details", "collapse", "disclosure", "toggle"], Text }
    Diagram { "Two boxes joined by a line: a diagram.", ["diagram", "flowchart", "chart", "graph"], Development }
    Divider { "A long line between two short ones: a divider.", ["divider", "separator", "rule", "horizontal"], Text }
    DollarSign { "A dollar sign: money or price.", ["dollar", "money", "price", "currency"], Commerce }
    Download { "Download.", ["save"], Actions }
    DownloadLine { "An arrow dropping onto a line: download.", ["download", "save", "fetch", "pull"], Actions }
    Droplet { "A water drop.", ["water", "drop", "liquid", "humidity"], Nature }
    Edit { "A pencil: edit.", ["pencil", "write"], Actions }
    Eraser { "An eraser: clear or erase.", ["eraser", "erase", "clear", "remove"], Design }
    Error { "A cross in a circle: error.", ["cross", "circle", "failure"], Status }
    Expand { "Arrows to opposite corners: expand.", ["fullscreen", "maximize", "enlarge"], Arrows }
    ExpandAll { "A card with a plus under a back layer: expand all.", ["expand", "all", "unfold", "open"], Arrows }
    ExternalLink { "Open externally.", ["open", "link"], Actions }
    Eye { "An eye: show.", ["show", "visible", "view"], Actions }
    EyeOff { "A struck-out eye: hide.", ["hide", "hidden"], Actions }
    FastForward { "Two triangles pointing right: fast forward.", ["forward", "fast", "seek"], Media }
    File { "A file.", ["document"], Files }
    FileArchive { "A file with a zipper: an archive.", ["file", "archive", "zip", "compressed"], Files }
    FileAudio { "A file with a music note: audio.", ["file", "audio", "music", "sound"], Files }
    FileBinary { "A file with two rows of dots: a binary or library.", ["file", "binary", "executable", "library"], Files }
    FileCode { "A file with angle brackets: source code.", ["file", "code", "source", "program"], Files }
    FileConfig { "A file with a gear: configuration.", ["file", "config", "settings", "gear"], Files }
    FileData { "A file with two key and value rows: data.", ["file", "data", "keys", "values"], Files }
    FileDiff { "A file with plus and minus signs: a diff or patch.", ["file", "diff", "patch", "changes"], Files }
    FileDocker { "A file with stacked containers on a hull: Docker.", ["file", "docker", "container", "compose"], Files }
    FileFont { "A file with a letter A: a font.", ["file", "font", "typeface", "type"], Files }
    FileGit { "A file with a branch graph: a Git file.", ["file", "git", "branch", "ignore"], Files }
    FileImage { "A file with mountains and a sun: an image.", ["file", "image", "picture", "photo"], Files }
    FileInfo { "A file with a letter i: a readme.", ["file", "readme", "info", "about"], Files }
    FileJson { "A file with curly braces: JSON.", ["file", "json", "braces", "data"], Files }
    FileKey { "A file with a key: environment variables or secrets.", ["file", "key", "env", "secret"], Files }
    FileLicense { "A file with a ribboned badge: a license.", ["file", "license", "badge", "legal"], Files }
    FileLock { "A file with a padlock: a lock file, certificate or key.", ["file", "lock", "certificate", "secure"], Files }
    FileMarkdown { "A file with a hash sign: Markdown.", ["file", "markdown", "hash", "heading"], Files }
    FileOpen { "A file with an arrow pointing out: open a file.", ["file", "open", "external"], Files }
    FilePackage { "A file with a cube: a package manifest.", ["file", "package", "manifest", "dependencies"], Files }
    FilePlus { "A file with a plus: new file.", ["file", "new", "add", "create"], Files }
    FileSearch { "A file with a magnifier: search in files.", ["file", "search", "find", "lookup"], Files }
    FileTest { "A file with a lab flask: a test file.", ["file", "test", "spec", "flask"], Files }
    FileShell { "A file with a prompt: a shell script.", ["file", "shell", "script", "terminal"], Files }
    FileText { "A file with lines of text: a document or log.", ["file", "text", "document", "log"], Files }
    FileVideo { "A file with a play triangle: video.", ["file", "video", "movie", "media"], Files }
    Files { "Two stacked sheets: files.", ["documents", "pages", "explorer"], Files }
    Film { "A film strip: film.", ["film", "movie", "cinema", "reel"], Media }
    Filter { "A funnel: filter.", ["funnel"], Actions }
    Flag { "A flag: mark or report.", ["flag", "report", "mark", "milestone"], Places }
    Flame { "A flame: fire, hot or trending.", ["fire", "hot", "trending", "burn"], Nature }
    Flask { "A conical lab flask: tests or experiments.", ["flask", "test", "spec", "experiment", "beaker"], Development }
    FloatingWindow { "A card floating in a window: dialog.", ["dialog", "modal", "popup", "window"], Layout }
    Folder { "A folder.", ["directory"], Files }
    FolderOpen { "An open folder with its front tipped forward.", ["folder", "open", "directory", "expanded"], Files }
    FolderPlus { "A folder with a plus sign: new folder.", ["folder", "new", "add", "directory"], Files }
    Folders { "A stack of folders: a box under two shorter layers.", ["folders", "stack", "project", "workspace"], Files }
    Font { "A letter A: a font.", ["font", "typeface", "letter", "type"], Text }
    Format { "Indented lines: format code.", ["format", "indent", "lines", "prettify"], Text }
    Gear { "A gear: settings.", ["settings", "cog", "preferences", "gear"], Actions }
    Gift { "A gift box: a present or reward.", ["gift", "present", "reward", "bonus"], Commerce }
    GitBranch { "Two commits joined by a curve: a Git branch.", ["git", "branch", "merge", "version"], Development }
    GitCommit { "A circle on a vertical line: a Git commit.", ["git", "commit", "revision", "version"], Development }
    GitCompare { "Two commits linked by opposing arrows: compare branches or commits.", ["git", "compare", "diff", "changes"], Development }
    GitFork { "Two branches joining into a single stem: a fork or worktree.", ["git", "fork", "worktree", "branch"], Development }
    GitMerge { "A branch curving back into the main line: a Git merge.", ["git", "merge", "branch", "combine"], Development }
    GitPullRequest { "Two branches with an arrow pointing to the main branch: a pull request.", ["git", "pull", "request", "pr", "merge"], Development }
    Globe { "A globe: web.", ["web", "internet", "browser", "world"], Places }
    GripHorizontal { "Two rows of dots: drag handle.", ["grip", "drag", "handle", "reorder"], Actions }
    GripVertical { "Two columns of dots: drag handle.", ["grip", "drag", "handle", "reorder"], Actions }
    Hammer { "A hammer: build or tools.", ["hammer", "build", "tool", "compile"], Development }
    HardDrive { "A drive box: disk storage.", ["drive", "disk", "storage", "hardware"], Devices }
    Hash { "A number sign.", ["hash", "number", "pound", "channel"], Symbols }
    Heading1 { "An H with a 1: first-level heading.", ["heading", "title", "h1"], Text }
    Heading2 { "An H with a 2: second-level heading.", ["heading", "subtitle", "h2"], Text }
    Heading3 { "An H with a 3: third-level heading.", ["heading", "section", "h3"], Text }
    Headphones { "A pair of headphones: listening.", ["headphones", "audio", "listen", "headset"], Media }
    Heart { "A heart: favorite.", ["favorite", "like"], Symbols }
    Help { "A question mark in a circle: help.", ["question"], Status }
    Highlight { "A letter A over a line: highlighted text.", ["highlight", "mark", "text", "color"], Text }
    History { "A clock with a backward arrow: history.", ["history", "log", "recent", "time"], Time }
    Home { "A house: home.", ["house"], Places }
    Hourglass { "An hourglass: waiting.", ["hourglass", "wait", "loading", "time"], Time }
    IgnoredFiles { "A file struck through: ignored files.", ["ignored", "file", "hidden", "exclude"], Files }
    Image { "Mountains and a sun in a frame: an image.", ["image", "picture", "photo", "landscape"], Media }
    Inbox { "A tray with a slot: inbox.", ["inbox", "tray", "messages", "received"], Communication }
    Indent { "Lines with an arrow pointing right: indent.", ["indent", "increase", "text", "tab"], Text }
    Infinity { "An infinity sign.", ["infinity", "infinite", "loop", "unlimited"], Symbols }
    Info { "An i in a circle: information.", ["information", "about"], Status }
    InfoLetter { "A letter i: information or a readme.", ["information", "readme", "letter"], Status }
    InlineMath { "A cross between two bars: inline math.", ["math", "inline", "formula", "variable"], Text }
    Italic { "A slanted letter I: italic.", ["italic", "emphasis", "text", "format"], Text }
    Key { "A key with one tooth: a password, secret or access.", ["key", "password", "access", "secret", "env"], Account }
    KeyValue { "Two rows of a dot and a line: keys and values.", ["keys", "values", "data", "properties"], Development }
    Keyboard { "A keyboard: shortcuts.", ["keyboard", "shortcuts", "keys", "keybindings"], Devices }
    Laptop { "An open laptop: computer.", ["laptop", "computer", "notebook", "device"], Devices }
    Layers { "Stacked layers.", ["layers", "stack", "levels", "arrange"], Design }
    Leaf { "A leaf: nature or eco.", ["leaf", "nature", "eco", "plant"], Nature }
    Lightbulb { "A light bulb: an idea or tip.", ["idea", "tip", "hint", "light"], Symbols }
    Link { "Two chain links: a link.", ["link", "url", "chain", "hyperlink"], Actions }
    List { "A list.", ["items"], Text }
    ListOrdered { "Lines numbered 1 and 2: an ordered list.", ["list", "ordered", "numbered"], Text }
    ListTree { "An indented list: tree view.", ["tree", "hierarchy", "outline", "indent"], Layout }
    Loader { "A ring with a gap: loading.", ["loading", "spinner", "progress", "busy"], Status }
    Locate { "A circle with four ticks: locate.", ["target", "crosshair", "focus", "find"], Actions }
    Lock { "A closed lock.", ["locked", "secure"], Account }
    LockKeyhole { "A closed lock with a keyhole.", ["locked", "secure", "keyhole", "private"], Account }
    LogIn { "An arrow entering a door: sign in.", ["login", "signin", "enter"], Actions }
    LogOut { "An arrow leaving a door: sign out.", ["logout", "signout", "exit", "leave"], Actions }
    Mail { "An envelope: mail.", ["envelope", "email"], Communication }
    Map { "A folded map.", ["map", "route", "directions", "atlas"], Places }
    MapPin { "A map pin: a location.", ["location", "place", "marker", "address"], Places }
    Markdown { "An M and a down arrow in a box: Markdown.", ["markdown", "document", "text"], Text }
    Menu { "Three horizontal lines: menu.", ["hamburger", "lines"], Layout }
    MessageCircle { "A round speech bubble: message.", ["message", "chat", "comment", "bubble"], Communication }
    MessageSquare { "A square speech bubble: message.", ["message", "chat", "comment", "feedback"], Communication }
    Mic { "A microphone: voice input.", ["microphone", "voice", "record", "audio"], Media }
    MicOff { "A struck-through microphone: muted input.", ["microphone", "mute", "voice", "off"], Media }
    Minus { "A minus sign.", ["subtract", "remove"], Actions }
    MinusCircle { "A minus in a circle: remove.", ["remove", "subtract", "delete", "minus"], Actions }
    Modules { "Four squares in a grid: modules.", ["modules", "grid", "blocks", "extensions"], Layout }
    Monitor { "A screen on a stand: desktop display.", ["monitor", "display", "screen", "desktop"], Devices }
    Moon { "A moon: dark.", ["dark", "night"], Nature }
    More { "Three dots: more.", ["dots", "ellipsis"], Actions }
    Mouse { "A computer mouse: pointer device.", ["mouse", "pointer", "click", "device"], Devices }
    Move { "Arrows in four directions: move.", ["move", "drag", "pan", "position"], Arrows }
    Music { "Two beamed notes: music.", ["music", "note", "song", "audio"], Media }
    MusicNote { "A single eighth note: audio.", ["music", "note", "audio", "sound"], Media }
    Navigation { "A navigation arrow: current direction.", ["navigation", "direction", "gps", "cursor"], Places }
    Outdent { "Lines with an arrow pointing left: outdent.", ["outdent", "decrease", "text", "dedent"], Text }
    Package { "A taped box with an open lid: package.", ["package", "box", "dependency", "shipping"], Development }
    Palette { "A painter's palette: colors or theme.", ["colors", "theme", "paint", "art"], Design }
    PanelBottom { "A window with a bottom panel.", ["panel", "bottom", "layout", "dock"], Layout }
    PanelBottomCollapsed { "A window with a collapsed bottom panel.", ["panel", "bottom", "collapsed", "hidden", "layout"], Layout }
    PanelBottomToEditor { "A bottom panel with an arrow up: move to the editor.", ["panel", "move", "editor", "up"], Layout }
    PanelRight { "A window with a right panel.", ["panel", "right", "layout", "dock"], Layout }
    PanelRightCollapsed { "A window with a collapsed right panel.", ["panel", "right", "collapsed", "hidden", "layout"], Layout }
    PanelRightToEditor { "A right panel with an arrow left: move to the editor.", ["panel", "move", "editor", "left"], Layout }
    Paperclip { "A paper clip: attachment.", ["attachment", "attach", "clip", "file"], Communication }
    Pause { "Pause.", ["media"], Media }
    PenTool { "A pen nib: the vector pen tool.", ["pen", "vector", "draw", "bezier"], Design }
    Percent { "A percent sign.", ["percent", "percentage", "ratio", "discount"], Symbols }
    Phone { "A handset: call.", ["phone", "call", "telephone", "contact"], Communication }
    Pin { "A pushpin: pin.", ["pin", "attach", "keep"], Actions }
    PinOff { "A struck-out pushpin: unpin.", ["pin", "unpin", "detach", "remove"], Actions }
    Pipette { "An eyedropper: pick a color.", ["eyedropper", "color", "picker", "sample"], Design }
    Play { "Play.", ["media", "start"], Media }
    PlaySquare { "A play triangle in a rounded square: video.", ["play", "video", "movie", "media"], Media }
    Plug { "An electric plug: plugins or connections.", ["plug", "plugin", "extension", "connect"], Devices }
    Plus { "A plus sign.", ["add", "new"], Actions }
    PlusCircle { "A plus in a circle: add.", ["add", "new", "create", "plus"], Actions }
    Power { "A power symbol: turn on or off.", ["power", "shutdown", "on", "off"], Actions }
    Printer { "A printer: print.", ["print", "printer", "paper"], Actions }
    Prompt { "A prompt without a box: a shell script.", ["prompt", "shell", "script", "command"], Development }
    Quote { "Lines beside a bar: a block quote.", ["quote", "blockquote", "citation"], Text }
    Receipt { "A receipt: a bill or invoice.", ["receipt", "bill", "invoice", "order"], Commerce }
    Redo { "Redo.", ["repeat"], Arrows }
    Refresh { "Refresh.", ["reload", "sync"], Arrows }
    Regex { "A dot and an asterisk: a regular expression.", ["regex", "regular", "expression", "pattern"], Development }
    Repeat { "Two arrows in a loop: repeat.", ["repeat", "loop", "cycle", "again"], Arrows }
    Replace { "An arrow bending down into a text box: replace.", ["replace", "substitute", "swap", "text"], Actions }
    ReplaceAll { "An arrow bending down into stacked text boxes: replace all.", ["replace", "all", "substitute", "bulk"], Actions }
    ReturnKey { "A return arrow: enter.", ["enter", "return", "key", "newline"], Arrows }
    Rewind { "Two triangles pointing left: rewind.", ["rewind", "back", "seek"], Media }
    Rocket { "A rocket: launch or deploy.", ["rocket", "launch", "deploy", "release"], Development }
    Rollback { "An arrow turning back to the left: roll back.", ["rollback", "revert", "reset", "back"], Arrows }
    RotateCcw { "A circular arrow turning counterclockwise: rotate left.", ["rotate", "counterclockwise", "turn", "reset"], Arrows }
    Rss { "A dot with two waves: feed.", ["rss", "feed", "subscribe", "news"], Communication }
    Save { "A floppy disk: save.", ["save", "disk", "store", "floppy"], Actions }
    Scissors { "Scissors: cut.", ["cut", "scissors", "trim"], Actions }
    Search { "A magnifier: search.", ["magnifier", "find"], Actions }
    Send { "A paper plane: send.", ["send", "submit", "message", "plane"], Actions }
    Server { "Two stacked units: server.", ["server", "host", "remote", "machine"], Devices }
    Settings { "Two sliders with knobs: settings.", ["sliders", "preferences", "options", "adjust"], Actions }
    Share { "Three connected nodes: share.", ["share", "network", "connect", "send"], Actions }
    Shield { "A shield: security.", ["security", "protection", "safe", "guard"], Account }
    ShieldCheck { "A shield with a check mark: protected.", ["security", "verified", "protected", "safe"], Account }
    ShoppingBag { "A shopping bag.", ["bag", "shop", "buy", "store"], Commerce }
    ShoppingCart { "A shopping cart.", ["cart", "shop", "buy", "checkout"], Commerce }
    Shrink { "Arrows from opposite corners: shrink.", ["fullscreen", "exit", "minimize", "reduce"], Arrows }
    Shuffle { "Two crossing arrows: shuffle.", ["shuffle", "random", "mix"], Arrows }
    Sidebar { "A window with a left sidebar.", ["sidebar", "panel", "layout", "left"], Layout }
    SidebarCollapsed { "A window with a collapsed left sidebar.", ["sidebar", "collapsed", "hidden", "layout"], Layout }
    Sigma { "A sigma: a math formula.", ["math", "formula", "sum", "equation"], Text }
    SingleColumn { "A window split into top and bottom.", ["rows", "unified", "diff", "layout"], Layout }
    SkipBack { "A triangle against a bar: previous track.", ["previous", "skip", "back", "track"], Media }
    SkipForward { "A triangle against a bar: next track.", ["next", "skip", "forward", "track"], Media }
    Smartphone { "A phone screen: mobile.", ["smartphone", "mobile", "phone", "device"], Devices }
    Smile { "A smiling face: happy or feedback.", ["smile", "happy", "emoji", "feedback"], Symbols }
    Snowflake { "A snowflake: cold or frozen.", ["snow", "cold", "winter", "freeze"], Nature }
    Sort { "Up and down arrows: sort.", ["order"], Arrows }
    Sparkle { "Two four-pointed stars: generate.", ["sparkle", "magic", "ai", "generate"], Nature }
    SplitView { "A window split into two halves.", ["split", "columns", "preview", "layout"], Layout }
    SquareCheck { "A check mark in a rounded square: a task.", ["task", "todo", "checkbox", "done"], Text }
    Star { "A star.", ["favorite", "rating"], Symbols }
    Stop { "A square: stop.", ["stop", "media", "halt", "square"], Media }
    Strikethrough { "A letter S struck through.", ["strikethrough", "strike", "delete", "text"], Text }
    Success { "A check mark in a circle: success.", ["check", "circle", "done"], Status }
    Sun { "A sun: light.", ["light", "day"], Nature }
    SymbolField { "A circle with a dot: variable.", ["field", "variable", "constant", "property"], Development }
    Symlink { "A short arrow pointing up and right: a symbolic link.", ["symlink", "link", "shortcut", "alias"], Files }
    Sync { "Two arrows chasing around a circle: sync.", ["sync", "exchange", "remote"], Arrows }
    Table { "A box with a header row, two rows and a column: a table or spreadsheet.", ["table", "grid", "cells", "spreadsheet", "csv"], Text }
    TableOfContents { "Lines with alternate ones indented: a table of contents.", ["contents", "toc", "outline", "index"], Text }
    Tablet { "A tablet screen: tablet.", ["tablet", "ipad", "device", "screen"], Devices }
    Tag { "A tag: label.", ["tag", "label", "release"], Development }
    Terminal { "A prompt in a box: terminal.", ["terminal", "console", "shell", "prompt"], Devices }
    Text { "Three lines, the last short: text.", ["text", "paragraph", "heading", "lines"], Text }
    ThumbsDown { "A thumb pointing down: dislike or reject.", ["dislike", "reject", "bad", "no"], Symbols }
    ThumbsUp { "A thumb pointing up: like or approve.", ["like", "approve", "good", "yes"], Symbols }
    Timer { "A stopwatch: a timer.", ["timer", "stopwatch", "countdown", "duration"], Time }
    Trash { "A trash can: delete.", ["delete", "remove", "bin"], Actions }
    Triangle { "A triangle.", ["triangle", "shape"], Symbols }
    Truck { "A delivery truck: shipping.", ["truck", "delivery", "shipping", "transport"], Commerce }
    Type { "A letter T: text type.", ["type", "font", "text", "typography"], Text }
    Umbrella { "An umbrella: rain protection.", ["umbrella", "rain", "protection", "insurance"], Nature }
    Underline { "An underlined U: underline.", ["underline", "text", "format"], Text }
    Undo { "Undo.", ["revert"], Arrows }
    Unlink { "A broken chain link: unlink.", ["unlink", "broken", "disconnect", "detach"], Actions }
    Unlock { "An open lock.", ["unlocked", "open"], Account }
    Upload { "Upload.", ["send"], Actions }
    UploadLine { "An arrow rising from a line: upload.", ["upload", "send", "publish", "push"], Actions }
    Usb { "A USB plug: connector.", ["usb", "plug", "connector", "port"], Devices }
    User { "A person: user.", ["person", "account", "profile"], Account }
    UserCheck { "A person with a check mark: a verified user.", ["user", "verified", "approved", "friend"], Account }
    UserMinus { "A person with a minus: remove a user.", ["user", "remove", "delete"], Account }
    UserPlus { "A person with a plus: add a user.", ["user", "add", "invite", "new"], Account }
    Users { "Two people: a group.", ["people", "group", "team", "members"], Account }
    Video { "A video camera: video.", ["video", "camera", "record", "movie"], Media }
    Volume { "A speaker with one wave: volume.", ["volume", "speaker", "sound", "audio"], Media }
    VolumeHigh { "A speaker with two waves: loud volume.", ["volume", "speaker", "loud", "sound"], Media }
    VolumeOff { "A speaker with a cross: muted sound.", ["volume", "mute", "speaker", "silent"], Media }
    Wallet { "A wallet: balance or funds.", ["wallet", "money", "balance", "funds"], Commerce }
    Warning { "An exclamation mark in a triangle: warning.", ["caution", "exclamation"], Status }
    WholeWord { "Letters on a bracket: match whole words.", ["word", "whole", "match", "search"], Text }
    Wifi { "A dot with three waves: wireless network.", ["wifi", "wireless", "network", "signal"], Devices }
    WifiOff { "Struck-through waves: no network.", ["wifi", "offline", "disconnected", "network"], Devices }
    WindowMaximize { "A square: maximize the window.", ["window", "maximize", "square", "fullscreen"], Layout }
    WindowRestore { "Two overlapping squares: restore the window.", ["window", "restore", "unmaximize"], Layout }
    Worktree { "Two boxes joined by a bent line: a worktree checked out from the same repository.", ["worktree", "git", "checkout", "branch"], Development }
    Wrench { "A wrench: tools or maintenance.", ["wrench", "tool", "fix", "maintenance"], Development }
    Zap { "A lightning bolt: power or speed.", ["lightning", "power", "fast", "energy"], Nature }
    Zipper { "A box with a zipper: a compressed archive.", ["zipper", "archive", "zip", "compressed"], Files }
    ZoomIn { "A magnifier with a plus: zoom in.", ["zoom", "magnify", "enlarge", "bigger"], Actions }
    ZoomOut { "A magnifier with a minus: zoom out.", ["zoom", "magnify", "reduce", "smaller"], Actions }
}
