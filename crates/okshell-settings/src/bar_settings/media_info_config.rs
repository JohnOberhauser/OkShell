use okshell_config::schema::bars::{MediaInfoConfig, VerticalTextDirection};
use okshell_i18n::t;
use relm4::gtk::prelude::*;
use relm4::{Component, ComponentParts, ComponentSender, gtk};

#[derive(Debug)]
pub struct MediaInfoConfigModel {
    config: MediaInfoConfig,
}

#[derive(Debug)]
pub enum MediaInfoConfigInput {
    ShowArtistChanged(bool),
    MinLengthChanged(u32),
    MaxLengthChanged(u32),
    VerticalTextDirectionChanged(VerticalTextDirection),
}

#[derive(Debug)]
pub enum MediaInfoConfigOutput {
    Changed(MediaInfoConfig),
}

#[relm4::component(pub)]
impl Component for MediaInfoConfigModel {
    type CommandOutput = ();
    type Input = MediaInfoConfigInput;
    type Output = MediaInfoConfigOutput;
    type Init = MediaInfoConfig;

    view! {
        #[root]
        gtk::Box {
            add_css_class: "settings-group",
            set_orientation: gtk::Orientation::Vertical,

            gtk::Box {
                add_css_class: "settings-row",
                set_orientation: gtk::Orientation::Horizontal,
                set_spacing: 16,

                gtk::Box {
                    set_orientation: gtk::Orientation::Vertical,
                    set_hexpand: true,
                    set_valign: gtk::Align::Center,

                    gtk::Label {
                        set_css_classes: &["label-medium", "settings-row-title"],
                        set_label: &t!("bar-media-info-show-artist"),
                        set_halign: gtk::Align::Start,
                    },
                },

                gtk::Switch {
                    set_valign: gtk::Align::Center,
                    set_active: model.config.show_artist,
                    connect_active_notify[sender] => move |s| {
                        sender.input(MediaInfoConfigInput::ShowArtistChanged(s.is_active()));
                    },
                },
            },

            gtk::Box {
                add_css_class: "settings-row",
                set_orientation: gtk::Orientation::Horizontal,
                set_spacing: 16,

                gtk::Box {
                    set_orientation: gtk::Orientation::Vertical,
                    set_hexpand: true,
                    set_valign: gtk::Align::Center,

                    gtk::Label {
                        set_css_classes: &["label-medium", "settings-row-title"],
                        set_label: &t!("bar-media-info-min-length"),
                        set_halign: gtk::Align::Start,
                    },
                    gtk::Label {
                        set_css_classes: &["label-small", "settings-row-subtitle"],
                        set_label: &t!("bar-media-info-min-length-description"),
                        set_halign: gtk::Align::Start,
                        set_xalign: 0.0,
                        set_wrap: true,
                        set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                    },
                },

                gtk::SpinButton {
                    set_valign: gtk::Align::Center,
                    set_range: (0.0, 1000.0),
                    set_increments: (10.0, 50.0),
                    set_value: model.config.min_length as f64,
                    connect_value_changed[sender] => move |s| {
                        sender.input(MediaInfoConfigInput::MinLengthChanged(s.value() as u32));
                    },
                },
            },

            gtk::Box {
                add_css_class: "settings-row",
                set_orientation: gtk::Orientation::Horizontal,
                set_spacing: 16,

                gtk::Box {
                    set_orientation: gtk::Orientation::Vertical,
                    set_hexpand: true,
                    set_valign: gtk::Align::Center,

                    gtk::Label {
                        set_css_classes: &["label-medium", "settings-row-title"],
                        set_label: &t!("bar-media-info-max-length"),
                        set_halign: gtk::Align::Start,
                    },
                    gtk::Label {
                        set_css_classes: &["label-small", "settings-row-subtitle"],
                        set_label: &t!("bar-media-info-max-length-description"),
                        set_halign: gtk::Align::Start,
                        set_xalign: 0.0,
                        set_wrap: true,
                        set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                    },
                },

                gtk::SpinButton {
                    set_valign: gtk::Align::Center,
                    set_range: (50.0, 1000.0),
                    set_increments: (10.0, 50.0),
                    set_value: model.config.max_length as f64,
                    connect_value_changed[sender] => move |s| {
                        sender.input(MediaInfoConfigInput::MaxLengthChanged(s.value() as u32));
                    },
                },
            },

            gtk::Box {
                add_css_class: "settings-row",
                set_orientation: gtk::Orientation::Horizontal,
                set_spacing: 16,

                gtk::Box {
                    set_orientation: gtk::Orientation::Vertical,
                    set_hexpand: true,
                    set_valign: gtk::Align::Center,

                    gtk::Label {
                        set_css_classes: &["label-medium", "settings-row-title"],
                        set_label: &t!("bar-media-info-vertical-text-direction"),
                        set_halign: gtk::Align::Start,
                    },
                    gtk::Label {
                        set_css_classes: &["label-small", "settings-row-subtitle"],
                        set_label: &t!("bar-media-info-vertical-text-direction-description"),
                        set_halign: gtk::Align::Start,
                        set_xalign: 0.0,
                        set_wrap: true,
                        set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                    },
                },

                gtk::DropDown::new(
                    Some(VerticalTextDirection::ALL.map(VerticalTextDirection::display_name).into_iter().collect::<gtk::StringList>()),
                    gtk::Expression::NONE,
                ) {
                    set_width_request: 200,
                    set_valign: gtk::Align::Center,
                    set_selected: VerticalTextDirection::ALL
                        .iter()
                        .position(|d| *d == model.config.vertical_text_direction)
                        .unwrap_or(0) as u32,
                    connect_selected_notify[sender] => move |d| {
                        let direction = VerticalTextDirection::ALL
                            .get(d.selected() as usize)
                            .copied()
                            .unwrap_or_default();
                        sender.input(MediaInfoConfigInput::VerticalTextDirectionChanged(direction));
                    },
                },
            },
        }
    }

    fn init(
        config: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let model = MediaInfoConfigModel { config };

        let widgets = view_output!();

        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, sender: ComponentSender<Self>, _root: &Self::Root) {
        let config = &mut self.config;
        match message {
            MediaInfoConfigInput::ShowArtistChanged(v) => config.show_artist = v,
            MediaInfoConfigInput::MinLengthChanged(v) => config.min_length = v,
            MediaInfoConfigInput::MaxLengthChanged(v) => config.max_length = v,
            MediaInfoConfigInput::VerticalTextDirectionChanged(v) => {
                config.vertical_text_direction = v
            }
        }
        let _ = sender.output(MediaInfoConfigOutput::Changed(self.config.clone()));
    }
}
