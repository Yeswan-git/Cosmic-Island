use crate::calendar::{self, CalendarState};
use crate::config::{normalize_hex, IslandConfig};
use crate::dbus_mpris::{self, MediaCommand, MediaState};
use crate::dbus_network::{self, NetworkState};
use crate::dbus_power::{self, PowerState};
use crate::notes::{NoteStore, QuickNote};
use crate::settings_view;
use crate::style;
use crate::sysmon::{self, SystemStats};
use crate::timer::{AlarmItem, AlarmStore, ClockTab, CountdownTimer, Stopwatch};
use chrono::{DateTime, Local, Timelike};
use cosmic::app::{Core, Task};
use cosmic::cosmic_config;
use cosmic::iced::alignment::{Horizontal, Vertical};
use cosmic::iced::futures::channel::mpsc;
use cosmic::iced::futures::SinkExt;
use cosmic::iced::window::Id;
use cosmic::iced::{Alignment, ContentFit, Length, Limits, Subscription};
use cosmic::surface::action::{app_popup, destroy_popup};
use cosmic::surface::surface_task;
use cosmic::widget::{
    button, column, container, icon, image, row, space, text, text_input, toggler, Space,
};
use cosmic::{Application, Element};
use std::collections::HashMap;
use std::time::{Duration, Instant};
use zbus::zvariant::Value;

pub const APP_ID: &str = "com.system76.CosmicAppletIsland";

pub struct IslandApplet {
    core: Core,
    popup: Option<Id>,
    config_handler: Option<cosmic_config::Config>,
    config: IslandConfig,
    show_settings: bool,
    accent_draft: String,
    background_draft: String,
    text_draft: String,
    now: DateTime<Local>,
    calendar: CalendarState,
    sys_stats: SystemStats,
    media: MediaState,
    power: PowerState,
    network: NetworkState,
    clock_tab: ClockTab,
    timer: CountdownTimer,
    stopwatch: Stopwatch,
    alarms: AlarmStore,
    alarm_draft_hour: u32,
    alarm_draft_minute: u32,
    notes: NoteStore,
    note_draft: String,
    eq_origin: Instant,
    eq_phase: f32,
}

#[derive(Debug, Clone)]
pub enum Message {
    TogglePopup,
    PopupClosed(Id),
    ToggleSettings,
    ConfigUseCustomColors(bool),
    ConfigApplyPreset(usize),
    ConfigAccentInput(String),
    ConfigBackgroundInput(String),
    ConfigTextInput(String),
    ConfigOpacityChanged(u32),
    ConfigResetDefaults,
    ConfigTogglePillClock(bool),
    ConfigTogglePillMedia(bool),
    ConfigTogglePillTimer(bool),
    ConfigTogglePillReminders(bool),
    ConfigTogglePillBattery(bool),
    ConfigToggleModCalendar(bool),
    ConfigToggleModMedia(bool),
    ConfigToggleModClockTools(bool),
    ConfigToggleModNotes(bool),
    ConfigToggleModSysmon(bool),
    ToggleHotspot,
    ClockTick,
    SysStatsUpdated(SystemStats),
    MediaUpdated(MediaState),
    MediaAction(MediaCommand),
    PowerUpdated(PowerState),
    NetworkUpdated(NetworkState),
    CalendarPrevMonth,
    CalendarNextMonth,
    CalendarSelectDay(u32),
    CalendarResetToday,
    CalendarToggleComposer,
    CalendarDraftTitleChanged(String),
    CalendarDraftTimeChanged(String),
    CalendarDraftKindChanged(bool),
    CalendarDraftColorChanged(u8),
    CalendarAddEvent,
    CalendarToggleEventDone(u64),
    CalendarDeleteEvent(u64),
    ClockTabSelected(ClockTab),
    TimerToggle,
    TimerReset,
    TimerPreset(u64),
    TimerAdjust(i64),
    TimerTick,
    StopwatchToggle,
    StopwatchLap,
    StopwatchReset,
    StopwatchTick,
    AlarmAdjustHour(i32),
    AlarmAdjustMinute(i32),
    AlarmAdd,
    AlarmToggle(u64),
    AlarmDelete(u64),
    AlarmDismiss,
    EqTick,
    NoteDraftChanged(String),
    NoteAdd,
    NoteToggle(u64),
    NoteDelete(u64),
    Noop,
}

impl Application for IslandApplet {
    type Executor = cosmic::SingleThreadExecutor;
    type Flags = ();
    type Message = Message;
    const APP_ID: &'static str = APP_ID;

    fn core(&self) -> &Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut Core {
        &mut self.core
    }

    fn init(core: Core, _flags: Self::Flags) -> (Self, Task<Self::Message>) {
        let now = Local::now();
        let (config_handler, config) = IslandConfig::load(APP_ID);
        let accent_draft = config.accent_hex.clone();
        let background_draft = config.background_hex.clone();
        let text_draft = config.text_hex.clone();
        let app = Self {
            core,
            popup: None,
            config_handler,
            config,
            show_settings: false,
            accent_draft,
            background_draft,
            text_draft,
            now,
            calendar: CalendarState::from_date(now.date_naive()),
            sys_stats: SystemStats::default(),
            media: MediaState::default(),
            power: PowerState::default(),
            network: NetworkState::default(),
            clock_tab: ClockTab::Timer,
            timer: CountdownTimer::new(1500),
            stopwatch: Stopwatch::default(),
            alarms: AlarmStore::load(),
            alarm_draft_hour: 7,
            alarm_draft_minute: 30,
            notes: NoteStore::load(),
            note_draft: String::new(),
            eq_origin: Instant::now(),
            eq_phase: 0.0,
        };
        (app, Task::none())
    }

    fn on_close_requested(&self, id: Id) -> Option<Message> {
        Some(Message::PopupClosed(id))
    }

    fn subscription(&self) -> Subscription<Self::Message> {
        let mut subs: Vec<Subscription<Self::Message>> = Vec::new();

        if self.config.clock_enabled() {
            let clock_sub = Subscription::run(|| {
                cosmic::iced::stream::channel(
                    8,
                    move |mut output: mpsc::Sender<Message>| async move {
                        loop {
                            let now = Local::now();
                            let wait_secs = (60 - now.second()).max(1) as u64;
                            tokio::time::sleep(Duration::from_secs(wait_secs)).await;
                            if output.send(Message::ClockTick).await.is_err() {
                                break;
                            }
                        }
                    },
                )
            });
            subs.push(clock_sub);
        }

        if self.config.media_enabled() {
            subs.push(dbus_mpris::subscription().map(Message::MediaUpdated));
        }

        if self.config.power_enabled() {
            subs.push(dbus_power::subscription().map(Message::PowerUpdated));
        }

        if self.config.network_enabled() {
            subs.push(dbus_network::subscription().map(Message::NetworkUpdated));
        }

        if self.timer.running {
            subs.push(
                cosmic::iced::time::every(Duration::from_secs(1)).map(|_| Message::TimerTick),
            );
        }

        if self.stopwatch.running && self.config.timer_tools_enabled() {
            subs.push(
                cosmic::iced::time::every(Duration::from_millis(100))
                    .map(|_| Message::StopwatchTick),
            );
        }

        if self.config.media_enabled() && self.media.is_playing() {
            subs.push(eq_animation_subscription());
        }

        if self.popup.is_some() && !self.show_settings && self.config.show_mod_sysmon {
            subs.push(sysmon::subscription().map(Message::SysStatsUpdated));
        }

        Subscription::batch(subs)
    }

