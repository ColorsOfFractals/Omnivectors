# Third-party attribution

Omnivectors uses open-source libraries and technologies.

## Vendored egui

- Project: egui
- Version: 0.37.0
- Upstream: https://github.com/emilk/egui
- Upstream commit: 841a328ba2dd8f6996beb7189ebb7fc00e668a2a
- License: MIT OR Apache-2.0

The vendored copy contains local modifications for the
Omnivectors gradient scrollbar, known as Omni Scroll.

The original upstream license documents are retained at:

- vendor/egui/LICENSE-MIT
- vendor/egui/LICENSE-APACHE

## Additional dependencies

Omnivectors uses wgpu, winit, CPAL, RustFFT, bytemuck,
pollster, image, winres and their transitive dependencies.

Dependency versions are recorded in Cargo.lock.

Third-party components remain subject to their respective
license terms. The Omnivectors MIT license does not replace
those terms.

Portable release packages include a dependency license
inventory and collected third-party license documents.
