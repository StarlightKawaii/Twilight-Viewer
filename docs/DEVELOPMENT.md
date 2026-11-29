# Current development state

This is a private development project, not a released viewer.

- Main has the initial first-person/build/photo controls and a native Apple
  Silicon Mac build workflow. Its first full compile is running.
- The workspaces branch is being prepared: original Twilight login/icon art,
  separate inventory name searches by default, visible Favourites with selected
  folders, the existing local asset preview exposed as Asset Workspace, and a
  new paced bulk .lsl inventory importer. It still needs compilation and tests.
- The bulk importer accepts multiple local files or a folder, reads UTF-8,
  creates new inventory entries without replacing originals, shows failures,
  cancels remaining work, and stops on an unconfirmed timeout. It does not run
  scripts in the world. The human must validate real grid imports.
- A soft fae mist replacement for the upstream technological rez effect is
  being investigated. It must remain local and preserve correct transparency,
  permissions, reduced-motion behavior and normal object loading.
- Inventory-object previews are constrained by the asset data the viewer may
  legitimately access before rezzing. Local mesh/material/texture previews are
  available through the upstream local import system.

No successful build, live-grid behavior or policy compliance is claimed until
it is actually verified. Review POLICY.md before any distribution.
