use std::path::PathBuf;

use image::{DynamicImage, ImageReader, Rgba, RgbaImage};
use rayon::prelude::*;

use super::config::{AnimationConfig, AnimationStyle};
use super::encoder::{temp_output_path, Sink};
use super::paths;
use super::pen::PenSprite;

const TRAIL_LEN: usize = 15;

pub fn generate<F>(config: &AnimationConfig, mut on_progress: F) -> Result<PathBuf, String>
where
    F: FnMut(f32),
{
    // ---------- 1. Cargar imagen ----------
    let img = ImageReader::open(&config.input_path)
        .map_err(|e| format!("No se pudo abrir la imagen: {e}"))?
        .decode()
        .map_err(|e| format!("No se pudo decodificar la imagen: {e}"))?;

    let img = maybe_resize(img, config.max_size);
    
    // Aplanar transparencia sobre fondo blanco
    let mut rgba = img.to_rgba8();
    for pixel in rgba.pixels_mut() {
        let a = pixel[3] as f32 / 255.0;
        pixel[0] = (pixel[0] as f32 * a + 255.0 * (1.0 - a)) as u8;
        pixel[1] = (pixel[1] as f32 * a + 255.0 * (1.0 - a)) as u8;
        pixel[2] = (pixel[2] as f32 * a + 255.0 * (1.0 - a)) as u8;
        pixel[3] = 255;
    }
    
    let rgb_img = DynamicImage::ImageRgba8(rgba).to_rgb8();
        // Clonamos para poder conservar rgb_img y usarlo más abajo
    let gray = DynamicImage::ImageRgb8(rgb_img.clone()).to_luma8();
    
    let (width, height) = gray.dimensions();
    let total_pixels = (width as usize) * (height as usize);
    on_progress(0.05);

    // ---------- 2. Binarización ----------
    let threshold = config.threshold;
    let invert = config.invert;
    let is_ink: Vec<bool> = gray
        .as_raw()
        .par_iter()
        .map(|&v| if invert { v > threshold } else { v < threshold })
        .collect();
    on_progress(0.10);

    let ink_indices: Vec<usize> = (0..total_pixels).filter(|&i| is_ink[i]).collect();
    let total_ink = ink_indices.len();

    if total_ink == 0 {
        return Err(format!("La imagen no contiene píxeles de tinta (umbral {threshold})."));
    }
    
    // ---------- 3. Extraer mapa de colores ----------
    let mut colors_map = vec![[255u8, 255, 255]; total_pixels];
    for &idx in &ink_indices {
        let x = (idx % width as usize) as u32;
        let y = (idx / width as usize) as u32;
        let p = rgb_img.get_pixel(x, y);
        if config.use_color {
            colors_map[idx] = [p[0], p[1], p[2]];
        } else {
            colors_map[idx] = [0, 0, 0]; // Forzar negro
        }
    }
    
    on_progress(0.20);

    // ---------- 4. Preparar ordenamientos y fases ----------
    let mut edge_ordered = Vec::new();
    let mut fill_ordered = Vec::new();
    let mut global_ordered = Vec::new();
    let mut edge_frames = 0;
    let mut fill_frames = 0;

    let anim_frames = (config.fps as f32 * config.duration_seconds).round().max(1.0) as u32;
    let hold_frames = (config.fps as f32 * config.hold_final_seconds).round().max(0.0) as u32;
    let total_frames = anim_frames + hold_frames;

    match config.style {
        AnimationStyle::SketchAndFill => {
            let (edges, interior) = paths::split_edges_and_interior(&is_ink, width as usize, height as usize);
            edge_ordered = paths::nearest_neighbor_order(&edges, width as usize, height as usize);
            fill_ordered = paths::zigzag_fill_order(&interior, width as usize, height as usize);

            edge_frames = (anim_frames as f32 * 0.55).round() as u32;
            fill_frames = anim_frames - edge_frames;
        }
        AnimationStyle::Reveal => {
            global_ordered = paths::reveal_order(&ink_indices, width as usize, height as usize, config.seed);
        }
        AnimationStyle::Whiteboard => {
            global_ordered = paths::nearest_neighbor_order(&ink_indices, width as usize, height as usize);
        }
        AnimationStyle::Sweep => {
            global_ordered = paths::sweep_order(&ink_indices, width as usize, height as usize, config.seed);
        }
        AnimationStyle::Radial => {
            global_ordered = paths::radial_order(&ink_indices, width as usize, height as usize, config.seed);
        }
    }
    on_progress(0.35);

    // ---------- 5. Crear Sink ----------
    let ext = config.format.extension();
    let output_path = temp_output_path(ext);
    // Pasamos config.use_color al sink
    let mut sink = Sink::create(config.format, &output_path, width as u16, height as u16, config.fps, config.use_color)?;

    // ---------- 6. Buffers ----------
    // Buffer que guarda el color RGB de cada píxel
    let mut buffer = vec![[255u8, 255, 255]; total_pixels];
    let mut render_buffer = RgbaImage::new(width, height);
    let w = width as usize;
    let h = height as usize;

    let use_pen = config.style == AnimationStyle::Whiteboard || config.style == AnimationStyle::SketchAndFill;
    let pen_sprite = if use_pen {
        let pen_path = std::path::Path::new("pen.svg");
        if pen_path.exists() {
            Some(PenSprite::load(pen_path, 64)?)
        } else {
            eprintln!("[img2anim] ADVERTENCIA: no se encontró pen.svg.");
            None
        }
    } else {
        None
    };

    let mut next_ink = 0usize;
    let mut next_edge = 0usize;
    let mut next_fill = 0usize;

    // ---------- 7. Generar frames ----------
    for frame_idx in 0..total_frames {
        let in_hold = frame_idx >= anim_frames;
        let mut active_path: &[usize] = &[];
        let mut active_index = 0;

        if config.style == AnimationStyle::SketchAndFill {
            if frame_idx < edge_frames {
                let target = ((frame_idx + 1) as f32 / edge_frames as f32 * edge_ordered.len() as f32) as usize;
                while next_edge < target {
                    let idx = edge_ordered[next_edge];
                    buffer[idx] = colors_map[idx];
                    next_edge += 1;
                }
                active_path = &edge_ordered;
                active_index = next_edge;
            } else if frame_idx < anim_frames {
                while next_edge < edge_ordered.len() {
                    let idx = edge_ordered[next_edge];
                    buffer[idx] = colors_map[idx];
                    next_edge += 1;
                }
                let fill_progress = (frame_idx - edge_frames + 1) as f32 / fill_frames.max(1) as f32;
                let target = (fill_progress * fill_ordered.len() as f32) as usize;
                while next_fill < target {
                    let idx = fill_ordered[next_fill];
                    buffer[idx] = colors_map[idx];
                    next_fill += 1;
                }
                active_path = &fill_ordered;
                active_index = next_fill;
            } else {
                while next_edge < edge_ordered.len() {
                    let idx = edge_ordered[next_edge];
                    buffer[idx] = colors_map[idx];
                    next_edge += 1;
                }
                while next_fill < fill_ordered.len() {
                    let idx = fill_ordered[next_fill];
                    buffer[idx] = colors_map[idx];
                    next_fill += 1;
                }
            }
        } else {
            let target = if !in_hold {
                ((frame_idx + 1) as f32 / anim_frames as f32 * total_ink as f32) as usize
            } else {
                total_ink
            };
            while next_ink < target {
                let idx = global_ordered[next_ink];
                buffer[idx] = colors_map[idx];
                next_ink += 1;
            }
            active_path = &global_ordered;
            active_index = next_ink;
        }

        // Renderizar fondo y tinta
        for y in 0..h {
            for x in 0..w {
                let idx = y * w + x;
                let c = buffer[idx];
                render_buffer.put_pixel(x as u32, y as u32, Rgba([c[0], c[1], c[2], 255]));
            }
        }

        // Dibujar bolígrafo y rastro
        if use_pen && !in_hold && active_index > 0 && active_index <= active_path.len() {
            let trail_start = active_index.saturating_sub(TRAIL_LEN);
            for i in trail_start..active_index {
                let idx = active_path[i];
                let tx = (idx % w) as u32;
                let ty = (idx / w) as u32;
                // Rastro gris claro
                render_buffer.put_pixel(tx, ty, Rgba([204, 204, 204, 255]));
            }

            if let Some(pen) = &pen_sprite {
                let curr_idx = active_path[active_index - 1];
                let curr_x = (curr_idx % w) as i32;
                let curr_y = (curr_idx / w) as i32;
                
                let next_idx = if active_index < active_path.len() { active_path[active_index] } else { curr_idx };
                let dx = (next_idx % w) as i32 - curr_x;
                let dy = (next_idx / w) as i32 - curr_y;
                let angle = if dx == 0 && dy == 0 { 0.0 } else { (dy as f32).atan2(dx as f32) };
                let adjusted_angle = angle + std::f32::consts::FRAC_PI_4;
                
                pen.draw(&mut render_buffer, curr_x, curr_y, adjusted_angle);
            }
        }

        sink.add_frame(&render_buffer)?;
        let progress = 0.35 + 0.60 * ((frame_idx + 1) as f32 / total_frames as f32);
        on_progress(progress);
    }

    sink.finish()?;
    on_progress(1.0);
    Ok(output_path)
}

fn maybe_resize(img: DynamicImage, max_size: u32) -> DynamicImage {
    let (w, h) = (img.width(), img.height());
    if w <= max_size && h <= max_size { return img; }
    let scale = max_size as f32 / w.max(h) as f32;
    let new_w = ((w as f32 * scale) as u32).max(1);
    let new_h = ((h as f32 * scale) as u32).max(1);
    img.resize_exact(new_w, new_h, image::imageops::FilterType::Triangle)
}