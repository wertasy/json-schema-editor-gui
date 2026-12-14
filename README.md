# jse-gui

[Native Shell](https://nsh.dev) windowed front end for the
[jse](https://github.com/wertasy/json-schema-editor-rs) schema-driven
configuration editor: a schema-driven field list with in-place sheets
(strings, enums, numbers, booleans, raw values, arrays, oneOf), the same
validation and atomic saves as the terminal editor — over a headless
terminal `App` driven through its own key dispatcher, so editing semantics
match the terminal UI by construction.

The editor core (model, parsing, schema handling, validation) lives in the
[`json-schema-editor`](https://github.com/wertasy/json-schema-editor-rs)
crate; this repository is only the windowed front end.

## Platforms

Linux (GTK 4), Windows, macOS, Android (APK), iOS (device package and
Simulator app). CI builds and publishes all of them on `v*` tags.

## Building

```sh
cargo build --release          # desktop binary: target/release/jse-gui
nsh package --target android   # or linux/windows/macos/ios — packaged apps
```

Linux needs GTK 4.14+ development packages and clang; Android needs the
SDK/NDK and a JDK; iOS/macOS need Xcode. The Native Shell CLI (`nsh`,
pinned `v0.7.0` in CI) assembles the packages; `nsh.json` points it at
this crate.

## Usage

The binary takes the same CLI as the terminal editor:

```sh
jse-gui [-s schema] config.(json|jsonc|yaml|yml|toml)
```

Without arguments it starts at the open screen: type a config path and
press Open, or press **Browse…** to pick the file with the system's picker
(the open dialog on the desktops, the document picker on Android). A picked
file is copied into the app's data directory and the copy is what edits and
saves; a config whose schema pointer cannot resolve opens schema-less with
a notice.

The Android back button/gesture closes the open sheet, pops one menu level,
and asks for confirmation on unsaved changes.
