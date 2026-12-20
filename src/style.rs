use crate::config::ThemePalette;
use cosmic::iced::{Background, Border, Color, Shadow, Vector};
use cosmic::theme;
use cosmic::widget::container;
use cosmic::Theme;

pub fn popup_surface_class(palette: ThemePalette) -> theme::Container<'static> {
    theme::Container::custom(move |theme: &Theme| {
        if palette.use_custom {
            let bg = Color::from_rgba(
                palette.background.r,
                palette.background.g,
                palette.background.b,
                palette.opacity,
            );
            let border_color = Color::from_rgba(
                palette.foreground.r,
                palette.foreground.g,
                palette.foreground.b,
                0.16,
            );
            return container::Style {
                text_color: Some(palette.foreground),
                background: Some(Background::Color(bg)),
                border: Border {
                    color: border_color,
                    width: 1.0,
                    radius: 20.0.into(),
                },
                shadow: Shadow::default(),
                icon_color: Some(palette.foreground),
                snap: true,
            };
        }

        let cosmic = theme.cosmic();
        let (bg, border_color) = if cosmic.is_dark {
            (
                Color::from_rgba(0.08, 0.09, 0.12, 0.72),
                Color::from_rgba(1.0, 1.0, 1.0, 0.12),
            )
        } else {
            (
                Color::from_rgba(0.96, 0.97, 0.99, 0.74),
                Color::from_rgba(0.08, 0.09, 0.12, 0.10),
            )
        };
        container::Style {
            text_color: None,
            background: Some(Background::Color(bg)),
            border: Border {
                color: border_color,
                width: 1.0,
                radius: 20.0.into(),
            },
            shadow: Shadow::default(),
            icon_color: None,
            snap: true,
        }
    })
}

pub fn idle_pill_class(expanded: bool, palette: ThemePalette) -> theme::Container<'static> {
    theme::Container::custom(move |theme: &Theme| {
        if palette.use_custom {
            let alpha = if expanded {
                (palette.opacity + 0.12).min(0.98)
            } else {
                (palette.opacity + 0.06).min(0.95)
            };
            let bg = Color::from_rgba(
                palette.background.r,
                palette.background.g,
                palette.background.b,
                alpha,
            );
            let border_color = Color::from_rgba(
                palette.accent.r,
                palette.accent.g,
                palette.accent.b,
                if expanded { 0.60 } else { 0.28 },
            );
            return container::Style {
                text_color: Some(palette.foreground),
                background: Some(Background::Color(bg)),
                border: Border {
                    color: border_color,
                    width: 1.0,
                    radius: 999.0.into(),
                },
                shadow: Shadow {
                    color: Color::from_rgba(0.0, 0.0, 0.0, 0.24),
                    offset: Vector::new(0.0, 2.0),
                    blur_radius: 8.0,
                },
                icon_color: Some(palette.foreground),
                snap: true,
            };
        }

        let cosmic = theme.cosmic();
        let is_dark = cosmic.is_dark;
        let bg = if expanded {
            if is_dark {
                Color::from_rgba(0.16, 0.17, 0.20, 0.92)
            } else {
                Color::from_rgba(0.10, 0.11, 0.13, 0.92)
            }
        } else if is_dark {
            Color::from_rgba(0.08, 0.09, 0.11, 0.84)
        } else {
            Color::from_rgba(0.07, 0.08, 0.10, 0.88)
        };
        let border_color = Color::from_rgba(1.0, 1.0, 1.0, if expanded { 0.22 } else { 0.12 });
        container::Style {
            text_color: Some(Color::WHITE),
            background: Some(Background::Color(bg)),
            border: Border {
                color: border_color,
                width: 1.0,
                radius: 999.0.into(),
            },
            shadow: Shadow {
                color: Color::from_rgba(0.0, 0.0, 0.0, 0.24),
                offset: Vector::new(0.0, 2.0),
                blur_radius: 8.0,
            },
            icon_color: Some(Color::WHITE),
            snap: true,
        }
    })
}