    fn update(&mut self, message: Self::Message) -> Task<Self::Message> {
        match message {
            Message::TogglePopup => {
                tracing::info!(open = self.popup.is_some(), "toggle popup");
                if let Some(id) = self.popup.take() {
                    self.show_settings = false;
                    return surface_task(destroy_popup(id));
                }
                return surface_task(app_popup::<Self>(
                    |_| Default::default(),
                    |app: &mut Self| {
                        let new_id = Id::unique();
                        app.popup.replace(new_id);
                        let mut popup_settings = app.core.applet.get_popup_settings(
                            app.core.main_window_id().unwrap(),
                            new_id,
                            Some((720, 520)),
                            None,
                            None,
                        );
                        popup_settings.positioner.size_limits = Limits::NONE
                            .min_width(680.0)
                            .max_width(760.0)
                            .min_height(1.0)
                            .max_height(820.0);
                        popup_settings
                    },
                    None,
                ));
            }
            Message::PopupClosed(id) => {
                tracing::info!(?id, "popup closed");
                if self.popup == Some(id) {
                    self.popup = None;
                    self.show_settings = false;
                }
            }
            Message::ToggleSettings => {
                self.show_settings = !self.show_settings;
            }
            Message::ConfigUseCustomColors(enabled) => {
                self.config.use_custom_colors = enabled;
                self.config.save(&self.config_handler);
            }
            Message::ConfigApplyPreset(index) => {
                self.config.apply_preset(index);
                self.accent_draft = self.config.accent_hex.clone();
                self.background_draft = self.config.background_hex.clone();
                self.text_draft = self.config.text_hex.clone();
                self.config.save(&self.config_handler);
            }
            Message::ConfigAccentInput(val) => {
                self.accent_draft = val.clone();
                if let Some(hex) = normalize_hex(&val) {
                    self.config.use_custom_colors = true;
                    self.config.accent_hex = hex;
                    self.config.save(&self.config_handler);
                }
            }
            Message::ConfigBackgroundInput(val) => {
                self.background_draft = val.clone();
                if let Some(hex) = normalize_hex(&val) {
                    self.config.use_custom_colors = true;
                    self.config.background_hex = hex;
                    self.config.save(&self.config_handler);
                }
            }
            Message::ConfigTextInput(val) => {
                self.text_draft = val.clone();
                if let Some(hex) = normalize_hex(&val) {
                    self.config.use_custom_colors = true;
                    self.config.text_hex = hex;
                    self.config.save(&self.config_handler);
                }
            }
            Message::ConfigOpacityChanged(pct) => {
                self.config.use_custom_colors = true;
                self.config.bg_opacity = (pct.clamp(35, 98) as f32) / 100.0;
                self.config.save(&self.config_handler);
            }
            Message::ConfigResetDefaults => {
                self.config = IslandConfig::default();
                self.accent_draft = self.config.accent_hex.clone();
                self.background_draft = self.config.background_hex.clone();
                self.text_draft = self.config.text_hex.clone();
                self.config.save(&self.config_handler);
            }
            Message::ConfigTogglePillClock(val) => {
                self.config.show_pill_clock = val;
                self.config.save(&self.config_handler);
            }
            Message::ConfigTogglePillMedia(val) => {
                self.config.show_pill_media = val;
                self.config.save(&self.config_handler);
            }
            Message::ConfigTogglePillTimer(val) => {
                self.config.show_pill_timer = val;
                self.config.save(&self.config_handler);
            }
            Message::ConfigTogglePillReminders(val) => {
                self.config.show_pill_reminders = val;
                self.config.save(&self.config_handler);
            }
            Message::ConfigTogglePillBattery(val) => {
                self.config.show_pill_battery = val;
                self.config.save(&self.config_handler);
            }
            Message::ConfigToggleModCalendar(val) => {
                self.config.show_mod_calendar = val;
                self.config.save(&self.config_handler);
            }
            Message::ConfigToggleModMedia(val) => {
                self.config.show_mod_media = val;
                self.config.save(&self.config_handler);
            }
            Message::ConfigToggleModClockTools(val) => {
                self.config.show_mod_clock_tools = val;
                self.config.save(&self.config_handler);
            }
            Message::ConfigToggleModNotes(val) => {
                self.config.show_mod_notes = val;
                self.config.save(&self.config_handler);
            }
            Message::ConfigToggleModSysmon(val) => {
                self.config.show_mod_sysmon = val;
                self.config.save(&self.config_handler);
            }
            Message::ToggleHotspot => {
                let active = self.network.hotspot_active;
                return Task::perform(
                    async move {
                        dbus_network::toggle_hotspot(active).await;
                    },
                    |_| cosmic::Action::App(Message::Noop),
                );
            }
            Message::ClockTick => {
                self.now = Local::now();
                self.calendar.sync_today(self.now.date_naive());
                let mut notifications: Vec<(String, String, &'static str, &'static str)> =
                    Vec::new();
                if let Some(fired) = self.alarms.check_trigger(self.now.hour(), self.now.minute()) {
                    notifications.push((
                        format!("Alarm · {}", fired.formatted_time()),
                        fired.label,
                        "alarm",
                        "alarm-symbolic",
                    ));
                }
                if let Some(due) = self.calendar.events.check_due_reminder(
                    self.now.date_naive(),
                    self.now.hour(),
                    self.now.minute(),
                ) {
                    let kind_label = if due.is_reminder { "Reminder" } else { "Event" };
                    let time_label = due.time.clone().unwrap_or_else(|| "Today".to_string());
                    notifications.push((
                        format!("{} · {}", kind_label, time_label),
                        due.title,
                        "reminder",
                        "x-office-calendar-symbolic",
                    ));
                }
                if !notifications.is_empty() {
                    return Task::perform(
                        async move {
                            for (summary, body, category, icon_name) in notifications {
                                send_desktop_notification(summary, body, category, icon_name).await;
                            }
                        },
                        |_| cosmic::Action::App(Message::Noop),
                    );
                }
            }
            Message::SysStatsUpdated(stats) => {
                self.sys_stats = stats;
            }
            Message::MediaUpdated(media) => {
                let was_playing = self.media.is_playing();
                self.media = media;
                if !was_playing && self.media.is_playing() {
                    self.eq_origin = Instant::now();
                    self.eq_phase = 0.0;
                }
            }
            Message::MediaAction(cmd) => {
                if let Some(bus_name) = self.media.bus_name.clone() {
                    return Task::perform(
                        async move {
                            let _ = dbus_mpris::send_command(bus_name, cmd).await;
                        },
                        |_| cosmic::Action::App(Message::Noop),
                    );
                }
            }
            Message::PowerUpdated(power) => {
                self.power = power;
            }
            Message::NetworkUpdated(network) => {
                self.network = network;
            }
            Message::CalendarPrevMonth => {
                self.calendar.prev_month();
            }
            Message::CalendarNextMonth => {
                self.calendar.next_month();
            }
            Message::CalendarSelectDay(day) => {
                self.calendar.select_day(day);
            }
            Message::CalendarResetToday => {
                self.now = Local::now();
                self.calendar.reset_today(self.now.date_naive());
            }
            Message::CalendarToggleComposer => {
                self.calendar.toggle_composer();
            }
            Message::CalendarDraftTitleChanged(val) => {
                self.calendar.draft_title = val;
                self.calendar.draft_error = false;
            }
            Message::CalendarDraftTimeChanged(val) => {
                self.calendar.draft_time = val;
            }
            Message::CalendarDraftKindChanged(is_reminder) => {
                self.calendar.draft_is_reminder = is_reminder;
            }
            Message::CalendarDraftColorChanged(idx) => {
                self.calendar.draft_color = idx.min(3);
            }
            Message::CalendarAddEvent => {
                self.calendar.submit_draft();
            }
            Message::CalendarToggleEventDone(id) => {
                self.calendar.events.toggle_done(id);
            }
            Message::CalendarDeleteEvent(id) => {
                self.calendar.events.delete(id);
            }
            Message::ClockTabSelected(tab) => {
                self.clock_tab = tab;
            }
            Message::TimerToggle => {
                self.timer.toggle();
            }
            Message::TimerReset => {
                self.timer.reset();
            }
            Message::TimerPreset(secs) => {
                self.timer.set_preset(secs);
            }
            Message::TimerAdjust(delta) => {
                self.timer.adjust_seconds(delta);
            }
            Message::TimerTick => {
                if self.timer.tick() {
                    let target_label = self.timer.format_target_label();
                    return Task::perform(
                        async move {
                            send_desktop_notification(
                                "Timer Finished".to_string(),
                                format!("{} countdown complete.", target_label),
                                "alarm",
                                "alarm-symbolic",
                            )
                            .await;
                        },
                        |_| cosmic::Action::App(Message::Noop),
                    );
                }
            }
            Message::StopwatchToggle => {
                self.stopwatch.toggle();
            }
            Message::StopwatchLap => {
                self.stopwatch.lap();
            }
            Message::StopwatchReset => {
                self.stopwatch.reset();
            }
            Message::StopwatchTick => {
                self.stopwatch.tick_tenth();
            }
            Message::AlarmAdjustHour(delta) => {
                self.alarm_draft_hour = (self.alarm_draft_hour as i32 + delta).rem_euclid(24) as u32;
            }
            Message::AlarmAdjustMinute(delta) => {
                self.alarm_draft_minute = (self.alarm_draft_minute as i32 + delta).rem_euclid(60) as u32;
            }
            Message::AlarmAdd => {
                let label = format!("Alarm {:02}:{:02}", self.alarm_draft_hour, self.alarm_draft_minute);
                self.alarms.add(self.alarm_draft_hour, self.alarm_draft_minute, label);
            }
            Message::AlarmToggle(id) => {
                self.alarms.toggle(id);
            }
            Message::AlarmDelete(id) => {
                self.alarms.delete(id);
            }
            Message::AlarmDismiss => {
                self.alarms.dismiss();
            }
            Message::EqTick => {
                self.eq_phase = self.eq_origin.elapsed().as_secs_f32() % 628.3185;
            }
            Message::NoteDraftChanged(value) => {
                self.note_draft = value;
            }
            Message::NoteAdd => {
                let trimmed = self.note_draft.trim().to_string();
                if !trimmed.is_empty() {
                    self.notes.add(trimmed);
                    self.note_draft.clear();
                }
            }
            Message::NoteToggle(id) => {
                self.notes.toggle(id);
            }
            Message::NoteDelete(id) => {
                self.notes.delete(id);
            }
            Message::Noop => {}
        }
        Task::none()
    }

