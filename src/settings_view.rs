use crate::app::Message;
use crate::config::{normalize_hex, parse_hex_color, IslandConfig, ThemePalette, COLOR_PRESETS};
use crate::style;
use cosmic::iced::{Alignment, Color, Length};
use cosmic::widget::{
    button, column, container, icon, row, scrollable, slider, space, text, text_input, toggler,
    Space,
};
use cosmic::Element;

pub fn view_settings<'a>(
    config: &'a IslandConfig,
    palette: ThemePalette,
    accent_draft: &'a str,
    background_draft: &'a str,
    text_draft: &'a str,
) -> Element<'a, Message> {
    let back_btn = button::custom(
        row![
            icon::from_name("go-previous-symbolic").size(14),
            text("Back").size(12),
        ]
        .spacing(6)
        .align_y(Alignment::Center)
        .padding([4, 10]),
    )
    .padding(0)
    .class(cosmic::theme::Button::Standard)
    .on_press(Message::ToggleSettings);

    let nav_bar = row![
        back_btn,
        column![
            text("Preferences").size(17),
            text("Live colors, frosted opacity & module visibility").size(11),
        ]
        .spacing(1),
        space::horizontal(),
        button::destructive("Reset to Defaults").on_press(Message::ConfigResetDefaults),
    ]
    .spacing(10)
    .align_y(Alignment::Center)
    .width(Length::Fill);

    let theme_mode_row = toggle_row(
        "Custom Colors (off = Follow COSMIC System Theme)",
        config.use_custom_colors,
        Message::ConfigUseCustomColors,
    );

    let mut swatch_items: Vec<Element<'a, Message>> = Vec::new();
    for (idx, preset) in COLOR_PRESETS.iter().enumerate() {
        let swatch_color =
            parse_hex_color(preset.accent_hex).unwrap_or_else(|| Color::from_rgb(0.22, 0.74, 0.97));
        let is_selected = config.use_custom_colors
            && config.accent_hex.eq_ignore_ascii_case(preset.accent_hex)
            && config.background_hex.eq_ignore_ascii_case(preset.background_hex);

        let swatch_btn = button::custom(
            row![
                container(Space::new().width(Length::Fixed(14.0)).height(Length::Fixed(14.0)))
                    .width(Length::Fixed(14.0))
                    .height(Length::Fixed(14.0))
                    .class(style::swatch_dot_class(swatch_color, is_selected)),
                text(preset.name).size(11),
            ]
            .spacing(6)
            .align_y(Alignment::Center)
            .padding([4, 8]),
        )
        .padding(0)
        .class(cosmic::theme::Button::Standard)
        .on_press(Message::ConfigApplyPreset(idx));

        swatch_items.push(swatch_btn.into());
    }

    let top_swatches: Vec<Element<'a, Message>> = swatch_items.drain(..3).collect();
    let swatches_row_top = row::with_children(top_swatches)
        .spacing(6)
        .width(Length::Fill);
    let swatches_row_bottom = row::with_children(swatch_items)
        .spacing(6)
        .width(Length::Fill);

    let hex_row = row![
        hex_input_field("Accent", accent_draft, Message::ConfigAccentInput),
        hex_input_field("Background / Pill", background_draft, Message::ConfigBackgroundInput),
        hex_input_field("Text / Foreground", text_draft, Message::ConfigTextInput),
    ]
    .spacing(8)
    .width(Length::Fill);

    let opacity_pct = (config.bg_opacity * 100.0).round().clamp(35.0, 98.0) as u32;
    let opacity_row = column![
        row![
            text("Frosted Glass Opacity").size(12),
            space::horizontal(),
            text(format!("{}%", opacity_pct)).size(12),
        ]
        .width(Length::Fill),
        slider(35..=98, opacity_pct, Message::ConfigOpacityChanged).width(Length::Fill),
    ]
    .spacing(4)
    .width(Length::Fill);

    let appearance_card = container(
        column![
            text("Appearance & Colors").size(13),
            theme_mode_row,
            swatches_row_top,
            swatches_row_bottom,
            hex_row,
            opacity_row,
        ]
        .spacing(10)
        .width(Length::Fill),
    )
    .padding(14)
    .width(Length::Fill)
    .class(style::glass_card_class(palette));

    let pill_card = container(
        column![
            text("Panel Pill Indicators").size(13),
            toggle_row("Date / Time", config.show_pill_clock, Message::ConfigTogglePillClock),
            toggle_row(
                "Active Audio / Media",
                config.show_pill_media,
                Message::ConfigTogglePillMedia,
            ),
            toggle_row(
                "Running Timer / Clock",
                config.show_pill_timer,
                Message::ConfigTogglePillTimer,
            ),
            toggle_row(
                "Today's Calendar Reminders",
                config.show_pill_reminders,
                Message::ConfigTogglePillReminders,
            ),
            toggle_row(
                "Battery / Charging",
                config.show_pill_battery,
                Message::ConfigTogglePillBattery,
            ),
        ]
        .spacing(8)
        .width(Length::Fill),
    )
    .padding(14)
    .width(Length::FillPortion(1))
    .class(style::glass_card_class(palette));

    let modules_card = container(
        column![
            text("Popup Modules").size(13),
            toggle_row(
                "Status & Calendar",
                config.show_mod_calendar,
                Message::ConfigToggleModCalendar,
            ),
            toggle_row(
                "Media Player (MPRIS)",
                config.show_mod_media,
                Message::ConfigToggleModMedia,
            ),
            toggle_row(
                "Time Tools (Timer / SW / Alarm)",
                config.show_mod_clock_tools,
                Message::ConfigToggleModClockTools,
            ),
            toggle_row(
                "Notes & Reminders",
                config.show_mod_notes,
                Message::ConfigToggleModNotes,
            ),
            toggle_row(
                "System Monitor (CPU / RAM / Net)",
                config.show_mod_sysmon,
                Message::ConfigToggleModSysmon,
            ),
        ]
        .spacing(8)
        .width(Length::Fill),
    )
    .padding(14)
    .width(Length::FillPortion(1))
    .class(style::glass_card_class(palette));

    let content = column![
        appearance_card,
        row![pill_card, modules_card]
            .spacing(12)
            .width(Length::Fill),
    ]
    .spacing(12)
    .width(Length::Fill);

    column![
        nav_bar,
        scrollable(content).height(Length::Fixed(500.0)),
    ]
    .spacing(12)
    .width(Length::Fill)
    .into()
}