pub fn indicator_chip_class(palette: ThemePalette) -> theme::Container<'static> {
    theme::Container::custom(move |_theme: &Theme| {
        let fg = if palette.use_custom {
            palette.foreground
        } else {
            Color::from_rgba(0.95, 0.97, 1.0, 0.95)
        };
        let bg = if palette.use_custom {
            Color::from_rgba(palette.accent.r, palette.accent.g, palette.accent.b, 0.18)
        } else {
            Color::from_rgba(1.0, 1.0, 1.0, 0.12)
        };
        let border = if palette.use_custom {
            Color::from_rgba(palette.accent.r, palette.accent.g, palette.accent.b, 0.32)
        } else {
            Color::from_rgba(1.0, 1.0, 1.0, 0.16)
        };
        container::Style {
            text_color: Some(fg),
            background: Some(Background::Color(bg)),
            border: Border {
                color: border,
                width: 0.75,
                radius: 999.0.into(),
            },
            shadow: Shadow::default(),
            icon_color: Some(fg),
            snap: true,
        }
    })
}

fn linearize_srgb(channel: f32) -> f32 {
    if channel <= 0.03928 {
        channel / 12.92
    } else {
        ((channel + 0.055) / 1.055).powf(2.4)
    }
}

fn relative_luminance(c: Color) -> f32 {
    0.2126 * linearize_srgb(c.r) + 0.7152 * linearize_srgb(c.g) + 0.0722 * linearize_srgb(c.b)
}

fn contrast_ratio(a: Color, b: Color) -> f32 {
    let l1 = relative_luminance(a);
    let l2 = relative_luminance(b);
    let lighter = l1.max(l2);
    let darker = l1.min(l2);
    (lighter + 0.05) / (darker + 0.05)
}

pub fn resolve_eq_bar_color(accent: Color, bg: Color, fg: Color) -> Color {
    let effective_bg = Color::from_rgb(
        bg.r * 0.82 + accent.r * 0.18,
        bg.g * 0.82 + accent.g * 0.18,
        bg.b * 0.82 + accent.b * 0.18,
    );
    if contrast_ratio(accent, effective_bg) >= 2.6 {
        return Color::from_rgb(accent.r, accent.g, accent.b);
    }
    if contrast_ratio(fg, effective_bg) >= 2.6 {
        return Color::from_rgb(fg.r, fg.g, fg.b);
    }
    if relative_luminance(effective_bg) < 0.45 {
        Color::from_rgb(0.97, 0.98, 0.99)
    } else {
        Color::from_rgb(0.06, 0.09, 0.16)
    }
}

pub fn eq_bar_class(palette: ThemePalette) -> theme::Container<'static> {
    theme::Container::custom(move |theme: &Theme| {
        let color = if palette.use_custom {
            resolve_eq_bar_color(palette.accent, palette.background, palette.foreground)
        } else {
            let cosmic = theme.cosmic();
            let acc = cosmic.accent_color();
            let accent = Color::from_rgb(acc.red, acc.green, acc.blue);
            let bg = Color::from_rgb(0.08, 0.09, 0.12);
            resolve_eq_bar_color(accent, bg, Color::WHITE)
        };
        container::Style {
            text_color: None,
            background: Some(Background::Color(color)),
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 999.0.into(),
            },
            shadow: Shadow::default(),
            icon_color: None,
            snap: true,
        }
    })
}

pub fn timer_chip_class() -> theme::Container<'static> {
    theme::Container::custom(|_theme: &Theme| container::Style {
        text_color: Some(Color::from_rgb(0.99, 0.90, 0.54)),
        background: Some(Background::Color(Color::from_rgba(0.98, 0.75, 0.14, 0.18))),
        border: Border {
            color: Color::from_rgba(0.98, 0.75, 0.14, 0.28),
            width: 0.75,
            radius: 999.0.into(),
        },
        shadow: Shadow::default(),
        icon_color: Some(Color::from_rgb(0.99, 0.90, 0.54)),
        snap: true,
    })
}

