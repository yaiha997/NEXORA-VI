# Integration ledger

Status: experimental 0.1, 2026-11-30.

| Change | Source commit | Status |
|---|---|---|
| FSR 3 2X | 29d8dbf | Integrated, check/build passed |
| Texture freshness | 71add4c | Integrated, check/build passed |
| Terrain UAV page-table copies | cfa18bf | Integrated, check/build passed |
| Mirror depth synchronization | 7da5c9d | Integrated, check/build passed |
| Face shader LDS bounds | 5560d1c | Conflicts; not integrated |
| Ambient depth correctness | 9e19f6b | Conflicts; not integrated |
| Render-target aliasing | cb6c0f0 | Missing dependency; not integrated |
| FSR movie gate | 9e61270 | Conflicts; not integrated |
| Mirror lighting | a3af274 | Conflicts; not integrated |
| Hardware DXR | Various candidates | Research only; not integrated |

20 candidate repositories were screened by metadata and README, not all individually built or benchmarked. Candidate claims are not independent measurements. Keep the known-working installation separate. A successful compile is not evidence of full-world correctness. Measure rendered FPS separately from generated FPS; compare the same save, scene, resolution and driver, track median, 1% low, crash count, missing geometry, textures, reflections and VRAM. Do not accept patches solely because a README reports high FPS.