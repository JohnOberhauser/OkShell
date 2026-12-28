use crate::common_widgets::slide_toggle::SlideToggle;
use okshell_i18n::t;
use okshell_removable_disks::{
    RemovableVolume, mount_volume, open_in_file_manager, show_notification,
    spawn_removable_volumes_watcher, unmount_volume,
};
use relm4::gtk::gio::prelude::ActionMapExt;
use relm4::gtk::glib::variant::ToVariant;
use relm4::gtk::prelude::{PopoverExt, WidgetExt};
use relm4::gtk::{Orientation, gio, glib};
use relm4::{Component, ComponentParts, ComponentSender, gtk};
use std::collections::HashSet;
use std::path::PathBuf;

const ACTION_PREFIX: &str = "removable";

#[derive(Debug)]
pub(crate) struct RemovableDisksModel {
    orientation: Orientation,
    volumes: Vec<RemovableVolume>,
    /// Object paths of volumes with a mount or unmount in progress.
    busy: HashSet<String>,
    menu: gio::Menu,
    toggle: SlideToggle,
}

#[derive(Debug)]
pub(crate) enum RemovableDisksInput {
    Mount(String),
    Unmount(String),
    Open(String),
}

#[derive(Debug)]
pub(crate) enum RemovableDisksOutput {}

pub(crate) struct RemovableDisksInit {
    pub(crate) orientation: Orientation,
}

#[derive(Debug)]
pub(crate) enum RemovableDisksCommandOutput {
    VolumesChanged(Vec<RemovableVolume>),
    /// A mount or unmount finished. `open` is set when the mount was
    /// started by "Open" and the new mount point should now be opened.
    Finished {
        object_path: String,
        failure: Option<String>,
        open: Option<PathBuf>,
    },
}

#[relm4::component(pub)]
impl Component for RemovableDisksModel {
    type CommandOutput = RemovableDisksCommandOutput;
    type Input = RemovableDisksInput;
    type Output = RemovableDisksOutput;
    type Init = RemovableDisksInit;

    view! {
        #[root]
        gtk::Revealer {
            gtk::Box {
                add_css_class: "removable-disks-bar-widget",
                set_hexpand: model.orientation == Orientation::Vertical,
                set_vexpand: model.orientation == Orientation::Horizontal,
                set_halign: gtk::Align::Center,
                set_valign: gtk::Align::Center,

                #[name = "menu_button"]
                gtk::MenuButton {
                    set_css_classes: &["ok-button-surface", "ok-bar-widget"],
                    set_hexpand: false,
                    set_vexpand: false,
                    set_icon_name: "usb-symbolic",
                    set_always_show_arrow: false,
                    set_menu_model: Some(&model.menu),
                }
            },
        }
    }

    fn init(
        params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        spawn_removable_volumes_watcher(&sender, RemovableDisksCommandOutput::VolumesChanged);

        let model = RemovableDisksModel {
            orientation: params.orientation,
            volumes: Vec::new(),
            busy: HashSet::new(),
            menu: gio::Menu::new(),
            toggle: SlideToggle::new(&root, params.orientation),
        };

        let widgets = view_output!();

        if let Some(popover) = widgets.menu_button.popover() {
            popover.set_has_arrow(false);
        }

        let actions = gio::SimpleActionGroup::new();
        Self::add_action(&actions, &sender, "mount", RemovableDisksInput::Mount);
        Self::add_action(&actions, &sender, "unmount", RemovableDisksInput::Unmount);
        Self::add_action(&actions, &sender, "open", RemovableDisksInput::Open);
        widgets
            .menu_button
            .insert_action_group(ACTION_PREFIX, Some(&actions));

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
            RemovableDisksInput::Mount(object_path) => {
                self.start_mount(&sender, object_path, false);
            }
            RemovableDisksInput::Unmount(object_path) => {
                let Some(label) = self.label_of(&object_path) else {
                    return;
                };
                self.busy.insert(object_path.clone());
                sender.oneshot_command(async move {
                    let failure = unmount_volume(&object_path).await.err().inspect(|message| {
                        show_notification(
                            t!("removable-disk-unmount-failed", label = label),
                            message.clone(),
                        );
                    });
                    RemovableDisksCommandOutput::Finished {
                        object_path,
                        failure,
                        open: None,
                    }
                });
            }
            RemovableDisksInput::Open(object_path) => {
                let Some(volume) = self.volume(&object_path) else {
                    return;
                };
                match volume.mount_point() {
                    Some(mount_point) => {
                        open_in_file_manager(volume.label.clone(), mount_point.clone())
                    }
                    None => self.start_mount(&sender, object_path, true),
                }
            }
        }

