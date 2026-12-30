use okshell_config::schema::bars::WorkspacesConfig;
use okshell_services::compositor::Workspace;
use okshell_services::compositor_service;
use relm4::gtk::pango;
use relm4::gtk::prelude::{ButtonExt, WidgetExt};
use relm4::{Component, ComponentParts, ComponentSender, gtk};
use tracing::error;

#[derive(Debug, Clone)]
pub(crate) struct WorkspaceModel {
    workspace: Workspace,
    is_active: bool,
    /// `Some(font)` -> show the workspace number in that font; `None` -> show the icon.
    number_font: Option<String>,
    use_letters: bool,
}

#[derive(Debug)]
pub(crate) enum WorkspaceInput {
    /// The workspace changed, or this button now stands for another one.
    Update {
        workspace: Workspace,
        is_active: bool,
    },
    WorkspaceClicked,
}

pub(crate) struct WorkspaceInit {
    pub(crate) workspace: Workspace,
    pub(crate) is_active: bool,
    pub(crate) config: WorkspacesConfig,
}

#[derive(Debug)]
pub(crate) enum WorkspaceOutput {}

#[relm4::component(pub)]
impl Component for WorkspaceModel {
    type CommandOutput = ();
    type Input = WorkspaceInput;
    type Output = WorkspaceOutput;
    type Init = WorkspaceInit;

    view! {
        #[root]
        gtk::Box {
            set_hexpand: false,
            set_vexpand: false,

            gtk::Button {
                set_css_classes: &["ok-button-surface", "ok-bar-widget"],
                set_hexpand: false,
                set_vexpand: false,
                connect_clicked[sender] => move |_| {
                    sender.input(WorkspaceInput::WorkspaceClicked);
                },

                gtk::Box {
                    set_halign: gtk::Align::Center,
                    set_valign: gtk::Align::Center,

                    #[name="image"]
                    gtk::Image {
                        set_visible: model.number_font.is_none(),
                        set_hexpand: true,
                        set_vexpand: true,
                        set_halign: gtk::Align::Center,
                        set_valign: gtk::Align::Center,
                        set_icon_name: Some("workspace-symbolic"),
                    },

                    // Two labels, so that a new text can fade in over the old one.
                    #[name="labels"]
                    gtk::Stack {
                        set_visible: model.number_font.is_some(),
                        set_hexpand: true,
                        set_vexpand: true,
                        set_halign: gtk::Align::Center,
                        set_valign: gtk::Align::Center,
                        set_hhomogeneous: false,
                        set_interpolate_size: true,
                        set_transition_type: gtk::StackTransitionType::Crossfade,
                        set_transition_duration: 200,

                        #[name="label"]
                        gtk::Label {
                            add_css_class: "label-large-bold",
                            set_label: &workspace_label(&model.workspace.label, model.use_letters),
                        },

                        #[name="other_label"]
                        gtk::Label {
                            add_css_class: "label-large-bold",
                        },
                    },
                }
            }
        }
    }

    fn init(
        params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let font = params.config.font.trim();
        let number_font = (!font.is_empty()).then(|| font.to_string());

        let model = WorkspaceModel {
            workspace: params.workspace,
            is_active: params.is_active,
            number_font,
            use_letters: params.config.use_letters,
        };

        let widgets = view_output!();

        if let Some(font) = &model.number_font {
            let attrs = font_attrs(font);
            widgets.label.set_attributes(Some(&attrs));
            widgets.other_label.set_attributes(Some(&attrs));
        }
        model.apply_active(&widgets);

        ComponentParts { model, widgets }
    }

    fn update_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        message: Self::Input,
        _sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            WorkspaceInput::Update {
                workspace,
                is_active,
            } => {
                let label = workspace_label(&workspace.label, self.use_letters);
                if label != workspace_label(&self.workspace.label, self.use_letters) {
                    std::mem::swap(&mut widgets.label, &mut widgets.other_label);
                    widgets.label.set_label(&label);
                }
                self.workspace = workspace;
                self.is_active = is_active;
                self.apply_active(widgets);
                widgets.labels.set_visible_child(&widgets.label);
            }
            WorkspaceInput::WorkspaceClicked => {
                let id = self.workspace.id.clone();
                tokio::spawn(async move {
                    if let Err(e) = compositor_service().focus_workspace(&id).await {
                        error!(error = %e, workspace = %id, "Failed to switch workspace");
                    }
                });
            }
        }
    }
}

impl WorkspaceModel {
    fn apply_active(&self, widgets: &WorkspaceModelWidgets) {
        if self.number_font.is_some() {
            if self.is_active {
                widgets.label.add_css_class("workspace-text-active");
            } else {
                widgets.label.remove_css_class("workspace-text-active");
            }
        } else {
            let icon = if self.is_active {
                "workspace-selected-symbolic"
            } else {
                "workspace-symbolic"
            };
            widgets.image.set_icon_name(Some(icon));
        }
    }
}

/// Parses a Pango font string like "JetBrains Mono Bold 11" or just
/// "JetBrains Mono". Fields left out (e.g. size) keep the label's CSS value.
fn font_attrs(font: &str) -> pango::AttrList {
    let attrs = pango::AttrList::new();
    let desc = pango::FontDescription::from_string(font);
    attrs.insert(pango::AttrFontDesc::new(&desc));
    attrs
}

fn workspace_label(label: &str, use_letters: bool) -> String {
    match label.parse::<u32>() {
        Ok(n @ 1..=26) if use_letters => char::from(b'a' + (n - 1) as u8).to_string(),
        _ => label.to_string(),
    }
}