pub fn charging_chip_class() -> theme::Container<'static> {
    theme::Container::custom(|_theme: &Theme| container::Style {
        text_color: Some(Color::from_rgb(0.65, 0.95, 0.81)),
        background: Some(Background::Color(Color::from_rgba(0.20, 0.83, 0.60, 0.18))),
        border: Border {
            color: Color::from_rgba(0.20, 0.83, 0.60, 0.28),
            width: 0.75,
            radius: 999.0.into(),
        },
        shadow: Shadow::default(),
        icon_color: Some(Color::from_rgb(0.65, 0.95, 0.81)),
        snap: true,
    })
}

pub fn hotspot_chip_class() -> theme::Container<'static> {
    theme::Container::custom(|_theme: &Theme| container::Style {
        text_color: Some(Color::from_rgb(0.73, 0.90, 0.99)),
        background: Some(Background::Color(Color::from_rgba(0.22, 0.74, 0.97, 0.20))),
        border: Border {
            color: Color::from_rgba(0.22, 0.74, 0.97, 0.30),
            width: 0.75,
            radius: 999.0.into(),
        },
        shadow: Shadow::default(),
        icon_color: Some(Color::from_rgb(0.73, 0.90, 0.99)),
        snap: true,
    })
}

pub fn play_button_circle_class(palette: ThemePalette) -> theme::Container<'static> {
    theme::Container::custom(move |theme: &Theme| {
        if palette.use_custom {
            let fg = Color::from_rgb(0.05, 0.06, 0.08);
            return container::Style {
                text_color: Some(fg),
                background: Some(Background::Color(palette.accent)),
                border: Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius: 999.0.into(),
                },
                shadow: Shadow::default(),
                icon_color: Some(fg),
                snap: true,
            };
        }

        let is_dark = theme.cosmic().is_dark;
        let (bg, fg) = if is_dark {
            (
                Color::from_rgb(0.98, 0.99, 1.0),
                Color::from_rgb(0.05, 0.06, 0.08),
            )
        } else {
            (
                Color::from_rgb(0.07, 0.08, 0.10),
                Color::from_rgb(0.98, 0.99, 1.0),
            )
        };
        container::Style {
            text_color: Some(fg),
            background: Some(Background::Color(bg)),
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 999.0.into(),
            },
            shadow: Shadow::default(),
            icon_color: Some(fg),
            snap: true,
        }
    })
}

pub fn transport_button_circle_class(palette: ThemePalette) -> theme::Container<'static> {
    theme::Container::custom(move |theme: &Theme| {
        if palette.use_custom {
            let bg = Color::from_rgba(
                palette.foreground.r,
                palette.foreground.g,
                palette.foreground.b,
                0.10,
            );
            return container::Style {
                text_color: Some(palette.foreground),
                background: Some(Background::Color(bg)),
                border: Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius: 999.0.into(),
                },
                shadow: Shadow::default(),
                icon_color: Some(palette.foreground),
                snap: true,
            };
        }

        let is_dark = theme.cosmic().is_dark;
        let bg = if is_dark {
            Color::from_rgba(1.0, 1.0, 1.0, 0.08)
        } else {
            Color::from_rgba(0.08, 0.09, 0.12, 0.07)
        };
        container::Style {
            text_color: None,
            background: Some(Background::Color(bg)),
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 999.0.into(),
            },
            shadow: Shadow::default(),
            icon_color: None,
            snap: true,
        }
    })
}

