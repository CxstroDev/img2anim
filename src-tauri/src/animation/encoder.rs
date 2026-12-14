use std::borrow::Cow;
use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use image::RgbaImage;

use crate::animation::config::ExportFormat;

pub enum Sink {
    Gif(GifSink),
    Ffmpeg(FfmpegSink),
}

impl Sink {
    // Añadimos el parámetro use_color
    pub fn create(format: ExportFormat, path: &Path, w: u16, h: u16, fps: u32, use_color: bool) -> Result<Self, String> {
        match format {
            ExportFormat::Gif => Ok(Sink::Gif(GifSink::new(path, w, h, fps, use_color)?)),
            ExportFormat::Mp4 => Ok(Sink::Ffmpeg(FfmpegSink::new(path, w, h, fps, VideoCodec::H264)?)),
            ExportFormat::Webm => Ok(Sink::Ffmpeg(FfmpegSink::new(path, w, h, fps, VideoCodec::Vp9)?)),
        }
    }

    pub fn add_frame(&mut self, img: &RgbaImage) -> Result<(), String> {
        match self {
            Sink::Gif(s) => s.add_frame(img),
            Sink::Ffmpeg(s) => s.add_frame(img),
        }
    }

    pub fn finish(self) -> Result<(), String> {
        match self {
            Sink::Gif(s) => s.finish(),
            Sink::Ffmpeg(s) => s.finish(),
        }
    }
}

// ---------- GIF ----------
pub struct GifSink {
    encoder: Option<gif::Encoder<File>>,
    width: u16,
    height: u16,
    delay_cs: u16,
    map_color: Box<dyn Fn([u8; 3]) -> u8 + Send + Sync>,
}

impl GifSink {
    fn new(path: &Path, width: u16, height: u16, fps: u32, use_color: bool) -> Result<Self, String> {
        let file = File::create(path).map_err(|e| format!("No se pudo crear GIF: {e}"))?;
        
        // Paleta base (siempre presente)
        let mut palette = vec![
            255, 255, 255, // 0: White
            0, 0, 0,       // 1: Black
            204, 204, 204, // 2: Trail grey
            255, 122, 69,  // 3: Pen orange
            255, 215, 0,   // 4: Pen yellow
        ];
        
        // Si el color está activo, agregamos un cubo de color de 216 colores
        if use_color {
            for r in 0..6 {
                for g in 0..6 {
                    for b in 0..6 {
                        palette.push((r * 51) as u8);
                        palette.push((g * 51) as u8);
                        palette.push((b * 51) as u8);
                    }
                }
            }
        }
        
        let mut enc = gif::Encoder::new(file, width, height, &palette)
            .map_err(|e| format!("Error al inicializar GIF: {e}"))?;
        enc.set_repeat(gif::Repeat::Infinite).ok();
        
        let delay_cs = (100 / fps.max(1)).max(2) as u16;
        
        // Mapeador de colores RGB a índices de la paleta
        let map_color = Box::new(move |c: [u8; 3]| -> u8 {
            if c[0] == 255 && c[1] == 255 && c[2] == 255 { return 0; }
            if c[0] == 0 && c[1] == 0 && c[2] == 0 { return 1; }
            if c[0] == 204 && c[1] == 204 && c[2] == 204 { return 2; }
            if c[0] == 255 && c[1] == 122 && c[2] == 69 { return 3; }
            if c[0] == 255 && c[1] == 215 && c[2] == 0 { return 4; }
            
            if use_color {
                // Mapeo rápido a la paleta de 6x6x6
                let r = (c[0] as u16 * 5 / 255) as u8;
                let g = (c[1] as u16 * 5 / 255) as u8;
                let b = (c[2] as u16 * 5 / 255) as u8;
                return 5 + r * 36 + g * 6 + b;
            }
            1 // Default a negro si no es a color
        });
        
        Ok(Self { encoder: Some(enc), width, height, delay_cs, map_color })
    }
    
    fn add_frame(&mut self, img: &RgbaImage) -> Result<(), String> {
        let enc = self.encoder.as_mut().ok_or("Encoder GIF cerrado")?;
        let mut frame = gif::Frame::default();
        frame.width = self.width;
        frame.height = self.height;
        frame.delay = self.delay_cs;
        frame.dispose = gif::DisposalMethod::Keep;
        
        let mut indexed = Vec::with_capacity(img.width() as usize * img.height() as usize);
        for pixel in img.pixels() {
            indexed.push((self.map_color)([pixel[0], pixel[1], pixel[2]]));
        }
        
        frame.buffer = Cow::Owned(indexed);
        enc.write_frame(&frame).map_err(|e| format!("Error al escribir frame GIF: {e}"))
    }
    
    fn finish(mut self) -> Result<(), String> {
        self.encoder.take();
        Ok(())
    }
}

// ---------- FFmpeg (MP4 / WebM) ----------
#[derive(Clone, Copy)]
enum VideoCodec {
    H264,
    Vp9,
}

pub struct FfmpegSink {
    child: Child,
    stdin: Option<ChildStdin>,
}

impl FfmpegSink {
    fn new(path: &Path, w: u16, h: u16, fps: u32, codec: VideoCodec) -> Result<Self, String> {
        let mut cmd = Command::new("ffmpeg");
        cmd.arg("-y")
            .arg("-loglevel").arg("error")
            .arg("-f").arg("rawvideo")
            .arg("-pix_fmt").arg("rgb24")
            .arg("-s").arg(format!("{w}x{h}"))
            .arg("-r").arg(fps.to_string())
            .arg("-i").arg("-");

        match codec {
            VideoCodec::H264 => {
                cmd.args(["-c:v", "libx264", "-crf", "18", "-preset", "fast"]);
            }
            VideoCodec::Vp9 => {
                cmd.args(["-c:v", "libvpx-vp9", "-crf", "30", "-b:v", "0", "-row-mt", "1"]);
            }
        }

        cmd.args(["-vf", "scale=trunc(iw/2)*2:trunc(ih/2)*2", "-pix_fmt", "yuv420p"]);
        cmd.arg(path).stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::piped());

        let mut child = cmd.spawn().map_err(|e| format!("No se pudo iniciar ffmpeg: {e}"))?;
        let stdin = child.stdin.take().ok_or("stdin de ffmpeg no disponible")?;
        Ok(Self { child, stdin: Some(stdin) })
    }

    fn add_frame(&mut self, img: &RgbaImage) -> Result<(), String> {
        let mut rgb = Vec::with_capacity(img.width() as usize * img.height() as usize * 3);
        for pixel in img.pixels() {
            rgb.push(pixel[0]);
            rgb.push(pixel[1]);
            rgb.push(pixel[2]);
        }
        self.stdin.as_mut().ok_or("stdin cerrado")?.write_all(&rgb)
            .map_err(|e| format!("Error escribiendo frame a ffmpeg: {e}"))
    }

    fn finish(mut self) -> Result<(), String> {
        drop(self.stdin.take());
        let out = self.child.wait_with_output().map_err(|e| format!("Error esperando ffmpeg: {e}"))?;
        if !out.status.success() {
            return Err(format!("ffmpeg falló: {}", String::from_utf8_lossy(&out.stderr)));
        }
        Ok(())
    }
}

pub fn temp_output_path(ext: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let pid = std::process::id();
    std::env::temp_dir().join(format!("img2anim-{pid}-{nanos:x}.{ext}"))
}