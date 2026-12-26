//! Profiles page: the config files the other pages save to.

use crate::rows::clear;
use crate::settings_clamp::SettingsClamp;
use okshell_common::scoped_effects::EffectScope;
use okshell_common::text_entry_dialog::{
    TextEntryDialogInit, TextEntryDialogModel, TextEntryDialogOutput,
};
use okshell_config::config_manager::config_manager;
use okshell_config::errors::{
    ProfileCreateError, ProfileDeleteError, ProfileDuplicateError, ProfileRenameError,
};
use okshell_i18n::t;
use reactive_graph::prelude::Get;
use relm4::gtk::prelude::*;
use relm4::{Component, ComponentParts, ComponentSender, Controller, gtk};

pub(crate) struct ProfileSettingsModel {
    active_profile: Option<String>,
    available_profiles: Vec<String>,
    pending_delete: Option<String>,
    profile_error: Option<String>,
    new_profile_dialog: Option<Controller<TextEntryDialogModel>>,
    rename_profile_dialog: Option<Controller<TextEntryDialogModel>>,
    duplicate_profile_dialog: Option<Controller<TextEntryDialogModel>>,
    _effects: EffectScope,
}

#[derive(Debug)]
pub(crate) enum ProfileSettingsInput {
    ActiveProfileEffect(Option<String>),
    AvailableProfilesEffect(Vec<String>),
    NewProfileClicked,
    ActivateProfileClicked(String),
    NewProfileNameChosen(String),
    DialogCanceled,
    DeleteProfileClicked(String),
    DeleteProfileConfirmed(String),
    DeleteProfileCanceled,
    RenameProfileClicked(String),
    RenameProfileChosen(String, String),
    DuplicateProfileClicked(String),
    DuplicateProfileChosen(String, String),
}

#[relm4::component(pub)]
impl Component for ProfileSettingsModel {
    type CommandOutput = ();
    type Input = ProfileSettingsInput;
    type Output = ();
    type Init = ();

    view! {
        #[root]
        gtk::ScrolledWindow {
            set_vscrollbar_policy: gtk::PolicyType::Automatic,
            set_hscrollbar_policy: gtk::PolicyType::Never,
            set_propagate_natural_height: false,
            set_propagate_natural_width: false,
            set_hexpand: true,
            set_vexpand: true,

            SettingsClamp::new(720) {
                set_hexpand: true,

                #[wrap(Some)]
                set_child = &gtk::Box {
                    add_css_class: "settings-page",
                    set_orientation: gtk::Orientation::Vertical,
                    set_spacing: 24,

                    gtk::Box {
                        set_orientation: gtk::Orientation::Horizontal,
                        set_spacing: 16,

                        gtk::Box {
                            set_orientation: gtk::Orientation::Vertical,
                            set_hexpand: true,
                            set_valign: gtk::Align::Center,

                            gtk::Label {
                                set_css_classes: &["label-xl-bold", "settings-page-title"],
                                set_label: &t!("profiles-page-title"),
                                set_halign: gtk::Align::Start,
                            },
                            gtk::Label {
                                set_css_classes: &["label-small", "settings-row-subtitle"],
                                set_label: &t!("profiles-description"),
                                set_halign: gtk::Align::Start,
                                set_xalign: 0.0,
                                set_wrap: true,
                                set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                            },
                        },

                        gtk::Button {
                            set_css_classes: &["label-medium", "ok-button-primary"],
                            set_label: &t!("profiles-new"),
                            set_valign: gtk::Align::Center,
                            connect_clicked => ProfileSettingsInput::NewProfileClicked,
                        },
                    },

                    gtk::Box {
                        set_orientation: gtk::Orientation::Vertical,
                        set_spacing: 8,

                        #[name = "profile_list"]
                        gtk::Box {
                            add_css_class: "settings-group",
                            set_orientation: gtk::Orientation::Vertical,
                        },

                        gtk::Label {
                            set_css_classes: &["label-small", "settings-row-subtitle"],
                            set_halign: gtk::Align::Start,
                            set_xalign: 0.0,
                            set_wrap: true,
                            set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                            #[watch]
                            set_visible: model.profile_error.is_some(),
                            #[watch]
                            set_label: model.profile_error.as_deref().unwrap_or(""),
                        },
                    },
                },
            },
        }
    }

