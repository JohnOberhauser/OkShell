use relm4::{
    ComponentParts, ComponentSender, SimpleComponent,
    gtk::{
        self, Align, Justification,
        glib::{self, SourceId},
        prelude::*,
    },
    once_cell,
};
use time::{OffsetDateTime, format_description::parse_borrowed};

static DATE_FORMAT: once_cell::sync::Lazy<Vec<time::format_description::FormatItem<'static>>> =
    once_cell::sync::Lazy::new(|| {
        parse_borrowed::<2>("[weekday repr:long]\n[month repr:long] [day padding:none], [year]")
            .unwrap()
    });

#[derive(Debug)]
pub(crate) struct DateModel {
    timer_id: Option<SourceId>,
    date: String,
}

#[derive(Debug)]
pub(crate) enum DateInput {
    UpdateDate,
}

#[derive(Debug)]
pub(crate) enum DateOutput {}

pub(crate) struct DateInit {}

#[relm4::component(pub)]
impl SimpleComponent for DateModel {
    type Input = DateInput;
    type Output = DateOutput;
    type Init = DateInit;

    view! {
        #[root]
        gtk::Box {
            add_css_class: "date-menu-widget",
            set_orientation: gtk::Orientation::Vertical,

            gtk::Label {
                add_css_class: "label-xl",
                #[watch]
                set_label: model.date.as_str(),
                set_xalign: 0.5,
                set_halign: Align::Center,
                set_justify: Justification::Center,
            },
        }
    }

    fn init(
        _params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let id = glib::timeout_add_local(std::time::Duration::from_secs(1), move || {
            sender.input(DateInput::UpdateDate);
            glib::ControlFlow::Continue
        });

        let model = DateModel {
            timer_id: Some(id),
            date: format_today(),
        };

        let widgets = view_output!();

        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, _sender: ComponentSender<Self>) {
        match message {
            DateInput::UpdateDate => self.date = format_today(),
        }
    }
}

impl Drop for DateModel {
    fn drop(&mut self) {
        if let Some(id) = self.timer_id.take() {
            id.remove();
        }
    }
}

fn format_today() -> String {
    let now = OffsetDateTime::now_local().unwrap_or_else(|_| OffsetDateTime::now_utc());
    now.format(&DATE_FORMAT).unwrap()
}
