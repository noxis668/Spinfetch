use std::fmt::Write;

const DEPTH: f32 = 3.0; // половина толщины логотипа
const CAMERA: f32 = 80.0; // расстояние до камеры

pub struct Scene {
    points: Vec<(f32, f32, f32, char)>, // x, y, z, символ
    width: usize,
    height: usize,
    color: (u8, u8, u8),
    cells: Vec<(char, f32)>, // символ и яркость
    zbuf: Vec<f32>,
}

impl Scene {
    pub fn new(logo: &[Vec<char>], color: (u8, u8, u8)) -> Self {
        let w = logo.iter().map(Vec::len).max().unwrap_or(1);
        let h = logo.len();
        let mut points = Vec::new();
        for (row, line) in logo.iter().enumerate() {
            for (col, &ch) in line.iter().enumerate() {
                if ch == ' ' {
                    continue;
                }
                let y = row as f32 - (h as f32 - 1.0) / 2.0;
                // несколько точек на клетку, чтобы при повороте не было дыр
                for dx in [-0.33, 0.0, 0.33] {
                    let x = col as f32 - (w as f32 - 1.0) / 2.0 + dx;
                    let mut z = -DEPTH;
                    while z <= DEPTH {
                        points.push((x, y, z, ch));
                        z += 0.5;
                    }
                }
            }
        }
        let (width, height) = (w + 8, h + 4);
        Scene {
            points,
            width,
            height,
            color,
            cells: vec![(' ', 0.0); width * height],
            zbuf: vec![f32::MAX; width * height],
        }
    }

    pub fn frame(&mut self, angle: f32, info: &[String]) -> String {
        self.cells.fill((' ', 0.0));
        self.zbuf.fill(f32::MAX);
        let (sin, cos) = angle.sin_cos();

        for &(x, y, z, ch) in &self.points {
            // поворот вокруг вертикальной оси + перспектива
            let rx = x * cos - z * sin;
            let rz = x * sin + z * cos;
            let p = CAMERA / (CAMERA + rz);
            let sx = (self.width as f32 / 2.0 + rx * p).floor();
            let sy = (self.height as f32 / 2.0 + y * p).floor();
            if sx < 0.0 || sy < 0.0 || sx >= self.width as f32 || sy >= self.height as f32 {
                continue;
            }
            let i = sy as usize * self.width + sx as usize;
            if rz < self.zbuf[i] {
                self.zbuf[i] = rz;
                let face = z.abs() > DEPTH - 0.25;
                self.cells[i] = if face {
                    (ch, 0.45 + 0.55 * cos.abs())
                } else {
                    (':', 0.2 + 0.3 * sin.abs())
                };
            }
        }

        let (r, g, b) = self.color;
        let mut out = String::new();
        let rows = self.height.max(info.len() + 2);
        for row in 0..rows {
            for col in 0..self.width {
                match (row < self.height).then(|| self.cells[row * self.width + col]) {
                    Some((ch, light)) if ch != ' ' => {
                        let s = |c: u8| (c as f32 * light) as u8;
                        let _ = write!(out, "\x1b[38;2;{};{};{}m{ch}", s(r), s(g), s(b));
                    }
                    _ => out.push(' '),
                }
            }
            out.push_str("\x1b[0m   ");
            if let Some(line) = row.checked_sub(2).and_then(|i| info.get(i)) {
                if let Some((key, val)) = line.split_once(": ") {
                    let _ = write!(out, "\x1b[1;38;2;{r};{g};{b}m{key}\x1b[0m: {val}");
                } else {
                    let _ = write!(out, "\x1b[1m{line}\x1b[0m");
                }
            }
            out.push_str("\x1b[K\n");
        }
        out
    }
}