    fn view(&self) -> Element<'_, Self::Message> {
        let palette = self.config.palette();
        let mut pill_items: Vec<Element<'_, Self::Message>> = Vec::new();

        if self.config.show_pill_media && self.media.is_playing() {
            let short_title = truncate_label(&self.media.title, 16);
            let mut media_row: Vec<Element<'_, Self::Message>> = Vec::new();
            if let Some(ref handle) = self.media.art_handle {
                media_row.push(
                    image(handle.clone())
                        .width(Length::Fixed(16.0))
                        .height(Length::Fixed(16.0))
                        .content_fit(ContentFit::Cover)
                        .border_radius(4.0)
                        .into(),
                );
            }
            media_row.push(self.view_eq_bars(false));
            media_row.push(text(short_title).size(12).into());
            let media_chip = container(
                row::with_children(media_row)
                    .spacing(6)
                    .align_y(Alignment::Center),
            )
            .padding([2, 8])
            .class(style::indicator_chip_class(palette));
            pill_items.push(media_chip.into());
        }

        if self.config.show_pill_timer {
            if let Some(alarm) = self.alarms.ringing() {
                let alarm_chip = container(
                    row![
                        icon::from_name("alarm-symbolic").size(13),
                        text(format!("{}!", alarm.formatted_time())).size(12)
                    ]
                    .spacing(4)
                    .align_y(Alignment::Center),
                )
                .padding([2, 8])
                .class(style::alarm_ring_chip_class());
                pill_items.push(alarm_chip.into());
            }

            if self.timer.is_active_indicator() {
                let timer_chip = container(
                    row![
                        icon::from_name("alarm-symbolic").size(13),
                        text(self.timer.formatted_remaining()).size(12)
                    ]
                    .spacing(4)
                    .align_y(Alignment::Center),
                )
                .padding([2, 8])
                .class(style::timer_chip_class());
                pill_items.push(timer_chip.into());
            }

            if self.stopwatch.is_active_indicator() {
                let sw_chip = container(
                    row![
                        icon::from_name("preferences-system-time-symbolic").size(13),
                        text(self.stopwatch.formatted_short()).size(12)
                    ]
                    .spacing(4)
                    .align_y(Alignment::Center),
                )
                .padding([2, 8])
                .class(style::stopwatch_chip_class());
                pill_items.push(sw_chip.into());
            }
        }

        if self.config.show_pill_clock {
            let formatted_clock = self.now.format("%a, %b %-d  %H:%M").to_string();
            pill_items.push(text(formatted_clock).size(13).into());
        }

        if self.config.show_pill_reminders {
            if let Some(summary) = self.calendar.events.today_pill_summary(
                self.now.date_naive(),
                self.now.hour(),
                self.now.minute(),
            ) {
                let sym = if summary.is_reminder {
                    "alarm-symbolic"
                } else {
                    "x-office-calendar-symbolic"
                };
                let reminder_chip = container(
                    row![
                        container(Space::new().width(5.0).height(5.0))
                            .class(style::calendar_dot_class(summary.color)),
                        icon::from_name(sym).size(12),
                        text(summary.label).size(12)
                    ]
                    .spacing(5)
                    .align_y(Alignment::Center),
                )
                .padding([2, 8])
                .class(style::reminder_chip_class(summary.color));
                pill_items.push(reminder_chip.into());
            }
        }

