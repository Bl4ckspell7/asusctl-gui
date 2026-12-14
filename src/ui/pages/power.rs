use adw::prelude::*;
use gtk4::glib;
use gtk4::glib::prelude::ObjectExt;
use gtk4::prelude::*;
use gtk4::subclass::prelude::*;
use libadwaita as adw;
use std::cell::{Cell, RefCell};

use crate::backend::{self, PowerProfile, ProfileState};
use crate::ui::{Refreshable, show_backend_error};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ChargeMode {
    FullCapacity,
    Balanced,
    MaxLifespan,
    Custom,
}

impl ChargeMode {
    const ALL: [Self; 4] = [
        Self::FullCapacity,
        Self::Balanced,
        Self::MaxLifespan,
        Self::Custom,
    ];

    const fn label(self) -> &'static str {
        match self {
            Self::FullCapacity => "Full Capacity",
            Self::Balanced => "Balanced",
            Self::MaxLifespan => "Max Lifespan",
            Self::Custom => "Custom",
        }
    }

    const fn description(self) -> &'static str {
        match self {
            Self::FullCapacity => "Charge to 100% for maximum battery runtime",
            Self::Balanced => "Charge to 80% for everyday use",
            Self::MaxLifespan => "Charge to 60% to maximize battery lifespan",
            Self::Custom => "Choose a custom charge limit with the slider",
        }
    }

    const fn limit(self) -> Option<u8> {
        match self {
            Self::FullCapacity => Some(100),
            Self::Balanced => Some(80),
            Self::MaxLifespan => Some(60),
            Self::Custom => None,
        }
    }

    const fn index(self) -> u32 {
        match self {
            Self::FullCapacity => 0,
            Self::Balanced => 1,
            Self::MaxLifespan => 2,
            Self::Custom => 3,
        }
    }

    const fn from_index(index: u32) -> Option<Self> {
        match index {
            0 => Some(Self::FullCapacity),
            1 => Some(Self::Balanced),
            2 => Some(Self::MaxLifespan),
            3 => Some(Self::Custom),
            _ => None,
        }
    }

    const fn from_limit(limit: u8) -> Self {
        match limit {
            100 => Self::FullCapacity,
            80 => Self::Balanced,
            60 => Self::MaxLifespan,
            _ => Self::Custom,
        }
    }

    const fn for_refreshed_limit(limit: u8, current: Option<Self>) -> Self {
        match current {
            Some(Self::Custom) => Self::Custom,
            _ => Self::from_limit(limit),
        }
    }
}

mod imp {
    use super::*;

    #[derive(Debug, Default)]
    pub struct PowerPage {
        pub available: RefCell<bool>,
        pub charge_control_available: RefCell<bool>,
        pub profile_radios: RefCell<Vec<gtk4::CheckButton>>,
        pub ac_combo: RefCell<Option<adw::ComboRow>>,
        pub battery_combo: RefCell<Option<adw::ComboRow>>,
        pub charge_preset_group: RefCell<Option<adw::ToggleGroup>>,
        pub charge_scale: RefCell<Option<gtk4::Scale>>,
        /// Last values read from or written to asusd, restored when a write
        /// fails and the re-read fails too.
        pub confirmed_profiles: Cell<ProfileState>,
        pub confirmed_charge_limit: Cell<Option<u8>>,
        pub refreshing: RefCell<bool>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for PowerPage {
        const NAME: &'static str = "PowerPage";
        type Type = super::PowerPage;
        type ParentType = gtk4::Box;
    }

    impl ObjectImpl for PowerPage {
        fn constructed(&self) {
            self.parent_constructed();
            self.obj().setup_ui();
            self.obj().refresh_data();
        }
    }

    impl WidgetImpl for PowerPage {}
    impl BoxImpl for PowerPage {}
}

glib::wrapper! {
    pub struct PowerPage(ObjectSubclass<imp::PowerPage>)
        @extends gtk4::Box, gtk4::Widget,
        @implements gtk4::Accessible, gtk4::Buildable, gtk4::ConstraintTarget, gtk4::Orientable;
}

impl PowerPage {
    pub fn new() -> Self {
        glib::Object::builder()
            .property("orientation", gtk4::Orientation::Vertical)
            .property("spacing", 24)
            .property("margin-top", 24)
            .property("margin-bottom", 24)
            .property("margin-start", 24)
            .property("margin-end", 24)
            .build()
    }

