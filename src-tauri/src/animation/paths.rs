use rayon::prelude::*;
use std::collections::VecDeque;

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

/// Relleno orgánico usando BFS (Flood Fill). 
/// El bolígrafo entra a una zona y hace un espiral expansivo hacia afuera.
pub fn bfs_fill_order(is_ink: &[bool], is_edge: &[bool], width: usize, height: usize) -> Vec<usize> {
    let mut ordered = Vec::new();
    let mut visited = vec![false; width * height];
    
    for start in 0..width * height {
        if is_ink[start] && !is_edge[start] && !visited[start] {
            let mut queue = VecDeque::new();
            queue.push_back(start);
            visited[start] = true;
            
            while let Some(idx) = queue.pop_front() {
                ordered.push(idx);
                let x = idx % width;
                let y = idx / width;
                
                // 8 vecinos para un espiral más suave
                for (dx, dy) in [(0, 1), (0, -1), (1, 0), (-1, 0), (1, 1), (-1, -1), (1, -1), (-1, 1)] {
                    let nx = x as i32 + dx;
                    let ny = y as i32 + dy;
                    if nx >= 0 && nx < width as i32 && ny >= 0 && ny < height as i32 {
                        let nidx = ny as usize * width + nx as usize;
                        if is_ink[nidx] && !is_edge[nidx] && !visited[nidx] {
                            visited[nidx] = true;
                            queue.push_back(nidx);
                        }
                    }
                }
            }
        }
    }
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
                    if dx == 0 && dy == 0 { continue; }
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
        if is_edge { edges.push(i); } else { interior.push(i); }
    }
    (edges, interior)
}