        if self.config.show_pill_battery && self.power.charging {
            let charge_chip = container(
                row![
                    icon::from_name("battery-full-charging-symbolic").size(13),
                    text(format!("{}%", self.power.percentage.round() as u8)).size(12)
                ]
                .spacing(4)
                .align_y(Alignment::Center),
            )
            .padding([2, 8])
            .class(style::charging_chip_class());
            pill_items.push(charge_chip.into());
        }

        if self.config.show_mod_calendar && self.network.hotspot_active {
            let hotspot_chip = container(
                row![
                    icon::from_name("network-wireless-hotspot-symbolic").size(13),
                    text("AP").size(11)
                ]
                .spacing(4)
                .align_y(Alignment::Center),
            )
            .padding([2, 8])
            .class(style::hotspot_chip_class());
            pill_items.push(hotspot_chip.into());
        }

        if pill_items.is_empty() {
            pill_items.push(icon::from_name("preferences-system-symbolic").size(14).into());
        }

        let pill_body = container(
            row::with_children(pill_items)
                .spacing(8)
                .align_y(Alignment::Center),
        )
        .padding([4, 14])
        .class(style::idle_pill_class(self.popup.is_some(), palette));

        let trigger = button::custom(pill_body)
            .padding(0)
            .class(cosmic::theme::Button::AppletIcon)
            .on_press_down(Message::TogglePopup);

        self.core.applet.autosize_window(trigger).into()
    }

    fn view_window(&self, _id: Id) -> Element<'_, Self::Message> {
        let palette = self.config.palette();

        let inner: Element<'_, Self::Message> = if self.show_settings {
            settings_view::view_settings(
                &self.config,
                palette,
                &self.accent_draft,
                &self.background_draft,
                &self.text_draft,
            )
        } else {
            let settings_btn = button::custom(
                container(icon::from_name("preferences-system-symbolic").size(16))
                    .width(Length::Fixed(32.0))
                    .height(Length::Fixed(32.0))
                    .align_x(Horizontal::Center)
                    .align_y(Vertical::Center)
                    .class(style::transport_button_circle_class(palette)),
            )
            .padding(0)
            .class(cosmic::theme::Button::AppletIcon)
            .on_press(Message::ToggleSettings);

            let mut header_items: Vec<Element<'_, Self::Message>> = vec![
                column![
                    text(self.now.format("%A, %B %-d").to_string()).size(18),
                    text(self.now.format("%H:%M").to_string()).size(13),
                ]
                .spacing(2)
                .into(),
                space::horizontal().into(),
            ];

            if self.config.show_mod_calendar {
                header_items.push(self.view_system_badges());
            }
            header_items.push(settings_btn.into());

            let header = row::with_children(header_items)
                .spacing(8)
                .align_y(Alignment::Center)
                .width(Length::Fill);

            let content_section: Element<'_, Self::Message> = if !self.config.has_any_popup_module() {
                container(
                    column![
                        icon::from_name("preferences-system-symbolic").size(28),
                        text("All modules hidden — open Settings to enable them").size(14),
                        button::suggested("Open Settings").on_press(Message::ToggleSettings),
                    ]
                    .spacing(10)
                    .align_x(Alignment::Center),
                )
                .padding(32)
                .width(Length::Fill)
                .align_x(Horizontal::Center)
                .class(style::glass_card_class(palette))
                .into()
            } else {
                let mut left_cards: Vec<Element<'_, Self::Message>> = Vec::new();
                if self.config.show_mod_calendar {
                    left_cards.push(
                        container(calendar::view_calendar(&self.calendar, palette))
                            .padding(14)
                            .width(Length::Fill)
                            .class(style::glass_card_class(palette))
                            .into(),
                    );
                }
                if self.config.show_mod_sysmon {
                    left_cards.push(
                        container(self.view_sysmon())
                            .padding(14)
                            .width(Length::Fill)
                            .class(style::glass_card_class(palette))
                            .into(),
                    );
                }

                let mut right_cards: Vec<Element<'_, Self::Message>> = Vec::new();
                if self.config.show_mod_media {
                    right_cards.push(
                        container(self.view_media_player())
                            .padding(14)
                            .width(Length::Fill)
                            .class(style::glass_card_class(palette))
                            .into(),
                    );
                }
                if self.config.show_mod_clock_tools {
                    right_cards.push(
                        container(self.view_clock_widget())
                            .padding(14)
                            .width(Length::Fill)
                            .class(style::glass_card_class(palette))
                            .into(),
                    );
                }
                if self.config.show_mod_notes {
                    right_cards.push(
                        container(self.view_notes_widget())
                            .padding(14)
                            .width(Length::Fill)
                            .class(style::glass_card_class(palette))
                            .into(),
                    );
                }

                match (left_cards.is_empty(), right_cards.is_empty()) {
                    (false, false) => row![
                        column::with_children(left_cards)
                            .spacing(12)
                            .width(Length::FillPortion(10)),
                        column::with_children(right_cards)
                            .spacing(12)
                            .width(Length::FillPortion(11)),
                    ]
                    .spacing(12)
                    .width(Length::Fill)
                    .into(),
                    (false, true) => column::with_children(left_cards)
                        .spacing(12)
                        .width(Length::Fill)
                        .into(),
                    _ => column::with_children(right_cards)
                        .spacing(12)
                        .width(Length::Fill)
                        .into(),
                }
            };

            column![header, content_section]
                .spacing(14)
                .width(Length::Fill)
                .into()
        };

        let body = container(inner)
            .padding(18)
            .width(Length::Fixed(720.0))
            .class(style::popup_surface_class(palette));

        self.core
            .applet
            .popup_container(body)
            .limits(
                Limits::NONE
                    .min_width(680.0)
                    .max_width(760.0)
                    .min_height(1.0)
                    .max_height(820.0),
            )
            .into()
    }

    fn style(&self) -> Option<cosmic::iced::theme::Style> {
        Some(cosmic::applet::style())
    }
}

impl IslandApplet {
    fn view_system_badges(&self) -> Element<'_, Message> {
        let palette = self.config.palette();
        let mut badges: Vec<Element<'_, Message>> = Vec::new();

        let battery_icon = if self.power.charging {
            "battery-full-charging-symbolic"
        } else {
            "battery-good-symbolic"
        };

        let battery_label = if let Some(ref rem) = self.power.time_remaining {
            format!("{}% · {}", self.power.percentage.round() as u8, rem)
        } else {
            format!("{}%", self.power.percentage.round() as u8)
        };

