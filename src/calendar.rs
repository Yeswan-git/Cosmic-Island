use crate::app::Message;
use crate::config::ThemePalette;
use crate::style;
use chrono::{Datelike, NaiveDate};
use cosmic::iced::alignment::{Horizontal, Vertical};
use cosmic::iced::{Alignment, Color, Length};
use cosmic::widget::{button, column, container, icon, row, space, text, text_input, Space};
use cosmic::Element;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

const WEEKDAYS: [&str; 7] = ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"];

const EVENT_COLORS: [(f32, f32, f32); 4] = [
    (0.22, 0.74, 0.97),
    (0.20, 0.83, 0.60),
    (0.96, 0.62, 0.04),
    (0.98, 0.44, 0.52),
];

pub fn event_color(idx: u8) -> Color {
    let (r, g, b) = EVENT_COLORS[(idx as usize).min(EVENT_COLORS.len() - 1)];
    Color::from_rgb(r, g, b)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CalendarEvent {
    pub id: u64,
    pub date: String,
    pub title: String,
    pub time: Option<String>,
    pub is_reminder: bool,
    pub color_idx: u8,
    pub done: bool,
}

#[derive(Debug, Clone, Default)]
pub struct CalendarEventStore {
    pub items: Vec<CalendarEvent>,
    next_id: u64,
    last_triggered_key: Option<String>,
}

impl CalendarEventStore {
    pub fn load() -> Self {
        let path = Self::storage_path();
        if let Ok(raw) = fs::read_to_string(&path) {
            if let Ok(items) = serde_json::from_str::<Vec<CalendarEvent>>(&raw) {
                let next_id = items.iter().map(|e| e.id).max().unwrap_or(0) + 1;
                return Self {
                    items,
                    next_id,
                    last_triggered_key: None,
                };
            }
        }
        Self {
            items: Vec::new(),
            next_id: 1,
            last_triggered_key: None,
        }
    }

    fn storage_path() -> PathBuf {
        let mut dir = dirs::data_local_dir().unwrap_or_else(|| PathBuf::from("."));
        dir.push("cosmic-applet-island");
        let _ = fs::create_dir_all(&dir);
        dir.push("events.json");
        dir
    }

    fn save(&self) {
        let path = Self::storage_path();
        if let Ok(json) = serde_json::to_string_pretty(&self.items) {
            let _ = fs::write(path, json);
        }
    }

    pub fn format_date_key(date: NaiveDate) -> String {
        date.format("%Y-%m-%d").to_string()
    }

    fn normalize_time(raw: &str) -> Option<String> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return None;
        }
        let mut parts = trimmed.split(':');
        let h_str = parts.next()?;
        let m_str = parts.next()?;
        if parts.next().is_some() {
            return None;
        }
        let h: u32 = h_str.parse().ok()?;
        let m: u32 = m_str.parse().ok()?;
        if h > 23 || m > 59 {
            return None;
        }
        Some(format!("{:02}:{:02}", h, m))
    }

    pub fn events_for_date(&self, date: NaiveDate) -> Vec<&CalendarEvent> {
        let key = Self::format_date_key(date);
        let mut list: Vec<&CalendarEvent> = self
            .items
            .iter()
            .filter(|ev| ev.date == key)
            .collect();
        list.sort_by(|a, b| match (&a.time, &b.time) {
            (None, Some(_)) => std::cmp::Ordering::Less,
            (Some(_), None) => std::cmp::Ordering::Greater,
            (Some(ta), Some(tb)) => ta.cmp(tb).then_with(|| a.id.cmp(&b.id)),
            (None, None) => a.id.cmp(&b.id),
        });
        list
    }

    pub fn colors_for_date(&self, date: NaiveDate) -> Vec<Color> {
        self.events_for_date(date)
            .into_iter()
            .take(3)
            .map(|ev| event_color(ev.color_idx))
            .collect()
    }

    pub fn add(
        &mut self,
        date: NaiveDate,
        title: String,
        time_raw: &str,
        is_reminder: bool,
        color_idx: u8,
    ) -> bool {
        let trimmed = title.trim();
        if trimmed.is_empty() {
            return false;
        }
        let id = self.next_id;
        self.next_id += 1;
        self.items.push(CalendarEvent {
            id,
            date: Self::format_date_key(date),
            title: trimmed.to_string(),
            time: Self::normalize_time(time_raw),
            is_reminder,
            color_idx: color_idx.min(3),
            done: false,
        });
        self.save();
        true
    }

    pub fn toggle_done(&mut self, id: u64) {
        if let Some(item) = self.items.iter_mut().find(|e| e.id == id) {
            item.done = !item.done;
            self.save();
        }
    }

    pub fn delete(&mut self, id: u64) {
        self.items.retain(|e| e.id != id);
        self.save();
    }

    pub fn check_due_reminder(
        &mut self,
        today: NaiveDate,
        hour: u32,
        minute: u32,
    ) -> Option<CalendarEvent> {
        let date_key = Self::format_date_key(today);
        let time_key = format!("{:02}:{:02}", hour, minute);
        let trigger_key = format!("{}@{}", date_key, time_key);
        if self.last_triggered_key.as_deref() == Some(&trigger_key) {
            return None;
        }
        let found = self
            .items
            .iter()
            .find(|e| !e.done && e.date == date_key && e.time.as_deref() == Some(&time_key))
            .cloned();
        if found.is_some() {
            self.last_triggered_key = Some(trigger_key);
        }
        found
    }

    pub fn today_pill_summary(
        &self,
        today: NaiveDate,
        hour: u32,
        minute: u32,
    ) -> Option<TodayPillSummary> {
        let active: Vec<&CalendarEvent> = self
            .events_for_date(today)
            .into_iter()
            .filter(|ev| !ev.done)
            .collect();
        if active.is_empty() {
            return None;
        }
        let current_time = format!("{:02}:{:02}", hour, minute);
        let primary = active
            .iter()
            .copied()
            .find(|ev| ev.time.as_deref().map(|t| t >= current_time.as_str()).unwrap_or(false))
            .or_else(|| active.iter().copied().find(|ev| ev.time.is_some()))
            .unwrap_or(active[0]);
        let count = active.len();
        let short_title = truncate_pill_title(&primary.title, 16);
        let label = match &primary.time {
            Some(t) if count > 1 => format!("{} · {} +{}", short_title, t, count - 1),
            Some(t) => format!("{} · {}", short_title, t),
            None if count > 1 => format!("{} +{}", short_title, count - 1),
            None => short_title,
        };
        Some(TodayPillSummary {
            label,
            color: event_color(primary.color_idx),
            is_reminder: primary.is_reminder,
            count,
        })
    }
}

