//! ksic patch (M66-002, D-0076): one chrome for every menu the editor draws.
//!
//! Upstream builds each menu by hand (13px text, rows of about 27px, 6px corners, a drop
//! shadow, Unicode glyphs as icons). ksic draws every other menu one way: 24px rows, a
//! 12px side inset, a 12px check slot at the leading edge, 14px labels, a neutral hover,
//! 1px full-bleed separators and a square panel with a 1px border and no shadow. The
//! sizes are rem, so the menus follow the host's zoom like the rest of its chrome.

use gpui::{
    AnyElement, CursorStyle, Div, ElementId, Hsla, InteractiveElement, IntoElement,
    ParentElement, SharedString, Stateful, Styled, Svg, div, px,
    rems, rgb, rgba, svg,
};

use crate::markdown_syntax::{ChromeIcons, SyntaxStyle};

/// One menu row, rem.
pub(crate) const ROW: f32 = 1.5;
/// A row's leading and trailing inset, rem.
pub(crate) const INSET: f32 = 0.75;
/// Label size, rem.
pub(crate) const TEXT: f32 = 0.875;
/// The panel's (and a row group's) top and bottom inset, and a separator's margin, rem.
pub(crate) const PAD: f32 = 0.25;
/// The leading check slot and the small icons beside labels, rem.
pub(crate) const SLOT: f32 = 0.75;
/// An icon that stands alone in a cell (the format bar, the colour row's actions), rem.
pub(crate) const ICON: f32 = 0.875;
/// A menu scrollbar thumb's width, px: square like the host's scrollbars.
pub(crate) const THUMB_W: f32 = 6.;

/// The colours and icons every editor menu draws with, from the host's style.
#[derive(Clone)]
pub(crate) struct MenuChrome {
    pub(crate) bg: Hsla,
    pub(crate) border: Hsla,
    pub(crate) fg: Hsla,
    pub(crate) muted: Hsla,
    pub(crate) hover: Hsla,
    pub(crate) divider: Hsla,
    pub(crate) danger: Hsla,
    pub(crate) icons: Option<ChromeIcons>,
}

impl MenuChrome {
    /// The host's menu colours; without a style, the dark menu upstream hardcoded.
    pub(crate) fn new(st: Option<&SyntaxStyle>) -> Self {
        Self {
            bg: st.map_or(rgb(0x26262b).into(), |s| s.popover_bg),
            border: st.map_or(rgb(0x45454c).into(), |s| s.popover_border),
            fg: st.map_or(rgb(0xe6e6e6).into(), |s| s.popover_fg),
            muted: st.map_or(rgba(0xffffff99).into(), |s| s.marker),
            hover: st.map_or(rgba(0x2f6fd628).into(), |s| s.popover_hover),
            divider: st.map_or(rgba(0xffffff2e).into(), |s| s.popover_divider),
            danger: st.map_or(rgb(0xE5484D).into(), |s| s.popover_danger),
            icons: st.and_then(|s| s.chrome_icons.clone()),
        }
    }

    /// A menu's panel: square, the popover fill, a 1px border, no shadow, 14px text and
    /// the arrow cursor (the editor's I-beam stops at the menu). The caller adds the
    /// inset its rows need and the dismiss listener.
    pub(crate) fn panel(&self) -> Div {
        div()
            .occlude()
            .cursor(CursorStyle::Arrow)
            .bg(self.bg)
            .border_1()
            .border_color(self.border)
            .text_color(self.fg)
            .text_size(rems(TEXT))
    }

    /// One 24px row: full bleed, a 12px inset, 8px between its parts, the neutral hover.
    pub(crate) fn row(&self, id: impl Into<ElementId>) -> Stateful<Div> {
        let hover = self.hover;
        div()
            .id(id)
            // A scrolling list's max height must not squeeze the rows.
            .flex_shrink_0()
            .flex()
            .flex_row()
            .items_center()
            .gap(rems(0.5))
            .h(rems(ROW))
            .px(rems(INSET))
            .whitespace_nowrap()
            .hover(move |s| s.bg(hover))
    }

    /// A row group's 1px rule, full bleed; the groups' own insets space it.
    pub(crate) fn rule(&self) -> Div {
        div().flex_shrink_0().h(px(1.)).bg(self.divider)
    }

    /// A separator inside a flat list: the rule with 4px above and below.
    pub(crate) fn separator(&self) -> Div {
        self.rule().my(rems(PAD))
    }

    /// The leading check slot: the host's check icon on the checked row, empty otherwise,
    /// so every label in the menu starts on one line.
    pub(crate) fn check_slot(&self, checked: bool, color: Hsla) -> Div {
        let slot = div()
            .w(rems(SLOT))
            .flex_none()
            .flex()
            .items_center()
            .justify_center();
        if !checked {
            return slot;
        }
        match &self.icons {
            Some(icons) => slot.child(self.icon(icons.check.clone(), SLOT, color)),
            None => slot.text_color(color).child("\u{2713}"),
        }
    }

    /// The muted chevron at the end of a row that opens a submenu.
    pub(crate) fn submenu_mark(&self) -> AnyElement {
        match &self.icons {
            Some(icons) => self
                .icon(icons.chevron_right.clone(), SLOT, self.muted)
                .into_any_element(),
            None => div()
                .text_size(px(10.))
                .text_color(self.muted)
                .child("\u{25b8}")
                .into_any_element(),
        }
    }

    /// A host icon at `size` rem in `color`.
    pub(crate) fn icon(&self, path: SharedString, size: f32, color: Hsla) -> Svg {
        svg()
            .path(path)
            .flex_none()
            .size(rems(size))
            .text_color(color)
    }

    /// A scrolling menu's thumb at `top` (px, from the panel's top) and `height` px.
    pub(crate) fn thumb(&self, top: f32, height: f32) -> Div {
        let mut color = self.muted;
        color.a = 0.5;
        div()
            .absolute()
            .top(px(top))
            .right(px(2.))
            .w(px(THUMB_W))
            .h(px(height))
            .bg(color)
    }
}
