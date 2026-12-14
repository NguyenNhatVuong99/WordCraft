# Visual regression — UDA Quest

This is the comparison stage, not an automated application driver yet.

1. Install dependencies: `py -m pip install -r tools/visual/requirements.txt`.
2. Prepare reference crops from docs/uda-quest/design, named 01.png through 11.png in tests/visual/reference. Exclude mockup annotations and presentation-board margins. Document crop coordinates and DPI; never resize captures to force a match.
3. Capture corresponding actual UI regions at the same size and DPI into tests/visual/actual. Logo and design-system references require dedicated component views; do not compare an entire design board with an application window.
4. Run VISUAL_TEST.bat. Missing files and dimension mismatches fail. Reports, amplified differences and overlays are written to tests/visual/diff.
5. Inspect each region and functional behavior manually. SSIM alone is not acceptance.

Next: implement a deterministic debug-only scene driver and capture harness using the existing egui integration. Do not fabricate production scores or XP. Do not mark visual acceptance until actual screenshots exist.
