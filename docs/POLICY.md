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


## Local acoustic materials

Acoustic material hints (Off, Glass, Stone, Metal, Wood) are stored only in
Twilight's local settings, keyed by prim UUID. Choosing one sends no simulator
command, changes no object metadata, adds no script and publishes no setting to
other viewers. Every unmarked prim is nonreflective for this effect. Unmarked
surfaces still stop sound rays; a reflector behind one is not exposed. Terrain
and water add no reverberation. The existing sound-delivery, mute, parcel and
permission rules remain in use. Voice, music and media are outside this room
reflection effect. This is a limited local acoustic approximation, not Linden
Lab approval of this viewer or a full multi-bounce acoustic simulation.

## 0.1.4 interface and appearance changes

The new menus, native-page workspace, read-only avatar preview and loading mist
change local presentation. They do not add a grid protocol, export option or
permissions shortcut. Environment choices keep the existing local EEP path and
RLVa locks. Attachment counts use the normal shared SL limit, and wear/rez
operations keep their original checks. Existing RLVa support is retained.

The current [Third-Party Viewer Policy](https://secondlife.com/corporate/third-party-viewers)
was reviewed again for these changes. This is an implementation review, not
Linden Lab approval or a certification of every upstream feature. The policy
requires normal permission/privacy protections, a distinct viewer identity,
and restrictions on changes to shared world behavior. Private personal builds
and distribution have different disclosure duties; keep the included notices
and privacy information with any distribution.