    fn setup_ui(&self) {
        let imp = self.imp();
        let features = backend::detect_features();

        if !features.asusctl_installed {
            *imp.available.borrow_mut() = false;
            let status = adw::StatusPage::builder()
                .icon_name("gnome-power-manager-symbolic")
                .title("Power Profiles Unavailable")
                .description("asusctl is not installed. Install asusctl to manage power profiles and charge control.")
                .vexpand(true)
                .build();
            self.append(&status);
            return;
        }

        *imp.available.borrow_mut() = true;
        *imp.charge_control_available.borrow_mut() = features.has_charge_control;

        // Page title
        let title = gtk4::Label::builder()
            .label("Power Profiles")
            .css_classes(["title-1"])
            .halign(gtk4::Align::Start)
            .build();

        self.append(&title);

        // Current profile group
        let current_group = adw::PreferencesGroup::builder()
            .title("Current Profile")
            .build();

        let profiles = [
            (
                PowerProfile::Quiet,
                "Quiet",
                "power-profile-power-saver-symbolic",
                "Reduced fan noise, lower performance",
            ),
            (
                PowerProfile::Balanced,
                "Balanced",
                "power-profile-balanced-symbolic",
                "Balance between performance and noise",
            ),
            (
                PowerProfile::Performance,
                "Performance",
                "power-profile-performance-symbolic",
                "Maximum performance",
            ),
        ];

        let mut radios: Vec<gtk4::CheckButton> = Vec::new();
        let mut first_radio: Option<gtk4::CheckButton> = None;

        for (profile, name, icon, description) in profiles {
            let row = adw::ActionRow::builder()
                .title(name)
                .subtitle(description)
                .activatable(true)
                .build();

            let icon_widget = gtk4::Image::from_icon_name(icon);
            row.add_prefix(&icon_widget);

            let radio = gtk4::CheckButton::builder()
                .valign(gtk4::Align::Center)
                .build();

            // Set the group for radio button behavior
            if let Some(ref group) = first_radio {
                radio.set_group(Some(group));
            } else {
                first_radio = Some(radio.clone());
            }

            // Connect toggled handler to set profile
            let profile_clone = profile;
            let this = self.clone();
            radio.connect_toggled(move |button| {
                if *this.imp().refreshing.borrow() || !button.is_active() {
                    return;
                }
                match backend::set_profile(profile_clone) {
                    Ok(()) => this.imp().confirmed_profiles.set(ProfileState {
                        active: Some(profile_clone),
                        ..this.imp().confirmed_profiles.get()
                    }),
                    Err(e) => {
                        log::error!("Failed to set profile: {e}");
                        show_backend_error(&this, "Couldn’t change the power profile", &e);
                        this.reconcile_profiles_after_write_failure();
                    }
                }
            });

            row.add_suffix(&radio);
            row.set_activatable_widget(Some(&radio));

            radios.push(radio);
            current_group.add(&row);
        }

        imp.profile_radios.replace(radios);

        self.append(&current_group);

        // AC power profile group
        let ac_group = adw::PreferencesGroup::builder()
            .title("On AC Power")
            .description("Profile to use when connected to power")
            .build();

        let ac_combo = adw::ComboRow::builder()
            .title("Power Profile")
            .model(&gtk4::StringList::new(&[
                "Quiet",
                "Balanced",
                "Performance",
            ]))
            .selected(2) // Performance by default on AC
            .build();

        // Connect AC combo to set profile on AC power
        {
            let this = self.clone();
            ac_combo.connect_selected_notify(move |combo| {
                if *this.imp().refreshing.borrow() {
                    return;
                }
                let profile = match combo.selected() {
                    0 => PowerProfile::Quiet,
                    1 => PowerProfile::Balanced,
                    2 => PowerProfile::Performance,
                    _ => return, // "Other": nothing to write
                };
                match backend::set_profile_ac(profile) {
                    Ok(()) => this.imp().confirmed_profiles.set(ProfileState {
                        on_ac: Some(profile),
                        ..this.imp().confirmed_profiles.get()
                    }),
                    Err(e) => {
                        log::error!("Failed to set AC profile: {e}");
                        show_backend_error(&this, "Couldn’t change the AC power profile", &e);
                        this.reconcile_profiles_after_write_failure();
                    }
                }
            });
        }

        imp.ac_combo.replace(Some(ac_combo.clone()));
        ac_group.add(&ac_combo);
        self.append(&ac_group);

        // Battery profile group
        let battery_group = adw::PreferencesGroup::builder()
            .title("On Battery")
            .description("Profile to use when on battery power")
            .build();

        let battery_combo = adw::ComboRow::builder()
            .title("Power Profile")
            .model(&gtk4::StringList::new(&[
                "Quiet",
                "Balanced",
                "Performance",
            ]))
            .selected(0) // Quiet by default on battery
            .build();

        // Connect battery combo to set profile on battery power
        {
            let this = self.clone();
            battery_combo.connect_selected_notify(move |combo| {
                if *this.imp().refreshing.borrow() {
                    return;
                }
                let profile = match combo.selected() {
                    0 => PowerProfile::Quiet,
                    1 => PowerProfile::Balanced,
                    2 => PowerProfile::Performance,
                    _ => return, // "Other": nothing to write
                };
                match backend::set_profile_battery(profile) {
                    Ok(()) => this.imp().confirmed_profiles.set(ProfileState {
                        on_battery: Some(profile),
                        ..this.imp().confirmed_profiles.get()
                    }),
                    Err(e) => {
                        log::error!("Failed to set battery profile: {e}");
                        show_backend_error(&this, "Couldn’t change the battery power profile", &e);
                        this.reconcile_profiles_after_write_failure();
                    }
                }
            });
        }

        imp.battery_combo.replace(Some(battery_combo.clone()));
        battery_group.add(&battery_combo);
        self.append(&battery_group);

        // Battery settings group (only if charge control is supported)
        if features.has_charge_control {
            let battery_settings = adw::PreferencesGroup::builder()
                .title("Battery Settings")
                .build();

            let charge_preset_row = adw::ActionRow::builder()
                .title("Charge Presets")
                .subtitle("Quick charge limits")
                .build();

            let charge_preset_group = adw::ToggleGroup::builder()
                .can_shrink(true)
                .valign(gtk4::Align::Center)
                .build();

            for mode in ChargeMode::ALL {
                charge_preset_group.add(
                    adw::Toggle::builder()
                        .label(mode.label())
                        .tooltip(mode.description())
                        .description(mode.description())
                        .build(),
                );
            }
            charge_preset_group.set_active(gtk4::INVALID_LIST_POSITION);

            {
                let this = self.clone();
                charge_preset_group.connect_active_notify(move |group| {
                    if *this.imp().refreshing.borrow() {
                        return;
                    }

                    let Some(mode) = ChargeMode::from_index(group.active()) else {
                        return;
                    };

                    this.set_custom_charge_limit_enabled(mode == ChargeMode::Custom);

                    let Some(limit) = mode.limit() else {
                        return;
                    };

                    match backend::set_charge_limit(limit) {
                        Ok(()) => this.apply_charge_limit(limit),
                        Err(e) => {
                            log::error!("Failed to set charge limit: {e}");
                            show_backend_error(&this, "Couldn’t change the charge limit", &e);
                            this.reconcile_charge_limit_after_write_failure();
                        }
                    }
                });
            }

            imp.charge_preset_group
                .replace(Some(charge_preset_group.clone()));
            charge_preset_row.add_suffix(&charge_preset_group);
            battery_settings.add(&charge_preset_row);

            let charge_limit_row = adw::ActionRow::builder()
                .title("Charge Limit")
                .subtitle("Limit maximum charge to extend battery lifespan")
                .build();

            let charge_scale = gtk4::Scale::builder()
                .orientation(gtk4::Orientation::Horizontal)
                .adjustment(&gtk4::Adjustment::new(80.0, 20.0, 100.0, 5.0, 10.0, 0.0))
                .hexpand(true)
                .valign(gtk4::Align::Center)
                .sensitive(false)
                .draw_value(true)
                .digits(0)
                .round_digits(0)
                .build();

            // Connect charge scale to set charge limit
            {
                let this = self.clone();
                charge_scale.connect_value_changed(move |scale| {
                    if *this.imp().refreshing.borrow() {
                        return;
                    }
                    let value = scale.value() as u8;
                    match backend::set_charge_limit(value) {
                        Ok(()) => this.apply_charge_limit(value),
                        Err(e) => {
                            log::error!("Failed to set charge limit: {e}");
                            show_backend_error(&this, "Couldn’t change the charge limit", &e);
                            this.reconcile_charge_limit_after_write_failure();
                        }
                    }
                });
            }

            imp.charge_scale.replace(Some(charge_scale.clone()));
            charge_limit_row.add_suffix(&charge_scale);
            battery_settings.add(&charge_limit_row);

            self.append(&battery_settings);
        }
    }

