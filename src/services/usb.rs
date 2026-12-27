use anyhow::{Context, Result, bail};
use plist::{Dictionary, Value};
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::time::Duration;

const SOCKET: &str = "/var/run/usbmuxd";
const HEADER_LEN: usize = 16;
const MAX_MESSAGE: usize = 1024 * 1024;
const VERSION: u32 = 1;
const PLIST_MESSAGE: u32 = 8;
const REFUSED: u64 = 3;

pub fn connect(port: u16) -> Result<UnixStream> {
    let device = first_device(&mut open_socket()?)?;
    let mut socket = open_socket()?;
    open_tunnel(&mut socket, device, port)?;
    Ok(socket)
}

fn open_socket() -> Result<UnixStream> {
    let socket = UnixStream::connect(SOCKET)
        .context("iPhone USB'de görünmüyor. Kabloyu tak ve telefonda \"Güven\"e bas")?;
    socket.set_read_timeout(Some(Duration::from_secs(5)))?;
    socket.set_write_timeout(Some(Duration::from_secs(5)))?;
    Ok(socket)
}

fn first_device(socket: &mut (impl Read + Write)) -> Result<u64> {
    let answer = ask(socket, message("ListDevices"))?;
    let devices = answer.get("DeviceList").and_then(Value::as_array);
    devices
        .into_iter()
        .flatten()
        .filter_map(Value::as_dictionary)
        .find(|device| is_usb(device))
        .and_then(|device| device.get("DeviceID")?.as_unsigned_integer())
        .context("iPhone USB'de görünmüyor. Kabloyu tak ve telefonda \"Güven\"e bas")
}

fn is_usb(device: &Dictionary) -> bool {
    let kind = device
        .get("Properties")
        .and_then(Value::as_dictionary)
        .and_then(|properties| properties.get("ConnectionType"))
        .and_then(Value::as_string);
    kind == Some("USB")
}

fn open_tunnel(socket: &mut (impl Read + Write), device: u64, port: u16) -> Result<()> {
    let mut request = message("Connect");
    request.insert("DeviceID".into(), device.into());
    let port_in_network_order = port.to_be();
    request.insert("PortNumber".into(), u64::from(port_in_network_order).into());
    let answer = ask(socket, request)?;
    match answer.get("Number").and_then(Value::as_unsigned_integer) {
        Some(0) => Ok(()),
        Some(REFUSED) => bail!("iPhone takılı ama DroidCam açık değil. Telefonda DroidCam'i aç"),
        other => bail!("USB bağlantısı kurulamadı (usbmuxd kodu: {other:?})"),
    }
}

fn message(kind: &str) -> Dictionary {
    let mut message = Dictionary::new();
    message.insert("MessageType".into(), kind.into());
    message.insert("ProgName".into(), "continuously-camera-recorder".into());
    message.insert("ClientVersionString".into(), "continuously-camera-recorder".into());
    message
}

fn ask(socket: &mut (impl Read + Write), request: Dictionary) -> Result<Dictionary> {
    send(socket, request)?;
    receive(socket)
}

fn send(socket: &mut impl Write, message: Dictionary) -> Result<()> {
    let mut body = Vec::new();
    Value::Dictionary(message).to_writer_xml(&mut body)?;
    let mut packet = Vec::new();
    for number in [(HEADER_LEN + body.len()) as u32, VERSION, PLIST_MESSAGE, 1] {
        packet.extend(number.to_le_bytes());
    }
    packet.extend(body);
    socket.write_all(&packet)?;
    Ok(())
}

fn receive(socket: &mut impl Read) -> Result<Dictionary> {
    let mut header = [0; HEADER_LEN];
    socket.read_exact(&mut header).context("usbmuxd yanıt vermedi")?;
    let length = u32::from_le_bytes([header[0], header[1], header[2], header[3]]) as usize;
    if !(HEADER_LEN..=MAX_MESSAGE).contains(&length) {
        bail!("usbmuxd yanıtı bozuk");
    }
    let mut body = vec![0; length - HEADER_LEN];
    socket.read_exact(&mut body)?;
    Value::from_reader_xml(body.as_slice())?.into_dictionary().context("usbmuxd yanıtı bozuk")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;

    fn fake_usbmuxd(answer: Dictionary) -> (UnixStream, thread::JoinHandle<Dictionary>) {
        let (ours, mut theirs) = UnixStream::pair().unwrap();
        let server = thread::spawn(move || {
            let request = receive(&mut theirs).unwrap();
            send(&mut theirs, answer).unwrap();
            request
        });
        (ours, server)
    }

    fn device(id: u64, kind: &str) -> Value {
        let mut properties = Dictionary::new();
        properties.insert("ConnectionType".into(), kind.into());
        let mut device = Dictionary::new();
        device.insert("DeviceID".into(), id.into());
        device.insert("Properties".into(), Value::Dictionary(properties));
        Value::Dictionary(device)
    }

    fn result(number: u64) -> Dictionary {
        let mut answer = Dictionary::new();
        answer.insert("Number".into(), number.into());
        answer
    }

    #[test]
    fn picks_the_usb_device() {
        let mut answer = Dictionary::new();
        let list = vec![device(4, "Network"), device(7, "USB")];
        answer.insert("DeviceList".into(), Value::Array(list));
        let (mut socket, _server) = fake_usbmuxd(answer);
        assert_eq!(first_device(&mut socket).unwrap(), 7);
    }

    #[test]
    fn sends_the_port_in_network_order() {
        let (mut socket, server) = fake_usbmuxd(result(0));
        open_tunnel(&mut socket, 7, 4747).unwrap();
        let request = server.join().unwrap();
        let port = request.get("PortNumber").and_then(Value::as_unsigned_integer);
        assert_eq!(port, Some(u64::from(4747u16.to_be())));
    }

    #[test]
    fn says_when_droidcam_is_closed() {
        let (mut socket, _server) = fake_usbmuxd(result(REFUSED));
        let error = open_tunnel(&mut socket, 7, 4747).unwrap_err();
        assert!(error.to_string().contains("DroidCam açık değil"));
    }
}
