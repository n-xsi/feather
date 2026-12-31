//! Cover art loader. Art URIs carry the size they're drawn at ("https://...#resona=96"). Worker
//! threads read the original from the disk cache (or download it), decode it and scale it to
//! that size, so the GPU never has to shrink a big cover (wgpu has no mipmaps here, and shrunk
//! textures shimmer while they scroll). The UI thread never touches the disk or the network,
//! and the newest request is served first, so what's on screen loads before what scrolled past.
//!
//! Memory: decoded pixels are handed over once and dropped (egui keeps only the GPU texture),
//! and covers that haven't been drawn for a while are forgotten (see `evict_unused`); they're
//! decoded again from the disk cache if they come back into view.

use crate::config::{hash_name, image_dir, trim_dir};
use eframe::egui::{
    self, ColorImage, Context, SizeHint,
    load::{ImageLoadResult, ImageLoader, ImagePoll, LoadError},
};
use std::{
    collections::HashMap,
    fs,
    sync::{Arc, Condvar, LazyLock, Mutex},
    task::Poll,
    thread,
    time::{Duration, Instant},
};

/// How many covers load at the same time.
const WORKERS: usize = 4;
/// Most space for covers on the disk, in bytes.
const DISK_SPACE: u64 = 400 * 1024 * 1024;

/// When each art URI was last drawn.
static LAST_USED: LazyLock<Mutex<HashMap<String, Instant>>> = LazyLock::new(Default::default);

/// URI for drawing `url` at `px` wide: the size is rounded up to a few buckets so the same cover
/// isn't decoded at many sizes.
pub fn art_uri(url: &str, px: f32) -> String {
    let sizes = [48u32, 64, 96, 128, 192, 256, 384, 512, 768, 1024, 1536];
    let px = sizes.into_iter().find(|b| *b as f32 >= px).unwrap_or(2048);
    format!("{url}#resona={px}")
}

/// Note that `uri` is on screen (or about to be).
pub fn touch(uri: &str) {
    let now = Instant::now();
    let mut used = LAST_USED.lock().unwrap();
    match used.get_mut(uri) {
        Some(t) => *t = now,
        None => {
            used.insert(uri.to_owned(), now);
        }
    }
}

/// Free the textures of art not drawn in the last `max_age` (their GPU memory, and egui's
/// bookkeeping). Cheap; call it every few seconds.
pub fn evict_unused(ctx: &Context, max_age: Duration) {
    let now = Instant::now();
    let old: Vec<String> = {
        let mut used = LAST_USED.lock().unwrap();
        used.extract_if(|_, t| now.duration_since(*t) > max_age).map(|(uri, _)| uri).collect()
    };
    for uri in &old {
        ctx.forget_image(uri);
    }
    if !old.is_empty() {
        log::debug!("art: freed {} covers", old.len());
    }
}

/// A cover that's loading, or what came of it.
type Entry = Poll<Result<Arc<ColorImage>, String>>;
type Covers = Arc<Mutex<HashMap<String, Entry>>>;

/// URIs to load, the newest last.
#[derive(Default)]
struct Jobs {
    queue: Mutex<Vec<String>>,
    added: Condvar,
}

impl Jobs {
    fn add(&self, uri: &str) {
        self.queue.lock().unwrap().push(uri.to_owned());
        self.added.notify_one();
    }

    /// The next one to load, once there is one.
    fn take(&self) -> String {
        let mut queue = self.queue.lock().unwrap();
        loop {
            match queue.pop() {
                Some(uri) => return uri,
                None => queue = self.added.wait(queue).unwrap(),
            }
        }
    }
}

#[derive(Default)]
pub struct ArtLoader {
    covers: Covers,
    jobs: Arc<Jobs>,
}

