# File Manager

A modern, native file manager built with Rust and [GPUI](https://gpui.rs/), featuring a Windows 11-inspired dark theme and responsive UI.

![Rust](https://img.shields.io/badge/Rust-1.70+-orange?logo=rust)
![Platform](https://img.shields.io/badge/Platform-Windows-blue?logo=windows)
![License](https://img.shields.io/badge/License-MIT-green)

## Features

- **Modern Dark Theme** — Windows 11-inspired design with custom client-side decorations
- **Dual View Modes** — Switch between simple list and detailed views
- **Smart Navigation** — Breadcrumb navigation, back/forward history, and quick access sidebar
- **Drive Detection** — Automatic detection of local, removable, network, and CD/ROM drives
- **Quick Access** — Sidebar with common locations (Desktop, Documents, Downloads, etc.)
- **Recently Used** — Track and quickly access recently visited folders
- **File Operations** — Copy, cut, paste, and delete files with clipboard support
- **Sortable Columns** — Sort by name, type, size, or modification date
- **File Type Icons** — Recognizes 50+ file extensions with appropriate icons
- **Collapsible Sidebar** — Maximize content area when needed

## Getting Started

### Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) 1.70 or later
- Windows 10/11 (uses Windows-specific APIs for drive detection)

### Installation

1. Clone the repository:
   ```bash
   git clone https://github.com/yourusername/filemanager.git
   cd filemanager
   ```

2. Build and run:
   ```bash
   cargo run --release
   ```

> [!TIP]
> The release build is significantly faster due to optimizations. For development, use `cargo run` without the `--release` flag.

## Usage

### Navigation

| Action | Method |
|--------|--------|
| Open folder | Double-click or Enter |
| Go back | Click ← or Alt+Left |
| Go forward | Click → or Alt+Right |
| Go up | Click ↑ or Backspace |
| Refresh | Click ↻ or F5 |

### Selection

- **Single select** — Click on a file or folder
- **Multi-select** — Ctrl+Click to toggle selection
- **Open file** — Double-click to open with default application

### View Modes

- **List View** — Compact view showing only names
- **Details View** — Full view with name, type, size, and modified date

## Architecture

```
src/
├── main.rs          # Application entry point
├── app.rs           # Main FileManager component and state
├── fs/
│   ├── mod.rs       # File system operations and drive detection
│   └── icons.rs     # Segoe MDL2 Assets icon mappings
└── ui/
    ├── mod.rs       # UI module exports
    ├── theme.rs     # Color theme definitions
    ├── toolbar.rs   # Toolbar component
    ├── sidebar.rs   # Sidebar component
    └── file_list.rs # File list component
```

## Dependencies

| Crate | Purpose |
|-------|---------|
| [gpui](https://crates.io/crates/gpui) | Native UI framework |
| [chrono](https://crates.io/crates/chrono) | Date/time formatting |
| [trash](https://crates.io/crates/trash) | Safe file deletion (recycle bin) |
| [open](https://crates.io/crates/open) | Open files with default application |
| [dirs-next](https://crates.io/crates/dirs-next) | Standard directory paths |
| [windows-sys](https://crates.io/crates/windows-sys) | Windows API bindings |

## Building

```bash
# Debug build
cargo build

# Release build (optimized)
cargo build --release
```

The release build includes:
- Link-time optimization (LTO)
- Symbol stripping
- Maximum optimization level

## Troubleshooting

### Icons not displaying correctly

This application uses the **Segoe MDL2 Assets** font for icons, which is included with Windows 10/11. If icons appear as boxes or question marks:

1. Verify the font is installed: Search for "Segoe MDL2 Assets" in Windows Settings > Fonts
2. If missing, the font can be restored by running `sfc /scannow` in an elevated command prompt

### Application won't start

Ensure you have the latest Visual C++ Redistributable installed. GPUI requires certain Windows runtime components.

## Resources

- [GPUI Documentation](https://gpui.rs/)
- [Segoe MDL2 Assets Icons](https://docs.microsoft.com/en-us/windows/apps/design/style/segoe-ui-symbol-font)
- [Rust Book](https://doc.rust-lang.org/book/)
