# D-0076: One menu anatomy and square editor blocks, by patching the kit and the editor

- Status: accepted (approved by the user, 2026-12-23: "Fix the still open")
- Date: 2026-12-23
- Task: M66-002

## Context

M66-001 walked every surface against `docs/DESIGN.md` and left two deviations that live in
code ksic does not own:

- **Menus.** ksic draws three kinds of menu. The top-bar menus (`app-ui`) follow DESIGN: 24px
  rows, a 12px side inset, a 12px check slot, 14px labels, a neutral `list_active` hover, 1px
  full-bleed separators, a square panel with no shadow. The kit's `PopupMenu`
  (`gpui-component` 0.13.0, every right-click menu, the tab strip's overflow menu) draws 26px
  rows 2px apart inside a 4px inset, 8px side padding and 2px separators, and has no option
  for anything else (`Size::Small` is 20px). The Live editor (`zorite-editor`) draws five
  menus of its own (the note's right-click menu with its Turn into flyout, the table, image,
  property and code-language menus): 13px text, rows of about 27px, 6px corners, a drop
  shadow, an accent-tinted hover, and Unicode glyphs as icons (`▸ ✓ ✕ … ↑ ↓ ← → ⧉ ▦ ▤ ▥ ⊞`).
- **Editor blocks.** The Live editor rounds the table border (6px), code blocks (6px), the
  embed chip, property pills, checkboxes, the code-card labels, the image grip and the table
  handles, and indents every table 22px past the text column to leave room for its row
  handle.

DESIGN: nothing is rounded but the raised button, no shadows, one accent never tints a row,
no glyphs as icons, 24px menu rows.

## Decision

1. **Vendor `gpui-component` 0.13.0** (`vendor/gpui-component`, a `[patch.crates-io]` entry)
   with one delta in `src/menu/popup_menu.rs`: the top-bar anatomy (24px full-bleed rows,
   12px inset, 8px between the check and the label, 1px separators with 4px above and
   below, the panel's 4px top and bottom inset only). Everything else is the registry source.
2. **Patch `vendor/zorite-editor`** (a new delta in its `PATCH.md`):
   - one menu chrome (`src/menu_chrome.rs`) that every editor menu uses: the same anatomy in
     rem, so it follows the app's zoom like every other menu; no shadow; square;
   - `SyntaxStyle::menu_icons: Option<MenuIcons>`: host icon paths for the check, the
     submenu chevron, the colour clear and more cells and the format bar; `None` keeps the
     upstream glyphs. The table menu drops its glyph column (no other ksic menu has one);
   - radius 0 for every block, chip, pill, handle, checkbox and thumb the editor paints;
   - a table starts on the text column (`TABLE_INSET` 0; the 22px vertical gutter for the
     column handles stays). The row handle straddles the table's leading border as before,
     so its outer half reaches 8px into the host's side padding; presses and hover there
     arrive through window-level listeners, like upstream's line grip. The handle, the hover
     zone and the outlines are clamped to the visible band, so a scrolled wide table never
     puts them over the sidebar.
3. **`app-ui`** sets `popover_hover` to `list_active` (the top-bar hover) and passes Lucide
   paths for `menu_icons` (bold, italic, underline, strikethrough and code join the bundled
   icons).

## Consequences

- Every menu in the app has one anatomy; a test holds the kit's row height and DESIGN states
  it. The editor's menus are not reachable from `app-ui` tests (no test ids), so they are
  covered by Xephyr evidence and the patch's own unit tests.
- Two vendored crates to re-apply on a `gpui-kit` or `zorite-editor` bump (`PATCH.md` in each,
  listed in AGENTS.md). Drop the `gpui-component` vendor when the kit takes a menu row size.
- Start time, idle memory and CPU were measured before and after (M66-002 log): the patches
  change constants and a few elements, nothing on the start path.
- Rejected: a ksic-drawn context menu for every right-click site (tree, tabs, item rows,
  calendar, backlinks, drawing) replaces the kit's keyboard navigation, submenus and window
  snapping with new code, for the same pixels. Rejected: `Size::Small` (20px rows, off the
  rhythm and smaller than the top bar's).
