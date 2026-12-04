# COSMIC Dynamic Island (`Cosmic-Island`)

A native Rust `libcosmic` top-panel applet for **Pop!_OS COSMIC** modeled after an iPhone Dynamic Island.

<!-- coderabbit-ai-generated:v1 -->
[!WARNING]
> **Unmaintained proof of concept.** Not a System76 project, the COSMIC
> developers will not support it.
> Feel free to **Fork it, refactor it, update it.**
>
> **Written with Gemini 4 Neon rHigh.** This code was AI-generated step by step and tested by myself.

<!-- coderabbit-ai-generated-section:v1:1a30ab69abf2e5c035eb65696f5eb59aa42f4e6784e657536cc2ae7291b02230 -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:1f0bdbe4443f22dc550fb82e439cf070c8dbd65c9a4060dec801cda5c75ef1da -->

![Cosmic Island logo](assets/logo.webp)

## Screenshots

<!-- /coderabbit-ai-generated:v1 -->

### Desktop

![COSMIC Dynamic Island on the desktop](assets/screenshots/desktop.png)

### Control popup

![Calendar, system monitor, media controls, timer, and notes](assets/screenshots/control-popup.png)

### Panel indicator

![Panel indicator showing media playback and the clock](assets/screenshots/panel-indicator.png)

<!-- /coderabbit-ai-generated:v1 -->

## Features (v2.1.1)

- **In-Popup Preferences & `cosmic-config` Persistence**:
  - Dedicated Settings gear icon (`preferences-system-symbolic`) in the popup header
  - Follow COSMIC System Theme or customize Accent, Background/Pill, Text/Foreground, and Frosted Glass Opacity live with curated presets, validated hex inputs, and Reset to Defaults
  - Toggle individual Panel Pill Indicators and Popup Modules on or off with automatic background subscription gating and no empty-state trap
- **Idle 24-Hour Panel Pill**: Displays only Day, Date, and 24-hour Time (`Sun, Nov 29  14:26`) at rest, sleeping until the next exact minute boundary.
- **Dynamic Side Indicators (Idle & Active Pill)**: Compact tinted pills appear automatically when active for:
  - Today's scheduled Calendar events & reminders (colored dot + bell/calendar icon + event/reminder name + upcoming time, plus `+N` count)
  - Live MPRIS media playback (album artwork + animated 3-bar equalizer + track ticker)
  - Active countdown timer, lap stopwatch, and ringing 24-hour alarms
  - Battery charging percentage via UPower D-Bus
  - Wi-Fi Hotspot (AP mode) indicator via NetworkManager D-Bus
- **Frosted Glass Control Popup**:
  - Interactive Google-Calendar-style monthly Calendar with colored event dots, selected-day agenda, inline Reminder/Event composer (`events.json` + `notify-send`), and Today jump
  - Popup-gated System Monitor with **CPU & RAM progress bars** and live RX/TX throughput
  - MPRIS2 Media Player with live cover art and Previous / Play-Pause / Next controls
  - Redesigned **Time Tools**: Full-width segmented switcher, recessed hero display wells, Countdown Timer with live progress bar & quick presets, 100ms Lap Stopwatch with delta splits, and 24-hour Alarm stepper dial with native switches (`alarms.json` + `notify-send`)
  - Local JSON Quick Notes & Reminders (`notes.json`)

## Build Dependencies (Pop!_OS / Ubuntu)

```bash
sudo apt update && sudo apt install -y \
  build-essential pkg-config git curl \
  libxkbcommon-dev libwayland-dev libdbus-1-dev \
  libudev-dev libfontconfig1-dev libfreetype-dev \
  libexpat1-dev
```

## Build & Install Locally

```bash
git clone https://github.com/Yeswan-git/Cosmic-Island.git
cd Cosmic-Island
cargo build --release
install -Dm755 target/release/cosmic-applet-island ~/.local/bin/cosmic-applet-island
sudo install -Dm755 target/release/cosmic-applet-island /usr/local/bin/cosmic-applet-island
install -Dm644 data/com.system76.CosmicAppletIsland.desktop \
  ~/.local/share/applications/com.system76.CosmicAppletIsland.desktop
install -Dm644 assets/icons/hicolor/512x512/apps/com.system76.CosmicAppletIsland.png \
  ~/.local/share/icons/hicolor/512x512/apps/com.system76.CosmicAppletIsland.png
update-desktop-database ~/.local/share/applications
pkill -x cosmic-applet-island || true
pkill -x cosmic-panel || systemctl --user restart cosmic-panel.service
```

Then open **COSMIC Settings -> Desktop -> Panel -> Configure Panel Applets -> Center -> Add Applet** and select **COSMIC Dynamic Island**.

## License

MIT — see [LICENSE](./LICENSE).

## Uninstall / Delete Cosmic Island

First remove the applet from the panel in **COSMIC Settings -> Desktop -> Panel -> Configure Panel Applets**, then run:

```bash
# Stop the applet if it is running
pkill -x cosmic-applet-island || true

# Remove the binary (both install locations used above)
rm -f ~/.local/bin/cosmic-applet-island
sudo rm -f /usr/local/bin/cosmic-applet-island

# Remove the desktop entry and icon
rm -f ~/.local/share/applications/com.system76.CosmicAppletIsland.desktop
rm -rf ~/.local/share/cosmic/com.system76.CosmicAppletIsland
rm -f ~/.local/share/icons/hicolor/512x512/apps/com.system76.CosmicAppletIsland.png
update-desktop-database ~/.local/share/applications

# Restart the panel so the applet disappears completely
pkill -x cosmic-panel || systemctl --user restart cosmic-panel.service
```

Optional — also delete its saved settings, notes and alarms:

```bash
rm -rf ~/.config/cosmic/com.system76.CosmicAppletIsland
rm -rf ~/.local/share/cosmic-applet-island
```
