use super::usb;
use crate::models::{CameraConfig, CameraKind};
use anyhow::{Context, Result, bail};
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::time::Duration;

const TIMEOUT: Duration = Duration::from_secs(5);

pub trait Connection: Read + Write + Send {}
impl<T: Read + Write + Send> Connection for T {}

pub fn open(camera: &CameraConfig) -> Result<Box<dyn Connection>> {
    match camera.kind {
        CameraKind::Usb => Ok(Box::new(usb::connect(camera.port)?)),
        CameraKind::Wifi => Ok(Box::new(connect_wifi(&camera.phone_ip, camera.port)?)),
        CameraKind::Local => bail!("Bu kamera DroidCam ile çalışmıyor"),
    }
}

fn connect_wifi(ip: &str, port: u16) -> Result<TcpStream> {
    let ip = ip.parse().context("Kamera ayarından iPhone'un IP adresini gir (DroidCam ekranında yazar)")?;
    let address = SocketAddr::new(ip, port);
    let socket = TcpStream::connect_timeout(&address, TIMEOUT)
        .with_context(|| format!("{address} adresine bağlanılamadı. DroidCam açık mı?"))?;
    socket.set_read_timeout(Some(TIMEOUT))?;
    socket.set_write_timeout(Some(TIMEOUT))?;
    Ok(socket)
}