pub fn glass_card_class(palette: ThemePalette) -> theme::Container<'static> {
    theme::Container::custom(move |theme: &Theme| {
        if palette.use_custom {
            let bg = Color::from_rgba(
                palette.foreground.r,
                palette.foreground.g,
                palette.foreground.b,
                0.07,
            );
            let border = Color::from_rgba(
                palette.foreground.r,
                palette.foreground.g,
                palette.foreground.b,
                0.14,
            );
            return container::Style {
                text_color: Some(palette.foreground),
                background: Some(Background::Color(bg)),
                border: Border {
                    color: border,
                    width: 1.0,
                    radius: 16.0.into(),
                },
                shadow: Shadow::default(),
                icon_color: Some(palette.foreground),
                snap: true,
            };
        }

        let cosmic = theme.cosmic();
        let (bg, border) = if cosmic.is_dark {
            (
                Color::from_rgba(1.0, 1.0, 1.0, 0.06),
                Color::from_rgba(1.0, 1.0, 1.0, 0.10),
            )
        } else {
            (
                Color::from_rgba(1.0, 1.0, 1.0, 0.56),
                Color::from_rgba(0.08, 0.09, 0.12, 0.08),
            )
        };
        container::Style {
            text_color: None,
            background: Some(Background::Color(bg)),
            border: Border {
                color: border,
                width: 1.0,
                radius: 16.0.into(),
            },
            shadow: Shadow::default(),
            icon_color: None,
            snap: true,
        }
    })
}

pub fn badge_surface_class(active: bool, palette: ThemePalette) -> theme::Container<'static> {
    theme::Container::custom(move |theme: &Theme| {
        let cosmic = theme.cosmic();
        let (ar, ag, ab) = if palette.use_custom {
            (palette.accent.r, palette.accent.g, palette.accent.b)
        } else {
            let accent = cosmic.accent_color();
            (accent.red, accent.green, accent.blue)
        };
        let (bg, border) = if active {
            (
                Color::from_rgba(ar, ag, ab, 0.22),
                Color::from_rgba(ar, ag, ab, 0.48),
            )
        } else if palette.use_custom {
            (
                Color::from_rgba(palette.foreground.r, palette.foreground.g, palette.foreground.b, 0.08),
                Color::from_rgba(palette.foreground.r, palette.foreground.g, palette.foreground.b, 0.16),
            )
        } else if cosmic.is_dark {
            (
                Color::from_rgba(1.0, 1.0, 1.0, 0.07),
                Color::from_rgba(1.0, 1.0, 1.0, 0.12),
            )
        } else {
            (
                Color::from_rgba(0.08, 0.09, 0.12, 0.05),
                Color::from_rgba(0.08, 0.09, 0.12, 0.10),
            )
        };
        container::Style {
            text_color: if palette.use_custom {
                Some(palette.foreground)
            } else {
                None
            },
            background: Some(Background::Color(bg)),
            border: Border {
                color: border,
                width: 1.0,
                radius: 999.0.into(),
            },
            shadow: Shadow::default(),
            icon_color: if palette.use_custom {
                Some(palette.foreground)
            } else {
                None
            },
            snap: true,
        }
    })
}

pub fn artwork_frame_class(palette: ThemePalette) -> theme::Container<'static> {
    theme::Container::custom(move |theme: &Theme| {
        let (ar, ag, ab) = if palette.use_custom {
            (palette.accent.r, palette.accent.g, palette.accent.b)
        } else {
            let accent = theme.cosmic().accent_color();
            (accent.red, accent.green, accent.blue)
        };
        container::Style {
            text_color: Some(Color::WHITE),
            background: Some(Background::Color(Color::from_rgba(ar, ag, ab, 0.28))),
            border: Border {
                color: Color::from_rgba(1.0, 1.0, 1.0, 0.14),
                width: 1.0,
                radius: 12.0.into(),
            },
            shadow: Shadow::default(),
            icon_color: Some(Color::WHITE),
            snap: true,
        }
    })
}

