use std::io::{Read, Result, Write};
use std::net::{TcpListener, TcpStream};
use std::process::{Child, Command, Stdio};

const JPEG_END: [u8; 2] = [0xFF, 0xD9];

fn main() -> Result<()> {
    let listener = TcpListener::bind("127.0.0.1:4747")?;
    println!("Sahte telefon hazır: 127.0.0.1:4747");
    for phone in listener.incoming() {
        println!("Bağlantı bitti: {:?}", serve(phone?));
    }
    Ok(())
}

fn serve(mut app: TcpStream) -> Result<()> {
    let mut request = [0; 64];
    let length = app.read(&mut request)?;
    let request = String::from_utf8_lossy(&request[..length]).to_string();
    println!("İstek: {request}");
    let size = request.rsplit('/').next().unwrap_or("1280x720");
    let (width, height) = size.split_once('x').unwrap_or(("1280", "720"));
    let mut header = [0; 9];
    header[..2].copy_from_slice(&width.parse::<u16>().unwrap_or(1280).to_be_bytes());
    header[2..4].copy_from_slice(&height.parse::<u16>().unwrap_or(720).to_be_bytes());
    app.write_all(&header)?;
    let mut ffmpeg = test_video(size)?;
    let result = send_frames(&mut ffmpeg, &mut app);
    ffmpeg.kill()?;
    ffmpeg.wait()?;
    result
}

fn test_video(size: &str) -> Result<Child> {
    Command::new("ffmpeg")
        .args(["-loglevel", "error", "-re", "-f", "lavfi", "-i", &format!("testsrc2=s={size}:r=30")])
        .args(["-c:v", "mjpeg", "-q:v", "4", "-f", "mjpeg", "-flush_packets", "1", "pipe:1"])
        .stdout(Stdio::piped())
        .spawn()
}

fn send_frames(ffmpeg: &mut Child, app: &mut TcpStream) -> Result<()> {
    let Some(video) = ffmpeg.stdout.as_mut() else {
        return Ok(());
    };
    let mut data = Vec::new();
    let mut chunk = [0; 65536];
    loop {
        let length = video.read(&mut chunk)?;
        if length == 0 {
            return Ok(());
        }
        data.extend(&chunk[..length]);
        while let Some(end) = data.windows(2).position(|pair| pair == JPEG_END) {
            let frame: Vec<u8> = data.drain(..end + 2).collect();
            app.write_all(&(frame.len() as u32).to_le_bytes())?;
            app.write_all(&frame)?;
        }
    }
}
