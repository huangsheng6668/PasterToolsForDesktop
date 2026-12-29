//! Thumbnails live only while the corresponding card is visible.
use std::path::PathBuf;
use std::sync::Arc;

use gpui::{div, img, prelude::*, px, App, Context, ObjectFit, RenderImage, Task, Window};
use tokio::sync::Semaphore;

use crate::image_util::load_image_bgra;
use crate::theme::ThemeTokens;

// Each decoder may briefly hold a full screenshot. Limit those allocations even
// on large monitors, and cancel queued work when a card leaves the viewport.
static DECODERS: Semaphore = Semaphore::const_new(2);

struct Preview {
    image: Option<Result<Arc<RenderImage>, ()>>,
    _task: Task<()>,
}

fn thumbnail(path: &std::path::Path) -> Result<Arc<RenderImage>, ()> {
    let mut decoded = load_image_bgra(path).map_err(|_| ())?;
    if decoded.width > 512 || decoded.height > 256 {
        // Resampling is channel independent. Keep the GPUI byte order throughout.
        let pixels =
            image::RgbaImage::from_raw(decoded.width, decoded.height, decoded.bgra).ok_or(())?;
        let small = image::DynamicImage::ImageRgba8(pixels)
            .thumbnail(512, 256)
            .into_rgba8();
        (decoded.width, decoded.height) = small.dimensions();
        decoded.bgra = small.into_raw();
    }
    decoded
        .into_render_image(0)
        .map(|(_, _, frame)| frame)
        .map_err(|_| ())
}

impl Preview {
    fn start(path: PathBuf, cx: &mut Context<Self>) -> Self {
        cx.on_release(|state, cx| {
            if let Some(Ok(image)) = state.image.take() {
                cx.defer(move |cx| cx.drop_image(image, None));
            }
        })
        .detach();
        let load = cx.background_executor().spawn(async move {
            let _permit = DECODERS.acquire().await.map_err(|_| ())?;
            thumbnail(&path)
        });
        let task = cx.spawn(async move |this, cx| {
            let result = load.await;
            let _ = this.update(cx, |state, cx| {
                state.image = Some(result);
                cx.notify();
            });
        });
        Self {
            image: None,
            _task: task,
        }
    }
}

#[derive(IntoElement)]
pub(super) struct Thumbnail {
    pub id: gpui::SharedString,
    pub path: PathBuf,
    pub fallback: &'static str,
    pub theme: ThemeTokens,
}

impl RenderOnce for Thumbnail {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let key = Arc::<std::path::Path>::from(self.path.as_path());
        let state = window.with_id(self.id, |window| {
            window.use_keyed_state(key, cx, |_, cx| Preview::start(self.path, cx))
        });
        let stage = div().size_full().flex().justify_center().items_center();
        match &state.read(cx).image {
            Some(Ok(frame)) => stage.child(
                img(frame.clone())
                    .size_full()
                    .object_fit(ObjectFit::Contain),
            ),
            Some(Err(())) => stage
                .text_size(px(12.))
                .text_color(self.theme.text_3)
                .child(self.fallback),
            None => stage.child(crate::assets::icon("image", 20., self.theme.text_3)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn large_image_is_scaled_and_missing_files_fail_cleanly() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("screen.png");
        assert!(thumbnail(&path).is_err());
        image::RgbaImage::new(1200, 600).save(&path).unwrap();
        let small = thumbnail(&path).unwrap();
        let size = small.size(0);
        let (width, height): (u32, u32) = (size.width.into(), size.height.into());
        assert_eq!((width, height), (512, 256));
    }
}
