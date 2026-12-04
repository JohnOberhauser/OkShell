use crate::menus::menu_widgets::weather::current::{CurrentInit, CurrentInput, CurrentModel};
use crate::menus::menu_widgets::weather::daily::{DailyInit, DailyInput, DailyModel};
use crate::menus::menu_widgets::weather::hourly::{HourlyInit, HourlyInput, HourlyModel};
use okshell_services::weather_service;
use okshell_utils::weather::spawn_weather_watcher;
use relm4::gtk::prelude::{BoxExt, ButtonExt, OrientableExt, WidgetExt};
use relm4::{Component, ComponentController, ComponentParts, ComponentSender, Controller, gtk};
use std::ops::Not;
use std::time::Duration;
use wayle_weather::{WeatherErrorKind, WeatherStatus};

const PAGE_CURRENT: &str = "current";
const PAGE_HOURLY: &str = "hourly";
const PAGE_DAILY: &str = "daily";

enum LoadingState {
    Loading,
    Loaded,
    Error,
}

pub(crate) struct WeatherModel {
    current_weather_controller: Controller<CurrentModel>,
    hourly_controller: Controller<HourlyModel>,
    daily_controller: Controller<DailyModel>,
    location: String,
    current_page: WeatherPage,
    previous_button_sensitive: bool,
    next_button_sensitive: bool,
    loading_state: LoadingState,
    error_msg: String,
}

#[derive(Debug, PartialEq, Clone)]
enum WeatherPage {
    Current,
    Hourly,
    Daily,
}

impl WeatherPage {
    fn stack_name(&self) -> &'static str {
        match self {
            WeatherPage::Current => PAGE_CURRENT,
            WeatherPage::Hourly => PAGE_HOURLY,
            WeatherPage::Daily => PAGE_DAILY,
        }
    }
}

#[derive(Debug)]
pub(crate) enum WeatherInput {
    PreviousClicked,
    NextClicked,
    RetryClicked,
}

#[derive(Debug)]
pub(crate) enum WeatherOutput {}

pub(crate) struct WeatherInit {}

#[derive(Debug)]
pub(crate) enum WeatherCommandOutput {
    WeatherChanged,
}

#[relm4::component(pub)]
impl Component for WeatherModel {
    type CommandOutput = WeatherCommandOutput;
    type Input = WeatherInput;
    type Output = WeatherOutput;
    type Init = WeatherInit;

    view! {
        #[root]
        gtk::Stack {
            add_css_class: "weather-menu-widget",
            set_transition_type: gtk::StackTransitionType::Crossfade,
            set_transition_duration: 250,

            add_named[Some("loading")] = &gtk::Box {
                set_hexpand: true,

                gtk::Label {
                    add_css_class: "label-medium-bold",
                    set_label: "Weather loading…",
                    set_hexpand: true,
                    set_xalign: 0.5,
                }
            },

            add_named[Some("error")] = &gtk::Box {
                add_css_class: "border-surface",
                set_orientation: gtk::Orientation::Vertical,
                set_hexpand: true,
                // Stop the inner box's vexpand from propagating up to the
                // stack, which would make the whole widget grab extra space.
                set_vexpand: false,

                gtk::Box {
                    set_orientation: gtk::Orientation::Vertical,
                    set_spacing: 8,
                    set_vexpand: true,
                    set_valign: gtk::Align::Center,
                    set_halign: gtk::Align::Center,

                    gtk::Label {
                        set_css_classes: &["label-medium-bold-error", "weather-error"],
                        #[watch]
                        set_label: model.error_msg.as_str(),
                    },

                    gtk::Button {
                        add_css_class: "ok-button-surface",
                        set_halign: gtk::Align::Center,
                        connect_clicked[sender] => move |_| {
                            sender.input(WeatherInput::RetryClicked);
                        },

                        gtk::Label {
                            add_css_class: "label-small",
                            set_label: "Retry",
                        },
                    },
                },
            },

            add_named[Some("loaded")] = &gtk::Box {
                set_orientation: gtk::Orientation::Vertical,

                gtk::Box {
                    set_orientation: gtk::Orientation::Horizontal,

                    gtk::Label {
                        add_css_class: "label-small-bold-variant",
                        #[watch]
                        set_label: model.location.as_str(),
                        set_hexpand: true,
                        set_xalign: 0.0
                    },

                    gtk::Button {
                        add_css_class: "ok-button-surface",
                        set_hexpand: false,
                        set_vexpand: false,
                        #[watch]
                        set_sensitive: model.previous_button_sensitive,
                        connect_clicked[sender] => move |_| {
                            sender.input(WeatherInput::PreviousClicked);
                        },

                        gtk::Image {
                            set_hexpand: true,
                            set_vexpand: true,
                            set_halign: gtk::Align::Center,
                            set_valign: gtk::Align::Center,
                            set_icon_name: Some("menu-left-symbolic"),
                        },
                    },

                    gtk::Button {
                        add_css_class: "ok-button-surface",
                        set_hexpand: false,
                        set_vexpand: false,
                        #[watch]
                        set_sensitive: model.next_button_sensitive,
                        connect_clicked[sender] => move |_| {
                            sender.input(WeatherInput::NextClicked);
                        },

                        gtk::Image {
                            set_hexpand: true,
                            set_vexpand: true,
                            set_halign: gtk::Align::Center,
                            set_valign: gtk::Align::Center,
                            set_icon_name: Some("menu-right-symbolic"),
                        },
                    },
                },

                #[name = "stack"]
                gtk::Stack {
                    set_transition_type: gtk::StackTransitionType::SlideLeftRight,
                    set_transition_duration: 200,
                    set_hexpand: true,
                    set_vexpand: false,
                }
            },

            #[watch]
            set_visible_child_name: match model.loading_state {
                LoadingState::Loading => "loading",
                LoadingState::Loaded => "loaded",
                LoadingState::Error => "error",
            },
        }
    }

