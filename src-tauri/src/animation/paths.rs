use rayon::prelude::*;

use crate::animation::noise::fbm;

/// Revelado orgánico: FBM + barrido diagonal (estilo original).
pub fn reveal_order(ink_indices: &[usize], width: usize, height: usize, seed: u32) -> Vec<usize> {
    let w = width as f32;
    let h = height as f32;
    let scale = 6.0_f32;

    let orders: Vec<f32> = ink_indices
        .par_iter()
        .map(|&i| {
            let x = (i % width) as f32;
            let y = (i / width) as f32;
            let base = fbm(x / w * scale, y / h * scale, seed, 4);
            let sweep = (x / w + y / h) * 0.5;
            let mut hsh = (i as u32).wrapping_mul(2_654_435_761).wrapping_add(seed);
            hsh ^= hsh >> 15;
            let jitter = (hsh as f32) / (u32::MAX as f32) * 0.08;
            base * 0.65 + sweep * 0.35 + jitter
        })
        .collect();

    let mut idx: Vec<usize> = (0..ink_indices.len()).collect();
    idx.par_sort_by(|&a, &b| {
        orders[a]
            .partial_cmp(&orders[b])
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    idx.into_iter().map(|j| ink_indices[j]).collect()
}

/// Barrido descendente: fila por fila, izquierda a derecha.
pub fn sweep_order(ink_indices: &[usize], width: usize, _height: usize, _seed: u32) -> Vec<usize> {
    let mut ordered = ink_indices.to_vec();
    ordered.par_sort_by_key(|&i| {
        let y = i / width;
        let x = i % width;
        (y, x)
    });
    ordered
}

/// Radial: del centro hacia afuera.
pub fn radial_order(ink_indices: &[usize], width: usize, height: usize, _seed: u32) -> Vec<usize> {
    let cx = width as f32 / 2.0;
    let cy = height as f32 / 2.0;
    let mut ordered = ink_indices.to_vec();
    ordered.par_sort_by(|&a, &b| {
        let ax = (a % width) as f32 - cx;
        let ay = (a / width) as f32 - cy;
        let bx = (b % width) as f32 - cx;
        let by = (b / width) as f32 - cy;
        let da = ax * ax + ay * ay;
        let db = bx * bx + by * by;
        da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
    });
    ordered
}

/// Ordena los bordes usando el "Vecino Más Cercano" para simular trazos continuos a mano.
pub fn nearest_neighbor_order(ink_indices: &[usize], width: usize, _height: usize) -> Vec<usize> {
    if ink_indices.is_empty() {
        return Vec::new();
    }
    let mut remaining: Vec<usize> = ink_indices.to_vec();
    let mut ordered = Vec::with_capacity(remaining.len());

    // Empezar por el píxel más arriba a la izquierda
    remaining.sort_by_key(|&i| (i / width, i % width));
    let mut current = remaining.remove(0);
    ordered.push(current);

    while !remaining.is_empty() {
        let cx = current % width;
        let cy = current / width;

        // Encontrar el píxel no visitado más cercano
        let mut best_dist = i64::MAX;
        let mut best_idx = 0;

        for (i, &candidate) in remaining.iter().enumerate() {
            let px = candidate % width;
            let py = candidate / width;
            let dist = ((px as i64 - cx as i64).pow(2) + (py as i64 - cy as i64).pow(2)) as i64;
            if dist < best_dist {
                best_dist = dist;
                best_idx = i;
            }
        }

        current = remaining.remove(best_idx);
        ordered.push(current);
    }
    ordered
}

/// Ordena el interior en zigzag (barrido horizontal de arriba a abajo) para el relleno.
pub fn zigzag_fill_order(interior_indices: &[usize], width: usize, _height: usize) -> Vec<usize> {
    let mut ordered = interior_indices.to_vec();
    ordered.par_sort_unstable_by(|&a, &b| {
        let ay = a / width;
        let by = b / width;
        if ay != by {
            ay.cmp(&by)
        } else {
            let ax = a % width;
            let bx = b % width;
            if ay % 2 == 0 {
                ax.cmp(&bx) // Filas pares: izquierda a derecha
            } else {
                bx.cmp(&ax) // Filas impares: derecha a izquierda
            }
        }
    });
    ordered
}

/// Separa los píxeles de tinta en (bordes, interior).
pub fn split_edges_and_interior(
    is_ink: &[bool],
    width: usize,
    height: usize,
) -> (Vec<usize>, Vec<usize>) {
    let results: Vec<(usize, bool)> = (0..width * height)
        .into_par_iter()
        .filter_map(|i| {
            if !is_ink[i] {
                return None;
            }
            let x = i % width;
            let y = i / width;
            let mut is_edge = false;
            'outer: for dy in -1i32..=1 {
                for dx in -1i32..=1 {
                    if dx == 0 && dy == 0 {
                        continue;
                    }
                    let nx = x as i32 + dx;
                    let ny = y as i32 + dy;
                    if nx < 0 || nx >= width as i32 || ny < 0 || ny >= height as i32 {
                        is_edge = true;
                        break 'outer;
                    }
                    if !is_ink[ny as usize * width + nx as usize] {
                        is_edge = true;
                        break 'outer;
                    }
                }
            }
            Some((i, is_edge))
        })
        .collect();

    let mut edges = Vec::new();
    let mut interior = Vec::new();
    for (i, is_edge) in results {
        if is_edge {
            edges.push(i);
        } else {
            interior.push(i);
        }
    }
    (edges, interior)
}