use crate::menus::list_height::set_list_height;
use crate::menus::menu_widgets::clipboard::clipboard_item::{
    ClipboardItemInit, ClipboardItemModel, preview_texture,
};
use okshell_clipboard::{ClipboardEntry, ClipboardHistory, clipboard_service};
use okshell_common::animated_list::{AnimatedList, AnimatedListInit};
use okshell_common::dynamic_box::generic_widget_controller::GenericWidgetController;
use okshell_config::schema::menus::ListHeight;
use okshell_i18n::t;
use relm4::gtk::gdk;
use relm4::gtk::prelude::*;
use relm4::{Component, ComponentParts, ComponentSender, Controller, gtk};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;
use tokio::sync::broadcast;
use tracing::{error, warn};

/// Space between the header and the content below it.
const HEADER_GAP: i32 = 12;

/// Space above each row; the first row's makes up the rest of `HEADER_GAP`.
const ROW_SPACING: i32 = 10;

/// Image previews by entry id. Rows are built and dropped as they scroll, so
/// this keeps each image from being converted and uploaded again every time.
type TextureCache = Rc<RefCell<HashMap<u64, gdk::Texture>>>;

pub(crate) struct ClipboardModel {
    /// Virtualized, so image-heavy histories only build the rows on screen.
    list: AnimatedList<Arc<ClipboardEntry>, u64>,
    textures: TextureCache,
    history: ClipboardHistory,
    delete_button_visible: bool,
}

#[derive(Debug)]
pub(crate) enum ClipboardInput {
    Refresh,
    DeleteAllClicked,
    /// The menu holding this widget was shown or hidden.
    ParentRevealChanged(bool),
}

#[derive(Debug)]
pub(crate) enum ClipboardOutput {
    CloseMenu,
}

pub(crate) struct ClipboardInit {
    pub height: ListHeight,
}

#[derive(Debug)]
pub(crate) enum ClipboardCommandOutput {}

#[relm4::component(pub)]
impl Component for ClipboardModel {
    type CommandOutput = ClipboardCommandOutput;
    type Input = ClipboardInput;
    type Output = ClipboardOutput;
    type Init = ClipboardInit;

    view! {
        #[root]
        gtk::Box {
            add_css_class: "clipboard-menu-widget",
            set_orientation: gtk::Orientation::Vertical,
            // Gaps are margins below: the list's share of the header gap lives
            // inside each row, so it collapses with the row (see `AnimatedList`).

            gtk::Box {
                set_orientation: gtk::Orientation::Horizontal,

                gtk::Label {
                    add_css_class: "label-medium-bold",
                    set_halign: gtk::Align::Start,
                    set_label: &t!("clipboard-history-title"),
                    set_hexpand: true,
                },

                gtk::Button {
                    add_css_class: "ok-button-surface",
                    set_valign: gtk::Align::Center,
                    connect_clicked[sender] => move |_| {
                        sender.input(ClipboardInput::DeleteAllClicked);
                    },

                    gtk::Label {
                        add_css_class: "label-small",
                        set_label: &t!("common-clear-all"),
                    },
                },
            },

            gtk::Label {
                add_css_class: "label-medium",
                #[watch]
                set_visible: !model.delete_button_visible,
                set_margin_top: HEADER_GAP,
                set_label: &t!("common-empty"),
            },

            model.list.widget().clone() -> gtk::ScrolledWindow {
                set_margin_top: HEADER_GAP - ROW_SPACING,
            },
        }
    }

    fn init(
        params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let service = clipboard_service();
        let history = service.history().clone();

        let event_sender = sender.clone();
        sender.command(move |_out, shutdown| async move {
            let service = clipboard_service();
            let mut rx = service.subscribe();
            let shutdown_fut = shutdown.wait();
            tokio::pin!(shutdown_fut);

            loop {
                tokio::select! {
                    () = &mut shutdown_fut => break,
                    result = rx.recv() => {
                        match result {
                            Ok(_) => {
                                event_sender.input(ClipboardInput::Refresh);
                            }
                            Err(broadcast::error::RecvError::Lagged(n)) => {
                                warn!("Clipboard panel missed {n} events, refreshing");
                                event_sender.input(ClipboardInput::Refresh);
                            }
                            Err(broadcast::error::RecvError::Closed) => {
                                error!("Clipboard broadcast channel closed");
                                break;
                            }
                        }
                    }
                }
            }
        });

        let textures: TextureCache = Rc::default();
        let row_textures = textures.clone();
        let list = AnimatedList::new(AnimatedListInit {
            key: Box::new(|entry: &Arc<ClipboardEntry>| entry.id),
            // An entry's content never changes under the same id.
            unchanged: Box::new(|a, b| a.id == b.id),
            create: Box::new(move |entry| {
                let texture = cached_texture(&row_textures, entry);
                let controller: Controller<ClipboardItemModel> = ClipboardItemModel::builder()
                    .launch(ClipboardItemInit {
                        entry: entry.clone(),
                        texture,
                    })
                    .detach();
                Box::new(controller) as Box<dyn GenericWidgetController>
            }),
            row_spacing: ROW_SPACING,
            transition_duration_ms: 200,
        });

        let model = ClipboardModel {
            list,
            textures,
            history,
            delete_button_visible: false,
        };

        set_list_height(model.list.widget(), params.height, 0);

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
            ClipboardInput::Refresh => {
                let items: Vec<Arc<ClipboardEntry>> =
                    self.history.entries().into_iter().map(Arc::new).collect();
                self.delete_button_visible = !items.is_empty();

                // Forget previews of entries that are gone.
                let live: HashSet<u64> = items.iter().map(|e| e.id).collect();
                self.textures.borrow_mut().retain(|id, _| live.contains(id));

                self.list.set_items(&items);
            }
            ClipboardInput::DeleteAllClicked => {
                clipboard_service().clear_history();
                let _ = sender.output(ClipboardOutput::CloseMenu);
            }
            ClipboardInput::ParentRevealChanged(revealed) => {
                // Newest entries are at the top, so open on them.
                if revealed {
                    self.list.scroll_to_top();
                }
            }
        }

        self.update_view(widgets, sender);
    }
}

fn cached_texture(cache: &TextureCache, entry: &ClipboardEntry) -> Option<gdk::Texture> {
    if let Some(texture) = cache.borrow().get(&entry.id) {
        return Some(texture.clone());
    }
    let texture = preview_texture(entry)?;
    cache.borrow_mut().insert(entry.id, texture.clone());
    Some(texture)
}
