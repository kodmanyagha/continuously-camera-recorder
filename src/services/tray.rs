use crate::language::t;
use crate::models::AppEvent;
use async_channel::Sender;
use ksni::blocking::{Handle, TrayMethods as _};
use ksni::menu::StandardItem;
use ksni::{Icon, MenuItem};

const ICON_SIZE: i32 = 32;
const RING_START_RADIUS: i32 = 12;
const RING_END_RADIUS: i32 = 15;
const WHITE: [u8; 4] = [255, 255, 255, 255];
const CLEAR: [u8; 4] = [0, 0, 0, 0];

pub struct AppTray {
    events: Sender<AppEvent>,
}

pub fn start(events: Sender<AppEvent>, wait_for_desktop: bool) -> Option<Handle<AppTray>> {
    match (AppTray { events }).assume_sni_available(wait_for_desktop).spawn() {
        Ok(tray) => Some(tray),
        Err(error) => {
            tracing::warn!("tray gösterilemedi: {error}");
            None
        }
    }
}

impl ksni::Tray for AppTray {
    fn id(&self) -> String {
        "continuously-camera-recorder".into()
    }

    fn title(&self) -> String {
        "Continuously Camera Recorder".into()
    }

    fn icon_pixmap(&self) -> Vec<Icon> {
        vec![Icon { width: ICON_SIZE, height: ICON_SIZE, data: icon_pixels() }]
    }

    fn activate(&mut self, _x: i32, _y: i32) {
        let _ = self.events.try_send(AppEvent::Show);
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        vec![menu_item(t("tray_open"), AppEvent::Show), menu_item(t("quit"), AppEvent::Quit)]
    }
}

fn menu_item(label: String, event: AppEvent) -> MenuItem<AppTray> {
    StandardItem {
        label,
        activate: Box::new(move |tray: &mut AppTray| {
            let _ = tray.events.try_send(event);
        }),
        ..Default::default()
    }
    .into()
}

fn icon_pixels() -> Vec<u8> {
    let center = ICON_SIZE / 2;
    let pixel = |i: i32| {
        let (x, y) = (i % ICON_SIZE - center, i / ICON_SIZE - center);
        let distance = x * x + y * y;
        if (RING_START_RADIUS.pow(2)..=RING_END_RADIUS.pow(2)).contains(&distance) { WHITE } else { CLEAR }
    };
    (0..ICON_SIZE * ICON_SIZE).flat_map(pixel).collect()
}