pub fn calendar_day_class(
    is_today: bool,
    is_selected: bool,
    palette: ThemePalette,
) -> theme::Container<'static> {
    theme::Container::custom(move |theme: &Theme| {
        let (ar, ag, ab) = if palette.use_custom {
            (palette.accent.r, palette.accent.g, palette.accent.b)
        } else {
            let accent = theme.cosmic().accent_color();
            (accent.red, accent.green, accent.blue)
        };
        let (bg, border, text_color) = if is_today {
            (
                Some(Background::Color(Color::from_rgb(ar, ag, ab))),
                Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius: 999.0.into(),
                },
                Some(Color::from_rgb(0.05, 0.07, 0.10)),
            )
        } else if is_selected {
            (
                Some(Background::Color(Color::from_rgba(ar, ag, ab, 0.22))),
                Border {
                    color: Color::from_rgba(ar, ag, ab, 0.55),
                    width: 1.0,
                    radius: 999.0.into(),
                },
                if palette.use_custom {
                    Some(palette.foreground)
                } else {
                    None
                },
            )
        } else {
            (
                None,
                Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius: 999.0.into(),
                },
                if palette.use_custom {
                    Some(palette.foreground)
                } else {
                    None
                },
            )
        };
        container::Style {
            text_color,
            background: bg,
            border,
            shadow: Shadow::default(),
            icon_color: None,
            snap: true,
        }
    })
}

pub fn progress_track_class() -> theme::Container<'static> {
    theme::Container::custom(|theme: &Theme| {
        let bg = if theme.cosmic().is_dark {
            Color::from_rgba(1.0, 1.0, 1.0, 0.12)
        } else {
            Color::from_rgba(0.08, 0.09, 0.12, 0.10)
        };
        container::Style {
            text_color: None,
            background: Some(Background::Color(bg)),
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 999.0.into(),
            },
            shadow: Shadow::default(),
            icon_color: None,
            snap: true,
        }
    })
}

pub fn progress_fill_class(is_cpu: bool, palette: ThemePalette) -> theme::Container<'static> {
    theme::Container::custom(move |_theme: &Theme| {
        let color = if is_cpu {
            if palette.use_custom {
                palette.accent
            } else {
                Color::from_rgb(0.49, 0.83, 0.99)
            }
        } else {
            Color::from_rgb(0.43, 0.91, 0.72)
        };
        container::Style {
            text_color: None,
            background: Some(Background::Color(color)),
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 999.0.into(),
            },
            shadow: Shadow::default(),
            icon_color: None,
            snap: true,
        }
    })
}

pub fn swatch_dot_class(color: Color, active: bool) -> theme::Container<'static> {
    theme::Container::custom(move |_theme: &Theme| container::Style {
        text_color: None,
        background: Some(Background::Color(color)),
        border: Border {
            color: if active {
                Color::WHITE
            } else {
                Color::from_rgba(1.0, 1.0, 1.0, 0.30)
            },
            width: if active { 2.0 } else { 1.0 },
            radius: 999.0.into(),
        },
        shadow: Shadow::default(),
        icon_color: None,
        snap: true,
    })
}

pub fn stopwatch_chip_class() -> theme::Container<'static> {
    theme::Container::custom(|_theme: &Theme| container::Style {
        text_color: Some(Color::from_rgb(0.84, 0.78, 1.0)),
        background: Some(Background::Color(Color::from_rgba(0.55, 0.36, 0.96, 0.22))),
        border: Border {
            color: Color::from_rgba(0.55, 0.36, 0.96, 0.36),
            width: 0.75,
            radius: 999.0.into(),
        },
        shadow: Shadow::default(),
        icon_color: Some(Color::from_rgb(0.84, 0.78, 1.0)),
        snap: true,
    })
}

pub fn alarm_ring_chip_class() -> theme::Container<'static> {
    theme::Container::custom(|_theme: &Theme| container::Style {
        text_color: Some(Color::from_rgb(1.0, 0.80, 0.82)),
        background: Some(Background::Color(Color::from_rgba(0.96, 0.25, 0.37, 0.24))),
        border: Border {
            color: Color::from_rgba(0.96, 0.25, 0.37, 0.42),
            width: 0.75,
            radius: 12.0.into(),
        },
        shadow: Shadow::default(),
        icon_color: Some(Color::from_rgb(1.0, 0.80, 0.82)),
        snap: true,
    })
}