fn truncate_pill_title(input: &str, max_chars: usize) -> String {
    let mut chars = input.chars();
    let collected: String = chars.by_ref().take(max_chars).collect();
    if chars.next().is_some() {
        format!("{}...", collected.trim_end())
    } else {
        collected
    }
}

#[derive(Debug, Clone)]
pub struct TodayPillSummary {
    pub label: String,
    pub color: Color,
    pub is_reminder: bool,
    pub count: usize,
}

#[derive(Debug, Clone)]
pub struct CalendarState {
    pub year: i32,
    pub month: u32,
    pub today: NaiveDate,
    pub selected: NaiveDate,
    pub events: CalendarEventStore,
    pub composer_open: bool,
    pub draft_title: String,
    pub draft_time: String,
    pub draft_is_reminder: bool,
    pub draft_color: u8,
    pub draft_error: bool,
}

impl CalendarState {
    pub fn from_date(date: NaiveDate) -> Self {
        Self {
            year: date.year(),
            month: date.month(),
            today: date,
            selected: date,
            events: CalendarEventStore::load(),
            composer_open: false,
            draft_title: String::new(),
            draft_time: String::new(),
            draft_is_reminder: true,
            draft_color: 0,
            draft_error: false,
        }
    }

    pub fn sync_today(&mut self, today: NaiveDate) {
        self.today = today;
    }

    pub fn reset_today(&mut self, today: NaiveDate) {
        self.today = today;
        self.year = today.year();
        self.month = today.month();
        self.selected = today;
    }

    pub fn prev_month(&mut self) {
        if self.month == 1 {
            self.month = 12;
            self.year -= 1;
        } else {
            self.month -= 1;
        }
    }

    pub fn next_month(&mut self) {
        if self.month == 12 {
            self.month = 1;
            self.year += 1;
        } else {
            self.month += 1;
        }
    }

    pub fn select_day(&mut self, day: u32) {
        if let Some(date) = NaiveDate::from_ymd_opt(self.year, self.month, day) {
            self.selected = date;
            self.draft_error = false;
        }
    }

    pub fn toggle_composer(&mut self) {
        self.composer_open = !self.composer_open;
        self.draft_error = false;
    }

    pub fn submit_draft(&mut self) {
        let added = self.events.add(
            self.selected,
            self.draft_title.clone(),
            &self.draft_time,
            self.draft_is_reminder,
            self.draft_color,
        );
        if added {
            self.draft_title.clear();
            self.draft_time.clear();
            self.draft_error = false;
            self.composer_open = false;
        } else {
            self.draft_error = true;
        }
    }

    pub fn is_viewing_today(&self) -> bool {
        self.year == self.today.year()
            && self.month == self.today.month()
            && self.selected == self.today
    }

