use image::{RgbaImage, Rgba};
use resvg::tiny_skia::{Pixmap, Transform};
use resvg::usvg;
use std::path::Path;

pub struct PenSprite {
    pub frames: Vec<RgbaImage>,
    pub tip_x: f32,
    pub tip_y: f32,
}

impl PenSprite {
    pub fn load(path: &Path, size: u32) -> Result<Self, String> {
        let svg_data = std::fs::read(path).map_err(|e| format!("No se pudo leer el SVG: {}", e))?;
        let opt = usvg::Options::default();
        let tree = usvg::Tree::from_data(&svg_data, &opt)
            .map_err(|e| format!("Error parseando SVG: {}", e))?;

        let mut frames = Vec::new();
        let svg_w = tree.size().width();
        let svg_h = tree.size().height();
        
        // Escalar para que quepa en el sprite (dejando un 20% de margen)
        let scale = (size as f32 * 0.8) / svg_w.max(svg_h);

        let offset_x = (size as f32 - svg_w * scale) / 2.0;
        let offset_y = (size as f32 - svg_h * scale) / 2.0;

        // Asumimos que la punta del bolígrafo está en la esquina inferior izquierda.
        // Si la punta no queda exacta, ajusta estos valores.
        let tip_x = offset_x; 
        let tip_y = offset_y + svg_h * scale;

        for i in 0..36 {
            let angle = (i * 10) as f32;
            let mut pixmap = Pixmap::new(size, size).unwrap();
            
            let mut transform = Transform::default();
            transform = transform.post_scale(scale, scale);
            transform = transform.post_translate(offset_x, offset_y);
            
            // Rotar alrededor de la punta del bolígrafo:
            // 1. Mover la punta al origen (0,0)
            transform = transform.post_translate(-tip_x, -tip_y);
            // 2. Rotar
            transform = transform.post_rotate(angle);
            // 3. Devolver la punta a su posición original
            transform = transform.post_translate(tip_x, tip_y);
            
            resvg::render(&tree, transform, &mut pixmap.as_mut());
            
            let img = RgbaImage::from_raw(size, size, pixmap.data().to_vec()).unwrap();
            frames.push(img);
        }

        Ok(Self { frames, tip_x, tip_y })
    }

    /// Dibuja el bolígrafo en el frame usando alpha blending.
    pub fn draw(&self, frame: &mut RgbaImage, x: i32, y: i32, angle_rad: f32) {
        let angle_deg = angle_rad.to_degrees().rem_euclid(360.0);
        let idx = ((angle_deg / 10.0).round() as usize) % 36;
        let sprite = &self.frames[idx];

        // Posicionar el sprite para que su punta coincida con (x, y)
        let draw_x = x - self.tip_x as i32;
        let draw_y = y - self.tip_y as i32;

        for (sx, sy, pixel) in sprite.enumerate_pixels() {
            let alpha = pixel[3] as f32 / 255.0;
            if alpha == 0.0 { continue; }
            
            let fx = draw_x + sx as i32;
            let fy = draw_y + sy as i32;
            
            if fx < 0 || fx >= frame.width() as i32 || fy < 0 || fy >= frame.height() as i32 {
                continue;
            }
            
            let frame_pixel = frame.get_pixel_mut(fx as u32, fy as u32);
            let r = (pixel[0] as f32 * alpha + frame_pixel[0] as f32 * (1.0 - alpha)) as u8;
            let g = (pixel[1] as f32 * alpha + frame_pixel[1] as f32 * (1.0 - alpha)) as u8;
            let b = (pixel[2] as f32 * alpha + frame_pixel[2] as f32 * (1.0 - alpha)) as u8;
            *frame_pixel = Rgba([r, g, b, 255]);
        }
    }
}