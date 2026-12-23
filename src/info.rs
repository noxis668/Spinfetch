use std::{env, fs};

pub struct OsRelease {
    pub id: String,
    pub name: String,
    pub color: (u8, u8, u8),
}

impl OsRelease {
    pub fn read() -> Self {
        let text = fs::read_to_string("/etc/os-release").unwrap_or_default();
        let get = |key: &str| {
            text.lines()
                .find_map(|l| l.strip_prefix(key)?.strip_prefix('='))
                .map(|v| v.trim_matches('"').to_string())
        };
        // ANSI_COLOR выглядит как "38;2;R;G;B"
        let color = get("ANSI_COLOR").and_then(|c| {
            let mut n = c.strip_prefix("38;2;")?.split(';').map(|v| v.parse().ok());
            Some((n.next()??, n.next()??, n.next()??))
        });
        OsRelease {
            id: get("ID").unwrap_or_else(|| "linux".into()),
            name: get("PRETTY_NAME").unwrap_or_else(|| "Linux".into()),
            color: color.unwrap_or((0, 215, 190)),
        }
    }
}

fn read(path: &str) -> String {
    fs::read_to_string(path).unwrap_or_default().trim().to_string()
}

fn var(name: &str) -> String {
    env::var(name).unwrap_or_else(|_| "?".into())
}

fn field(text: &str, key: &str) -> Option<String> {
    let line = text.lines().find(|l| l.starts_with(key))?;
    Some(line.split_once(':')?.1.trim().to_string())
}

fn memory() -> String {
    let text = read("/proc/meminfo");
    let gib = |key| {
        field(&text, key)
            .and_then(|v| v.split_whitespace().next()?.parse::<f64>().ok())
            .unwrap_or(0.0)
            / 1024.0
            / 1024.0
    };
    let total = gib("MemTotal");
    format!("{:.1} / {total:.1} GiB", total - gib("MemAvailable"))
}

fn uptime() -> String {
    let secs = read("/proc/uptime")
        .split_whitespace()
        .next()
        .and_then(|v| v.parse::<f64>().ok())
        .unwrap_or(0.0) as u64;
    format!("{}d {}h {}m", secs / 86400, secs / 3600 % 24, secs / 60 % 60)
}

fn packages() -> String {
    // pacman: каждый пакет — отдельная папка
    match fs::read_dir("/var/lib/pacman/local") {
        Ok(dir) => {
            let n = dir.flatten().filter(|e| e.path().is_dir()).count();
            format!("{n} (pacman)")
        }
        Err(_) => "?".into(),
    }
}

pub fn collect(os: &OsRelease) -> Vec<String> {
    let title = format!("{}@{}", var("USER"), read("/proc/sys/kernel/hostname"));
    let shell = var("SHELL");
    vec![
        title.clone(),
        "-".repeat(title.chars().count()),
        format!("OS: {}", os.name),
        format!("Host: {}", read("/sys/devices/virtual/dmi/id/product_name")),
        format!("Kernel: {}", read("/proc/sys/kernel/osrelease")),
        format!("Uptime: {}", uptime()),
        format!("Packages: {}", packages()),
        format!("Shell: {}", shell.rsplit('/').next().unwrap_or("?")),
        format!("WM: {}", var("XDG_CURRENT_DESKTOP")),
        format!("Terminal: {}", var("TERM")),
        format!("CPU: {}", field(&read("/proc/cpuinfo"), "model name").unwrap_or("?".into())),
        format!("Memory: {}", memory()),
    ]
}
