# zellij-colorful

A small Zellij plugin that assigns a random dark background color to each new terminal pane.

It is intended to exercise the `set_pane_color` plugin API.

![zellij-colorful in action](zellij-colorful.png)

## Setup (until PR #4737 is merged)

This plugin requires the `set_pane_color` API from
[PR #4737](https://github.com/zellij-org/zellij/pull/4737).
Until that PR is merged, you need to build both zellij and this plugin
from source. Here's how:

### 1. Install prerequisites

- Rust toolchain: https://rustup.rs
- wasm32 target: `rustup target add wasm32-wasip1`
- protoc: https://github.com/protocolbuffers/protobuf#protobuf-compiler-installation

### 2. Clone and build zellij from the PR branch

```bash
git clone https://github.com/karlbunch/zellij.git
cd zellij
git checkout feat/pane-background-color
cargo xtask install /usr/local/bin/zellij
cd ..
```

### 3. Clone and build this plugin

The plugin must be cloned alongside the zellij directory (it uses a
relative path to `zellij-tile`):

```bash
git clone https://github.com/karlbunch/zellij-colorful.git
cd zellij-colorful
cargo build --release --target wasm32-wasip1
```

Output: `target/wasm32-wasip1/release/zellij-colorful.wasm`

## Install

```bash
mkdir -p ~/.config/zellij
cp target/wasm32-wasip1/release/zellij-colorful.wasm ~/.config/zellij/zellij-colorful.wasm
```

## Configure Zellij

Add a plugin alias in `~/.config/zellij/config.kdl`:

```kdl
plugins {
    colorful location="file:~/.config/zellij/zellij-colorful.wasm"
}
```

Load it in the background on startup:

```kdl
load_plugins {
    "colorful"
}
```

Restart Zellij after editing config.

## Quick Test Via Layout

This repo includes `test-layout.kdl`:

```bash
zellij --config-dir $PWD --layout ./test-layout.kdl
```

## Behavior

- Subscribes to `PaneUpdate`.
- Tracks pane IDs already processed.
- Colors only terminal panes (skips plugin panes).
- Skips panes that already have `default_bg` set.
- Calls `set_pane_color(PaneId::Terminal(...), None, Some("#RRGGBB"))`.

## Notes

- On first run, Zellij may ask to grant plugin permissions (`ReadApplicationState`, `ChangeApplicationState`).
- The plugin is for testing and uses simple pseudo-random dark color generation.
