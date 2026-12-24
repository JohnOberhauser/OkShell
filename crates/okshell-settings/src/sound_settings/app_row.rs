//! An app that's playing or recording: its volume and device.

use crate::rows::{dim_label, title_label};
use crate::sound_settings::controls::{Choice, VolumeControl, apply};
use okshell_common::watch;
use okshell_services::audio_devices::{AudioDevice, AudioDirection, volume_level, with_level};
use okshell_services::media_site::stream_site;
use relm4::gtk::prelude::*;
use relm4::{Component, ComponentParts, ComponentSender, gtk};
use std::sync::Arc;
use wayle_audio::core::stream::AudioStream;

pub struct AppRowModel {
    stream: Arc<AudioStream>,
    direction: AudioDirection,
    devices: Vec<AudioDevice>,
    title: gtk::Label,
    subtitle: gtk::Label,
    device: Choice,
    volume: VolumeControl,
}

pub struct AppRowInit {
    pub stream: Arc<AudioStream>,
    pub direction: AudioDirection,
    /// Fits the row to the sound menu, without the choice of device.
    pub in_menu: bool,
}

#[derive(Debug)]
pub enum AppRowInput {
    DeviceSelected(usize),
    MuteClicked,
    VolumeChanged(f64),
    /// A change didn't work, so show what's really set again.
    Failed,
}

#[derive(Debug)]
pub enum AppRowCommandOutput {
    Changed,
}

#[relm4::component(pub)]
impl Component for AppRowModel {
    type CommandOutput = AppRowCommandOutput;
    type Input = AppRowInput;
    type Output = ();
    type Init = AppRowInit;

    view! {
        #[root]
        gtk::Box {
            set_orientation: gtk::Orientation::Vertical,
            set_spacing: if in_menu { 4 } else { 8 },
        }
    }

    fn init(
        AppRowInit {
            stream,
            direction,
            in_menu,
        }: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        watch!(
            sender,
            [
                stream.name.watch(),
                stream.application_name.watch(),
                stream.volume.watch(),
                stream.muted.watch(),
                stream.device_index.watch(),
                direction.changes()
            ],
            |out| {
                let _ = out.send(AppRowCommandOutput::Changed);
            }
        );

        let input = sender.input_sender();
        let device = Choice::new({
            let input = input.clone();
            move |i| input.emit(AppRowInput::DeviceSelected(i))
        });
        let volume = VolumeControl::new(
            direction,
            {
                let input = input.clone();
                move || input.emit(AppRowInput::MuteClicked)
            },
            {
                let input = input.clone();
                move |level| input.emit(AppRowInput::VolumeChanged(level))
            },
        );

        let title = title_label("");
        let subtitle = dim_label("");
        subtitle.set_halign(gtk::Align::Start);
        subtitle.set_ellipsize(gtk::pango::EllipsizeMode::End);
        show_full_text_on_hover(&title);
        show_full_text_on_hover(&subtitle);
        let names = gtk::Box::new(gtk::Orientation::Vertical, 0);
        names.set_valign(gtk::Align::Center);
        names.append(&title);
        names.append(&subtitle);

        let top = gtk::Box::new(gtk::Orientation::Horizontal, 16);
        top.append(&names);
        if in_menu {
            volume.fit_to_menu();
            names.set_margin_start(10);
            names.set_margin_end(10);
        } else {
            root.add_css_class("settings-row");
            top.append(&device.widget);
        }
        root.append(&top);
        root.append(&volume.widget);

        let mut model = AppRowModel {
            stream,
            direction,
            devices: Vec::new(),
            title,
            subtitle,
            device,
            volume,
        };
        model.show();
        let widgets = view_output!();

        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, sender: ComponentSender<Self>, _root: &Self::Root) {
        let stream = self.stream.clone();
        let input = sender.input_sender().clone();
        let failed = move || input.emit(AppRowInput::Failed);
        match message {
            AppRowInput::DeviceSelected(i) => {
                if let Some(key) = self.devices.get(i).map(AudioDevice::key) {
                    apply(async move { stream.move_to_device(key).await }, failed);
                }
            }
            AppRowInput::MuteClicked => {
                apply(
                    async move { stream.set_mute(!stream.muted.get()).await },
                    failed,
                );
            }
            AppRowInput::VolumeChanged(level) => {
                let volume = with_level(&stream.volume.get(), level);
                apply(async move { stream.set_volume(volume).await }, failed);
            }
            AppRowInput::Failed => self.show(),
        }
    }

    fn update_cmd(
        &mut self,
        message: Self::CommandOutput,
        _sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            AppRowCommandOutput::Changed => self.show(),
        }
    }
}

impl AppRowModel {
    fn show(&mut self) {
        let stream = &self.stream;
        let name = stream.name.get();
        let app = stream.application_name.get().filter(|app| !app.is_empty());
        // The second line tells apart several from the same app.
        let (title, subtitle) = match (app, stream_site(stream)) {
            (Some(app), Some((site, track))) => (format!("{app} | {site}"), track),
            (Some(app), None) if app != name => (app, name),
            _ => (name, String::new()),
        };
        self.title.set_label(&title);
        self.subtitle.set_label(&subtitle);
        self.subtitle.set_visible(!subtitle.is_empty());

        self.volume
            .set(volume_level(&stream.volume.get()), stream.muted.get());
        self.volume
            .widget
            .set_visible(stream.has_volume.get() && stream.volume_writable.get());

        self.devices = self.direction.devices();
        let current = stream.device_index.get();
        self.device.set(
            self.devices.iter().map(AudioDevice::description).collect(),
            self.devices.iter().position(|d| d.key().index == current),
        );
    }
}

/// A tooltip with the label's text, only while it's cut off.
fn show_full_text_on_hover(label: &gtk::Label) {
    label.set_has_tooltip(true);
    label.connect_query_tooltip(|label, _, _, _, tooltip| {
        tooltip.set_text(Some(&label.text()));
        label.layout().is_ellipsized()
    });
}
