# Current development state

This is a private development project, not a released viewer.

- Main has the initial first-person/build/photo controls and a native Apple
  Silicon Mac build workflow. Its first full compile and offline build/photo
  smoke tests passed in run 46295620458.
- The next development build includes original Twilight login/icon art,
  separate inventory name searches by default, visible Favourites with selected
  folders, the existing local asset preview exposed as Asset Workspace, and a
  new paced bulk .lsl inventory importer. These additions need their own
  successful compile and offline smoke tests.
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
