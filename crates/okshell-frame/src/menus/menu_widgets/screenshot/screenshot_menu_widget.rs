use crate::common_widgets::big_button::BigButton;
use crate::common_widgets::option_list::OptionsListOutput;
use crate::common_widgets::revealer_row::revealer_row::{
    RevealerRowInit, RevealerRowInput, RevealerRowModel,
};
use crate::common_widgets::revealer_row::revealer_row_label::{
    RevealerRowLabelInit, RevealerRowLabelInput, RevealerRowLabelModel,
};
use crate::menus::menu_widgets::screenshot::delay_option::{
    DelayOption, DelayOptionsList, delay_options,
};
use crate::menus::menu_widgets::screenshot::save_option::{
    SaveOptionRow, SaveOptionsList, save_target_label,
};
use notify_rust::Notification;
use okshell_i18n::t;
use okshell_screenshot::{
    CaptureArea, OutputTarget, ScreenshotRequest, ScreenshotResult, has_last_region,
    take_screenshot,
};
use okshell_services::compositor_service;
use okshell_sounds::play_shutter;
use okshell_utils::notifications::show_file_saved_notification;
use relm4::gtk::prelude::*;
use relm4::{
    Component, ComponentController, ComponentParts, ComponentSender, Controller, gtk, gtk::glib,
};
use std::time::Duration;

pub(crate) struct ScreenshotMenuWidgetModel {
    delay: u32,
    delay_row: Controller<RevealerRowModel<RevealerRowLabelModel, DelayOptionsList>>,
    save_option: OutputTarget,
    save_row: Controller<RevealerRowModel<RevealerRowLabelModel, SaveOptionsList>>,
    has_last_region: bool,
    include_cursor: bool,
}

#[derive(Debug)]
pub(crate) enum ScreenshotMenuWidgetInput {
    DelaySelected(DelayOption),
    SaveOptionSelected(SaveOptionRow),
    AllClicked,
    MonitorClicked,
    WindowClicked,
    AreaClicked,
    LastAreaClicked,
    IncludeCursorChanged(bool),
    ParentRevealChanged(bool),
}

#[derive(Debug)]
pub(crate) enum ScreenshotMenuWidgetOutput {
    CloseMenu,
}

pub(crate) struct ScreenshotMenuWidgetInit {}

#[derive(Debug)]
pub(crate) enum ScreenshotMenuWidgetCommandOutput {}

#[relm4::component(pub)]
impl Component for ScreenshotMenuWidgetModel {
    type CommandOutput = ScreenshotMenuWidgetCommandOutput;
    type Input = ScreenshotMenuWidgetInput;
    type Output = ScreenshotMenuWidgetOutput;
    type Init = ScreenshotMenuWidgetInit;