pub fn clock_tab_bar_class() -> theme::Container<'static> {
    theme::Container::custom(|theme: &Theme| {
        let (bg, border) = if theme.cosmic().is_dark {
            (
                Color::from_rgba(0.0, 0.0, 0.0, 0.26),
                Color::from_rgba(1.0, 1.0, 1.0, 0.10),
            )
        } else {
            (
                Color::from_rgba(0.06, 0.09, 0.15, 0.06),
                Color::from_rgba(0.06, 0.09, 0.15, 0.10),
            )
        };
        container::Style {
            text_color: None,
            background: Some(Background::Color(bg)),
            border: Border {
                color: border,
                width: 1.0,
                radius: 12.0.into(),
            },
            shadow: Shadow::default(),
            icon_color: None,
            snap: true,
        }
    })
}

pub fn clock_well_class(palette: ThemePalette) -> theme::Container<'static> {
    theme::Container::custom(move |theme: &Theme| {
        let (bg, border) = if palette.use_custom {
            (
                Color::from_rgba(0.0, 0.0, 0.0, 0.24),
                Color::from_rgba(
                    palette.foreground.r,
                    palette.foreground.g,
                    palette.foreground.b,
                    0.10,
                ),
            )
        } else if theme.cosmic().is_dark {
            (
                Color::from_rgba(0.0, 0.0, 0.0, 0.22),
                Color::from_rgba(1.0, 1.0, 1.0, 0.09),
            )
        } else {
            (
                Color::from_rgba(0.06, 0.09, 0.15, 0.05),
                Color::from_rgba(0.06, 0.09, 0.15, 0.09),
            )
        };
        container::Style {
            text_color: if palette.use_custom {
                Some(palette.foreground)
            } else {
                None
            },
            background: Some(Background::Color(bg)),
            border: Border {
                color: border,
                width: 1.0,
                radius: 12.0.into(),
            },
            shadow: Shadow::default(),
            icon_color: None,
            snap: true,
        }
    })
}

pub fn clock_row_class(palette: ThemePalette) -> theme::Container<'static> {
    theme::Container::custom(move |theme: &Theme| {
        let (bg, border) = if palette.use_custom {
            (
                Color::from_rgba(
                    palette.foreground.r,
                    palette.foreground.g,
                    palette.foreground.b,
                    0.05,
                ),
                Color::from_rgba(
                    palette.foreground.r,
                    palette.foreground.g,
                    palette.foreground.b,
                    0.08,
                ),
            )
        } else if theme.cosmic().is_dark {
            (
                Color::from_rgba(1.0, 1.0, 1.0, 0.04),
                Color::from_rgba(1.0, 1.0, 1.0, 0.07),
            )
        } else {
            (
                Color::from_rgba(0.06, 0.09, 0.15, 0.04),
                Color::from_rgba(0.06, 0.09, 0.15, 0.07),
            )
        };
        container::Style {
            text_color: if palette.use_custom {
                Some(palette.foreground)
            } else {
                None
            },
            background: Some(Background::Color(bg)),
            border: Border {
                color: border,
                width: 1.0,
                radius: 10.0.into(),
            },
            shadow: Shadow::default(),
            icon_color: None,
            snap: true,
        }
    })
}

pub fn calendar_dot_class(color: Color) -> theme::Container<'static> {
    theme::Container::custom(move |_theme: &Theme| container::Style {
        text_color: None,
        background: Some(Background::Color(color)),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: 999.0.into(),
        },
        shadow: Shadow::default(),
        icon_color: None,
        snap: true,
    })
}

pub fn reminder_chip_class(color: Color) -> theme::Container<'static> {
    theme::Container::custom(move |_theme: &Theme| container::Style {
        text_color: Some(color),
        background: Some(Background::Color(Color::from_rgba(
            color.r,
            color.g,
            color.b,
            0.20,
        ))),
        border: Border {
            color: Color::from_rgba(color.r, color.g, color.b, 0.45),
            width: 0.75,
            radius: 999.0.into(),
        },
        shadow: Shadow::default(),
        icon_color: Some(color),
        snap: true,
    })
}
