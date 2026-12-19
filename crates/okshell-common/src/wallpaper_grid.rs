//! Thumbnail grid of the images in a folder. Clicking a thumbnail sends
//! `WallpaperGridOutput::Clicked(path)`; the parent decides what to do with it.
//! Used by the wallpaper menu and the wallpaper settings page.

use okshell_i18n::t;
use relm4::gtk::prelude::*;
use relm4::gtk::{gdk, gdk_pixbuf, gio, glib};
use relm4::{Component, ComponentParts, ComponentSender, gtk};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

fn is_image_file(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|ext| {
            matches!(
                ext.to_lowercase().as_str(),
                "png" | "jpg" | "jpeg" | "webp" | "bmp" | "svg" | "tiff" | "tif"
            )
        })
}

#[derive(Debug)]
pub struct WallpaperGridModel {
    dir_monitor: Option<gio::FileMonitor>,
    files: Vec<PathBuf>,
    list_store: gio::ListStore,
    filter: gtk::CustomFilter,
}

#[derive(Debug)]
pub enum WallpaperGridInput {
    SetDirectory(String),
    SetSearch(String),
    FileAdded(PathBuf),
    FileRemoved(PathBuf),
}

#[derive(Debug)]
pub enum WallpaperGridOutput {
    Clicked(PathBuf),
}

pub struct WallpaperGridInit {
    pub thumbnail_width: i32,
    pub thumbnail_height: i32,
    /// Number of thumbnail rows visible before the grid scrolls.
    pub row_count: u32,
}

#[relm4::component(pub)]
impl Component for WallpaperGridModel {
    type CommandOutput = ();
    type Input = WallpaperGridInput;
    type Output = WallpaperGridOutput;
    type Init = WallpaperGridInit;

    view! {
        #[root]
        gtk::Box {
            set_orientation: gtk::Orientation::Vertical,
            set_height_request: (params.thumbnail_height * params.row_count as i32) + 24,

            gtk::ScrolledWindow {
                add_css_class: "border-surface",
                set_hexpand: true,
                set_vexpand: true,
                #[watch]
                set_visible: !model.files.is_empty(),
                set_hscrollbar_policy: gtk::PolicyType::Never,
                set_vscrollbar_policy: gtk::PolicyType::Automatic,

                #[name = "grid_view"]
                gtk::GridView {
                    set_orientation: gtk::Orientation::Vertical,
                    set_min_columns: 1,
                    set_max_columns: 16,
                    add_css_class: "wallpaper-grid",
                }
            },

            gtk::Label {
                #[watch]
                set_visible: model.files.is_empty(),
                set_vexpand: true,
                set_valign: gtk::Align::Center,
                set_css_classes: &["wallpaper-empty-message", "label-medium-bold"],
                set_label: &t!("wallpaper-grid-empty"),
            },
        }
    }

