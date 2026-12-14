// src-tauri/src/animation/noise.rs

/// Hash pseudo-aleatorio determinista para coordenadas enteras.
#[inline]
fn hash2d(x: i32, y: i32, seed: u32) -> f32 {
    let mut h = (x as u32)
        .wrapping_mul(374_761_393)
        .wrapping_add((y as u32).wrapping_mul(668_265_263))
        .wrapping_add(seed);
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    h ^= h >> 16;
    (h as f32) / (u32::MAX as f32)
}

/// Interpolación suave (smoothstep) para evitar artefactos lineales.
#[inline]
fn smoothstep(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

/// Value noise 2D con interpolación bilineal suave.
fn value_noise(x: f32, y: f32, seed: u32) -> f32 {
    let xi = x.floor() as i32;
    let yi = y.floor() as i32;
    let xf = x - xi as f32;
    let yf = y - yi as f32;
    let u = smoothstep(xf);
    let v = smoothstep(yf);

    let a = hash2d(xi,     yi,     seed);
    let b = hash2d(xi + 1, yi,     seed);
    let c = hash2d(xi,     yi + 1, seed);
    let d = hash2d(xi + 1, yi + 1, seed);

    let ab = a + (b - a) * u;
    let cd = c + (d - c) * u;
    ab + (cd - ab) * v
}

/// FBM: suma de varias octavas de value noise.
/// Genera patrones orgánicos con detalle a múltiples escalas.
pub fn fbm(x: f32, y: f32, seed: u32, octaves: u32) -> f32 {
    let mut sum = 0.0;
    let mut amplitude = 1.0;
    let mut frequency = 1.0;
    let mut norm = 0.0;

    for o in 0..octaves {
        sum += value_noise(x * frequency, y * frequency, seed.wrapping_add(o)) * amplitude;
        norm += amplitude;
        amplitude *= 0.5;
        frequency *= 2.0;
    }

    sum / norm
}