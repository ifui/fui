//! The one-time system report shown on the probe's overview page.

/// Facts collected before the first frame. Collection never contacts the network.
pub(super) struct Report {
    pub(super) rows: Vec<(String, String)>,
}

impl Report {
    /// Collects what this binary and the current desktop session say about themselves.
    pub(super) fn collect() -> Self {
        let mut rows = vec![
            ("探针版本".into(), env!("CARGO_PKG_VERSION").into()),
            ("上游基线".into(), "CPUI 19c602d（dev，2026-12-21）".into()),
            ("构建目标".into(), env!("FUI_PROBE_TARGET").into()),
            ("操作系统".into(), os_display()),
            ("CPU 架构".into(), std::env::consts::ARCH.into()),
            ("glibc".into(), glibc_version()),
            ("显示会话".into(), display_session()),
            (
                "绘制方式".into(),
                "CPU 软件渲染（fui-render）；无 GPU / WebView2 / 网络客户端".into(),
            ),
            (
                "探针模式".into(),
                "只读系统信息；不写配置；不自动上传".into(),
            ),
        ];
        // Keep the rows owned so the report can outlive the startup environment reads.
        rows.shrink_to_fit();
        Self { rows }
    }
}

#[cfg(target_os = "linux")]
fn os_display() -> String {
    if let Ok(contents) = std::fs::read_to_string("/etc/os-release") {
        for line in contents.lines() {
            if let Some(name) = line.strip_prefix("PRETTY_NAME=") {
                let name = name.trim().trim_matches('"');
                if !name.is_empty() {
                    return name.to_owned();
                }
            }
        }
    }
    format!("Linux ({})", std::env::consts::ARCH)
}

#[cfg(not(target_os = "linux"))]
fn os_display() -> String {
    std::env::consts::OS.to_owned()
}

#[cfg(all(target_os = "linux", target_env = "gnu"))]
fn glibc_version() -> String {
    use std::process::Command;

    let output = match Command::new("ldd").arg("--version").output() {
        Ok(output) => output,
        Err(error) => return format!("不可用（ldd 未运行：{error}）"),
    };
    let bytes = if output.status.success() {
        &output.stdout
    } else {
        &output.stderr
    };
    let text = String::from_utf8_lossy(bytes);
    match text.lines().map(str::trim).find(|line| !line.is_empty()) {
        Some(first) => first.to_owned(),
        None => "不可用（ldd 没有输出）".into(),
    }
}

#[cfg(not(all(target_os = "linux", target_env = "gnu")))]
fn glibc_version() -> String {
    "不适用（非 Linux GNU 目标）".into()
}

#[cfg(target_os = "linux")]
fn display_session() -> String {
    let mut parts = Vec::new();
    for key in ["XDG_SESSION_TYPE", "WAYLAND_DISPLAY", "DISPLAY"] {
        if let Ok(value) = std::env::var(key) {
            let value = value.trim();
            if !value.is_empty() {
                parts.push(format!("{key}={value}"));
            }
        }
    }
    if parts.is_empty() {
        "未检测到 X11/Wayland 环境变量".into()
    } else {
        parts.join(" · ")
    }
}

#[cfg(not(target_os = "linux"))]
fn display_session() -> String {
    "不适用（非 Linux 显示会话）".into()
}
