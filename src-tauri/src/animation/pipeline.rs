use std::path::PathBuf;

use image::{DynamicImage, ImageReader, Rgba, RgbaImage};
use rayon::prelude::*;

use super::config::AnimationConfig;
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
    let gray = DynamicImage::ImageRgb8(rgb_img.clone()).to_luma8();
    
    let (width, height) = gray.dimensions();
    let w_usize = width as usize;
    let h_usize = height as usize;
    let total_pixels = w_usize * h_usize;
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

    // ---------- 3. Separar bordes e interior ----------
    let (edges, interior) = paths::split_edges_and_interior(&is_ink, w_usize, h_usize);
    let total_ink = edges.len() + interior.len();

    if total_ink == 0 {
        return Err(format!("La imagen no contiene píxeles de tinta (umbral {threshold})."));
    }
    on_progress(0.25);

    // ---------- 4. Generar rutas ----------
    let edge_ordered = paths::nearest_neighbor_order(&edges, w_usize, h_usize);
    
    // Creamos un array booleano rápido para saber qué píxeles son borde
    let mut is_edge_arr = vec![false; total_pixels];
    for &idx in &edges {
        is_edge_arr[idx] = true;
    }
    
    // Pasamos los tipos correctos (usize) a bfs_fill_order
    let fill_ordered = paths::bfs_fill_order(&is_ink, &is_edge_arr, w_usize, h_usize);
    
    let total_edges = edge_ordered.len();
    let total_fill = fill_ordered.len();
    on_progress(0.35);

    // ---------- 5. Distribución de frames (Velocidad constante) ----------
    let anim_frames = (config.fps as f32 * config.duration_seconds).round().max(1.0) as u32;
    let hold_frames = (config.fps as f32 * config.hold_final_seconds).round().max(0.0) as u32;
    let total_frames = anim_frames + hold_frames;

    // El bolígrafo se mueve a la misma velocidad (píxeles por frame) en ambas fases
    let total_strokes = total_edges + total_fill;
    let edge_frames = if total_strokes > 0 {
        ((total_edges as f32 / total_strokes as f32) * anim_frames as f32).round() as u32
    } else {
        0
    }.min(anim_frames);
    let fill_frames = anim_frames - edge_frames;

    // ---------- 6. Mapa de colores ----------
    let mut colors_map = vec![[255u8, 255, 255]; total_pixels];
    for &idx in edges.iter().chain(interior.iter()) {
        let x = (idx % w_usize) as u32;
        let y = (idx / w_usize) as u32;
        let p = rgb_img.get_pixel(x, y);
        colors_map[idx] = if config.use_color { [p[0], p[1], p[2]] } else { [0, 0, 0] };
    }

    // ---------- 7. Configurar Sink ----------
    let ext = config.format.extension();
    let output_path = temp_output_path(ext);
    let mut sink = Sink::create(config.format, &output_path, width as u16, height as u16, config.fps, config.use_color)?;

    let mut buffer = vec![[255u8, 255, 255]; total_pixels];
    let mut render_buffer = RgbaImage::new(width, height);

    let pen_sprite = {
        let pen_path = std::path::Path::new("pen.svg");
        if pen_path.exists() {
            Some(PenSprite::load(pen_path, 64)?)
        } else {
            eprintln!("[img2anim] ADVERTENCIA: no se encontró pen.svg.");
            None
        }
    };

    let mut next_edge = 0usize;
    let mut next_fill = 0usize;

    // ---------- 8. Bucle principal ----------
    for frame_idx in 0..total_frames {
        let in_hold = frame_idx >= anim_frames;
        let mut active_path: &[usize] = &[];
        let mut active_index = 0;

        if frame_idx < edge_frames {
            // Fase A: Boceto
            let target = ((frame_idx + 1) as f32 / edge_frames as f32 * total_edges as f32) as usize;
            while next_edge < target && next_edge < total_edges {
                let idx = edge_ordered[next_edge];
                buffer[idx] = colors_map[idx];
                next_edge += 1;
            }
            active_path = &edge_ordered;
            active_index = next_edge;
        } else if frame_idx < anim_frames {
            // Fase B: Relleno
            // Asegurar que terminamos los bordes si hubo redondeo
            while next_edge < total_edges {
                let idx = edge_ordered[next_edge];
                buffer[idx] = colors_map[idx];
                next_edge += 1;
            }
            
            let fill_progress = (frame_idx - edge_frames + 1) as f32 / fill_frames.max(1) as f32;
            let target = (fill_progress * total_fill as f32) as usize;
            while next_fill < target && next_fill < total_fill {
                let idx = fill_ordered[next_fill];
                buffer[idx] = colors_map[idx];
                next_fill += 1;
            }
            active_path = &fill_ordered;
            active_index = next_fill;
        } else {
            // Hold final
            while next_edge < total_edges {
                let idx = edge_ordered[next_edge];
                buffer[idx] = colors_map[idx];
                next_edge += 1;
            }
            while next_fill < total_fill {
                let idx = fill_ordered[next_fill];
                buffer[idx] = colors_map[idx];
                next_fill += 1;
            }
        }

        // Renderizar fondo y tinta
        for y in 0..h_usize {
            for x in 0..w_usize {
                let idx = y * w_usize + x;
                let c = buffer[idx];
                render_buffer.put_pixel(x as u32, y as u32, Rgba([c[0], c[1], c[2], 255]));
            }
        }

        // Dibujar bolígrafo y rastro
        if !in_hold && active_index > 0 && active_index <= active_path.len() {
            let trail_start = active_index.saturating_sub(TRAIL_LEN);
            for i in trail_start..active_index {
                let idx = active_path[i];
                let tx = (idx % w_usize) as u32;
                let ty = (idx / w_usize) as u32;
                render_buffer.put_pixel(tx, ty, Rgba([204, 204, 204, 255]));
            }

            if let Some(pen) = &pen_sprite {
                let curr_idx = active_path[active_index - 1];
                let curr_x = (curr_idx % w_usize) as i32;
                let curr_y = (curr_idx / w_usize) as i32;
                
                let next_idx = if active_index < active_path.len() { active_path[active_index] } else { curr_idx };
                let dx = (next_idx % w_usize) as i32 - curr_x;
                let dy = (next_idx / w_usize) as i32 - curr_y;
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