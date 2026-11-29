# Current development state

This is a private development project, not a released viewer.

- Main has the initial first-person/build/photo controls and a native Apple
  Silicon Mac build workflow. Its first full compile and offline build/photo
  smoke tests passed in run 46295620458.
- Version 0.1.1-dev.1 includes original Twilight login/icon art,
  separate inventory name searches by default, visible Favourites with selected
  folders, the existing local asset preview exposed as Asset Workspace, and a
  new paced bulk .lsl inventory importer. Its native compile and all seven
  offline launch/capture checks passed in run 46299180579.
- The bulk importer accepts multiple local files or a folder, reads UTF-8,
  creates new inventory entries without replacing originals, shows failures,
  cancels remaining work, and stops on an unconfirmed timeout. It does not run
  scripts in the world. The human must validate real grid imports.
- Soft, transparent fae mist replaces the technological rez effect. It uses
  the existing loading state, a temporary blended draw pass and a local shader.
  Its strength/off controls and reduced-motion gate never alter object assets.
  Native Metal captures cover loading, fully loaded and disabled states.
- Inventory-object previews are constrained by the asset data the viewer may
  legitimately access before rezzing. Local mesh/material/texture previews are
  available through the upstream local import system.

Live-grid behavior and full policy compliance remain unverified. A successful
compile alone does not settle either. Review POLICY.md before distribution.

## Verified offline build

- Source commit: d5dedb6acfcdeb60b3a49fd032cf89625a661f4e.
- Run: https://github.com/annawolf8a/Twilight-Viewer/actions/runs/46299180579
- Apple Silicon release compile, app metadata and ad-hoc signature checks passed.
- Two input-state tests and the local script scanner test passed.
- Native captures passed for building, photography, bulk script UI, local mesh
  workspace, loading mist, finished textures, and disabled mist.
- The loading test exercised 400 scene objects and confirmed mist reached
  loading faces; the disabled test confirmed zero mist faces.
- These tests do not sign into SL, create grid inventory, validate every
  upstream feature, or establish performance on the user's specific Mac.
- The agent could verify the captures were produced, but local retrieval of
  the image archive was blocked, so it has not visually inspected them.

The packaging follow-up passed in run 46301958302. It adds individual
upstream font/art/code notices to the app and records the tested binary input
hash before re-signing the app bundle. Its source/overlay digest, app metadata,
ad-hoc signature and temporary-file exclusion checks passed. The final
180,537,610-byte artifact is 15326506354. No viewer code was recompiled or
changed during this packaging step.
