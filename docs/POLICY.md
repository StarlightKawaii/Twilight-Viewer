# Second Life policy and release status

Twilight is built to follow the [Second Life terms](https://lindenlab.com/legal/second-life-terms-and-conditions),
[Third-Party Viewer Policy](https://secondlife.com/corporate/third-party-viewers)
and [Community Standards](https://lindenlab.com/legal/community-standards).

The tester reported **11/11 manual viewer-policy checks passed** on December 2,
2026. These covered content permissions, privacy and shared-world behavior.
The tested platform/build was not separately recorded with that confirmation.
Full code and distribution compliance review remains in progress. This project
does not claim Linden Lab approval or certification.

## Design protections

- Twilight uses its own viewer name and version.
- Object exports retain component ownership and creator checks. Protected
  asset identifiers remain subject to the existing access checks.
- TLS checks and terms-acceptance paths remain in use. Required Second Life
  viewer statistics retain their normal reporting paths.
- Mist, private avatar previews and quality relief change local rendering;
  they do not change other residents' object metadata or shared physics.
- Optional RLVa support is retained. Relevant restrictions remain in use.
- Local acoustic-material hints are saved in local settings and do not change
  object names, descriptions or simulator data.
- Creator LUT packs with unclear fork-redistribution grants are omitted from
  Twilight's built-in pack list. Original notices remain with the source.

## Downloads and responsibilities

The releases include matching build source, licences and known-limit notices.
Installation is chosen by the user. The Mac and Windows packages retain the
signing limitations explained in the [running guide](RUNNING.md).

All residents remain responsible for how they use the viewer. Bug reports are
reviewed and submitted by the user. The [privacy notice](PRIVACY.md) describes
local storage, normal grid traffic and optional services.

This software is not provided or supported by Linden Lab, the makers of Second Life.