fn toggle_row<'a, F>(label: &'a str, active: bool, on_toggle: F) -> Element<'a, Message>
where
    F: Fn(bool) -> Message + 'a,
{
    row![
        text(label).size(12).width(Length::Fill),
        toggler(active).on_toggle(on_toggle),
    ]
    .spacing(8)
    .align_y(Alignment::Center)
    .width(Length::Fill)
    .into()
}

fn hex_input_field<'a, F>(label: &'a str, value: &'a str, on_input: F) -> Element<'a, Message>
where
    F: Fn(String) -> Message + 'a,
{
    let is_valid = normalize_hex(value).is_some();
    let preview = parse_hex_color(value).unwrap_or_else(|| Color::from_rgb(0.45, 0.45, 0.48));
    let status = if is_valid { "Valid hex" } else { "Use #RRGGBB" };

    column![
        row![
            container(Space::new().width(Length::Fixed(12.0)).height(Length::Fixed(12.0)))
                .width(Length::Fixed(12.0))
                .height(Length::Fixed(12.0))
                .class(style::swatch_dot_class(preview, is_valid)),
            text(label).size(11),
        ]
        .spacing(6)
        .align_y(Alignment::Center),
        text_input("#RRGGBB", value)
            .on_input(on_input)
            .width(Length::Fill),
        text(status).size(10),
    ]
    .spacing(4)
    .width(Length::FillPortion(1))
    .into()
}
