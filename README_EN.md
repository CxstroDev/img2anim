<p align="center">
  <a href="README.md">🇪🇸 Español</a> | <b>🇬🇧 English</b>
</p>

# img2anim

> Turn any static image into a real-time whiteboard drawing animation — 100% offline, CPU-optimized, and cross-platform.

[![License](https://img.shields.io/badge/license-Apache%202.0-blue.svg)](LICENSE)
[![Made with Rust](https://img.shields.io/badge/backend-Rust-orange.svg)](https://www.rust-lang.org/)
[![Made with Tauri](https://img.shields.io/badge/framework-Tauri%202-24C8DB.svg)](https://tauri.app/)
[![Platform](https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-lightgrey.svg)]()

**img2anim** is a lightweight desktop application that transforms a static image into a smooth "drawing" animation — as if a pen were sketching the outlines and then filling in the colors in real time. No cloud, no GPU required, no trackers. Just your CPU and a pen.

<!-- 
  🎬 Add a preview GIF here after your first release. 
  Example: ![Demo](docs/demo.gif)
-->

---

## ✨ Features

- 🖊️ **Realistic sketch effect** — the pen traces the image's contours first, then fills the interior with an organic flood-fill animation.
- 🎨 **Color or black & white** — keep the original colors of your image or render it as pure ink.
- 💾 **Multiple export formats** — GIF, MP4 (H.264), and WebM (VP9).
- ⚡ **CPU-first performance** — the pipeline is parallelized with `rayon`, so it takes advantage of every core you have.
- 📴 **100% offline** — no internet, no accounts, no telemetry.
- 🖥️ **Cross-platform** — Windows (primary), macOS, and Linux supported via Tauri.
- 🎯 **Real-time preview** — see the generated animation inside the app before saving.

---

## 🖼️ How It Works

The animation pipeline is entirely written in **Rust** and runs natively:

1. **Load & flatten** — the image is loaded, resized to a maximum dimension, and any transparency is flattened over a white background.
2. **Binarize** — each pixel is classified as "ink" or "paper" using a configurable threshold (with optional inversion).
3. **Split edges vs. interior** — pixels on the contour are separated from the solid interior using an 8-neighborhood check.
4. **Order the sketch** — the pen traces the edges using a **nearest-neighbor path**, giving an organic "hand-drawn" feel.
5. **Order the fill** — the interior is filled using a **BFS flood-fill**, creating a natural spiral expansion from the center of each region.
6. **Render frames** — for each frame, a rotated SVG pen sprite is overlaid on top of the pixel buffer with alpha blending.
7. **Encode** — frames are streamed to `gif` (native) or `ffmpeg` (for MP4/WebM).

The whole process runs in parallel and never blocks the UI thread.

---

## 🚀 Installation

### Pre-built binaries

> Coming soon — check the [Releases](https://github.com/TU_USUARIO/img2anim/releases) page.

### Build from source

#### Requirements

- [Rust](https://www.rust-lang.org/tools/install) (stable, `x86_64-pc-windows-msvc` toolchain on Windows)
- [Node.js 18+](https://nodejs.org/)
- [Visual Studio C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) (Windows only)
- [FFmpeg](https://www.gyan.dev/ffmpeg/builds/) *(optional — only needed for MP4/WebM export; GIF works out of the box)*

#### Steps

```bash
# 1. Clone the repository
git clone https://github.com/TU_USUARIO/img2anim.git
cd img2anim

# 2. Install frontend dependencies
npm install

# 3. Run in development mode
npm run tauri dev

# 4. Build a production executable
npm run tauri build
```

The generated installer will be inside src-tauri/target/release/bundle/.

A note about the pen sprite
The pen is rendered from an SVG file located at src-tauri/pen.svg. You can swap it with any SVG of your choice — the app will automatically render it at 36 different angles to match the drawing direction.

If the file is missing, the app falls back to a simple orange circle marker.

---

## 🎮 Usage

Select an image — click "Seleccionar imagen…" and choose a PNG, JPG, BMP, or WebP file.

Choose a format — GIF (small, universally compatible), MP4 (best quality), or WebM (best compression).

Adjust the parameters (optional — defaults work for most images):

Parameter	Description
FPS	Frames per second of the animation (5–60).
Duration	Total seconds of the animation. Increase for high-detail images.
Threshold	Brightness cutoff (0–255) between "ink" and "paper".
Invert	Flip ink/paper — useful for light drawings on dark backgrounds.
Use original color	Renders the animation with the source image's real colors.
Max size	Maximum dimension in pixels — smaller = faster generation.
Hold final	Seconds the finished image stays on screen before looping.
Seed	Noise seed (reserved for future animation styles).
Generate — the progress bar shows the real-time status of the pipeline.

Preview — the finished animation plays directly inside the app.

Save as… — export to any location on your disk.

---

## 🧱 Tech Stack

Layer	Technology
Desktop framework	Tauri 2
Backend	Rust (image, gif, rayon, resvg, tiny-skia)
Frontend	TypeScript + Vite (Vanilla)
Video encoding	ffmpeg (external, optional)
🗺️ Roadmap
☑ Basic sketch + fill animation
☑ Multi-format export (GIF / MP4 / WebM)
☑ Color mode
☑ Custom pen sprite (SVG)
☑ Remember last-used directories
□ Presets: "Fast / Balanced / High Quality"
□ Auto-download FFmpeg on first use
□ Batch processing
□ Custom pen size and trail color
□ Spanish / English localization

---

## 🤝 Contributing

Pull requests, bug reports, and feature suggestions are welcome.

Fork the repository.

Create a feature branch: git checkout -b feat/my-feature.

Commit your changes: git commit -m "feat: add my feature".

Push: git push origin feat/my-feature.

Open a Pull Request.

Please follow Conventional Commits for commit messages.

---

## 📄 License

Licensed under the Apache License 2.0 — see the LICENSE file for details.

You are free to use, modify, and distribute this software, including for commercial purposes, as long as you preserve the copyright notice and license text.

---
## 🙏 Acknowledgements

The original inspiration comes from daslearning-org/image-to-animation-offline.

The pen SVG was custom-made for this project.

Built with the incredible Tauri, Rust, and image-rs ecosystems.

---
## <p align="center"> Made with 🦀 and a very patient pen. </p>