    fn init(
        _params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        spawn_weather_watcher(&sender, || WeatherCommandOutput::WeatherChanged);

        // Build the pages up front (with placeholder content) so the "loaded"
        // child has its real height even before the first successful fetch.
        // The homogeneous outer stack then sizes loading/error to match.
        let current_weather_controller = CurrentModel::builder().launch(CurrentInit {}).detach();
        let hourly_controller = HourlyModel::builder().launch(HourlyInit {}).detach();
        let daily_controller = DailyModel::builder().launch(DailyInit {}).detach();

        let model = WeatherModel {
            current_weather_controller,
            hourly_controller,
            daily_controller,
            location: "".to_string(),
            current_page: WeatherPage::Current,
            previous_button_sensitive: false,
            next_button_sensitive: true,
            loading_state: LoadingState::Loading,
            error_msg: "Error loading weather".to_string(),
        };

        let widgets = view_output!();

        widgets.stack.add_titled(
            model.current_weather_controller.widget(),
            Some(PAGE_CURRENT),
            "Current",
        );
        widgets.stack.add_titled(
            model.hourly_controller.widget(),
            Some(PAGE_HOURLY),
            "Hourly",
        );
        widgets
            .stack
            .add_titled(model.daily_controller.widget(), Some(PAGE_DAILY), "Daily");

        widgets.stack.set_visible_child_name(PAGE_CURRENT);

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
            WeatherInput::PreviousClicked => {
                self.current_page = match self.current_page {
                    WeatherPage::Current => WeatherPage::Current,
                    WeatherPage::Hourly => WeatherPage::Current,
                    WeatherPage::Daily => WeatherPage::Hourly,
                };
            }
            WeatherInput::NextClicked => {
                self.current_page = match self.current_page {
                    WeatherPage::Current => WeatherPage::Hourly,
                    WeatherPage::Hourly => WeatherPage::Daily,
                    WeatherPage::Daily => WeatherPage::Daily,
                };
            }
            WeatherInput::RetryClicked => {
                // there is no retry, so set the poll interval to the same normal value to
                // kick off restarting the polling service.
                weather_service().set_poll_interval(Duration::from_mins(15));
            }
        }

        self.update_page_state(&widgets.stack);
        self.update_view(widgets, sender);
    }

    fn update_cmd_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        message: Self::CommandOutput,
        sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            WeatherCommandOutput::WeatherChanged => {
                let service = weather_service();

                match service.status.get() {
                    WeatherStatus::Loading => self.loading_state = LoadingState::Loading,
                    WeatherStatus::Loaded => {
                        if let Some(weather) = service.weather.get() {
                            self.current_weather_controller.emit(CurrentInput::Update(
                                weather.current.clone(),
                                weather.astronomy.clone(),
                            ));
                            self.hourly_controller
                                .emit(HourlyInput::Update(weather.hourly.clone()));
                            self.daily_controller
                                .emit(DailyInput::Update(weather.daily.clone()));

                            if weather.location.city.is_empty().not() {
                                self.location = format!(
                                    "{}, {}",
                                    weather.location.city.clone(),
                                    if let Some(region) = &weather.location.region {
                                        region
                                    } else {
                                        &weather.location.country
                                    }
                                );
                            } else {
                                self.location = format!(
                                    "{}, {}",
                                    weather.location.lat.clone(),
                                    weather.location.lon.clone(),
                                );
                            }
                        }

                        self.loading_state = LoadingState::Loaded
                    }
                    WeatherStatus::Error(error) => {
                        self.loading_state = LoadingState::Error;
                        self.error_msg = error_message(&error).to_string();
                    }
                }
            }
        }

        self.update_view(widgets, sender);
    }
}

impl WeatherModel {
    fn update_page_state(&mut self, stack: &gtk::Stack) {
        self.previous_button_sensitive = self.current_page != WeatherPage::Current;
        self.next_button_sensitive = self.current_page != WeatherPage::Daily;
        stack.set_visible_child_name(self.current_page.stack_name());
    }
}

fn error_message(error: &WeatherErrorKind) -> &'static str {
    match error {
        WeatherErrorKind::Network => "Error loading weather. Check network.",
        WeatherErrorKind::ApiKeyMissing { provider: _ } => {
            "Error loading weather. Api key missing."
        }
        WeatherErrorKind::LocationNotFound { query: _ } => {
            "Error loading weather. Location not found."
        }
        WeatherErrorKind::RateLimited => "Error loading weather. Too many requests.",
        WeatherErrorKind::Other => "Error loading weather.",
    }
}
