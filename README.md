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

The original gallery and [SlintTh](theme/LICENSE) code use [BSD-3-Clause](LICENSE). The desktop application integrates Slint 1.18.1 under [Slint Royalty-Free 2.0](https://slint.dev/legal/royalty-free/). **Help → About** displays the standard `AboutSlint` widget.

Build the SDK locally. Distribute the application with the gallery and theme BSD notices, [theme modification notice](theme/NOTICE) and applicable dependency notices. Preserve upstream notices. Do not publish the prepared SDK or expose Slint APIs under these terms. See [theme distribution instructions](theme/README.md#licensing-and-distribution).

![About page with the Made with Slint badge](docs/gallery/about.png)
