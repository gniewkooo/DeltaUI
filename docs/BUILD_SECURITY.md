# Secure build and verification

## Rebuild on Windows x64

Use a clean checkout of the intended commit, a trusted Rust toolchain, official
Visual Studio C++ Build Tools and Windows SDK (host x64, targets x64 and x86),
and NSIS. The audited CI used Rust 1.101.0 (x86_64-pc-windows-msvc) and NSIS
3.13.0. Commit identity and exact tool versions matter. The scripts use the
toolchain on PATH; they never automatically run an executable from TEMP.
Do not download portable binaries from unknown sources.

From an x64 Native Tools Command Prompt:

```bat
rustc -Vv
cargo -V
cargo fmt --all -- --check
cargo check --locked
cargo clippy --locked --all-targets
cargo test --locked
cargo build --locked --release
cargo check --locked --features custom-keyboard
cargo clippy --locked --all-targets --features custom-keyboard
cargo test --locked --features custom-keyboard
call build-installer.cmd
```

The standard installer always rebuilds without custom-keyboard. The executable is
`bin/DeltaUI.exe`, and the setup is `bin/DeltaUI-Setup.exe`. The latter contains
an x64 application and an x86 NSIS license plugin built into the isolated
`bin/nsis-plugins` directory. Do not distribute that directory separately.
A fresh checkout avoids leftover files in build folders. The output may differ
between builds even for the same source; compare hashes only to the exact
published artifacts, not to an arbitrary rebuild.

The application is a Win32 desktop program without web or .NET runtime.
MSVC builds import VCRUNTIME140.dll; verify launch on a clean Windows 10/11 x64
machine and install the official Microsoft x64 redistributable only if required
and authorized. Do not bundle random copies of DLLs. The installer does not
automatically install that redistributable.

## SHA-256

In PowerShell, from the project root:

```powershell
$files = @('bin/DeltaUI.exe', 'bin/DeltaUI-Setup.exe')
$files | ForEach-Object {
  "$((Get-FileHash -LiteralPath $_ -Algorithm SHA256).Hash.ToLowerInvariant())  $(Split-Path $_ -Leaf)"
} | Set-Content -Encoding ascii bin/SHA256SUMS.txt
Get-Content bin/SHA256SUMS.txt
```

If distributing the setup under the versioned release filename, generate the
manifest after naming and signing the final assets. Compare the downloaded
file's full SHA-256 to a manifest obtained from a trusted distribution channel.
Never use a matching hash as evidence that an untrusted source is harmless.

## Authenticode preparation (not yet executed)

A real, authorized code-signing certificate and Windows SDK SignTool are needed.
Keep private keys out of Git, CI logs and ordinary files. Use the certificate
provider's approved hardware token or signing service and its RFC 3161 timestamp
URL. The example uses a certificate already made available in the user's
certificate store; substitute an actual thumbprint and provider URL.

1. Complete the build above. Sign the app and x86 plugin **before** repackaging.
2. Run the NSIS compiler directly, not build-installer.cmd again (that script
   rebuilds payloads). The NSIS-generated uninstaller requires a separately
   supported signing hook/process if it too is to be signed; signing the
   outer installer does not sign embedded executable files.
3. Sign and verify the resulting setup; compute fresh hashes for the signed
   release assets.

```bat
signtool sign /sha1 CERT_THUMBPRINT /fd SHA256 /tr PROVIDER_TIMESTAMP_URL /td SHA256 bin\DeltaUI.exe
signtool verify /pa /v bin\DeltaUI.exe
signtool sign /sha1 CERT_THUMBPRINT /fd SHA256 /tr PROVIDER_TIMESTAMP_URL /td SHA256 bin\nsis-plugins\LicenseScroll.dll
signtool verify /pa /v bin\nsis-plugins\LicenseScroll.dll
makensis /WX installer\DeltaUI-Setup.nsi
signtool sign /sha1 CERT_THUMBPRINT /fd SHA256 /tr PROVIDER_TIMESTAMP_URL /td SHA256 bin\DeltaUI-Setup.exe
signtool verify /pa /v bin\DeltaUI-Setup.exe
```

Run each command only after the previous succeeded. SignTool /sha1 selects
the certificate thumbprint, not the digest algorithm used for signing.
Signatures identify the publisher and protect integrity, not guarantee
antivirus approval; certificate purchase, issuance, signing, or enrollment
in a third-party service was not performed.

## Release gate

- Check source diff, CI logs, and provenance; keep the candidate on the audit
  branch until the owner authorizes merging.
- Run install, repair, reinstall, upgrade and uninstall in a disposable Windows
  test profile, verifying the license, shortcuts, registry, and export retention.
- Run offline UI and native rendering checks, then read the compatible keyboard.
  Explicit approval and a verified backup are needed before hardware-write tests.
- Inventory locked dependencies and third-party notices. Run an advisory scan
  with approved tools and a current database. Resolve relevant vulnerabilities.
- Verify signatures if available; generate final hashes and scan only files
  approved for external submission. Do not evade antivirus or disable it.
- Publish only after owner review. The CI build workflow does not publish
  binaries, and the release workflow must not be manually dispatched during audit.

## Input and local data

WM_KEYDOWN/UP handling is scoped to the program's window. GetKeyState is used
for Ctrl+S, Shift+Tab, Caps Lock and Scroll Lock state, not for globally recording
keystrokes. The Macro tab exposes Record and Stop actions, a visible status and
an event cap; focus loss cancels the recording. Explicit saving transfers
supported macro events to the keyboard. Exported .delta files can contain
macros and are not encrypted; send them only where intended. SHA-256 in the
backup validates integrity, not origin or authenticity. Language is stored in
HKCU\Software\DeltaUI; settings exports contain language, polling and debounce.
