//! Thumbnail grid of the images and videos in a folder. Clicking a thumbnail sends
//! `WallpaperGridOutput::Clicked(path)`; the parent decides what to do with it.
//! Used by the wallpaper menu and the wallpaper settings page.

use okshell_i18n::t;
use okshell_image::video::{is_video_file, thumbnail};
use relm4::gtk::prelude::*;
use relm4::gtk::{gdk, gdk_pixbuf, gio, glib};
use relm4::{Component, ComponentParts, ComponentSender, gtk};
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;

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

/// Whether `path` can be used as a wallpaper, going by its extension.
fn is_wallpaper_file(path: &Path) -> bool {
    is_image_file(path) || is_video_file(path)
}

/// The images and videos directly in `dir`, sorted by path. Empty if it can't be read.
pub fn wallpaper_files(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut files: Vec<PathBuf> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| is_wallpaper_file(path))
        .collect();
    files.sort();
    files
}

/// How many thumbnails to keep, about 15 MB of them in the wallpaper menu.
const MAX_THUMBNAILS: usize = 200;

/// Decoded thumbnails by path, so scrolling back doesn't decode images again.
/// Drops the least recently used ones when there are more than `capacity`.
#[derive(Debug)]
struct ThumbnailCache {
    /// Each with the value of `clock` when it was last used.
    thumbnails: HashMap<String, (gdk::MemoryTexture, u64)>,
    clock: u64,
    capacity: usize,
}

impl ThumbnailCache {
    fn new(capacity: usize) -> Self {
        Self {
            thumbnails: HashMap::new(),
            clock: 0,
            capacity,
        }
    }

    fn get(&mut self, path: &str) -> Option<gdk::MemoryTexture> {
        self.clock += 1;
        let (texture, last_used) = self.thumbnails.get_mut(path)?;
        *last_used = self.clock;
        Some(texture.clone())
    }

    fn insert(&mut self, path: String, texture: gdk::MemoryTexture) {
        self.clock += 1;
        self.thumbnails.insert(path, (texture, self.clock));
        if self.thumbnails.len() > self.capacity {
            let oldest = self
                .thumbnails
                .iter()
                .min_by_key(|(_, (_, last_used))| *last_used)
                .map(|(path, _)| path.clone());
            if let Some(oldest) = oldest {
                self.thumbnails.remove(&oldest);
            }
        }
    }

    fn remove(&mut self, path: &str) {
        self.thumbnails.remove(path);
    }

    fn clear(&mut self) {
        self.thumbnails.clear();
    }
}

#[derive(Debug)]
pub struct WallpaperGridModel {
    dir_monitor: Option<gio::FileMonitor>,
    files: Vec<PathBuf>,
    list_store: gio::ListStore,
    filter: gtk::CustomFilter,
    thumbnails: Rc<RefCell<ThumbnailCache>>,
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
    pub min_height: i32,
    /// Ask for the height of all thumbnails instead of just `min_height`.
    pub propagate_natural_height: bool,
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
            set_height_request: params.min_height,

            gtk::ScrolledWindow {
                add_css_class: "border-surface",
                set_hexpand: true,
                set_vexpand: true,
                #[watch]
                set_visible: !model.files.is_empty(),
                set_hscrollbar_policy: gtk::PolicyType::Never,
                set_vscrollbar_policy: gtk::PolicyType::Automatic,
                set_propagate_natural_height: params.propagate_natural_height,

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
        let thumbnails = Rc::new(RefCell::new(ThumbnailCache::new(MAX_THUMBNAILS)));

        factory.connect_setup(move |_, list_item| {
            let list_item = list_item.downcast_ref::<gtk::ListItem>().unwrap();
            let picture = gtk::Picture::new();
            picture.set_content_fit(gtk::ContentFit::Cover);
            picture.set_width_request(thumbnail_width);
            picture.set_height_request(thumbnail_height);
            picture.add_css_class("wallpaper-thumbnail");
            list_item.set_child(Some(&picture));
        });

        let cache = thumbnails.clone();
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

            let cached = cache.borrow_mut().get(&path_str);
            if let Some(texture) = cached {
                picture.set_paintable(Some(&texture));
                return;
            }

            // Decode on a worker thread and await it, so the main loop never blocks.
            let cache_insert = cache.clone();
            glib::spawn_future_local(async move {
                let decode_path = path_str.clone();
                let result = gio::spawn_blocking(move || {
                    if is_video_file(Path::new(&decode_path)) {
                        let image = thumbnail(Path::new(&decode_path), thumbnail_height as u32)?;
                        let (width, height) = (image.width() as i32, image.height() as i32);
                        let bytes = glib::Bytes::from_owned(image.into_raw());
                        return Some((bytes, width, height, width * 3, false));
                    }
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

                    cache_insert.borrow_mut().insert(path_str, texture.clone());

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
            thumbnails,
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
                if is_wallpaper_file(&path) {
                    // Also sent when a file was overwritten. Adding it again
                    // then loads the new image.
                    self.remove_file(&path);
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
            WallpaperGridInput::FileRemoved(path) => self.remove_file(&path),
        }
    }
}

impl WallpaperGridModel {
    fn remove_file(&mut self, path: &Path) {
        self.files.retain(|p| p != path);
        let path_str = path.to_string_lossy();
        self.thumbnails.borrow_mut().remove(&path_str);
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

    fn load_directory(&mut self, directory: &str, sender: &ComponentSender<Self>) {
        self.dir_monitor = None;
        self.files.clear();
        self.list_store.remove_all();
        self.thumbnails.borrow_mut().clear();

        let path = Path::new(directory);
        if !path.is_dir() {
            return;
        }

        let dir = gio::File::for_path(path);

        self.files = wallpaper_files(path);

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

        for file_path in &self.files {
            self.list_store
                .append(&gtk::StringObject::new(&file_path.to_string_lossy()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texture() -> gdk::MemoryTexture {
        let bytes = glib::Bytes::from_static(&[0; 3]);
        gdk::MemoryTexture::new(1, 1, gdk::MemoryFormat::R8g8b8, &bytes, 3)
    }

    #[test]
    fn least_recently_used_thumbnail_goes_first() {
        let mut cache = ThumbnailCache::new(2);
        cache.insert("a".into(), texture());
        cache.insert("b".into(), texture());
        assert!(cache.get("a").is_some());
        cache.insert("c".into(), texture());

        assert!(cache.get("b").is_none());
        assert!(cache.get("a").is_some());
        assert!(cache.get("c").is_some());
    }

    #[test]
    fn replacing_a_thumbnail_drops_no_other() {
        let mut cache = ThumbnailCache::new(2);
        cache.insert("a".into(), texture());
        cache.insert("b".into(), texture());
        let newer = texture();
        cache.insert("b".into(), newer.clone());

        assert!(cache.get("a").is_some());
        assert_eq!(cache.get("b"), Some(newer));
    }

    #[test]
    fn removed_thumbnails_are_forgotten() {
        let mut cache = ThumbnailCache::new(2);
        cache.insert("a".into(), texture());
        cache.remove("a");
        assert!(cache.get("a").is_none());
    }
}