    pub fn month_title(&self) -> String {
        let name = match self.month {
            1 => "January",
            2 => "February",
            3 => "March",
            4 => "April",
            5 => "May",
            6 => "June",
            7 => "July",
            8 => "August",
            9 => "September",
            10 => "October",
            11 => "November",
            _ => "December",
        };
        format!("{} {}", name, self.year)
    }

    pub fn days_in_month(&self) -> u32 {
        let (next_y, next_m) = if self.month == 12 {
            (self.year + 1, 1)
        } else {
            (self.year, self.month + 1)
        };
        let first_this = NaiveDate::from_ymd_opt(self.year, self.month, 1).unwrap();
        let first_next = NaiveDate::from_ymd_opt(next_y, next_m, 1).unwrap();
        (first_next - first_this).num_days() as u32
    }

    pub fn leading_blanks(&self) -> u32 {
        let first = NaiveDate::from_ymd_opt(self.year, self.month, 1).unwrap();
        first.weekday().num_days_from_sunday()
    }
}

pub fn view_calendar(state: &CalendarState, palette: ThemePalette) -> Element<'_, Message> {
    let mut nav = row![text(state.month_title()).size(13)]
        .spacing(6)
        .align_y(Alignment::Center)
        .width(Length::Fill);

    if !state.is_viewing_today() {
        nav = nav.push(
            button::standard("Today").on_press(Message::CalendarResetToday),
        );
    }

    nav = nav
        .push(space::horizontal())
        .push(
            button::icon(icon::from_name("go-previous-symbolic"))
                .icon_size(14)
                .on_press(Message::CalendarPrevMonth),
        )
        .push(
            button::icon(icon::from_name("go-next-symbolic"))
                .icon_size(14)
                .on_press(Message::CalendarNextMonth),
        );

    let header_row = row::with_children(
        WEEKDAYS
            .iter()
            .map(|label| {
                container(text(*label).size(11))
                    .width(Length::FillPortion(1))
                    .align_x(Horizontal::Center)
                    .into()
            })
            .collect::<Vec<Element<'_, Message>>>(),
    )
    .spacing(2)
    .width(Length::Fill);

    let leading = state.leading_blanks();
    let total_days = state.days_in_month();
    let total_cells = ((leading + total_days + 6) / 7) * 7;

    let mut week_rows: Vec<Element<'_, Message>> = Vec::new();
    let mut current_week: Vec<Element<'_, Message>> = Vec::new();

    for cell in 0..total_cells {
        if cell < leading || cell >= leading + total_days {
            current_week.push(
                container(text(""))
                    .width(Length::FillPortion(1))
                    .height(Length::Fixed(32.0))
                    .into(),
            );
        } else {
            let day = cell - leading + 1;
            let date = NaiveDate::from_ymd_opt(state.year, state.month, day).unwrap();
            let is_today = date == state.today;
            let is_selected = date == state.selected;
            let colors = state.events.colors_for_date(date);

            let dots: Element<'_, Message> = if colors.is_empty() {
                Space::new().width(4.0).height(4.0).into()
            } else {
                let mut dot_items: Vec<Element<'_, Message>> = Vec::new();
                for color in colors {
                    let dot_color = if is_today {
                        Color::from_rgb(0.05, 0.07, 0.10)
                    } else {
                        color
                    };
                    dot_items.push(
                        container(Space::new().width(4.0).height(4.0))
                            .class(style::calendar_dot_class(dot_color))
                            .into(),
                    );
                }
                row::with_children(dot_items)
                    .spacing(2)
                    .align_y(Alignment::Center)
                    .into()
            };

            let day_content = column![text(format!("{}", day)).size(12), dots]
                .spacing(2)
                .align_x(Alignment::Center);

            let day_box = container(day_content)
                .width(Length::Fill)
                .height(Length::Fixed(32.0))
                .align_x(Horizontal::Center)
                .align_y(Vertical::Center)
                .class(style::calendar_day_class(is_today, is_selected, palette));

            let day_btn = button::custom(day_box)
                .padding(0)
                .width(Length::FillPortion(1))
                .class(cosmic::theme::Button::Text)
                .on_press(Message::CalendarSelectDay(day));

            current_week.push(day_btn.into());
        }

        if current_week.len() == 7 {
            let finished = std::mem::take(&mut current_week);
            week_rows.push(
                row::with_children(finished)
                    .spacing(2)
                    .width(Length::Fill)
                    .into(),
            );
        }
    }

    let day_events = state.events.events_for_date(state.selected);
    let selected_label = state.selected.format("%a, %b %-d").to_string();
    let count_label = if day_events.is_empty() {
        "Free".to_string()
    } else if day_events.len() == 1 {
        "1 item".to_string()
    } else {
        format!("{} items", day_events.len())
    };

    let toggle_label = if state.composer_open { "Close" } else { "+ Add" };
    let agenda_header = row![
        text(selected_label).size(12),
        text(count_label).size(11),
        space::horizontal(),
        button::standard(toggle_label).on_press(Message::CalendarToggleComposer),
    ]
    .spacing(8)
    .align_y(Alignment::Center)
    .width(Length::Fill);

    let mut root = column![
        nav,
        header_row,
        column::with_children(week_rows).spacing(2),
        agenda_header,
    ]
    .spacing(8)
    .width(Length::Fill);

    if state.composer_open {
        let reminder_btn: Element<'_, Message> = if state.draft_is_reminder {
            button::suggested("Reminder")
                .width(Length::FillPortion(1))
                .on_press(Message::CalendarDraftKindChanged(true))
                .into()
        } else {
            button::standard("Reminder")
                .width(Length::FillPortion(1))
                .on_press(Message::CalendarDraftKindChanged(true))
                .into()
        };

        let event_btn: Element<'_, Message> = if !state.draft_is_reminder {
            button::suggested("Event")
                .width(Length::FillPortion(1))
                .on_press(Message::CalendarDraftKindChanged(false))
                .into()
        } else {
            button::standard("Event")
                .width(Length::FillPortion(1))
                .on_press(Message::CalendarDraftKindChanged(false))
                .into()
        };

        let mut color_items: Vec<Element<'_, Message>> = Vec::new();
        for idx in 0..4u8 {
            let dot = container(Space::new().width(16.0).height(16.0))
                .class(style::swatch_dot_class(event_color(idx), state.draft_color == idx));
            color_items.push(
                button::custom(dot)
                    .padding(0)
                    .class(cosmic::theme::Button::Text)
                    .on_press(Message::CalendarDraftColorChanged(idx))
                    .into(),
            );
        }
        let color_row = row::with_children(color_items)
            .spacing(6)
            .align_y(Alignment::Center);

        let mut composer_col = column![
            row![reminder_btn, event_btn].spacing(6).width(Length::Fill),
            text_input("Add reminder or event title...", &state.draft_title)
                .on_input(Message::CalendarDraftTitleChanged)
                .on_submit(|_| Message::CalendarAddEvent),
            text_input("HH:MM (blank for all day)", &state.draft_time)
                .on_input(Message::CalendarDraftTimeChanged)
                .on_submit(|_| Message::CalendarAddEvent),
            row![
                color_row,
                space::horizontal(),
                button::suggested("Save").on_press(Message::CalendarAddEvent),
            ]
            .spacing(8)
            .align_y(Alignment::Center)
            .width(Length::Fill),
        ]
        .spacing(8)
        .width(Length::Fill);

        if state.draft_error {
            composer_col = composer_col.push(text("Enter a title before saving.").size(11));
        }

        root = root.push(
            container(composer_col)
                .padding([10, 10])
                .width(Length::Fill)
                .class(style::clock_well_class(palette)),
        );
    }

    if day_events.is_empty() {
        root = root.push(
            container(text("No events or reminders for this day.").size(11))
                .padding([10, 10])
                .width(Length::Fill)
                .align_x(Horizontal::Center)
                .class(style::clock_row_class(palette)),
        );
    } else {
        let mut agenda_items: Vec<Element<'_, Message>> = Vec::new();
        for ev in day_events.into_iter().take(5) {
            let time_label = ev.time.clone().unwrap_or_else(|| "All day".to_string());
            let kind_label = if ev.is_reminder { "Reminder" } else { "Event" };
            let status_icon = if ev.done {
                "object-select-symbolic"
            } else {
                "radio-symbolic"
            };
            let title_text = if ev.done {
                format!("✓ {}", ev.title)
            } else {
                ev.title.clone()
            };

            let row_content = row![
                container(Space::new().width(6.0).height(6.0))
                    .class(style::calendar_dot_class(event_color(ev.color_idx))),
                button::icon(icon::from_name(status_icon))
                    .icon_size(14)
                    .on_press(Message::CalendarToggleEventDone(ev.id)),
                column![
                    text(title_text).size(12),
                    text(format!("{} · {}", time_label, kind_label)).size(10),
                ]
                .spacing(2)
                .width(Length::Fill),
                button::icon(icon::from_name("user-trash-symbolic"))
                    .icon_size(14)
                    .on_press(Message::CalendarDeleteEvent(ev.id)),
            ]
            .spacing(6)
            .align_y(Alignment::Center)
            .width(Length::Fill);

            agenda_items.push(
                container(row_content)
                    .padding([8, 10])
                    .width(Length::Fill)
                    .class(style::clock_row_class(palette))
                    .into(),
            );
        }
        root = root.push(
            column::with_children(agenda_items)
                .spacing(6)
                .width(Length::Fill),
        );
    }

    root.into()
}