    fn init(
        _params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let mut effects = EffectScope::new();

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let active_profile = config_manager().active_profile().get();
            sender_clone.input(ProfileSettingsInput::ActiveProfileEffect(active_profile));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let available_profiles = config_manager().available_profiles().get();
            sender_clone.input(ProfileSettingsInput::AvailableProfilesEffect(
                available_profiles,
            ));
        });

        let model = ProfileSettingsModel {
            active_profile: None,
            available_profiles: Vec::new(),
            pending_delete: None,
            profile_error: None,
            new_profile_dialog: None,
            rename_profile_dialog: None,
            duplicate_profile_dialog: None,
            _effects: effects,
        };

        let widgets = view_output!();

        ComponentParts { model, widgets }
    }

    fn update_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        message: Self::Input,
        sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            ProfileSettingsInput::ActivateProfileClicked(name) => {
                if self.active_profile.as_deref() != Some(name.as_str()) {
                    config_manager().set_active_profile(Some(name));
                }
            }
            ProfileSettingsInput::ActiveProfileEffect(profile) => {
                self.active_profile = profile;
                self.rebuild_profile_rows(&widgets.profile_list, &sender);
            }
            ProfileSettingsInput::AvailableProfilesEffect(profiles) => {
                if self
                    .pending_delete
                    .as_ref()
                    .is_some_and(|p| !profiles.contains(p))
                {
                    self.pending_delete = None;
                }
                self.available_profiles = profiles;
                self.rebuild_profile_rows(&widgets.profile_list, &sender);
            }
            ProfileSettingsInput::NewProfileClicked => {
                let dialog = TextEntryDialogModel::builder()
                    .launch(TextEntryDialogInit {
                        message: t!("profiles-new-dialog-message"),
                        negative_label: t!("common-cancel"),
                        positive_label: t!("profiles-new-dialog-create"),
                        entry_placeholder: t!("profiles-new-dialog-placeholder"),
                        entry2_placeholder: String::new(),
                        show_second_entry: false,
                    })
                    .forward(sender.input_sender(), |msg| match msg {
                        TextEntryDialogOutput::PositiveSelected(name, _) => {
                            ProfileSettingsInput::NewProfileNameChosen(name)
                        }
                        TextEntryDialogOutput::NegativeSelected => {
                            ProfileSettingsInput::DialogCanceled
                        }
                    });

                self.new_profile_dialog = Some(dialog);
            }
            ProfileSettingsInput::NewProfileNameChosen(name) => {
                self.profile_error = config_manager()
                    .create_profile(name.trim())
                    .err()
                    .map(|e| create_error_message(&e));
            }
            ProfileSettingsInput::RenameProfileClicked(name) => {
                self.profile_error = None;
                let from = name.clone();
                let dialog = TextEntryDialogModel::builder()
                    .launch(TextEntryDialogInit {
                        message: t!("profiles-rename-dialog-message", name = name.as_str()),
                        negative_label: t!("common-cancel"),
                        positive_label: t!("common-rename"),
                        entry_placeholder: t!("profiles-rename-dialog-placeholder"),
                        entry2_placeholder: String::new(),
                        show_second_entry: false,
                    })
                    .forward(sender.input_sender(), move |msg| match msg {
                        TextEntryDialogOutput::PositiveSelected(to, _) => {
                            ProfileSettingsInput::RenameProfileChosen(from.clone(), to)
                        }
                        TextEntryDialogOutput::NegativeSelected => {
                            ProfileSettingsInput::DialogCanceled
                        }
                    });

                self.rename_profile_dialog = Some(dialog);
            }
            ProfileSettingsInput::RenameProfileChosen(from, to) => {
                self.profile_error = config_manager()
                    .rename_profile(&from, to.trim())
                    .err()
                    .map(|e| rename_error_message(&e));
            }
            ProfileSettingsInput::DuplicateProfileClicked(name) => {
                self.profile_error = None;
                let source = name.clone();
                let dialog = TextEntryDialogModel::builder()
                    .launch(TextEntryDialogInit {
                        message: t!("profiles-duplicate-dialog-message", name = name.as_str()),
                        negative_label: t!("common-cancel"),
                        positive_label: t!("common-duplicate"),
                        entry_placeholder: t!(
                            "profiles-duplicate-default-name",
                            name = name.as_str()
                        ),
                        entry2_placeholder: String::new(),
                        show_second_entry: false,
                    })
                    .forward(sender.input_sender(), move |msg| match msg {
                        TextEntryDialogOutput::PositiveSelected(new, _) => {
                            ProfileSettingsInput::DuplicateProfileChosen(source.clone(), new)
                        }
                        TextEntryDialogOutput::NegativeSelected => {
                            ProfileSettingsInput::DialogCanceled
                        }
                    });

                self.duplicate_profile_dialog = Some(dialog);
            }
            ProfileSettingsInput::DuplicateProfileChosen(source, new) => {
                self.profile_error = config_manager()
                    .duplicate_profile(&source, new.trim())
                    .err()
                    .map(|e| duplicate_error_message(&e));
            }
            ProfileSettingsInput::DialogCanceled => {
                // do nothing
            }
            ProfileSettingsInput::DeleteProfileClicked(name) => {
                self.profile_error = None;
                self.pending_delete = Some(name);
                self.rebuild_profile_rows(&widgets.profile_list, &sender);
            }
            ProfileSettingsInput::DeleteProfileConfirmed(name) => {
                self.pending_delete = None;
                if self.available_profiles.len() > 1 {
                    self.profile_error = config_manager()
                        .delete_profile(name.as_str())
                        .err()
                        .map(|e| delete_error_message(&e));
                }
                self.rebuild_profile_rows(&widgets.profile_list, &sender);
            }
            ProfileSettingsInput::DeleteProfileCanceled => {
                self.pending_delete = None;
                self.rebuild_profile_rows(&widgets.profile_list, &sender);
            }
        }

        self.update_view(widgets, sender);
    }
}

