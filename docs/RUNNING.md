# Downloading and opening Twilight Viewer

Current packages are development previews. The Mac package has an ad-hoc
signature, not an Apple Developer ID signature or notarization. The Windows
package has no publisher certificate. These conditions can cause OS warnings.

## Check the download first

1. Download the ZIP and its SHA256SUMS file from the same
   [Twilight GitHub release](https://github.com/annawolf8a/Twilight-Viewer/releases).
2. Check that the filename is for your system. Compare its SHA-256 value with
   the matching entry in the checksum file.
3. Extract the whole ZIP before opening the app. Keep included files together.

On Mac, Terminal can show the ZIP's checksum:

~~~sh
shasum -a 256 Twilight-Viewer-0.1.4-dev.17-macos-arm64.zip
~~~

On Windows, PowerShell can show it:

~~~powershell
Get-FileHash -Algorithm SHA256 .\Twilight-Viewer-0.1.4-dev.17-windows-x64.zip
~~~

A matching checksum shows that the file matches the published package. It is
not a malware scan or a promise that the program has no bugs.

## Mac

1. Extract the Mac ZIP in Finder.
2. Move **Twilight Viewer.app** to Applications or another folder you choose.
3. Open it once. If macOS blocks it because the developer cannot be verified,
   first check the source and checksum and decide whether you trust this copy.
4. If you choose to continue, open **System Settings → Privacy & Security**,
   find the message about Twilight, and choose **Open Anyway**. Confirm the
   normal macOS prompt yourself. Labels may vary with macOS.

Follow [Apple's guidance for opening downloaded apps](https://support.apple.com/en-us/102445).
Do not turn off Gatekeeper or remove quarantine protections with Terminal commands.
A warning that an app is damaged or contains malware needs investigation rather
than an override.

## Windows

1. Right-click the Windows ZIP and choose **Extract All**.
2. Open the extracted **Twilight Viewer** folder.
3. Open **twilight-viewer.exe**. Keep **libc++.dll**, **libunwind.dll** and the
   other included files beside it. Administrator access is not normally needed.
4. If SmartScreen shows an unrecognized-app warning, inspect **More info**.
   After checking the source and checksum, only if you trust this specific
   development build, you may choose **Run anyway** when Windows offers it.
   A managed computer may not allow that choice.

Keep Microsoft Defender and SmartScreen enabled. If antivirus identifies a
specific threat or quarantines a file, stop and report the detection name;
do not disable protection or add a broad exclusion.

Microsoft explains how download reputation affects warnings in its
[SmartScreen guide](https://learn.microsoft.com/en-us/windows/security/operating-system-security/virus-and-threat-protection/microsoft-defender-smartscreen/).
An unrecognized-app warning alone does not show that malware was found.
It also does not show that a file is safe.

## What has been checked

- The published Mac and Windows ZIP checksums match the uploaded files.
- Matching source archives and third-party licence notices accompany the builds.
- The Mac app's local signature and archive integrity were checked.
- The Windows x64 executable's version, icon and required runtime DLLs were checked.
- Offline checks passed, and the tester reported 11 manual viewer-policy checks passed.

These checks support transparency and download integrity. They do not certify
that the app is risk-free, and no independent antivirus or security-audit result
is being claimed. Full security, compatibility and performance testing
remain in progress. Dev.17 corrects the reference-profile override and broad
graphics ceilings. On an existing profile, choose **Apply Recommended** in
Graphics to update values left by the old recommendation. Manual choices are
preserved until you choose a new recommendation or change them yourself.

Read the [privacy notice](PRIVACY.md) and [system requirements](SYSTEM-REQUIREMENTS.md)
before signing in. You choose when to share logs, screenshots or reports.
