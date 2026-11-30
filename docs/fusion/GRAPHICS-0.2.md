# NEXORA VI 0.2 - graphics correctness

Date: 2026-11-30. Three upstream patches integrated with original commit authors preserved:

| Upstream commit | Change | Scope |
|---|---|---|
| `bc76eb8` | BCPack BC7 dictionary index correction | Texture decoding |
| `a231183` | Ocean height map tiled read-back for each console | Water geometry data |
| `e2d7854` | No sky for reflection rays which miss geometry | Floor grain / reflection correctness |

The commits were sourced through [VIctory-Neo](https://github.com/KyleS98/VIctory-Neo); the ocean patch credits [DoubleGhosty/cool_fox](https://github.com/DoubleGhosty/cool_fox). Tested on Windows with RTX 3080 Ti. `cargo check --locked --offline -p victory`, `cargo test --locked --offline -p victory-formats --lib` (43 passed, 0 failed, 5 ignored), and optimized `cargo build --release --locked --offline -p victory` all succeeded with warnings. `git diff --check` succeeded.

Runtime smoke test: Series X, 1440p, DLAA (native AA, no intended upscaling), FSR 3 2X, fullscreen. Log confirmed NVIDIA Streamline mode DLAA, signed AMD DLLs loaded and a 2560x1440 interpolation swapchain; the game window responded. A subsequent DLAA dispatch logged render=[2560, 1440] and output=[2560, 1440], confirming a native-resolution dispatch. Earlier startup samples reported zero active FSR-generated presents; successful initialization is not proof of active generation. The first complex scene had 1,188 pipelines being made and severe cold-cache stutter. This does not establish full-map visual correctness, 30+ rendered FPS or hardware DXR. Ray tracing remains off in this candidate. Full water tiled-light shader fixes and BRDF changes do not directly apply to this base and were deferred; no claim of a fully fixed sea. The previous runtime and data were left untouched.

Next regression targets: same saved scene, asphalt/road markings, terrain transitions, daylight, water/waves and reflections; compare frametimes and missing draws before promoting further GPU changes.