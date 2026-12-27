# DeltaUI 1.0.1 — draft release notes (not published)

This candidate improves the reliability and transparency of the build,
installer, device identity checks and input/UI handling. Existing features
remain available, including RGB, assignment, two layers, profiles, macros,
Key Priority and backup/import/export.

- The installer rebuilds the standard application from source before packaging.
- The installer requires interactive license acceptance; unattended install is
  intentionally rejected. Silent uninstall remains supported.
- USB device identity is checked again on the opened handle; unexpected UI
  values and buffer allocation failures are handled more safely.
- CI tests both standard and custom-keyboard configurations and records SHA-256.

**Before publishing:** complete interactive installation/upgrade/uninstall
checks, physical keyboard and Windows 10/11 smoke tests, dependency advisory
review, final signing (if available) and exact published-file checksum generation.
The owner must authorize publishing. Do not label old antivirus detections as
false positives without evidence; re-scan only with the owner's explicit permission.

Proposed assets: `DeltaUI-1.0.1-x64-Setup.exe`,
`DeltaUI-1.0.1-ThirdPartyNotices.zip`, `SHA256SUMS.txt`.
A portable `DeltaUI.exe` may be distributed only if expressly approved.