        badges.push(
            container(
                row![
                    icon::from_name(battery_icon).size(15),
                    text(battery_label).size(12),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
            )
            .padding([6, 10])
            .class(style::badge_surface_class(self.power.charging, palette))
            .into(),
        );

        let hotspot_label = if self.network.hotspot_active {
            if self.network.hotspot_ssid.is_empty() {
                "Hotspot On".to_string()
            } else {
                format!("AP · {}", truncate_label(&self.network.hotspot_ssid, 12))
            }
        } else {
            "Hotspot Off".to_string()
        };

        let hotspot_btn = button::custom(
            container(
                row![
                    icon::from_name("network-wireless-hotspot-symbolic").size(15),
                    text(hotspot_label).size(12),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
            )
            .padding([6, 10])
            .class(style::badge_surface_class(self.network.hotspot_active, palette)),
        )
        .padding(0)
        .class(cosmic::theme::Button::AppletIcon)
        .on_press(Message::ToggleHotspot);

        badges.push(hotspot_btn.into());

        row::with_children(badges)
            .spacing(8)
            .align_y(Alignment::Center)
            .into()
    }

    fn view_sysmon(&self) -> Element<'_, Message> {
        column![
            text("System Monitor").size(13),
            row![
                self.view_usage_meter("CPU", self.sys_stats.cpu_percent, true),
                self.view_usage_meter("RAM", self.sys_stats.ram_percent, false),
            ]
            .spacing(12)
            .width(Length::Fill),
            row![
                column![
                    text("Download").size(11),
                    text(sysmon::format_rate(self.sys_stats.rx_bytes_per_sec)).size(13),
                ]
                .spacing(2)
                .width(Length::FillPortion(1)),
                column![
                    text("Upload").size(11),
                    text(sysmon::format_rate(self.sys_stats.tx_bytes_per_sec)).size(13),
                ]
                .spacing(2)
                .width(Length::FillPortion(1)),
            ]
            .spacing(12)
            .width(Length::Fill),
        ]
        .spacing(10)
        .width(Length::Fill)
        .into()
    }