        self.rebuild_menu();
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
            RemovableDisksCommandOutput::VolumesChanged(volumes) => {
                // Forget in-progress work for disks that were pulled out.
                self.busy
                    .retain(|path| volumes.iter().any(|v| &v.object_path == path));
                self.volumes = volumes;
                if self.volumes.is_empty() {
                    // Don't leave an empty menu open while the button slides shut.
                    widgets.menu_button.popdown();
                }
                self.toggle.set_shown(!self.volumes.is_empty());
            }
            RemovableDisksCommandOutput::Finished {
                object_path,
                failure,
                open,
            } => {
                self.busy.remove(&object_path);
                if let (None, Some(mount_point)) = (failure, open) {
                    let label = self.label_of(&object_path).unwrap_or_default();
                    open_in_file_manager(label, mount_point);
                }
            }
        }

        self.rebuild_menu();
        self.update_view(widgets, sender);
    }
}

impl RemovableDisksModel {
    fn add_action(
        actions: &gio::SimpleActionGroup,
        sender: &ComponentSender<Self>,
        name: &str,
        to_input: fn(String) -> RemovableDisksInput,
    ) {
        let action = gio::SimpleAction::new(name, Some(glib::VariantTy::STRING));
        let sender = sender.clone();
        action.connect_activate(move |_, parameter| {
            if let Some(object_path) = parameter.and_then(|p| p.str()) {
                sender.input(to_input(object_path.to_string()));
            }
        });
        actions.add_action(&action);
    }

    fn volume(&self, object_path: &str) -> Option<&RemovableVolume> {
        self.volumes.iter().find(|v| v.object_path == object_path)
    }

    fn label_of(&self, object_path: &str) -> Option<String> {
        self.volume(object_path).map(|v| v.label.clone())
    }

    fn start_mount(&mut self, sender: &ComponentSender<Self>, object_path: String, open: bool) {
        let Some(label) = self.label_of(&object_path) else {
            return;
        };
        self.busy.insert(object_path.clone());
        sender.oneshot_command(async move {
            let (failure, open) = match mount_volume(&object_path).await {
                Ok(mount_point) => (None, open.then_some(mount_point)),
                Err(message) => {
                    show_notification(
                        t!("removable-disk-mount-failed", label = label),
                        message.clone(),
                    );
                    (Some(message), None)
                }
            };
            RemovableDisksCommandOutput::Finished {
                object_path,
                failure,
                open,
            }
        });
    }

    fn rebuild_menu(&self) {
        self.menu.remove_all();

        for volume in &self.volumes {
            let section = gio::Menu::new();
            let target = volume.object_path.to_variant();

            if self.busy.contains(&volume.object_path) {
                // No action, so GTK shows it disabled.
                section.append(Some(&t!("removable-disk-working")), None);
            } else {
                let toggle = if volume.is_mounted() {
                    (t!("removable-disk-unmount"), "unmount")
                } else {
                    (t!("removable-disk-mount"), "mount")
                };
                for (label, action) in [(t!("removable-disk-open"), "open"), toggle] {
                    let item = gio::MenuItem::new(Some(&label), None);
                    item.set_action_and_target_value(
                        Some(&format!("{ACTION_PREFIX}.{action}")),
                        Some(&target),
                    );
                    section.append_item(&item);
                }
            }

            let size = glib::format_size(volume.size);
            let heading = t!(
                "removable-disk-heading",
                label = volume.label.as_str(),
                size = size.as_str()
            );
            self.menu.append_section(Some(&heading), &section);
        }
    }
}
