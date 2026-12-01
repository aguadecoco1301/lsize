# lsize

A fast, colorful directory size analyzer written in Rust. Lists files and directories with their sizes, recursively calculating directory sizes.

## Features

- **Recursive directory size calculation** — Shows the total size of directories including all nested contents
- **Color-coded output** — Directories in blue, files in default terminal color
- **Human-readable sizes** — Uses binary units (KiB, MiB, GiB, etc.)
- **Sorted output** — Directories first, then by size (largest first)
- **Cross-platform** — Works on Linux, macOS, and Windows

## Installation

### From Source

```bash
git clone https://github.com/aguadecoco1301/lsize.git
cd lsize
cargo install --path .
```

### Requirements

- Rust 1.75+ (2024 edition)

## Usage

```bash
# Analyze current directory
lsize

# Analyze specific directory
lsize /path/to/directory
lsize ~/Documents
```

## Output Example

```text
/home/user/projects
TOTAL               162.02 MiB

NAME                      SIZE
target/             161.99 MiB
.git/                32.13 KiB
src/                  2.88 KiB
README.md             2.01 KiB
Cargo.lock            1.23 KiB
Cargo.toml               114 B
.gitignore                 8 B
```

- **Blue entries** = directories (with trailing `/`)
- **White entries** = files
- Sizes shown in binary units (B, KiB, MiB, GiB, TiB)
- Sorted: directories first, then by size descending

## How It Works

1. Reads the specified directory (or current directory by default)
2. For each entry:
   - **Files**: Uses `metadata().len()` for instant size
   - **Directories**: Recursively traverses and sums all file sizes
3. Sorts results: directories first, then by size (largest first)
4. Prints formatted table with total at the top

## TODO

- [ ] **Loading spinner** — Show a spinner/animation while scanning directories so users know work is happening
- [ ] **Directory cache** — Cache computed directory sizes to avoid re-scanning the same directories on subsequent runs or when navigating back

## Contributing

Contributions welcome! Please open a **Issue** or **PR** (pull request) for:
- Bug fixes
- Feature requests (open an issue or PR with your idea)
- Performance improvements
- Documentation updates

## License

MIT License — see [LICENSE](LICENSE) for details.
