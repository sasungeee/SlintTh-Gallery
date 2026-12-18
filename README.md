# SlintTh Gallery

A Linux desktop application for previewing a SlintTh configuration on standard Slint widgets. The first three tabs show enabled and disabled controls, interactive states, and data widgets. Use the mouse or keyboard to compare hover, press, selection and focus.

![Gallery showing enabled and disabled widgets](docs/gallery/controls.png)

## Download and run

Install Git, Python 3.12+, Rust 1.92+ and the Linux windowing dependencies for Slint's winit backend. Clone with submodules to fetch the exact theme revision used by this application:

```sh
git clone --recurse-submodules https://github.com/sasungeee/SlintTh-Gallery.git
cd SlintTh-Gallery
python3 theme/tools/prepare.py
cargo run --locked
```

For an existing clone, run `git submodule update --init` before preparing the SDK. Preparation downloads checksum-verified Slint 1.18.1 sources or uses the Cargo cache. Subsequent launches only need `cargo run --locked`. To integrate the theme into another application, see the [SlintTh theme repository](https://github.com/sasungeee/SlintTh).

## Preview your configuration

The gallery reads `~/.config/SlintTh/config.toml` on startup, or `$XDG_CONFIG_HOME/SlintTh/config.toml` when an absolute XDG path is set. To experiment in a directory dedicated to the gallery:

```sh
mkdir -p build/preview/SlintTh
cp -i examples/config.toml build/preview/SlintTh/config.toml
XDG_CONFIG_HOME="$PWD/build/preview" cargo run --locked
```

Edit the preview copy, close the window, then rerun the last command. Both examples use the same keys and values. Only global settings are active initially. [English config](examples/config.toml) · [Russian config](examples/config.ru.toml)

For example, uncomment `[widgets.TabWidget]`, set `tab-detached = true`, `selected-radius = 16` and `inactive-radius = 0`, then switch pages to see the rounded outline move with the selection.

## Development

The Rust entry point is in `src/main.rs`. Edit `ui/gallery.slint` to change the layout and run `cargo test --locked` to render the gallery headlessly and exercise widget interactions. The `theme/` submodule pins the SDK source. When updating that dependency, refresh both TOML examples from `theme/examples/` and rebuild its SDK in a fresh directory.

## License

SlintTh Gallery, including its source code, is licensed under [GPL-3.0-only](LICENSE). The application uses [SlintTh](theme/README.md#licensing-and-distribution) and Slint 1.18.1 under GPLv3. **Help → About** displays the copyright, license and warranty notice.

Include the GPL, the [historical BSD notices](LICENSE-BSD-3-Clause), [theme notices](theme/NOTICE) and applicable dependency notices with releases. Offer complete corresponding source alongside binary downloads, including the pinned theme submodule, SDK sources, dependencies and build scripts.

![Gallery copyright and GPLv3 notice](docs/gallery/about.png)
