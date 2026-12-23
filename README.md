# spinfetch

I wanted a fetch tool where the logo actually spins, so here it is.

It's like neofetch/fastfetch, but your distro's logo rotates in 3D in the terminal. Written in Rust, no external crates.

## Requirements

- Linux
- Rust
- fastfetch (I grab the logo from it, without it you just get a spinning ring)

## Install

```bash
git clone https://github.com/noxis668/spinfetch
cd spinfetch
cargo install --path .
```

Then run `spinfetch`. Press any key to quit.

If you want your own ASCII art instead:

```bash
spinfetch logo.txt
```

## Notes

- package count only works with pacman for now
- no Windows or macOS support

It's an early version, so if something looks broken, open an issue.