impl ArtLoader {
    pub fn install(ctx: &Context) {
        let _ = fs::create_dir_all(image_dir());
        thread::spawn(|| trim_dir(&image_dir(), DISK_SPACE));
        let loader = ArtLoader::default();
        for _ in 0..WORKERS {
            let (covers, jobs, ctx) = (loader.covers.clone(), loader.jobs.clone(), ctx.clone());
            thread::spawn(move || work(&covers, &jobs, &ctx));
        }
        ctx.add_image_loader(Arc::new(loader));
    }
}

/// Loads one cover after the other.
fn work(covers: &Covers, jobs: &Jobs, ctx: &Context) {
    loop {
        let uri = jobs.take();
        let result = load_art(&uri);
        if let Some(entry) = covers.lock().unwrap().get_mut(&uri) {
            *entry = Poll::Ready(result);
        }
        ctx.request_repaint();
    }
}

fn load_art(uri: &str) -> Result<Arc<ColorImage>, String> {
    let (url, px) = match uri.rsplit_once("#resona=") {
        Some((url, px)) => (url, px.parse::<u32>().ok()),
        None => (uri, None),
    };
    let mut img = image::load_from_memory(&original(url)?).map_err(|e| e.to_string())?;
    let (w, h) = (img.width() as f32, img.height() as f32);
    if let Some(px) = px
        && img.width().max(img.height()) > px + px / 8
    {
        let scale = px as f32 / w.max(h);
        let scaled = |side: f32| ((side * scale).round() as u32).max(1);
        img = img.resize_exact(scaled(w), scaled(h), image::imageops::FilterType::CatmullRom);
    }
    let rgba = img.to_rgba8();
    let size = [rgba.width() as usize, rgba.height() as usize];
    Ok(Arc::new(ColorImage::from_rgba_unmultiplied(size, rgba.as_raw())))
}

/// The picture as it is at `url`: a file, or from the disk cache, or downloaded into that.
fn original(url: &str) -> Result<Vec<u8>, String> {
    if let Some(path) = url.strip_prefix("file://") {
        return fs::read(path).map_err(|e| e.to_string());
    }
    let path = image_dir().join(hash_name(url));
    if let Ok(bytes) = fs::read(&path) {
        return Ok(bytes);
    }
    let r = ehttp::fetch_blocking(&ehttp::Request::get(url))?;
    if !r.ok {
        return Err(format!("{} {}", r.status, r.status_text));
    }
    let _ = fs::write(&path, &r.bytes);
    Ok(r.bytes)
}

impl ImageLoader for ArtLoader {
    fn id(&self) -> &str {
        egui::generate_loader_id!(ArtLoader)
    }

    fn load(&self, _: &Context, uri: &str, _: SizeHint) -> ImageLoadResult {
        if !["https://", "http://", "file://"].iter().any(|start| uri.starts_with(start)) {
            return Err(LoadError::NotSupported);
        }
        let mut covers = self.covers.lock().unwrap();
        match covers.get(uri) {
            // Handed over once: egui turns it into a texture (or the caller keeps what it needs), so
            // the pixels aren't kept here too. Asked again, it's decoded again.
            Some(Poll::Ready(Ok(image))) => {
                let image = image.clone();
                covers.remove(uri);
                return Ok(ImagePoll::Ready { image });
            }
            Some(Poll::Ready(Err(e))) => return Err(LoadError::Loading(e.clone())),
            Some(Poll::Pending) => {}
            None => {
                covers.insert(uri.to_owned(), Poll::Pending);
                self.jobs.add(uri);
            }
        }
        Ok(ImagePoll::Pending { size: None })
    }

    fn forget(&self, uri: &str) {
        self.covers.lock().unwrap().remove(uri);
    }

    fn forget_all(&self) {
        self.covers.lock().unwrap().clear();
    }

    fn byte_size(&self) -> usize {
        let covers = self.covers.lock().unwrap();
        let sizes = covers.values().map(|entry| match entry {
            Poll::Ready(Ok(image)) => image.pixels().len() * 4,
            _ => 0,
        });
        sizes.sum()
    }

    fn has_pending(&self) -> bool {
        self.covers.lock().unwrap().values().any(|entry| entry.is_pending())
    }
}