impl ProfileSettingsModel {
    fn rebuild_profile_rows(&self, list: &gtk::Box, sender: &ComponentSender<Self>) {
        clear(list);

        let can_delete = self.available_profiles.len() > 1;

        for name in &self.available_profiles {
            let is_active = self.active_profile.as_deref() == Some(name.as_str());
            let is_pending = self.pending_delete.as_deref() == Some(name.as_str());

            let row = gtk::Box::new(gtk::Orientation::Horizontal, 16);
            row.add_css_class("settings-row");

            let text = gtk::Box::new(gtk::Orientation::Vertical, 0);
            text.set_hexpand(true);
            text.set_valign(gtk::Align::Center);

            let title = gtk::Label::new(Some(name));
            title.set_css_classes(&["label-medium", "settings-row-title"]);
            title.set_halign(gtk::Align::Start);
            title.set_ellipsize(gtk::pango::EllipsizeMode::End);
            text.append(&title);

            if is_pending {
                let subtitle = gtk::Label::new(Some(&t!("profiles-delete-confirm")));
                subtitle.set_css_classes(&["label-small", "settings-row-subtitle"]);
                subtitle.set_halign(gtk::Align::Start);
                subtitle.set_xalign(0.0);
                subtitle.set_wrap(true);
                subtitle.set_natural_wrap_mode(gtk::NaturalWrapMode::None);
                text.append(&subtitle);
            }

            row.append(&text);

            let buttons = gtk::Box::new(gtk::Orientation::Horizontal, 8);
            buttons.set_valign(gtk::Align::Center);

            if is_pending {
                let cancel = gtk::Button::with_label(&t!("common-cancel"));
                cancel.set_css_classes(&["label-medium", "ok-button-surface-container-low"]);
                let s = sender.clone();
                cancel.connect_clicked(move |_| {
                    s.input(ProfileSettingsInput::DeleteProfileCanceled);
                });
                buttons.append(&cancel);

                let confirm = gtk::Button::with_label(&t!("common-delete"));
                confirm.set_css_classes(&["label-medium", "ok-button-primary"]);
                let s = sender.clone();
                let n = name.clone();
                confirm.connect_clicked(move |_| {
                    s.input(ProfileSettingsInput::DeleteProfileConfirmed(n.clone()));
                });
                buttons.append(&confirm);
            } else {
                if is_active {
                    let active = gtk::Label::new(Some(&t!("profiles-active")));
                    active.set_css_classes(&["label-medium-bold", "settings-row-subtitle"]);
                    active.set_valign(gtk::Align::Center);
                    buttons.append(&active);
                } else {
                    let activate = gtk::Button::with_label(&t!("profiles-activate"));
                    activate.set_css_classes(&["label-medium", "ok-button-primary"]);
                    let s = sender.clone();
                    let n = name.clone();
                    activate.connect_clicked(move |_| {
                        s.input(ProfileSettingsInput::ActivateProfileClicked(n.clone()));
                    });
                    buttons.append(&activate);
                }

                let menu_items = gtk::Box::new(gtk::Orientation::Vertical, 2);
                let popover = gtk::Popover::new();
                popover.set_has_arrow(false);
                popover.set_position(gtk::PositionType::Bottom);
                popover.set_child(Some(&menu_items));

                let entries: [(String, bool, fn(String) -> ProfileSettingsInput); 3] = [
                    (
                        t!("common-rename"),
                        true,
                        ProfileSettingsInput::RenameProfileClicked,
                    ),
                    (
                        t!("common-duplicate"),
                        true,
                        ProfileSettingsInput::DuplicateProfileClicked,
                    ),
                    (
                        t!("common-delete"),
                        can_delete,
                        ProfileSettingsInput::DeleteProfileClicked,
                    ),
                ];
                for (label, sensitive, make_input) in entries {
                    let item = gtk::Button::with_label(&label);
                    item.set_css_classes(&["label-medium", "flat"]);
                    item.set_sensitive(sensitive);
                    if let Some(child) = item.child().and_downcast::<gtk::Label>() {
                        child.set_xalign(0.0);
                    }
                    let s = sender.clone();
                    let n = name.clone();
                    let p = popover.clone();
                    item.connect_clicked(move |_| {
                        p.popdown();
                        s.input(make_input(n.clone()));
                    });
                    menu_items.append(&item);
                }

                let more = gtk::MenuButton::new();
                more.set_icon_name("dots-vertical-symbolic");
                more.set_tooltip_text(Some(&t!("profiles-more-actions")));
                more.set_valign(gtk::Align::Center);
                more.set_size_request(40, 40);
                more.set_popover(Some(&popover));
                if let Some(inner) = more.first_child() {
                    inner.add_css_class("ok-button-surface-container-low");
                }
                buttons.append(&more);
            }

            row.append(&buttons);
            list.append(&row);
        }
    }
}