    fn init(
        params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let list_store = gio::ListStore::new::<gtk::StringObject>();
        let filter = gtk::CustomFilter::new(|_| true);
        let filter_model =
            gtk::FilterListModel::new(Some(list_store.clone()), Some(filter.clone()));
        let selection = gtk::SingleSelection::new(Some(filter_model.clone()));
        selection.set_autoselect(false);
        selection.set_can_unselect(true);

        let thumbnail_width = params.thumbnail_width;
        let thumbnail_height = params.thumbnail_height;

        let factory = gtk::SignalListItemFactory::new();
        let texture_cache: Arc<Mutex<HashMap<String, gdk::MemoryTexture>>> = Arc::default();

        factory.connect_setup(move |_, list_item| {
            let list_item = list_item.downcast_ref::<gtk::ListItem>().unwrap();
            let picture = gtk::Picture::new();
            picture.set_content_fit(gtk::ContentFit::Cover);
            picture.set_width_request(thumbnail_width);
            picture.set_height_request(thumbnail_height);
            picture.add_css_class("wallpaper-thumbnail");
            list_item.set_child(Some(&picture));
        });

        let cache = texture_cache.clone();
        factory.connect_bind(move |_, list_item| {
            let list_item = list_item.downcast_ref::<gtk::ListItem>().unwrap();
            let string_obj = list_item
                .item()
                .and_downcast::<gtk::StringObject>()
                .unwrap();
            let path_str = string_obj.string().to_string();
            let picture = list_item.child().and_downcast::<gtk::Picture>().unwrap();

            picture.set_paintable(gdk::Paintable::NONE);
            unsafe { picture.set_data::<String>("loading-path", path_str.clone()) };

            if let Some(texture) = cache.lock().unwrap().get(&path_str) {
                picture.set_paintable(Some(texture));
                return;
            }

            // Decode on a worker thread and await it, so the main loop never blocks.
            let cache_insert = cache.clone();
            glib::spawn_future_local(async move {
                let decode_path = path_str.clone();
                let result = gio::spawn_blocking(move || {
                    let pixbuf = gdk_pixbuf::Pixbuf::from_file_at_scale(
                        &decode_path,
                        -1,
                        thumbnail_height,
                        true,
                    )
                    .ok()?;
                    let bytes = pixbuf.pixel_bytes()?;
                    Some((
                        bytes,
                        pixbuf.width(),
                        pixbuf.height(),
                        pixbuf.rowstride(),
                        pixbuf.has_alpha(),
                    ))
                })
                .await
                .ok()
                .flatten();

                let still_current = unsafe {
                    picture
                        .data::<String>("loading-path")
                        .map(|p| p.as_ref() == &path_str)
                        .unwrap_or(false)
                };

                if still_current && let Some((bytes, width, height, rowstride, has_alpha)) = result
                {
                    let format = if has_alpha {
                        gdk::MemoryFormat::R8g8b8a8
                    } else {
                        gdk::MemoryFormat::R8g8b8
                    };
                    let texture =
                        gdk::MemoryTexture::new(width, height, format, &bytes, rowstride as usize);

                    cache_insert
                        .lock()
                        .unwrap()
                        .insert(path_str, texture.clone());

                    picture.set_paintable(Some(&texture));
                }
            });
        });

        factory.connect_unbind(|_, list_item| {
            let list_item = list_item.downcast_ref::<gtk::ListItem>().unwrap();
            let picture = list_item.child().and_downcast::<gtk::Picture>().unwrap();
            picture.set_paintable(gdk::Paintable::NONE);
            unsafe { picture.set_data::<String>("loading-path", String::new()) };
        });

        let model = WallpaperGridModel {
            dir_monitor: None,
            files: Vec::new(),
            list_store,
            filter,
        };

        let widgets = view_output!();

        widgets.grid_view.set_model(Some(&selection));
        widgets.grid_view.set_factory(Some(&factory));
        widgets.grid_view.set_single_click_activate(true);

        let output = sender.output_sender().clone();
        widgets.grid_view.connect_activate(move |_, position| {
            if let Some(item) = filter_model.item(position) {
                let string_obj = item.downcast_ref::<gtk::StringObject>().unwrap();
                let path = PathBuf::from(string_obj.string().as_str());
                output.emit(WallpaperGridOutput::Clicked(path));
            }
        });

        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, sender: ComponentSender<Self>, _root: &Self::Root) {
        match message {
            WallpaperGridInput::SetDirectory(directory) => {
                self.load_directory(&directory, &sender);
            }
            WallpaperGridInput::SetSearch(text) => {
                let text_lower = text.to_lowercase();
                self.filter.set_filter_func(move |obj| {
                    if text_lower.is_empty() {
                        return true;
                    }
                    let string_obj = obj.downcast_ref::<gtk::StringObject>().unwrap();
                    let path = string_obj.string().to_lowercase();
                    Path::new(path.as_str())
                        .file_name()
                        .and_then(|n| n.to_str())
                        .is_some_and(|name| name.contains(text_lower.as_str()))
                });
            }
            WallpaperGridInput::FileAdded(path) => {
                if is_image_file(&path) && !self.files.contains(&path) {
                    self.files.push(path.clone());
                    let path_str = path.to_string_lossy().to_string();
                    let mut insert_pos = self.list_store.n_items();
                    for i in 0..self.list_store.n_items() {
                        if let Some(item) = self.list_store.item(i) {
                            let existing = item.downcast_ref::<gtk::StringObject>().unwrap();
                            if path_str.as_str() < existing.string().as_str() {
                                insert_pos = i;
                                break;
                            }
                        }
                    }
                    self.list_store
                        .insert(insert_pos, &gtk::StringObject::new(&path_str));
                }
            }
            WallpaperGridInput::FileRemoved(path) => {
                self.files.retain(|p| p != &path);
                let path_str = path.to_string_lossy().to_string();
                for i in 0..self.list_store.n_items() {
                    if let Some(item) = self.list_store.item(i) {
                        let existing = item.downcast_ref::<gtk::StringObject>().unwrap();
                        if existing.string().as_str() == path_str {
                            self.list_store.remove(i);
                            break;
                        }
                    }
                }
            }
        }
    }
}

impl WallpaperGridModel {
    fn load_directory(&mut self, directory: &str, sender: &ComponentSender<Self>) {
        self.dir_monitor = None;
        self.files.clear();
        self.list_store.remove_all();

        let path = Path::new(directory);
        if !path.is_dir() {
            return;
        }

        let dir = gio::File::for_path(path);

        if let Ok(enumerator) = dir.enumerate_children(
            gio::FILE_ATTRIBUTE_STANDARD_NAME,
            gio::FileQueryInfoFlags::NONE,
            gio::Cancellable::NONE,
        ) {
            while let Ok(Some(info)) = enumerator.next_file(gio::Cancellable::NONE) {
                let child_path = path.join(info.name());
                if is_image_file(&child_path) {
                    self.files.push(child_path);
                }
            }
        }

        if let Ok(monitor) =
            dir.monitor_directory(gio::FileMonitorFlags::NONE, gio::Cancellable::NONE)
        {
            let sender = sender.clone();
            monitor.connect_changed(move |_, file, _, event| {
                let Some(path) = file.path() else {
                    return;
                };
                match event {
                    gio::FileMonitorEvent::ChangesDoneHint => {
                        sender.input(WallpaperGridInput::FileAdded(path));
                    }
                    gio::FileMonitorEvent::Deleted => {
                        sender.input(WallpaperGridInput::FileRemoved(path));
                    }
                    _ => {}
                }
            });
            self.dir_monitor = Some(monitor);
        }

        let mut sorted: Vec<_> = self.files.iter().collect();
        sorted.sort();
        for file_path in sorted {
            self.list_store
                .append(&gtk::StringObject::new(&file_path.to_string_lossy()));
        }
    }
}
