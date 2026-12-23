mod info;
mod logo;
mod render;

use std::io::{self, Read, Write};
use std::process::{Command, Stdio};
use std::time::Duration;

fn stty(args: &[&str]) {
    let _ = Command::new("stty").args(args).stdin(Stdio::inherit()).status();
}

/// Возвращает терминал в нормальное состояние, даже если программа запаникует.
struct Terminal;

impl Terminal {
    fn enter() -> Self {
        stty(&["-echo", "-icanon", "-isig", "min", "0", "time", "0"]);
        print!("\x1b[?1049h\x1b[?25l\x1b[?7l\x1b[2J");
        Terminal
    }
}

impl Drop for Terminal {
    fn drop(&mut self) {
        print!("\x1b[?7h\x1b[?25h\x1b[?1049l");
        let _ = io::stdout().flush();
        stty(&["echo", "icanon", "isig"]);
    }
}

fn main() -> io::Result<()> {
    let os = info::OsRelease::read();
    let logo = logo::load(std::env::args().nth(1), &os.id)?;
    let info = info::collect(&os);
    let mut scene = render::Scene::new(&logo, os.color);
    let mut angle = 0.0_f32;
    let last;

    {
        let _term = Terminal::enter();
        let mut out = io::stdout().lock();
        let mut key = [0u8; 16];
        loop {
            let frame = scene.frame(angle, &info);
            write!(out, "\x1b[H{frame}")?;
            out.flush()?;
            // любая клавиша (и Ctrl+C) — выход
            if io::stdin().read(&mut key)? > 0 {
                break;
            }
            angle += 0.07;
            std::thread::sleep(Duration::from_millis(33));
        }
        last = scene.frame(0.35, &info);
    }

    // как обычный fetch: после выхода картинка остаётся в терминале
    print!("{last}");
    Ok(())
}
