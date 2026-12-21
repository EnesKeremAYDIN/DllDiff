# DllDiff release verification

## Scope

DllDiff 1.0.0 is a Windows x64 desktop application for static PE comparison. Selected DLLs are read as data and are never executed.

## Verification

- Rust formatting and Clippy checks passed.
- All 26 automated tests passed, including UI layout, keyboard navigation, selection and filtering tests.
- Headless layouts were checked at 760×520, 1024×768, 1180×780, 1920×1080 and 2560×1440 in both themes.
- DPI scaling at 100%, 125% and 150% was simulated in headless tests.
- The Windows x64 release build and responsive-window smoke test passed.
- The executable SHA-256 was verified against the packaged checksum.

## Limitations

Native DPI changes, every graphics driver and Windows 11 were not independently verified. Static PE inspection cannot establish ABI compatibility. The portable executable is unsigned. See the README for additional limitations.

## Rebuild

Run `.\scripts\build-release.ps1` on Windows with the Rust MSVC toolchain and Visual Studio C++ Build Tools installed.