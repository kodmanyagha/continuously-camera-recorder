use super::camera_menu::{Selected, Source, camera_menu};
use super::camera_preview::CameraPreview;
use super::minutes_menu::minutes_menu;
use super::ui::{choice, error_text, field, text_box};
use crate::models::{CameraConfig, CameraKind, VideoSize};
use crate::views::main_window::MainWindow;
use anyhow::{Context as _, Result, ensure};
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::*;
use std::cell::{Cell, RefCell};
use std::net::IpAddr;
use std::rc::Rc;

pub struct CameraForm {
    id: String,
    source: Selected,
    size: Cell<VideoSize>,
    fps: Cell<u32>,
    minutes: Rc<Cell<u64>>,
    name: Entity<InputState>,
    phone_ip: Entity<InputState>,
    port: Entity<InputState>,
    pub preview: Entity<CameraPreview>,
    pub error: RefCell<String>,
}

impl CameraForm {
    pub fn new(old: Option<CameraConfig>, window: &mut Window, cx: &mut Context<MainWindow>) -> Self {
        let main = cx.entity();
        let source: Selected = Rc::new(RefCell::new(old.as_ref().map(source_of)));
        let old = old.unwrap_or_else(|| CameraConfig { id: new_id(), ..Default::default() });
        let phone_ip = text_box(old.phone_ip, window, cx);
        let port = text_box(old.port.to_string(), window, cx);
        let preview =
            cx.new(|cx| CameraPreview::new(source.clone(), phone_ip.clone(), port.clone(), main, cx));
        Self {
            source,
            size: Cell::new(old.size),
            fps: Cell::new(old.fps),
            minutes: Rc::new(Cell::new(old.minutes)),
            name: text_box(old.name, window, cx),
            phone_ip,
            port,
            preview,
            id: old.id,
            error: RefCell::default(),
        }
    }

    pub fn read(&self, cx: &App) -> Result<CameraConfig> {
        let value = |input: &Entity<InputState>| input.read(cx).value().trim().to_string();
        let name = value(&self.name);
        ensure!(!name.is_empty(), "Kameraya bir ad ver");
        let source = self.source.borrow().clone().context("Listeden bir kamera seç")?;
        let phone_ip = value(&self.phone_ip);
        if source.kind == CameraKind::Wifi {
            phone_ip.parse::<IpAddr>().context("IP adresi hatalı. Örnek: 192.168.1.25")?;
        }
        Ok(CameraConfig {
            id: self.id.clone(),
            name,
            kind: source.kind,
            device: source.device,
            device_name: source.name,
            phone_ip,
            port: value(&self.port).parse().context("Port hatalı")?,
            fps: self.fps.get(),
            minutes: self.minutes.get(),
            size: self.size.get(),
        })
    }

    pub fn render(self: Rc<Self>, cx: &App) -> impl IntoElement {
        let kind = self.source.borrow().as_ref().map(|source| source.kind);
        let fields = v_flex()
            .flex_1()
            .min_w_0()
            .gap_3()
            .child(field("Kamera adı", Input::new(&self.name), cx))
            .child(field("Kamera", h_flex().child(camera_menu(&self.source)), cx))
            .children(kind.map(|kind| self.camera_settings(kind, cx)))
            .children(error_text(&self.error.borrow(), cx));
        h_flex().items_start().gap_4().child(fields).child(field("Görüntü", self.preview.clone(), cx))
    }

    fn camera_settings(self: &Rc<Self>, kind: CameraKind, cx: &App) -> Div {
        let (wifi, droidcam) = (kind == CameraKind::Wifi, kind != CameraKind::Local);
        v_flex()
            .gap_3()
            .children(wifi.then(|| {
                field("iPhone IP adresi (DroidCam ekranında yazar)", Input::new(&self.phone_ip), cx)
            }))
            .children(droidcam.then(|| field("DroidCam portu", Input::new(&self.port), cx)))
            .child(field("Çözünürlük", self.size_buttons(), cx))
            .child(field("FPS", self.fps_buttons(), cx))
            .child(field("Ne kadarı saklansın", minutes_menu(&self.minutes, cx), cx))
    }

    fn size_buttons(self: &Rc<Self>) -> Div {
        h_flex().gap_2().children(VideoSize::CHOICES.map(|size| {
            let form = self.clone();
            choice(size.to_string(), self.size.get() == size, move || form.size.set(size))
        }))
    }

    fn fps_buttons(self: &Rc<Self>) -> Div {
        h_flex().gap_2().children(CameraConfig::FPS_CHOICES.map(|fps| {
            let form = self.clone();
            choice(fps.to_string(), self.fps.get() == fps, move || form.fps.set(fps))
        }))
    }
}

fn source_of(camera: &CameraConfig) -> Source {
    match camera.kind {
        CameraKind::Local => {
            Source { kind: camera.kind, name: camera.device_name.clone(), device: camera.device.clone() }
        }
        kind => Source::droidcam(kind),
    }
}

fn new_id() -> String {
    chrono::Local::now().timestamp_millis().to_string()
}
