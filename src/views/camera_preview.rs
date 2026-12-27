use super::camera_menu::Selected;
use super::picture::state_text;
use crate::models::{CameraConfig, CameraKind, CameraState, VideoSize};
use crate::services::camera::Camera;
use crate::views::main_window::MainWindow;
use gpui_kit::component::input::InputState;
use gpui_kit::component::v_flex;
use gpui_kit::*;
use std::net::IpAddr;
use std::sync::Arc;
use std::time::{Duration, Instant};

const REFRESH: Duration = Duration::from_millis(33);
const WAIT_FOR_TYPING: Duration = Duration::from_millis(500);
const SIZE: VideoSize = VideoSize { width: 640, height: 480 };

pub struct CameraPreview {
    source: Selected,
    phone_ip: Entity<InputState>,
    port: Entity<InputState>,
    main: Entity<MainWindow>,
    wanted: Option<CameraConfig>,
    changed: Instant,
    camera: Option<Camera>,
    old_cameras: Vec<Camera>,
    state: CameraState,
    picture: Option<Arc<RenderImage>>,
    _watcher: Task<()>,
}

impl CameraPreview {
    pub fn new(
        source: Selected,
        phone_ip: Entity<InputState>,
        port: Entity<InputState>,
        main: Entity<MainWindow>,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.on_release(|this, cx| this.set_picture(None, cx)).detach();
        Self {
            source,
            phone_ip,
            port,
            main,
            wanted: None,
            changed: Instant::now(),
            camera: None,
            old_cameras: Vec::new(),
            state: CameraState::Connecting,
            picture: None,
            _watcher: Self::watch(cx),
        }
    }

    pub fn take_camera(&mut self) -> Option<Camera> {
        self.changed = Instant::now();
        self.camera.take()
    }

    fn watch(cx: &mut Context<Self>) -> Task<()> {
        cx.spawn(async move |this, cx| {
            while this.update(cx, |this, cx| this.refresh(cx)).is_ok() {
                cx.background_executor().timer(REFRESH).await;
            }
        })
    }

    fn refresh(&mut self, cx: &mut Context<Self>) {
        let main = self.main.read(cx);
        let wanted = self.chosen_camera(cx).filter(|camera| !main.is_using(camera));
        if wanted != self.wanted {
            self.close_camera(cx);
            self.wanted = wanted;
            self.changed = Instant::now();
        } else if self.camera.is_none() && self.changed.elapsed() > WAIT_FOR_TYPING {
            self.open_camera();
        }
        self.read_camera(cx);
    }

    fn chosen_camera(&self, cx: &App) -> Option<CameraConfig> {
        let source = self.source.borrow().clone()?;
        let phone_ip = self.phone_ip.read(cx).value().trim().to_string();
        if source.kind == CameraKind::Wifi {
            phone_ip.parse::<IpAddr>().ok()?;
        }
        let port = self.port.read(cx).value().trim().parse().ok()?;
        Some(CameraConfig {
            kind: source.kind,
            device: source.device,
            phone_ip,
            port,
            size: SIZE,
            ..Default::default()
        })
    }

    fn open_camera(&mut self) {
        if let Some(camera) = self.wanted.clone() {
            let old = std::mem::take(&mut self.old_cameras);
            self.camera = Some(Camera::start_without_recording(camera, old));
        }
    }

    fn close_camera(&mut self, cx: &mut Context<Self>) {
        if let Some(camera) = self.camera.take() {
            camera.stop();
            self.old_cameras.push(camera);
        }
        self.state = CameraState::Connecting;
        self.set_picture(None, cx);
        cx.notify();
    }

    fn read_camera(&mut self, cx: &mut Context<Self>) {
        let Some(camera) = &self.camera else {
            return;
        };
        let (state, picture) = (camera.state(), camera.take_picture());
        let is_working = matches!(state, CameraState::Working(_));
        if state != self.state {
            self.state = state;
            cx.notify();
        }
        if picture.is_some() || !is_working {
            self.set_picture(picture.filter(|_| is_working), cx);
            cx.notify();
        }
    }

    fn set_picture(&mut self, picture: Option<Arc<RenderImage>>, cx: &mut App) {
        if let Some(old) = std::mem::replace(&mut self.picture, picture) {
            cx.drop_image(old, None);
        }
    }

    fn picture_or_text(&self, cx: &App) -> (Option<Arc<RenderImage>>, String) {
        if self.source.borrow().is_none() {
            return (None, "Kamera seçince görüntüsü burada görünür.".into());
        }
        let Some(camera) = self.chosen_camera(cx) else {
            return (None, "IP adresi ve port doğru olunca görüntü burada görünür.".into());
        };
        let main = self.main.read(cx);
        if main.is_using(&camera) {
            (main.picture.clone(), state_text(&main.state))
        } else {
            (self.picture.clone(), state_text(&self.state))
        }
    }
}

impl Render for CameraPreview {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let area = v_flex()
            .w(px(256.))
            .h(px(192.))
            .items_center()
            .justify_center()
            .overflow_hidden()
            .rounded_md()
            .bg(black())
            .text_color(white());
        match self.picture_or_text(cx) {
            (Some(picture), _) => area.child(img(picture).size_full().object_fit(ObjectFit::Contain)),
            (None, text) => area.p_3().child(div().text_xs().text_center().child(text)),
        }
    }
}
