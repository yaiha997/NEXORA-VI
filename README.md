# NEXORA VI

**Visual fidelity. Measured performance. No shortcuts.**

An experimental Windows x64 / Direct3D 12 compatibility-layer research project maintained by [yaiha997](https://github.com/yaiha997). Built on FurrVI HIGH and the GPL-licensed VIctory community. Not affiliated with Rockstar Games, AMD or NVIDIA.

## Project identity

NEXORA VI aims to improve image correctness, terrain, reflections, frame pacing and stability through small, reproducible integrations. The target is 30+ **rendered** FPS on RTX 3080 Ti, with optional AMD FSR 3 2X for displayed frames. This is a target, not a benchmark result.

## Experimental milestone 0.2

- BC7 texture dictionary correction, ocean height-map read-back and reflection grain correction.
- 43 format tests passed; optimized build and 1440p DLAA/FSR startup smoke test passed.
- [Graphics 0.2 verification and limitations](docs/fusion/GRAPHICS-0.2.md)

## Experimental milestone 0.1

- AMD FSR 3 frame generation integration from upstream commit `29d8dbf`.
- Small texture freshness: `71add4c`.
- Terrain page-table host copies: `cfa18bf`.
- Mirror depth synchronization: `7da5c9d`.
- Rust type check and optimized release build passed. Visual quality, full-map stability and 30+ rendered FPS remain unverified.

## Build

Windows, Rust/MSVC toolchain, Direct3D 12. From the source directory:

```powershell
cargo build --release --locked -p victory
```

Use only lawfully obtained title files. No game files, saves, GPU SDK binaries, credentials or generated shader cache belong in this repository. Install the required vendor runtimes separately under their respective licenses.

## Engineering and attribution

- [Candidate review (20 repositories)](docs/fusion/candidate-readme-review.csv)
- [Integration status](docs/fusion/INTEGRATION.md)
- [Original FurrVI/VIctory documentation](docs/fusion/upstream-readme.md)
- [FurrVI HIGH](https://github.com/furrVIco/furrVI-high) v1.0.3, based on [VIctory-NVIDIA](https://github.com/trustno1-coder/VIctory-NVIDIA) `d12eb1b23da4cad2f551a3dd49e82a87e564122a`.
- The texture, terrain and mirror patches were sourced through [VIctory-Neo](https://github.com/KyleS98/VIctory-Neo). Original commit authors are retained in Git history.

Distributed under [GPL-3.0-or-later](LICENSE). Existing copyright and licensing notices remain in force. This is an independent derivative, not an official game port.