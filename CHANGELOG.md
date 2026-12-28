# Changelog

## 1.0.1 — security-hardening candidate (unreleased)

- Show a white braided coiled cable, matching the original USB-C lead, on the keyboard preview; it visibly detaches and RGB goes dark when the keyboard is unplugged. Hardware controls are locked until a validated read; unsaved drafts are preserved.

### Preview

- Slide the main keyboard downward and fade it out over half a second on navigation to Macro or Settings.
- Add local light/dark appearance and six pastel accent presets; redesign dropdowns with matching colors and selection markers.
- Add a short, motion-preference-aware crossfade for major views and option changes, without animating routine clicks or dragging.
- Animate lighting effects in the active Lighting tab. The simulation changes only local preview pixels, not device settings or USB traffic.

### Security and reliability

- Rebuild the standard installer payload from the locked source instead of
  packaging an existing EXE. Remove automatic use of a portable toolchain from TEMP.
- Validate the VID/PID on the opened HID handle before sending feature reports.
- Avoid blocking the UI on a premature USB completion notification.
- Bound popup selection indices, including unexpected device-supplied values.
- Reject silent installation that would bypass the interactive license agreement;
  fail closed if the license scrolling control cannot be monitored.
- Check GDI drawing surface dimensions and allocation failures before accessing
  the pixel buffer; retain the old surface when resizing fails.
- Pin CI actions and the tested Rust/NSIS versions; minimize credential exposure.
- Exercise unattended-install rejection in CI, inspect PE dependencies, and record
  SHA-256 values for test binaries.

The existing UI, RGB, profiles, macro functions, key priority, export/import and
supported device definition remain in place. No firmware update is introduced.
This candidate has not been published or merged. Real-device and interactive
installer regression tests remain release prerequisites.