    view! {
        #[root]
        gtk::Box {
            set_css_classes: &["screenshot-menu-widget", "border-surface", "padding-md"],
            set_hexpand: false,
            set_orientation: gtk::Orientation::Vertical,

            gtk::Label {
                add_css_class: "label-large-bold",
                set_label: &t!("screenshot-menu-title"),
                set_margin_bottom: 8,
            },

            model.delay_row.widget().clone() {},
            model.save_row.widget().clone() {},

            gtk::Box {
                set_orientation: gtk::Orientation::Horizontal,
                set_height_request: 48,

                gtk::Image {
                    set_css_classes: &["image-surface", "screenshot-cursor-row-icon"],
                    set_icon_name: Some("input-mouse-symbolic"),
                    set_width_request: 48,
                },

                gtk::Label {
                    add_css_class: "label-medium-bold",
                    set_margin_start: 10,
                    set_hexpand: true,
                    set_xalign: 0.0,
                    set_label: &t!("screenshot-menu-show-cursor"),
                },

                gtk::Switch {
                    set_valign: gtk::Align::Center,
                    set_margin_end: 6,
                    #[watch]
                    #[block_signal(include_cursor_handler)]
                    set_active: model.include_cursor,
                    connect_state_set[sender] => move |_, enabled| {
                        sender.input(ScreenshotMenuWidgetInput::IncludeCursorChanged(enabled));
                        glib::Propagation::Proceed
                    } @include_cursor_handler,
                },
            },

            gtk::Box {
                add_css_class: "big-button-row",
                set_margin_top: 8,
                set_orientation: gtk::Orientation::Horizontal,
                set_homogeneous: true,
                set_hexpand: true,
                set_spacing: 8,

                #[template]
                BigButton {
                    connect_clicked[sender] => move |_| {
                        sender.input(ScreenshotMenuWidgetInput::AllClicked);
                    },

                    #[template_child]
                    icon {
                        set_icon_name: Some("screenshot-all-symbolic"),
                    },
                    #[template_child]
                    label {
                        set_label: &t!("common-all"),
                    },
                },

                #[template]
                BigButton {
                    connect_clicked[sender] => move |_| {
                        sender.input(ScreenshotMenuWidgetInput::MonitorClicked);
                    },

                    #[template_child]
                    icon {
                        set_icon_name: Some("screenshot-monitor-symbolic"),
                    },
                    #[template_child]
                    label {
                        set_label: &t!("common-monitor"),
                    },
                },

                #[template]
                BigButton {
                    set_visible: compositor_service().capabilities().window_geometry,
                    connect_clicked[sender] => move |_| {
                        sender.input(ScreenshotMenuWidgetInput::WindowClicked);
                    },

                    #[template_child]
                    icon {
                        set_icon_name: Some("screenshot-window-symbolic"),
                    },
                    #[template_child]
                    label {
                        set_label: &t!("common-window"),
                    },
                },

                #[template]
                BigButton {
                    connect_clicked[sender] => move |_| {
                        sender.input(ScreenshotMenuWidgetInput::AreaClicked);
                    },

                    #[template_child]
                    icon {
                        set_icon_name: Some("screenshot-area-symbolic"),
                    },
                    #[template_child]
                    label {
                        set_label: &t!("common-area"),
                    },
                },
            },

            gtk::Button {
                set_css_classes: &["ok-button-surface", "ok-button-medium", "screenshot-repeat-area-button"],
                set_margin_top: 8,
                #[watch]
                set_visible: model.has_last_region,
                connect_clicked[sender] => move |_| {
                    sender.input(ScreenshotMenuWidgetInput::LastAreaClicked);
                },

                gtk::Box {
                    set_orientation: gtk::Orientation::Horizontal,

                    gtk::Image {
                        set_icon_name: Some("media-repeat-symbolic"),
                        set_width_request: 48,
                    },

                    gtk::Label {
                        add_css_class: "label-medium",
                        set_margin_start: 10,
                        set_label: &t!("screenshot-menu-repeat-last-area"),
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
        let delay_row_content = RevealerRowLabelModel::builder()
            .launch(RevealerRowLabelInit {
                label: t!("screenshot-menu-delay", seconds = 0),
            })
            .detach();

        let delay_row_revealed_content = DelayOptionsList::builder()
            .launch(delay_options())
            .forward(sender.input_sender(), |msg| match msg {
                OptionsListOutput::Selected(opt) => ScreenshotMenuWidgetInput::DelaySelected(opt),
            });

        let delay_row = RevealerRowModel::<RevealerRowLabelModel, DelayOptionsList>::builder()
            .launch(RevealerRowInit {
                icon_name: "stopwatch-symbolic".into(),
                action_button_sensitive: false,
                always_revealed: false,
                content: delay_row_content,
                revealed_content: delay_row_revealed_content,
            })
            .detach();

        let save_option_row_content = RevealerRowLabelModel::builder()
            .launch(RevealerRowLabelInit {
                label: save_target_label(&OutputTarget::FileAndClipboard),
            })
            .detach();

        let save_option_row_revealed_content = SaveOptionsList::builder()
            .launch(vec![
                SaveOptionRow {
                    value: OutputTarget::FileAndClipboard,
                    icon_name: "screenshot-save-both-symbolic".into(),
                },
                SaveOptionRow {
                    value: OutputTarget::Clipboard,
                    icon_name: "screenshot-save-clipboard-symbolic".into(),
                },
                SaveOptionRow {
                    value: OutputTarget::File,
                    icon_name: "screenshot-save-file-symbolic".into(),
                },
            ])
            .forward(sender.input_sender(), |msg| match msg {
                OptionsListOutput::Selected(opt) => {
                    ScreenshotMenuWidgetInput::SaveOptionSelected(opt)
                }
            });

        let save_option_row = RevealerRowModel::<RevealerRowLabelModel, SaveOptionsList>::builder()
            .launch(RevealerRowInit {
                icon_name: "screenshot-save-both-symbolic".into(),
                action_button_sensitive: false,
                always_revealed: false,
                content: save_option_row_content,
                revealed_content: save_option_row_revealed_content,
            })
            .detach();

        let model = ScreenshotMenuWidgetModel {
            delay: 0,
            delay_row,
            save_option: OutputTarget::FileAndClipboard,
            save_row: save_option_row,
            has_last_region: has_last_region(),
            include_cursor: false,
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
            ScreenshotMenuWidgetInput::DelaySelected(opt) => {
                self.delay = opt.value;
                self.delay_row
                    .model()
                    .content
                    .emit(RevealerRowLabelInput::SetLabel(t!(
                        "screenshot-menu-delay",
                        seconds = opt.value
                    )));
                self.delay_row.emit(RevealerRowInput::SetRevealed(false));
            }
            ScreenshotMenuWidgetInput::SaveOptionSelected(opt) => {
                self.save_option = opt.value.clone();
                self.save_row
                    .model()
                    .content
                    .emit(RevealerRowLabelInput::SetLabel(save_target_label(
                        &opt.value,
                    )));
                self.save_row
                    .emit(RevealerRowInput::UpdateActionIconName(opt.icon_name));
                self.save_row.emit(RevealerRowInput::SetRevealed(false));
            }
            ScreenshotMenuWidgetInput::AllClicked => {
                let _ = sender.output(ScreenshotMenuWidgetOutput::CloseMenu);
                take_screenshot(
                    ScreenshotRequest {
                        area: CaptureArea::All,
                        target: self.save_option.clone(),
                        include_cursor: self.include_cursor,
                        save_dir: screenshot_save_dir(),
                    },
                    Duration::from_secs(self.delay as u64).max(Duration::from_millis(500)),
                    |result| match result {
                        Ok(r) => complete_screenshot(r),
                        Err(e) => eprintln!("screenshot failed: {e}"),
                    },
                );
            }
            ScreenshotMenuWidgetInput::MonitorClicked => {
                let _ = sender.output(ScreenshotMenuWidgetOutput::CloseMenu);
                take_screenshot(
                    ScreenshotRequest {
                        area: CaptureArea::SelectMonitor,
                        target: self.save_option.clone(),
                        include_cursor: self.include_cursor,
                        save_dir: screenshot_save_dir(),
                    },
                    Duration::from_secs(self.delay as u64),
                    move |result| match result {
                        Ok(r) => complete_screenshot(r),
                        Err(e) => eprintln!("screenshot failed: {e}"),
                    },
                );
            }
            ScreenshotMenuWidgetInput::WindowClicked => {
                let _ = sender.output(ScreenshotMenuWidgetOutput::CloseMenu);
                take_screenshot(
                    ScreenshotRequest {
                        area: CaptureArea::SelectWindow,
                        target: self.save_option.clone(),
                        include_cursor: self.include_cursor,
                        save_dir: screenshot_save_dir(),
                    },
                    Duration::from_secs(self.delay as u64),
                    move |result| match result {
                        Ok(r) => complete_screenshot(r),
                        Err(e) => eprintln!("screenshot failed: {e}"),
                    },
                );
            }
            ScreenshotMenuWidgetInput::ParentRevealChanged(revealed) => {
                if revealed {
                    self.has_last_region = has_last_region();
                }
            }
            ScreenshotMenuWidgetInput::IncludeCursorChanged(enabled) => {
                self.include_cursor = enabled;
            }
            ScreenshotMenuWidgetInput::LastAreaClicked => {
                let _ = sender.output(ScreenshotMenuWidgetOutput::CloseMenu);
                take_screenshot(
                    ScreenshotRequest {
                        area: CaptureArea::LastRegion,
                        target: self.save_option.clone(),
                        include_cursor: self.include_cursor,
                        save_dir: screenshot_save_dir(),
                    },
                    // No selection overlay here, so give the menu time to close first.
                    Duration::from_secs(self.delay as u64).max(Duration::from_millis(500)),
                    |result| match result {
                        Ok(r) => complete_screenshot(r),
                        Err(e) => eprintln!("screenshot failed: {e}"),
                    },
                );
            }
            ScreenshotMenuWidgetInput::AreaClicked => {
                let _ = sender.output(ScreenshotMenuWidgetOutput::CloseMenu);
                take_screenshot(
                    ScreenshotRequest {
                        area: CaptureArea::SelectRegion,
                        target: self.save_option.clone(),
                        include_cursor: self.include_cursor,
                        save_dir: screenshot_save_dir(),
                    },
                    Duration::from_secs(self.delay as u64),
                    |result| match result {
                        Ok(r) => complete_screenshot(r),
                        Err(e) => eprintln!("screenshot failed: {e}"),
                    },
                );
            }
        }

        // Overriding update_with_view skips the automatic view update, so run the
        // #[watch] bindings (e.g. the repeat-area row's visibility) here.
        self.update_view(widgets, sender);
    }
}

/// The screenshot folder from settings, read at capture time so changes apply immediately.
fn screenshot_save_dir() -> std::path::PathBuf {
    use okshell_config::schema::config::ConfigStoreFields;
    use reactive_graph::traits::GetUntracked;
    okshell_config::config_manager::config_manager()
        .config()
        .general()
        .get_untracked()
        .screenshot_dir()
}

fn complete_screenshot(result: ScreenshotResult) {
    play_shutter();

    match (result.saved_path, result.in_clipboard) {
        (Some(path), true) => {
            show_file_saved_notification(t!("screenshot-saved-and-copied"), path);
        }
        (Some(path), false) => {
            show_file_saved_notification(t!("screenshot-saved"), path);
        }
        (None, true) => {
            Notification::new()
                .summary(&t!("screenshot-copied"))
                .appname("okshell")
                .show()
                .ok();
        }
        (None, false) => {}
    }
}