    fn view_usage_meter<'a>(
        &self,
        label: &'a str,
        percent: f32,
        is_cpu: bool,
    ) -> Element<'a, Message> {
        let palette = self.config.palette();
        let clamped = percent.clamp(0.0, 100.0);
        let filled = clamped.round() as u16;
        let remaining = 100u16.saturating_sub(filled);

        let mut bar_segments: Vec<Element<'a, Message>> = Vec::new();
        if filled > 0 {
            bar_segments.push(
                container(Space::new().width(Length::Fill).height(Length::Fixed(6.0)))
                    .width(Length::FillPortion(filled))
                    .height(Length::Fixed(6.0))
                    .class(style::progress_fill_class(is_cpu, palette))
                    .into(),
            );
        }
        if remaining > 0 {
            bar_segments.push(
                Space::new()
                    .width(Length::FillPortion(remaining))
                    .height(Length::Fixed(6.0))
                    .into(),
            );
        }

        let bar = container(row::with_children(bar_segments).width(Length::Fill))
            .width(Length::Fill)
            .height(Length::Fixed(6.0))
            .class(style::progress_track_class());

        column![
            row![
                text(label).size(11),
                space::horizontal(),
                text(format!("{:.0}%", clamped)).size(15),
            ]
            .align_y(Alignment::Center)
            .width(Length::Fill),
            bar,
        ]
        .spacing(5)
        .width(Length::FillPortion(1))
        .into()
    }

    fn view_media_player(&self) -> Element<'_, Message> {
        let palette = self.config.palette();
        let title_text = if self.media.title.is_empty() {
            "No active player".to_string()
        } else {
            truncate_label(&self.media.title, 26)
        };

        let artist_text = if self.media.artist.is_empty() {
            if self.media.player_identity.is_empty() {
                "Waiting for MPRIS playback".to_string()
            } else {
                truncate_label(&self.media.player_identity, 28)
            }
        } else {
            truncate_label(&self.media.artist, 28)
        };

        let player_label = if self.media.player_identity.is_empty() {
            "Player".to_string()
        } else {
            truncate_label(&self.media.player_identity, 14)
        };

        let status_label = if self.media.is_playing() {
            format!("MPRIS · {} · Playing", player_label)
        } else if self.media.bus_name.is_some() {
            format!("MPRIS · {} · Paused", player_label)
        } else {
            "MPRIS · Ready".to_string()
        };

        let status_row: Element<'_, Message> = if self.media.is_playing() {
            row![self.view_eq_bars(false), text(status_label).size(11)]
                .spacing(6)
                .align_y(Alignment::Center)
                .into()
        } else {
            text(status_label).size(11).into()
        };

        let play_icon = if self.media.is_playing() {
            "media-playback-pause-symbolic"
        } else {
            "media-playback-start-symbolic"
        };

        let artwork: Element<'_, Message> = if let Some(ref handle) = self.media.art_handle {
            container(
                image(handle.clone())
                    .width(Length::Fixed(48.0))
                    .height(Length::Fixed(48.0))
                    .content_fit(ContentFit::Cover)
                    .border_radius(12.0),
            )
            .width(Length::Fixed(48.0))
            .height(Length::Fixed(48.0))
            .class(style::artwork_frame_class(palette))
            .into()
        } else if self.media.is_playing() {
            container(self.view_eq_bars(true))
                .width(Length::Fixed(48.0))
                .height(Length::Fixed(48.0))
                .align_x(Horizontal::Center)
                .align_y(Vertical::Center)
                .class(style::artwork_frame_class(palette))
                .into()
        } else {
            container(icon::from_name("audio-x-generic-symbolic").size(22))
                .width(Length::Fixed(48.0))
                .height(Length::Fixed(48.0))
                .align_x(Horizontal::Center)
                .align_y(Vertical::Center)
                .class(style::artwork_frame_class(palette))
                .into()
        };

        let prev_btn = button::custom(
            container(icon::from_name("media-skip-backward-symbolic").size(15))
                .width(Length::Fixed(32.0))
                .height(Length::Fixed(32.0))
                .align_x(Horizontal::Center)
                .align_y(Vertical::Center)
                .class(style::transport_button_circle_class(palette)),
        )
        .padding(0)
        .class(cosmic::theme::Button::AppletIcon)
        .on_press(Message::MediaAction(MediaCommand::Previous));

        let play_btn = button::custom(
            container(icon::from_name(play_icon).size(16))
                .width(Length::Fixed(36.0))
                .height(Length::Fixed(36.0))
                .align_x(Horizontal::Center)
                .align_y(Vertical::Center)
                .class(style::play_button_circle_class(palette)),
        )
        .padding(0)
        .class(cosmic::theme::Button::AppletIcon)
        .on_press(Message::MediaAction(MediaCommand::PlayPause));

        let next_btn = button::custom(
            container(icon::from_name("media-skip-forward-symbolic").size(15))
                .width(Length::Fixed(32.0))
                .height(Length::Fixed(32.0))
                .align_x(Horizontal::Center)
                .align_y(Vertical::Center)
                .class(style::transport_button_circle_class(palette)),
        )
        .padding(0)
        .class(cosmic::theme::Button::AppletIcon)
        .on_press(Message::MediaAction(MediaCommand::Next));

        let controls = row![prev_btn, play_btn, next_btn]
            .spacing(6)
            .align_y(Alignment::Center);

        row![
            artwork,
            column![
                text(title_text).size(14),
                text(artist_text).size(12),
                status_row,
            ]
            .spacing(2)
            .width(Length::Fill),
            controls,
        ]
        .spacing(12)
        .align_y(Alignment::Center)
        .width(Length::Fill)
        .into()
    }

    fn view_clock_widget(&self) -> Element<'_, Message> {
        let palette = self.config.palette();

        let tab_rail = container(
            row![
                clock_tab_button("Timer", ClockTab::Timer, self.clock_tab == ClockTab::Timer),
                clock_tab_button(
                    "Stopwatch",
                    ClockTab::Stopwatch,
                    self.clock_tab == ClockTab::Stopwatch,
                ),
                clock_tab_button("Alarm", ClockTab::Alarm, self.clock_tab == ClockTab::Alarm),
            ]
            .spacing(4)
            .width(Length::Fill),
        )
        .padding(4)
        .width(Length::Fill)
        .class(style::clock_tab_bar_class());

        let mut sections: Vec<Element<'_, Message>> = vec![tab_rail.into()];

        if let Some(ringing) = self.alarms.ringing() {
            let banner = container(
                row![
                    icon::from_name("alarm-symbolic").size(16),
                    text(format!("Alarm {} ringing", ringing.formatted_time())).size(13),
                    space::horizontal(),
                    button::suggested("Dismiss").on_press(Message::AlarmDismiss),
                ]
                .spacing(10)
                .align_y(Alignment::Center)
                .width(Length::Fill),
            )
            .padding([8, 12])
            .width(Length::Fill)
            .class(style::alarm_ring_chip_class());
            sections.push(banner.into());
        }

        match self.clock_tab {
            ClockTab::Timer => {
                let target_label = self.timer.format_target_label();
                let fill_pct = (self.timer.progress_fraction() * 100.0).round() as u16;
                let fill_portion = fill_pct.max(if self.timer.remaining_secs > 0 { 1 } else { 0 });
                let rem_portion = 100u16.saturating_sub(fill_portion);

                let mut bar_children: Vec<Element<'_, Message>> = Vec::new();
                if fill_portion > 0 {
                    bar_children.push(
                        container(Space::new().width(Length::Fill).height(Length::Fixed(6.0)))
                            .width(Length::FillPortion(fill_portion))
                            .height(Length::Fixed(6.0))
                            .class(style::progress_fill_class(true, palette))
                            .into(),
                    );
                }
                if rem_portion > 0 {
                    bar_children.push(
                        Space::new()
                            .width(Length::FillPortion(rem_portion))
                            .height(Length::Fixed(6.0))
                            .into(),
                    );
                }

                let progress_track = container(row::with_children(bar_children).width(Length::Fill))
                    .width(Length::Fill)
                    .height(Length::Fixed(6.0))
                    .class(style::progress_track_class());

                let display_well = container(
                    column![
                        text(self.timer.formatted_remaining()).size(32),
                        text(format!(
                            "{} · {} target",
                            self.timer.status_label(),
                            target_label
                        ))
                        .size(11),
                        progress_track,
                    ]
                    .spacing(8)
                    .align_x(Alignment::Center)
                    .width(Length::Fill),
                )
                .padding([14, 16])
                .width(Length::Fill)
                .class(style::clock_well_class(palette));
                sections.push(display_well.into());

                let presets_row = row![
                    preset_button("5m", 300, self.timer.initial_secs == 300),
                    preset_button("15m", 900, self.timer.initial_secs == 900),
                    preset_button("25m", 1500, self.timer.initial_secs == 1500),
                    button::standard("-1m")
                        .width(Length::FillPortion(1))
                        .on_press(Message::TimerAdjust(-60)),
                    button::standard("+1m")
                        .width(Length::FillPortion(1))
                        .on_press(Message::TimerAdjust(60)),
                ]
                .spacing(6)
                .width(Length::Fill);
                sections.push(presets_row.into());

                let toggle_label = if self.timer.running { "Pause" } else { "Start" };
                let actions_row = row![
                    button::suggested(toggle_label)
                        .width(Length::Fill)
                        .on_press(Message::TimerToggle),
                    button::standard("Reset").on_press(Message::TimerReset),
                ]
                .spacing(8)
                .align_y(Alignment::Center)
                .width(Length::Fill);
                sections.push(actions_row.into());
            }
            ClockTab::Stopwatch => {
                let lap_count = self.stopwatch.laps.len();
                let lap_word = if lap_count == 1 { "lap" } else { "laps" };

                let display_well = container(
                    column![
                        text(self.stopwatch.formatted_full()).size(32),
                        text(format!(
                            "{} · {} {}",
                            self.stopwatch.status_label(),
                            lap_count,
                            lap_word
                        ))
                        .size(11),
                    ]
                    .spacing(6)
                    .align_x(Alignment::Center)
                    .width(Length::Fill),
                )
                .padding([14, 16])
                .width(Length::Fill)
                .class(style::clock_well_class(palette));
                sections.push(display_well.into());

                let toggle_label = if self.stopwatch.running { "Pause" } else { "Start" };
                let lap_btn = if self.stopwatch.elapsed_tenths > 0 {
                    button::standard("Lap").on_press(Message::StopwatchLap)
                } else {
                    button::standard("Lap")
                };

                let actions_row = row![
                    button::suggested(toggle_label)
                        .width(Length::Fill)
                        .on_press(Message::StopwatchToggle),
                    lap_btn,
                    button::standard("Reset").on_press(Message::StopwatchReset),
                ]
                .spacing(8)
                .align_y(Alignment::Center)
                .width(Length::Fill);
                sections.push(actions_row.into());

                if self.stopwatch.laps.is_empty() {
                    sections.push(
                        container(
                            text("Start the stopwatch, then press Lap to record splits.").size(12),
                        )
                        .width(Length::Fill)
                        .align_x(Horizontal::Center)
                        .padding([4, 0])
                        .into(),
                    );
                } else {
                    let mut lap_rows: Vec<Element<'_, Message>> = Vec::new();
                    let total_laps = self.stopwatch.laps.len();
                    for (idx, lap_tenths) in self.stopwatch.laps.iter().take(4).enumerate() {
                        let lap_num = total_laps.saturating_sub(idx);
                        let prev_lap = self.stopwatch.laps.get(idx + 1).copied().unwrap_or(0);
                        let split_tenths = lap_tenths.saturating_sub(prev_lap);
                        let split_text = format!("+{}", Stopwatch::format_tenths(split_tenths));
                        let total_text = Stopwatch::format_tenths(*lap_tenths);
                        lap_rows.push(
                            container(
                                row![
                                    text(format!("Lap {}", lap_num)).size(12),
                                    space::horizontal(),
                                    text(split_text).size(11),
                                    space::horizontal(),
                                    text(total_text).size(12),
                                ]
                                .spacing(8)
                                .align_y(Alignment::Center)
                                .width(Length::Fill),
                            )
                            .padding([6, 10])
                            .width(Length::Fill)
                            .class(style::clock_row_class(palette))
                            .into(),
                        );
                    }
                    sections.push(column::with_children(lap_rows).spacing(6).into());
                }
            }
            ClockTab::Alarm => {
                let hour_stepper = row![
                    button::standard("-").on_press(Message::AlarmAdjustHour(-1)),
                    column![
                        text(format!("{:02}", self.alarm_draft_hour)).size(28),
                        text("Hour").size(10),
                    ]
                    .spacing(2)
                    .align_x(Alignment::Center),
                    button::standard("+").on_press(Message::AlarmAdjustHour(1)),
                ]
                .spacing(8)
                .align_y(Alignment::Center);

                let minute_stepper = row![
                    button::standard("-").on_press(Message::AlarmAdjustMinute(-5)),
                    column![
                        text(format!("{:02}", self.alarm_draft_minute)).size(28),
                        text("Min").size(10),
                    ]
                    .spacing(2)
                    .align_x(Alignment::Center),
                    button::standard("+").on_press(Message::AlarmAdjustMinute(5)),
                ]
                .spacing(8)
                .align_y(Alignment::Center);

                let dial_row = row![
                    space::horizontal(),
                    hour_stepper,
                    text(":").size(24),
                    minute_stepper,
                    space::horizontal(),
                ]
                .spacing(12)
                .align_y(Alignment::Center)
                .width(Length::Fill);

                let add_label = format!(
                    "Add alarm for {:02}:{:02}",
                    self.alarm_draft_hour, self.alarm_draft_minute
                );

                let dial_well = container(
                    column![
                        dial_row,
                        button::suggested(add_label)
                            .width(Length::Fill)
                            .on_press(Message::AlarmAdd),
                    ]
                    .spacing(12)
                    .width(Length::Fill),
                )
                .padding([12, 14])
                .width(Length::Fill)
                .class(style::clock_well_class(palette));
                sections.push(dial_well.into());

                let list_header = row![
                    text("Scheduled Alarms").size(11),
                    space::horizontal(),
                    text(format!("{} active · 24h", self.alarms.enabled_count())).size(11),
                ]
                .align_y(Alignment::Center)
                .width(Length::Fill);
                sections.push(list_header.into());

                let mut alarm_rows: Vec<Element<'_, Message>> = Vec::new();
                for alarm in self.alarms.items().iter().take(4) {
                    alarm_rows.push(self.view_alarm_row(alarm, palette));
                }
                if alarm_rows.is_empty() {
                    alarm_rows.push(
                        container(text("No alarms scheduled yet.").size(12))
                            .width(Length::Fill)
                            .align_x(Horizontal::Center)
                            .padding([6, 0])
                            .into(),
                    );
                }
                sections.push(column::with_children(alarm_rows).spacing(6).into());
            }
        }

        column::with_children(sections)
            .spacing(12)
            .width(Length::Fill)
            .into()
    }

    fn view_alarm_row<'a>(
        &self,
        alarm: &'a AlarmItem,
        palette: crate::config::ThemePalette,
    ) -> Element<'a, Message> {
        let alarm_id = alarm.id;
        container(
            row![
                toggler(alarm.enabled).on_toggle(move |_| Message::AlarmToggle(alarm_id)),
                text(alarm.formatted_time()).size(14),
                text(alarm.label.as_str()).size(12).width(Length::Fill),
                button::icon(icon::from_name("user-trash-symbolic"))
                    .icon_size(14)
                    .on_press(Message::AlarmDelete(alarm_id)),
            ]
            .spacing(10)
            .align_y(Alignment::Center)
            .width(Length::Fill),
        )
        .padding([8, 12])
        .width(Length::Fill)
        .class(style::clock_row_class(palette))
        .into()
    }

    fn view_notes_widget(&self) -> Element<'_, Message> {
        let input_row = row![
            text_input("Add quick note or reminder...", &self.note_draft)
                .on_input(Message::NoteDraftChanged)
                .on_submit(|_| Message::NoteAdd)
                .width(Length::Fill),
            button::suggested("Add").on_press(Message::NoteAdd),
        ]
        .spacing(8)
        .align_y(Alignment::Center);

        let mut list_items: Vec<Element<'_, Message>> = Vec::new();
        for note in self.notes.items().iter().take(5) {
            list_items.push(self.view_note_row(note));
        }

        if list_items.is_empty() {
            list_items.push(text("No reminders saved yet.").size(12).into());
        }

        column![
            text("Quick Notes & Reminders").size(13),
            input_row,
            column::with_children(list_items).spacing(6),
        ]
        .spacing(8)
        .width(Length::Fill)
        .into()
    }

    fn view_note_row<'a>(&self, note: &'a QuickNote) -> Element<'a, Message> {
        let check_icon = if note.done {
            "checkbox-checked-symbolic"
        } else {
            "checkbox-symbolic"
        };

        let label = if note.done {
            format!("[x] {}", note.text)
        } else {
            note.text.clone()
        };

        row![
            button::icon(icon::from_name(check_icon))
                .icon_size(14)
                .on_press(Message::NoteToggle(note.id)),
            text(label).size(13).width(Length::Fill),
            button::icon(icon::from_name("user-trash-symbolic"))
                .icon_size(14)
                .on_press(Message::NoteDelete(note.id)),
        ]
        .spacing(6)
        .align_y(Alignment::Center)
        .width(Length::Fill)
        .into()
    }

    fn view_eq_bars(&self, large: bool) -> Element<'_, Message> {
        let palette = self.config.palette();
        let t = self.eq_phase;
        let (bar_w, gap, min_h, span_h, box_h) = if large {
            (4.0, 3, 5.0, 17.0, 22.0)
        } else {
            (3.0, 2, 3.0, 9.0, 12.0)
        };
        let box_w = bar_w * 3.0 + (gap as f32) * 2.0;
        let h1 = eq_bar_height(t, 0.92, 0.00, min_h, span_h)
            .round()
            .clamp(min_h, box_h);
        let h2 = eq_bar_height(t, 0.78, 0.22, min_h, span_h)
            .round()
            .clamp(min_h, box_h);
        let h3 = eq_bar_height(t, 1.06, 0.44, min_h, span_h)
            .round()
            .clamp(min_h, box_h);

        container(
            row![
                eq_bar_slot(bar_w, h1, box_h, palette),
                eq_bar_slot(bar_w, h2, box_h, palette),
                eq_bar_slot(bar_w, h3, box_h, palette)
            ]
            .spacing(gap)
            .align_y(Alignment::End),
        )
        .width(Length::Fixed(box_w))
        .height(Length::Fixed(box_h))
        .align_y(Vertical::Bottom)
        .into()
    }
}

