# Security policy

DeltaUI is an independent Windows keyboard configuration utility. Please report
suspected vulnerabilities privately to **deltaui.kontakt@gmail.com**. Do not
include account credentials, private macros, full device backups, or other
personal data when a minimal reproduction suffices.

Include the app version, SHA-256 of the affected file, operating system,
device model, symptoms, and reproducible steps. If an antivirus flags a
file, include the engine name, detection label, and report link if available.
Do not assume a detection is a false positive; please do not disable antivirus
protection or run a file merely to investigate a warning.

Use releases obtained from the project's official distribution channel, and
verify the published SHA-256 values. A hash checks integrity against a trusted
reference; it is not a digital signature or a guarantee of safety.

The application handles keyboard events delivered to its own window, including
an explicit, visible macro recording mode. Recording is canceled on focus loss.
The application does not implement a global keyboard hook, a background
keylogger, telemetry, or an online update client. USB traffic is used to
configure supported devices. Exports can contain macros and user-selected
settings; treat them as potentially sensitive.

See [build verification](docs/BUILD_SECURITY.md) and the
[security audit](docs/SECURITY_AUDIT.md) for scope and known limitations.
No response-time commitment or independent security certification is implied.
