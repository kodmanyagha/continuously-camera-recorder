use super::connection::Connection;
use super::frames::FrameSource;
use crate::models::VideoSize;
use anyhow::{Context, Result, bail};

const HEADER_LEN: usize = 9;
const MAX_SIDE: u32 = 9999;
const MAX_FRAME: usize = 16 * 1024 * 1024;

pub struct DroidCam {
    connection: Box<dyn Connection>,
    size: VideoSize,
}

impl DroidCam {
    pub fn start(mut connection: Box<dyn Connection>, wanted: VideoSize) -> Result<Self> {
        connection.write_all(format!("CMD /v3/video/jpg/{wanted}").as_bytes())?;
        let mut header = [0; HEADER_LEN];
        connection
            .read_exact(&mut header)
            .context("DroidCam yanıt vermedi. Başka bir program kullanıyor olabilir")?;
        Ok(Self { connection, size: read_size(&header)? })
    }
}

impl FrameSource for DroidCam {
    fn size(&self) -> VideoSize {
        self.size
    }

    fn next_frame(&mut self) -> Result<Vec<u8>> {
        let mut length = [0; 4];
        self.connection.read_exact(&mut length).context("Görüntü kesildi")?;
        let length = u32::from_le_bytes(length) as usize;
        if length == 0 || length > MAX_FRAME {
            bail!("DroidCam'den bozuk veri geldi");
        }
        let mut frame = vec![0; length];
        self.connection.read_exact(&mut frame).context("Görüntü kesildi")?;
        Ok(frame)
    }
}

fn read_size(header: &[u8; HEADER_LEN]) -> Result<VideoSize> {
    let width = u32::from(u16::from_be_bytes([header[0], header[1]]));
    let height = u32::from(u16::from_be_bytes([header[2], header[3]]));
    let ok = 1..=MAX_SIDE;
    if !ok.contains(&width) || !ok.contains(&height) {
        bail!("DroidCam beklenmeyen bir yanıt verdi. Uygulama meşgul olabilir");
    }
    Ok(VideoSize { width, height })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::os::unix::net::UnixStream;

    const SIZE: VideoSize = VideoSize { width: 1280, height: 720 };

    fn start_with(answer: &[u8]) -> (Result<DroidCam>, UnixStream) {
        let (ours, mut theirs) = UnixStream::pair().unwrap();
        theirs.write_all(answer).unwrap();
        (DroidCam::start(Box::new(ours), SIZE), theirs)
    }

    #[test]
    fn reads_size_and_frames() {
        let mut answer = vec![0x02, 0x80, 0x01, 0xE0, 0, 0, 0, 0, 0];
        answer.extend([3, 0, 0, 0, 0xFF, 0xD8, 0xFF]);
        let (camera, mut phone) = start_with(&answer);
        let mut camera = camera.unwrap();
        assert_eq!(camera.size(), VideoSize { width: 640, height: 480 });
        assert_eq!(camera.next_frame().unwrap(), [0xFF, 0xD8, 0xFF]);
        let mut request = [0; 26];
        phone.read_exact(&mut request).unwrap();
        assert_eq!(&request, b"CMD /v3/video/jpg/1280x720");
    }

    #[test]
    fn rejects_an_http_answer() {
        assert!(start_with(b"HTTP/1.1 503 Busy").0.is_err());
    }
}