fn eq_animation_subscription() -> Subscription<Message> {
    Subscription::run(|| {
        cosmic::iced::stream::channel(
            4,
            move |mut output: mpsc::Sender<Message>| async move {
                let mut ticker = tokio::time::interval(Duration::from_millis(66));
                ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
                loop {
                    ticker.tick().await;
                    if output.send(Message::EqTick).await.is_err() {
                        break;
                    }
                }
            },
        )
    })
}

fn clock_tab_button<'a>(label: &'a str, tab: ClockTab, active: bool) -> Element<'a, Message> {
    let btn = if active {
        button::suggested(label)
    } else {
        button::standard(label)
    };
    btn.width(Length::FillPortion(1))
        .on_press(Message::ClockTabSelected(tab))
        .into()
}

fn preset_button<'a>(label: &'a str, secs: u64, active: bool) -> Element<'a, Message> {
    let btn = if active {
        button::suggested(label)
    } else {
        button::standard(label)
    };
    btn.width(Length::FillPortion(1))
        .on_press(Message::TimerPreset(secs))
        .into()
}

fn eq_bar_slot(
    width: f32,
    height: f32,
    box_h: f32,
    palette: crate::config::ThemePalette,
) -> Element<'static, Message> {
    let clamped_h = height.clamp(2.0, box_h);
    let top_gap = (box_h - clamped_h).max(0.0);
    let bar = container(
        Space::new()
            .width(Length::Fixed(width))
            .height(Length::Fixed(clamped_h)),
    )
    .width(Length::Fixed(width))
    .height(Length::Fixed(clamped_h))
    .class(style::eq_bar_class(palette));

    column![
        Space::new()
            .width(Length::Fixed(width))
            .height(Length::Fixed(top_gap)),
        bar
    ]
    .width(Length::Fixed(width))
    .height(Length::Fixed(box_h))
    .into()
}

