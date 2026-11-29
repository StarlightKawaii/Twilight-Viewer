# Development policy and release status

Policy reviewed: 2026-11-29.

Reference: https://secondlife.com/corporate/third-party-viewers

Twilight is not certified, approved, listed or fully audited. A successful
compile does not establish compliance. Directory listing is a separate
self-certification process, not an independent compliance test.

## Rules for the implementation

- Use a distinct viewer channel and version, including at login and in About.
- Keep the official permissions and privacy checks. Never add a copy/export
  bypass, reveal protected assets or alter creator/owner metadata.
- Preserve required viewer statistics and accurate platform information.
- Use ordinary simulator movement and standard camera behavior. New controls
  must not increase movement speed, bypass parcel access or change physics.
- Do not store Twilight-only data in shared world assets, names or messages.
- Keep TLS checking, account security, existing terms acceptance and consent.
- Keep upstream code and dependency licenses and identify all modifications.
- Do not distribute assets whose license grants are unclear for a fork.

## Before a release

The complete patched source and notices must accompany the exact binary, or
otherwise be made available as the applicable licenses require. Publish the
disclosures, privacy notice, support status and known limits before installation.
Use Twilight's own name and icon. Arrange signing/notarization separately; never
turn off Gatekeeper or certificate checking as a packaging step.

Offline checks come first. Only the human signs into a grid and tests real
movement, building permissions, teleports, inventory, media and voice. Record
the results before calling a build ready for regular use.
