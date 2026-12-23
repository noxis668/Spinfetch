use std::{fs, io, process::Command};

/// Порядок поиска: файл из аргумента -> логотип из fastfetch -> простое кольцо.
pub fn load(path: Option<String>, os_id: &str) -> io::Result<Vec<Vec<char>>> {
    let text = match path {
        Some(p) => fs::read_to_string(p)?,
        None => from_fastfetch(os_id).unwrap_or_else(ring),
    };
    let grid = parse(&text);
    if grid.is_empty() {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "пустой логотип"));
    }
    Ok(grid)
}

fn from_fastfetch(os_id: &str) -> Option<String> {
    let out = Command::new("fastfetch")
        .args(["--logo", os_id, "--structure", "Break", "--pipe", "false"])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let text = strip_ansi(&String::from_utf8_lossy(&out.stdout));
    (text.trim().lines().count() > 3).then_some(text)
}

fn strip_ansi(s: &str) -> String {
    let mut out = String::new();
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c != '\x1b' {
            if c != '\r' {
                out.push(c);
            }
        } else if chars.next() == Some('[') {
            for c in chars.by_ref() {
                if ('@'..='~').contains(&c) {
                    break;
                }
            }
        }
    }
    out
}

fn parse(text: &str) -> Vec<Vec<char>> {
    let lines: Vec<&str> = text.lines().map(str::trim_end).collect();
    let Some(start) = lines.iter().position(|l| !l.is_empty()) else {
        return Vec::new();
    };
    let end = lines.iter().rposition(|l| !l.is_empty()).unwrap_or(start);
    let lines = &lines[start..=end];
    let indent = lines
        .iter()
        .filter(|l| !l.is_empty())
        .map(|l| l.chars().take_while(|&c| c == ' ').count())
        .min()
        .unwrap_or(0);
    lines.iter().map(|l| l.chars().skip(indent).collect()).collect()
}

fn ring() -> String {
    let mut s = String::new();
    for y in -9..=9 {
        for x in -18..=18 {
            let r = ((x as f32 / 2.0).powi(2) + (y as f32).powi(2)).sqrt();
            s.push(if (5.0..=9.2).contains(&r) { '#' } else { ' ' });
        }
        s.push('\n');
    }
    s
}