    /// A `None` profile shows no radio and "Other" in a combo, never a wrong profile.
    fn apply_profile_state(&self, state: ProfileState) {
        let imp = self.imp();
        *imp.refreshing.borrow_mut() = true;
        imp.confirmed_profiles.set(state);

        {
            let radios = imp.profile_radios.borrow();
            let _guards: Vec<_> = radios.iter().map(|radio| radio.freeze_notify()).collect();
            match state.active {
                Some(profile) => {
                    if let Some(radio) = radios.get(profile_index(profile) as usize) {
                        radio.set_active(true);
                    }
                }
                None => radios.iter().for_each(|radio| radio.set_active(false)),
            }
        }

        for (combo, profile) in [
            (&imp.ac_combo, state.on_ac),
            (&imp.battery_combo, state.on_battery),
        ] {
            if let Some(combo) = combo.borrow().as_ref() {
                let _guard = combo.freeze_notify();
                show_combo_profile(combo, profile);
            }
        }

        *imp.refreshing.borrow_mut() = false;
    }

    fn reconcile_profiles_after_write_failure(&self) {
        match backend::get_profile_state() {
            Ok(state) => self.apply_profile_state(state),
            Err(e) => {
                log::error!("Failed to reconcile profile state after write failure: {e}");
                self.apply_profile_state(self.imp().confirmed_profiles.get());
            }
        }
    }

