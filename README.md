# SegCut

<p align="center">
  <img src="./apps/extension/images/logo-alt.webp" height="100" alt="SegCut logo" />
</p>

<h3 align="center">Cut videos. Keep only what matters.</h3>

<p align="center">
  A fast and lightweight tool for cutting and downloading specific segments from online videos — without manually downloading the entire video.
</p>

<p align="center">
  <a href="https://github.com/madhanmaaz/segcut/releases">Downloads</a> ·
  <a href="https://github.com/madhanmaaz/segcut/issues">Report an Issue</a> ·
  <a href="https://github.com/madhanmaaz/segcut">Source Code</a>
</p>

---

## Overview

SegCut makes it easy to extract the exact parts of online videos you want. Select a video, specify the segments, and let SegCut handle the downloading and processing. No need to download an entire video just to keep a few clips.

## Features

- **Precise clipping** — Select specific start and end times.
- **Segment downloads** — Download multiple video segments independently.
- **Parallel processing** — Download multiple segments concurrently.
- **Progress tracking** — Monitor download progress, speed, and segment status.
- **Lightweight workflow** — Get only the clips you need.
- **Desktop application** — Manage video segment downloads from a dedicated interface.

## Screenshots

<p align="center">
  <img src="./assets/screenshots/extension.webp" alt="SegCut browser extension" width="85%" />
  <br />
  <em>SegCut browser extension</em>
</p>

<p align="center">
  <img src="./assets/screenshots/segcut.webp" alt="SegCut desktop application" width="85%" />
  <br />
  <em>SegCut desktop application</em>
</p>

---

## Installation

### 1. Clone the repository

```bash
git clone https://github.com/madhanmaaz/segcut.git
cd segcut
```

### 2. Install the browser extension

> Note: SegCut is not currently published on the Chrome Web Store. You can install it manually using Chrome's Developer mode.

1. Open Google Chrome.
2. Navigate to `chrome://extensions/`.
3. Enable **Developer mode**.
4. Click **Load unpacked**.
5. Select the `apps/extension/` directory from the cloned repository.
6. Pin SegCut to your browser toolbar.
7. Open a supported video webpage and click the SegCut icon.

### 3. Desktop application

Download the latest available desktop build from:

**[SegCut Releases](https://github.com/madhanmaaz/segcut/releases)**

Extract the downloaded archive and run the application.

If no prebuilt release is available for your platform, you can build it from source using the instructions below.

---

## Build from Source

SegCut's desktop application is written in Rust.

### Requirements

- [Rust](https://www.rust-lang.org/tools/install)
- Cargo
- [FFmpeg](https://ffmpeg.org/) (if not bundled with the application)

### Build

```bash
cd apps/server
cargo build --release
```

The compiled executable will be available in:

```text
target/release/
```

---

## Project Structure

```text
segcut/
├── apps/
│   ├── extension/    # Browser extension
│   └── server/       # Desktop application
├── assets/
│   └── screenshots/  # Project screenshots
└── README.md
```

---

## Contributing

Contributions, bug reports, and feature suggestions are welcome!

1. Fork the repository.
2. Create a feature branch.
3. Make your changes.
4. Submit a pull request.

For bugs or feature requests, please [open an issue](https://github.com/madhanmaaz/segcut/issues).

## License

See the [LICENSE](./LICENSE) file for licensing information.

---

<p align="center">
  <strong>Made with ❤️ by <a href="https://github.com/madhanmaaz">Madhanmaaz</a></strong>
</p>
