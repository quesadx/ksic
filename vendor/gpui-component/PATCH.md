# ksic patch: gpui-component 0.13.0

`vendor/gpui-component` is the Apache-2.0 crates.io source of `gpui-component` 0.13.0, the
component crate of `gpui-kit` 0.13.0 (`git diff --no-index` against the registry copy shows
the whole delta; the crates.io `.cargo_vcs_info.json` and `.cargo-ok` marker files are
dropped). Why: [D-0076](../../docs/decisions/0076-one-menu-anatomy-and-square-editor-blocks.md),
task M66-002. Every changed line carries a `ksic patch (D-0076)` comment.

Delta:

- **Menu rows** (`src/menu/popup_menu.rs`): every `PopupMenu` (ksic's right-click menus and
  the tab strip's overflow menu) draws the anatomy of ksic's top-bar menus: rows 1.5rem
  (24px; upstream 1.625rem) and full bleed with a 0.75rem (12px) inset (upstream 0.5rem
  inside a 4px panel inset), the items container inset only top and bottom (`py_1`; upstream
  `p_1` and `gap_y_0p5` between rows), 8px between the check slot and the label (`gap_x_2`
  on the label, element, item and submenu rows; upstream 4px), and separators a 1px hairline
  with 4px above and below (upstream 2px, pulled into the side inset). `submenu_target`
  attaches a submenu with no gap across, so its border lies on the parent's, one hairline
  (upstream 0.5rem). The unit test `test_submenu_placement` follows.
- **No shadow when the theme has none** (`src/styled.rs` `popover_style`, `src/popover.rs`
  `dropdown_popup`, `src/dialog/dialog.rs`): with `Theme::shadow` false (ksic sets it), a
  popup surface draws a 1px border in `theme.border` instead of the translucent ring and
  the drop shadow, the dropdown entrance animates no shadow, and a dialog draws no shadow
  under its border. Upstream drew them whatever the theme said. With `shadow` on, nothing
  changes.

Test in ksic: `app-ui` `shell::tests::note_tabs::the_tab_menu_rows_are_the_top_bar_rows`.

Updating `gpui-kit`: copy the new registry source of the matching `gpui-component` over this
directory, re-apply the delta, and update the `[patch.crates-io]` entry in the workspace
`Cargo.toml`. Drop the vendor when the kit takes a menu row size and honours
`Theme::shadow` for popups.