    fn apply_charge_limit(&self, limit: u8) {
        let imp = self.imp();
        *imp.refreshing.borrow_mut() = true;
        imp.confirmed_charge_limit.set(Some(limit));

        let current_mode = imp
            .charge_preset_group
            .borrow()
            .as_ref()
            .and_then(|group| ChargeMode::from_index(group.active()));
        let mode = ChargeMode::for_refreshed_limit(limit, current_mode);

        if let Some(scale) = imp.charge_scale.borrow().as_ref() {
            let _guard = scale.freeze_notify();
            scale.set_value(limit as f64);
            scale.set_sensitive(mode == ChargeMode::Custom);
        }

        if let Some(group) = imp.charge_preset_group.borrow().as_ref() {
            let _guard = group.freeze_notify();
            group.set_active(mode.index());
        }

        *imp.refreshing.borrow_mut() = false;
    }

    fn set_custom_charge_limit_enabled(&self, enabled: bool) {
        if let Some(scale) = self.imp().charge_scale.borrow().as_ref() {
            scale.set_sensitive(enabled);
        }
    }

    fn reconcile_charge_limit_after_write_failure(&self) {
        match backend::get_charge_limit_dbus() {
            Ok(limit) => self.apply_charge_limit(limit),
            Err(e) => {
                log::error!("Failed to reconcile charge limit after write failure: {e}");
                if let Some(limit) = self.imp().confirmed_charge_limit.get() {
                    self.apply_charge_limit(limit);
                }
            }
        }
    }

    /// Refresh/reload all data on this page
    fn refresh_data(&self) {
        let imp = self.imp();

        if !*imp.available.borrow() {
            return;
        }

        // Get current profile state via CLI (more reliable mapping)
        match backend::get_profile_state() {
            Ok(state) => self.apply_profile_state(state),
            Err(e) => {
                log::error!("Failed to get profile state: {e}");
            }
        }

        // Load charge limit via D-Bus (only if charge control is supported)
        if *imp.charge_control_available.borrow() {
            match backend::get_charge_limit_dbus() {
                Ok(limit) => self.apply_charge_limit(limit),
                Err(e) => {
                    log::error!("Failed to get charge limit: {e}");
                }
            }
        }
    }
}

/// Number of profiles the combos offer.
const PROFILE_COUNT: u32 = 3;

/// An AdwComboRow can't show "nothing selected", so a `None` profile selects
/// an "Other" item that exists only while asusd reports such a profile.
fn show_combo_profile(combo: &adw::ComboRow, profile: Option<PowerProfile>) {
    let Some(list) = combo.model().and_downcast::<gtk4::StringList>() else {
        return;
    };
    match profile {
        Some(profile) => {
            combo.set_selected(profile_index(profile));
            if list.n_items() > PROFILE_COUNT {
                list.remove(PROFILE_COUNT);
            }
        }
        None => {
            if list.n_items() == PROFILE_COUNT {
                list.append("Other");
            }
            combo.set_selected(PROFILE_COUNT);
        }
    }
}

/// Position in the radio list and in the AC/battery combos.
const fn profile_index(profile: PowerProfile) -> u32 {
    match profile {
        PowerProfile::Quiet => 0,
        PowerProfile::Balanced => 1,
        PowerProfile::Performance => 2,
    }
}

impl Default for PowerPage {
    fn default() -> Self {
        Self::new()
    }
}

impl Refreshable for PowerPage {
    fn refresh(&self) {
        self.refresh_data();
    }
}

#[cfg(test)]
#[path = "tests/power_tests.rs"]
mod tests;
