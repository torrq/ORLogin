use gpui_kit::component::select::SelectItem;
use gpui_kit::component::{Theme, ThemeMode};
use gpui_kit::{
    div, linear_color_stop, linear_gradient, px, rgb, rgba, white, App, Background, Div, Hsla,
    SharedString, Styled,
};

/// UI font size bounds / default (px). ORLogin ships a fixed size; kept configurable for the theme.
pub const MIN_UI_FONT_SIZE: f32 = 12.0;
pub const MAX_UI_FONT_SIZE: f32 = 22.0;
pub const DEFAULT_UI_FONT_SIZE: f32 = 15.0;

#[inline]
pub fn with_alpha(c: Hsla, a: f32) -> Hsla {
    Hsla { a, ..c }
}

#[inline]
pub fn hex(c: u32) -> Hsla {
    rgb(c).into()
}

#[inline]
pub fn hex_alpha(c: u32) -> Hsla {
    rgba(c).into()
}

/// Color palette shared with OSRO Memory Reader (Obsidian Terminal Pro dark + ORTools BlueLight).
#[derive(Debug, Clone, Copy)]
pub struct ThemePalette {
    pub dark: bool,
    pub base: Hsla,
    pub surface: Hsla,
    pub surface_alt: Hsla,
    pub panel: Hsla,
    pub panel_hover: Hsla,
    pub header_grad_left: Hsla,
    pub header_grad_right: Hsla,
    pub border: Hsla,
    pub input_bg: Hsla,
    pub input_border: Hsla,
    pub primary: Hsla,
    pub primary_hover: Hsla,
    pub primary_text: Hsla,
    pub accent: Hsla,
    pub text: Hsla,
    pub subtle: Hsla,
    pub muted: Hsla,
    pub green: Hsla,
    pub hp_fill: Hsla,
    pub hp_border: Hsla,
    pub sp_fill: Hsla,
    pub sp_border: Hsla,
    pub weight_fill: Hsla,
    pub weight_border: Hsla,
    pub map_lime: Hsla,
    pub amber: Hsla,
    pub red: Hsla,
}

impl ThemePalette {
    pub fn get(dark: bool) -> Self {
        if dark {
            Self {
                dark: true,
                base: hex(0x0D0E11),
                surface: hex(0x131519),
                surface_alt: hex(0x090A0D),
                panel: hex(0x1A1D23),
                panel_hover: hex(0x232832),
                header_grad_left: hex(0x081120),
                header_grad_right: hex(0x0E1E38),
                border: hex(0x23262E),
                input_bg: hex(0x101216),
                input_border: hex(0x2E333F),
                primary: hex(0x2984FF),
                primary_hover: hex(0x1C6CE0),
                primary_text: white(),
                accent: hex(0x58A6FF),
                text: hex(0xECEEF2),
                subtle: hex(0x9CA3B0),
                muted: hex(0x6B7280),
                green: hex(0x67D924),
                hp_fill: hex(0x4EA81E),
                hp_border: hex(0x3B7D17),
                sp_fill: hex(0x2984FF),
                sp_border: hex(0x185EC7),
                weight_fill: hex(0xB4462A),
                weight_border: hex(0x88331E),
                map_lime: hex(0x7EE72B),
                amber: hex(0xF59E0B),
                red: hex(0xE05248),
            }
        } else {
            Self {
                dark: false,
                base: hex(0xEBEFF5),
                surface: hex(0xFAFCFF),
                surface_alt: hex(0xDBE3EE),
                panel: hex(0xE1E8F2),
                panel_hover: hex(0xCDDAEC),
                header_grad_left: hex(0x8FC8F5),
                header_grad_right: hex(0xDFF0FF),
                border: hex(0xA6B5C9),
                input_bg: white(),
                input_border: hex(0x94A3B8),
                primary: hex(0x006DD1),
                primary_hover: hex(0x113E99),
                primary_text: white(),
                accent: hex(0x006DD1),
                text: hex(0x111827),
                subtle: hex(0x4B5563),
                muted: hex(0x6B7280),
                green: hex(0x15803D),
                hp_fill: hex(0x16A34A),
                hp_border: hex(0x148014),
                sp_fill: hex(0x0284C7),
                sp_border: hex(0x0066FF),
                weight_fill: hex(0xB45309),
                weight_border: hex(0x962D1E),
                map_lime: hex(0x3F7D00),
                amber: hex(0xD97706),
                red: hex(0xDC2626),
            }
        }
    }
}