fn create_error_message(e: &ProfileCreateError) -> String {
    match e {
        ProfileCreateError::InvalidName => t!("profiles-error-invalid-name"),
        ProfileCreateError::AlreadyExists => t!("profiles-error-already-exists"),
        ProfileCreateError::Io(e) => t!("profiles-error-create", error = e.to_string()),
    }
}

fn rename_error_message(e: &ProfileRenameError) -> String {
    match e {
        ProfileRenameError::InvalidName => t!("profiles-error-invalid-name"),
        ProfileRenameError::NotFound => t!("profiles-error-not-found"),
        ProfileRenameError::AlreadyExists => t!("profiles-error-already-exists"),
        ProfileRenameError::Io(e) => t!("profiles-error-rename", error = e.to_string()),
    }
}

fn duplicate_error_message(e: &ProfileDuplicateError) -> String {
    match e {
        ProfileDuplicateError::InvalidName => t!("profiles-error-invalid-name"),
        ProfileDuplicateError::NotFound => t!("profiles-error-not-found"),
        ProfileDuplicateError::AlreadyExists => t!("profiles-error-already-exists"),
        ProfileDuplicateError::Io(e) => {
            t!("profiles-error-duplicate", error = e.to_string())
        }
    }
}

fn delete_error_message(e: &ProfileDeleteError) -> String {
    match e {
        ProfileDeleteError::NotFound => t!("profiles-error-not-found"),
        ProfileDeleteError::Io(e) => t!("profiles-error-delete", error = e.to_string()),
    }
}
