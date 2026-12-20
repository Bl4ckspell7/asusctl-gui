# Changelog

All notable changes to this project will be documented in this file.

## [0.5.2] - 2026-12-20

### Bug Fixes

- *(power)* Show unknown asusctl profiles as unset instead of failing
- *(ui)* Restore the last confirmed value when a write and its re-read fail
- *(aura)* Hide the mode help button when a mode has no help
- *(slash)* Log failed show-on state reads
- *(system)* Match keyboard brightness levels as whole words
- *(about)* Show Unknown for missing distribution and kernel

## [0.5.1] - 2026-11-04

### Features

- *(backend)* Read and set the boot sound
- *(ui)* Add System page with a boot sound switch

### Bug Fixes

- *(backend)* Treat errors asusctl prints on stdout as failures

### Documentation

- Mention the boot sound in README and app metadata
- Refresh screenshots

## [0.5.0] - 2026-11-03

### Features

- *(backend)* Add GPU mode switching via asus-armoury
- *(ui)* Add GPU page with reboot button
- *(backend)* Read and set Aura lighting power states
- *(ui)* Add lighting state switches to the Aura page

### Documentation

- Mention GPU switching in README and app metadata
- Mention Aura lighting states in README

## [0.4.3] - 2026-10-10

### Features

- *(prefs)* Add ROG key shortcut to open the app

### Bug Fixes

- *(app)* Raise existing window instead of opening a second one

## [0.4.2] - 2026-09-18

### Bug Fixes

- *(ui)* Round sliders to integers while dragging

## [0.4.0] - 2026-09-13

### Features

- *(ui)* Add charge limit presets

## [0.3.0] - 2026-09-10

### Features

- *(ui)* Show backend write failures in toasts

### Bug Fixes

- *(backend)* Tighten asusd service-down detection
- *(preferences)* Clarify refresh interval wording
- *(ui)* Restore Aura mode after failed updates
- *(ui)* Restore Slash controls after failed toggle
- *(slash)* Use asusctl 6.4 command syntax
- *(backend)* Preserve stderr from failed asusctl commands

### Documentation

- Require asusctl 6.4.0 or newer

## [0.2.0] - 2026-07-29

### Features

- *(renovate)* Add config and cargo-sources postUpgradeTask
- *(backend)* Read DMI info from sysfs
- *(about)* Show BIOS, vendors and serial number
- *(about)* Add copy button for revealed serial

## [0.1.2] - 2026-07-10

### Bug Fixes

- Refresh Cargo.lock and cargo-sources.json

### Documentation

- *(readme)* Update asusctl links to GitHub

## [0.1.1] - 2026-06-02

### Bug Fixes

- *(backend)* Detect missing asusctl under Flatpak
- *(flatpak)* Build on the stable branch

### Documentation

- *(readme)* Point install to GitHub releases
- Correct DEVELOPMENT.md prerequisite versions

## [0.1.0] - 2026-06-02

### Features

- Periodically refresh data
- Implement aura lighting mode controls
- Add keyboard shortcuts for Preferences/About, move Quit to separated menu section
- Log all backend setting changes to stderr
- Add custom rainbow effect with adjustable speed
- Add asus-armoury driver detection on About page
- Add distro and kernel version, reorganize About page sections
- Add Flatpak build support
- Add flatpak-spawn --host support for sandbox compatibility
- Update app icon to laptop with wrench design
- Async feature detection with loading spinner
- Replace eprintln! with log + env_logger
- Redesign app icon with gradient background
- Upgrade to libadwaita 1.9 and migrate to adw::Sidebar
- Collapse sidebar on narrow windows using adw::Breakpoint
- Upgrade to libadwaita 1.9 and migrate to adw::Sidebar
- Collapse sidebar on narrow windows using adw::Breakpoint
- *(ci)* Add manual release workflow

### Bug Fixes

- Gschema description
- About page: use different icons
- Update backend cli commands for asusctl version 6.3.0
- Prevent slash from auto-enabling on app startup
- Add refresh guards to power and aura pages
- Aura lighting mode not detected when changed externally
- Update CLI commands for asusctl 6.3.2
- Detect features at startup and gate UI for unsupported hardware
- Init pacman keyring before installing dependencies in CI
- Use freeze_notify guards to prevent GTK state warnings
- Read host os-release in Flatpak for real distro name
- Remove stack transition to prevent page switch flicker
- Use per-page ScrolledWindow to prevent scroll state transfer
- Regenerate `cargo-sources.json` for flatpak build, caused by `cargo.toml` changes
- Correct aura D-Bus mode mapping and color group visibility
- Use exact word matching for aura mode parsing to prevent substring false positives
- Regenerate cargo-sources.json for updated Cargo.lock
- Regenerate cargo-sources.json for updated Cargo.lock
- Display charge limit scale as integer (no decimals)
- Use v4_20 feature flag — v4_22 requires unreleased GTK 4.22
- Use v4_20 feature flag — v4_22 requires unreleased GTK 4.22
- Prevent content clipping on narrow window resize
- Increase minimum window height from 140 to 314
- Regenerate cargo-sources.json for updated Cargo.lock
- Refresh Cargo.lock and cargo-sources.json

### Refactor

- Split monolithic backend into feature modules
- Replace slash config file parsing with D-Bus reads
- Extract app name constant and update window title
- Extract default window dimensions as constants
- Use CARGO_PKG_VERSION for about dialog version
- Move unit tests into separate files under backend/tests/
- Replace aura mode toggle buttons with ComboRow dropdown
- Remove custom rainbow effect in favor of native asusctl rainbow modes

### Documentation

- Fix power page name
- Add screenshots section to README
- Add DEVELOPMENT.md and simplify README
- Reorganize README and DEVELOPMENT docs
- Clean up README and add flatpak install instructions
- Minor edit in `README.me`
- Minor edit in README.me
- Add CI build status badges to README
- Update AI disclaimer section in README
- Add trademark notice to README
- Add cargo update and cargo upgrade commands to DEVELOPMENT.md
- Add link to asusctl in requirements section

### Other

- Use correct website url
- Add sections Acknowledgements & License