/// Apply the shared (ORMem-derived) palette and typography scaling onto `gpui-component`'s global `Theme` and GPUI's
/// `rem_size` so DataTable, Input, Select, TabBar, Progress, Checkbox, Slider, and Scrollbars share unified colors and typography.
pub fn apply_ui_font_size(font_size: f32, window: Option<&mut gpui_kit::Window>, cx: &mut App) {
    let clamped = font_size.clamp(
        MIN_UI_FONT_SIZE,
        MAX_UI_FONT_SIZE,
    );
    Theme::update(cx, |theme| {
        theme.font_size = px(clamped);
        theme.mono_font_size = px((clamped - 1.0).max(13.0));
    });
    if let Some(w) = window {
        w.set_rem_size(px(clamped + 4.0));
    }
}

pub fn apply_gpui_theme(dark: bool, font_size: f32, cx: &mut App) -> ThemePalette {
    let p = ThemePalette::get(dark);
    let mode = if dark {
        ThemeMode::Dark
    } else {
        ThemeMode::Light
    };
    if Theme::global(cx).mode != mode {
        Theme::change(mode, None, cx);
    }

    let clamped = font_size.clamp(
        MIN_UI_FONT_SIZE,
        MAX_UI_FONT_SIZE,
    );
    Theme::update(cx, |theme| {
        theme.radius = px(5.0);
        theme.radius_lg = px(7.0);
        theme.font_size = px(clamped);
        theme.mono_font_size = px((clamped - 1.0).max(13.0));
        theme.shadow = false;
        theme.focus_ring = false;
        theme.font_family = "Segoe UI".into();
        theme.mono_font_family = "Consolas".into();

        let c = &mut theme.colors;
        c.background = p.base;
        c.foreground = p.text;
        c.border = p.border;
        c.input = p.input_border;
        c.ring = p.accent;
        c.muted = p.panel;
        c.muted_foreground = p.muted;

        c.primary = p.primary;
        c.primary_hover = p.primary_hover;
        c.primary_active = p.primary_hover;
        c.primary_foreground = p.primary_text;

        c.button_primary = p.primary;
        c.button_primary_hover = p.primary_hover;
        c.button_primary_active = p.primary_hover;
        c.button_primary_foreground = p.primary_text;

        c.secondary = p.panel;
        c.secondary_hover = p.panel_hover;
        c.secondary_active = p.panel_hover;
        c.secondary_foreground = p.text;

        c.button_secondary = p.panel;
        c.button_secondary_hover = p.panel_hover;
        c.button_secondary_active = p.panel_hover;
        c.button_secondary_foreground = p.text;

        c.accent = p.panel_hover;
        c.accent_foreground = p.text;

        c.popover = p.surface;
        c.popover_foreground = p.text;

        c.list = p.surface;
        c.list_even = p.surface_alt;
        c.list_head = p.panel;
        c.list_hover = p.panel_hover;
        c.list_active = if dark { hex(0x213452) } else { hex(0xD4E4FA) };
        c.list_active_border = p.accent;

        c.table = p.surface;
        c.table_even = if dark { hex(0x16181E) } else { hex(0xF1F5FB) };
        c.table_head = p.panel;
        c.table_head_foreground = p.subtle;
        c.table_hover = p.panel_hover;
        c.table_active = if dark { hex(0x213452) } else { hex(0xD4E4FA) };
        c.table_active_border = p.accent;
        c.table_row_border = p.border;

        c.link = p.accent;
        c.link_hover = p.primary;
        c.link_active = p.primary_hover;

        c.tab = p.panel;
        c.tab_foreground = p.subtle;
        c.tab_active = p.base;
        c.tab_active_foreground = p.text;
        c.tab_bar = p.base;
        c.tab_bar_segmented = p.panel;

        c.status_bar = p.panel;
        c.status_bar_border = p.border;

        theme.tokens.tab_active = p.primary.into();
        theme.tokens.tab_bar_segmented = p.panel.into();
    });

    p
}

pub fn header_gradient(pal: ThemePalette) -> Background {
    linear_gradient(
        90.0,
        linear_color_stop(pal.header_grad_left, 0.0),
        linear_color_stop(pal.header_grad_right, 1.0),
    )
}

/// Consistent bordered surface card container.
pub fn card_box(pal: ThemePalette) -> Div {
    div()
        .bg(pal.surface)
        .border_1()
        .border_color(pal.border)
        .rounded(px(6.0))
        .p(px(10.0))
}

/// Typed item wrapper for `gpui_component::select::Select` / `SearchableVec`.
#[derive(Clone, Debug, PartialEq)]
pub struct LabeledChoice<T: Clone + PartialEq> {
    pub label: SharedString,
    pub value: T,
}

impl<T: Clone + PartialEq> LabeledChoice<T> {
    pub fn new(label: impl Into<SharedString>, value: T) -> Self {
        Self {
            label: label.into(),
            value,
        }
    }
}

impl<T: Clone + PartialEq> SelectItem for LabeledChoice<T> {
    type Value = T;

    fn title(&self) -> SharedString {
        self.label.clone()
    }

    fn value(&self) -> &Self::Value {
        &self.value
    }
}
