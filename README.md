# fetch-craft

Interactive TUI for customizing fastfetch configuration with live preview.

<!-- demo gif -->

## Features

- **Live preview** – see the output of `fastfetch` update in real time as you edit
- **Module management** – toggle modules on/off, reorder with `u`/`d`, or toggle all with `a`
- **Logo selector** – pick from built-in ASCII presets or load a custom logo from a file
- **Color picker** – per-module key and value colors from a 256-color grid navigable with arrow keys
- **Appearance settings** – configurable separator, padding, and per-module alignment
- **Presets** – save, load, delete, export, and import named configurations, plus a random preset mode
- **XDG compliance** – reads from and writes to `$XDG_CONFIG_HOME/fastfetch/config.jsonc`

## Requirements

- Rust 1.70+ (to build from source)
- [fastfetch](https://github.com/fastfetch-cli/fastfetch) >= 2.0 installed and available in `$PATH`

## Installation

### From source

```bash
git clone https://github.com/your-username/fetch-craft.git
cd fetch-craft
cargo install --path .
```

Or use the install script:

```bash
chmod +x install.sh
./install.sh
```

The binary is placed in `~/.local/bin`. Make sure that directory is in your `$PATH`.

## Usage

```bash
fetch-craft
```

Navigate with **Tab** between panels. The preview panel on the right shows the real output of `fastfetch` using your current settings.

### Keybindings

| Key | Action |
|---|---|
| `Tab` / `Shift+Tab` | Next / previous panel |
| `j` / `k` or `↑` / `↓` | Move selection in list |
| `Space` | Toggle module on/off |
| `d` / `u` | Move module down / up |
| `a` | Toggle all modules |
| `c` / `v` | Edit key / value color of selected module |
| `A` (Shift+a) | Cycle alignment (Left → Center → Right) |
| `←` / `→` or `h` / `l` | Cycle logo, separator, or adjust padding |
| `Enter` | Confirm (load preset, select color) |
| `s` | Save configuration to disk |
| `p` | Go to Presets panel |
| `L` (Shift+l) | Load selected preset |
| `D` (Shift+d) | Delete selected preset |
| `E` (Shift+e) | Export preset to file |
| `I` (Shift+i) | Import preset from file |
| `r` | Load random preset |
| `q` | Quit (with confirmation if there are unsaved changes) |
| `Q` (Shift+q) | Force quit (skip confirmation) |
| `Esc` | Cancel / close dialog |

## Configuration

fetch-craft reads and writes your fastfetch configuration at:

```
$XDG_CONFIG_HOME/fastfetch/config.jsonc
```

Which defaults to:

```
~/.config/fastfetch/config.jsonc
```

The editor works on a temporary copy. Changes are only written to disk when you press `s`. If you quit without saving (`q`), you will be prompted to confirm.

### Presets

Presets are stored at:

```
$XDG_CONFIG_HOME/fetch-craft/presets.json
```

- **Save** (`s` in the Presets panel): name the current config and store it as a preset
- **Load** (`L` or `Enter`): apply a preset's modules, colors, and display settings
- **Export** (`E`): write a preset as a standalone `.json` file
- **Import** (`I`): load a `.json` config file as a new preset
- **Delete** (`D`): remove a preset from the store
- **Random** (`r`): apply a random preset from the store

## Project structure

```
fetch-craft/
├── Cargo.toml
├── install.sh
├── uninstall.sh
├── README.md
└── src/
    ├── main.rs          # Entry point, event loop, keybindings
    ├── app.rs           # Application state and logic
    ├── ui.rs            # Ratatui layout and rendering
    ├── config.rs        # Fastfetch config parsing and serialization
    ├── modules.rs       # Module list with toggle, reorder, alignment
    ├── colors.rs        # 256-color palette and color picker state
    ├── preview.rs       # Fastfetch subprocess management
    └── presets.rs       # Preset CRUD and persistence
```

## Contributing

Issues and pull requests are welcome. If you are adding a feature, consider:

- Keeping the dependency tree lean: prefer standard library solutions over external crates
- Adding unit tests for new parsing or validation logic
- Testing with the latest stable fastfetch

## License

MIT
