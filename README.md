# Orbit Browser

A small Linux browser built with Rust, GTK and WebKit.

## How to run

1. Unzip the folder.
2. Open a terminal inside the folder.
3. Run:

   ```bash
   ./run.sh
   ```

   If it says "permission denied", use `bash run.sh` instead.

`run.sh` does everything:

- checks the system libraries (GTK, WebKitGTK, libsoup, compiler) and installs only the missing ones
- checks Rust and installs it only if missing
- builds and starts the browser

If everything is already installed, it goes straight to running.

The first run takes a few minutes because it compiles the project. Later runs are fast.

## Supported systems

Ubuntu / Debian, Fedora, Arch (and similar). It asks for your sudo password only when something needs installing.

## Features

- Tabs, new tab page, light and dark theme
- Developer mode (right-click, Inspect Element)
- Blocked site page
- Settings, Bookmarks (star button) and History

Bookmarks and history are saved in `~/.orbit_bookmarks.json` and `~/.orbit_history.json`.

## Notes

The `libsoup-WARNING ... database is locked` lines in the terminal are harmless.
