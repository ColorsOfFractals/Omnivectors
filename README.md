<p align="center">
  <img src="assets/Omnivectors_Icon.png" width="180" alt="Omnivectors">
</p>

<h1 align="center">Omnivectors</h1>

<p align="center">
  <i>A little universe of everything.</i>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Version-0.1.1-blue">
  <img src="https://img.shields.io/badge/Platform-Windows%20x64-purple">
  <img src="https://img.shields.io/badge/License-MIT-green">
  <img src="https://img.shields.io/badge/Engine-Rust%20%2B%20wgpu-orange">
</p>

## What is Omnivectors?

Omnivectors is an interactive, GPU-powered visual synthesizer
built around mathematics, geometry, color, movement and music.

Part visualizer, part creative playground, part little universe.

Explore procedural worlds, discover unfamiliar mathematical forms,
experiment with visual parameters, and experience your favorite
music through a different lens.

## Features

- 31 procedural visual worlds
- 8 animated interface themes
- Real-time GPU rendering and live previews
- Interactive visual synthesis controls
- Procedural seed variations
- Temporal feedback and trails
- Optional system audio modulation
- Fullscreen immersion
- Portable Windows application

## The Vector Workshop

Choose a world and make it your own.

Adjust speed, color, intensity, distortion, symmetry, scale,
rotation, complexity and glow. Combine these parameters with
temporal feedback and audio modulation to create new variations.

Explore geometric, cosmic, organic, digital and mathematical
visual environments, including Tesseract, Metatron, Mandelbrot,
Lissajous, Chladni, Nebula and Strange Attractor.

The visual worlds are artistic interpretations of their
underlying concepts, rather than scientific simulations.

## Getting started

Visit the GitHub Releases section for portable builds when available.

Extract the Windows x64 archive and launch Omnivectors.exe.

No installer is required.

## Controls

| Input | Action |
| --- | --- |
| Click | Enter the Workshop from the introduction |
| F11 | Toggle fullscreen |
| Tab | Pin or unpin immersion controls |
| Space | Generate another variation |
| Escape | Return to the Workshop from immersion |

## Audio modulation

Omnivectors can analyze system audio locally through WASAPI
loopback capture.

Bass, midrange, treble and overall signal intensity influence
different visual parameters.

Audio is not recorded to disk. Audio modulation is optional.
Once initialized, the audio capture worker remains active
until the application exits.

## Building from source

Requirements:

- Windows x64
- Rust and Cargo
- Microsoft C++ Build Tools and Windows SDK
- Compatible graphics hardware and drivers

Build:

    cargo build --release --locked --bin omnivectors

Run:

    .\target\release\omnivectors.exe

Run the regression tests:

    cargo test --locked

## Technology

- Rust
- wgpu
- WGSL
- egui
- winit
- CPAL
- RustFFT

Omnivectors includes a locally modified version of egui for
its custom gradient scrollbar presentation.

See THIRD-PARTY.md for attribution.

## Why Omnivectors exists

Mathematics, music, geometry and color are fascinating things.

Omnivectors brings them together in a playful, interactive
environment designed around curiosity and exploration.

This project was developed through an iterative collaboration
between a human creator and artificial intelligence, combining
creative direction, software experimentation, technical
troubleshooting and real-world testing.

Omnivectors does not claim to invent the mathematical or artistic
concepts it explores. Its purpose is to make those concepts
accessible, expressive and enjoyable.

Explore something unfamiliar.
Put on your favorite music.
Turn some knobs.
Discover something beautiful.

## Development status

Version 0.1.0 is an experimental initial release.

Development testing was performed on Windows 11 with an
NVIDIA RTX 4060. Other hardware configurations remain unverified.

## License

Omnivectors project code is released under the MIT License.

Third-party components retain their respective licenses.

---

<p align="center">
  <i>A little universe of everything.</i>
</p>

## Optional Start Menu Integration

Beginning with portable package v0.1.1, Omnivectors includes
`Create Start Menu Shortcut.bat`.

1. Extract the portable archive.
2. Move the folder to its permanent location.
3. Run the batch file and confirm shortcut creation.
4. Search for Omnivectors in the Windows Start Menu.

No administrator privileges or installer are required.
If the application folder moves, run the batch file again.

Version 0.1.1 is a packaging-only update.
The underlying application executable remains unchanged
from v0.1.0.