fn eq_bar_height(t: f32, period_secs: f32, delay_secs: f32, min_h: f32, span_h: f32) -> f32 {
    let angle = ((t + delay_secs) / period_secs) * std::f32::consts::TAU;
    let primary = 0.5 - 0.5 * angle.cos();
    let harmonic = 0.5 - 0.5 * (angle * 1.5 + 0.7).cos();
    let wave = (primary * 0.75 + harmonic * 0.25).clamp(0.0, 1.0);
    min_h + wave * span_h
}

fn truncate_label(input: &str, max_chars: usize) -> String {
    let mut chars = input.chars();
    let collected: String = chars.by_ref().take(max_chars).collect();
    if chars.next().is_some() {
        format!("{}...", collected.trim_end())
    } else {
        collected
    }
}

async fn send_desktop_notification(
    summary: String,
    body: String,
    category: &'static str,
    icon_name: &'static str,
) {
    let sent_via_dbus = match zbus::Connection::session().await {
        Ok(conn) => {
            let mut hints: HashMap<&str, Value<'_>> = HashMap::new();
            hints.insert("desktop-entry", Value::from("com.system76.CosmicAppletIsland"));
            hints.insert("category", Value::from(category));
            hints.insert("urgency", Value::from(2u8));
            hints.insert("suppress-sound", Value::from(false));
            hints.insert(
                "sound-name",
                Value::from(if category == "alarm" {
                    "alarm-clock-elapsed"
                } else {
                    "complete"
                }),
            );
            conn.call_method(
                Some("org.freedesktop.Notifications"),
                "/org/freedesktop/Notifications",
                Some("org.freedesktop.Notifications"),
                "Notify",
                &(
                    "COSMIC Dynamic Island",
                    0u32,
                    icon_name,
                    summary.as_str(),
                    body.as_str(),
                    Vec::<&str>::new(),
                    hints,
                    -1i32,
                ),
            )
            .await
            .is_ok()
        }
        Err(_) => false,
    };

    if !sent_via_dbus {
        let _ = tokio::process::Command::new("notify-send")
            .args([
                "-a",
                "COSMIC Dynamic Island",
                "-u",
                "critical",
                "-i",
                icon_name,
                "-c",
                category,
                &summary,
                &body,
            ])
            .output()
            .await;
    }

    play_notification_ting().await;
}

fn build_ting_wav_bytes() -> Vec<u8> {
    let sample_rate: u32 = 44_100;
    let total_samples: usize = 220_500;
    let data_bytes: u32 = (total_samples * 2) as u32;
    let riff_size: u32 = 36 + data_bytes;
    let mut wav = Vec::with_capacity(44 + data_bytes as usize);
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&riff_size.to_le_bytes());
    wav.extend_from_slice(b"WAVE");
    wav.extend_from_slice(b"fmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&sample_rate.to_le_bytes());
    wav.extend_from_slice(&(sample_rate * 2).to_le_bytes());
    wav.extend_from_slice(&2u16.to_le_bytes());
    wav.extend_from_slice(&16u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_bytes.to_le_bytes());

    let tau = std::f32::consts::TAU;
    let strike_offsets = [0.0_f32, 1.0_f32, 2.0_f32, 3.0_f32, 4.0_f32];
    for i in 0..total_samples {
        let t = i as f32 / sample_rate as f32;
        let mut mixed = 0.0_f32;
        for &offset in &strike_offsets {
            if t < offset {
                continue;
            }
            let st = t - offset;
            if st > 1.35 {
                continue;
            }
            let attack = (st / 0.004).min(1.0);
            let p1 = (tau * 1567.98_f32 * st).sin() * (-st * 4.4_f32).exp() * 0.50 * attack;
            let p2 = (tau * 3135.96_f32 * st).sin() * (-st * 7.5_f32).exp() * 0.25 * attack;
            let p3 = (tau * 4327.0_f32 * st).sin() * (-st * 12.0_f32).exp() * 0.14 * attack;
            let p4 = if st > 0.085 {
                let dt = st - 0.085;
                let sh_attack = (dt / 0.004).min(1.0);
                (tau * 2093.0_f32 * dt).sin() * (-dt * 4.8_f32).exp() * 0.30 * sh_attack
            } else {
                0.0
            };
            mixed += p1 + p2 + p3 + p4;
        }
        let pcm = (mixed.clamp(-0.98, 0.98) * i16::MAX as f32) as i16;
        wav.extend_from_slice(&pcm.to_le_bytes());
    }
    wav
}

async fn play_notification_ting() {
    let wav_path = std::env::temp_dir().join("cosmic_applet_island_ting_v2.wav");
    let wav_bytes = build_ting_wav_bytes();
    let needs_write = std::fs::metadata(&wav_path)
        .map(|meta| meta.len() != wav_bytes.len() as u64)
        .unwrap_or(true);
    if !needs_write || std::fs::write(&wav_path, &wav_bytes).is_ok() {
        let path_str = wav_path.to_string_lossy().into_owned();
        for player in ["pw-play", "paplay", "aplay"] {
            if let Ok(status) = tokio::process::Command::new(player)
                .arg(&path_str)
                .status()
                .await
            {
                if status.success() {
                    return;
                }
            }
        }
        if let Ok(status) = tokio::process::Command::new("ffplay")
            .args(["-nodisp", "-autoexit", "-loglevel", "quiet", &path_str])
            .status()
            .await
        {
            if status.success() {
                return;
            }
        }
        if let Ok(status) = tokio::process::Command::new("mpv")
            .args(["--no-video", "--really-quiet", &path_str])
            .status()
            .await
        {
            if status.success() {
                return;
            }
        }
    }

    for _ in 0..5 {
        let mut played = false;
        for sound_id in ["complete", "bell", "message-new-instant"] {
            if let Ok(status) = tokio::process::Command::new("canberra-gtk-play")
                .args(["-i", sound_id, "-d", "COSMIC Dynamic Island Ting"])
                .status()
                .await
            {
                if status.success() {
                    played = true;
                    break;
                }
            }
        }
        if !played {
            break;
        }
        tokio::time::sleep(Duration::from_millis(850)).await;
    }
}
