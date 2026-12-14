import { invoke, convertFileSrc } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { open, save } from "@tauri-apps/plugin-dialog";
import { revealItemInDir } from "@tauri-apps/plugin-opener";
import type { AnimationConfig, ExportFormat, AnimationStyle } from "./types";
import { FORMAT_INFO } from "./types";
import "./styles.css";

const $ = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;

const selectImageBtn = $<HTMLButtonElement>("select-image");
const imagePathEl = $<HTMLParagraphElement>("image-path");
const previewImg = $<HTMLImageElement>("preview");
const videoPreview = $<HTMLVideoElement>("video-preview");
const previewEmpty = $<HTMLDivElement>("preview-empty");
const generateBtn = $<HTMLButtonElement>("generate");
const saveBtn = $<HTMLButtonElement>("save-btn");
const progressBar = $<HTMLDivElement>("progress-bar");
const progressFill = $<HTMLDivElement>("progress-fill");
const progressText = $<HTMLSpanElement>("progress-text");
const statusEl = $<HTMLDivElement>("status");
const statusText = $<HTMLSpanElement>("status-text");
const revealBtn = $<HTMLButtonElement>("reveal-btn");
const formatSelect = $<HTMLSelectElement>("format");

const fpsInput = $<HTMLInputElement>("fps");
const durationInput = $<HTMLInputElement>("duration");
const thresholdInput = $<HTMLInputElement>("threshold");
const invertInput = $<HTMLInputElement>("invert");
const maxSizeInput = $<HTMLInputElement>("max-size");
const holdInput = $<HTMLInputElement>("hold");
const seedInput = $<HTMLInputElement>("seed");
const styleSelect = $<HTMLSelectElement>("style");
const useColorInput = $<HTMLInputElement>("use-color");

let currentInputPath: string | null = null;
let lastTempPath: string | null = null;
let lastFormat: ExportFormat = "gif";
let unlistenProgress: UnlistenFn | null = null;

// ---------- Selección de imagen ----------
selectImageBtn.addEventListener("click", async () => {
  const selected = await open({
    multiple: false,
    filters: [{ name: "Imágenes", extensions: ["png", "jpg", "jpeg", "bmp", "webp"] }],
  });
  if (!selected || Array.isArray(selected)) return;

  currentInputPath = selected;
  imagePathEl.textContent = selected.split(/[\\/]/).pop() ?? selected;
  imagePathEl.title = selected;

  // Reset de preview
  resetPreview();
  previewImg.src = convertFileSrc(selected);
  previewImg.hidden = false;
  previewEmpty.hidden = true;

  generateBtn.disabled = false;
  saveBtn.hidden = true;
  hideStatus();
});

// ---------- Generación ----------
generateBtn.addEventListener("click", async () => {
  if (!currentInputPath) return;

  const format = formatSelect.value as ExportFormat;
  const config: AnimationConfig = {
    input_path: currentInputPath,
    format,
    style: styleSelect.value as AnimationStyle,
    use_color: useColorInput.checked, // <-- Añadido
    fps: clampInt(fpsInput.value, 5, 60, 20),
    duration_seconds: clampFloat(durationInput.value, 0.5, 30, 4),
    threshold: clampInt(thresholdInput.value, 0, 255, 128),
    invert: invertInput.checked,
    max_size: clampInt(maxSizeInput.value, 128, 4096, 1280),
    hold_final_seconds: clampFloat(holdInput.value, 0, 10, 1.5),
    seed: clampInt(seedInput.value, 0, Number.MAX_SAFE_INTEGER, 42),
  };

  await runGeneration(config, format);
});

async function runGeneration(config: AnimationConfig, format: ExportFormat) {
  generateBtn.disabled = true;
  generateBtn.textContent = "Generando…";
  saveBtn.hidden = true;
  progressBar.hidden = false;
  progressFill.style.width = "0%";
  progressText.textContent = "0%";
  hideStatus();

  if (unlistenProgress) unlistenProgress();
  unlistenProgress = await listen<number>("animation-progress", (e) => {
    const pct = Math.round(e.payload * 100);
    progressFill.style.width = `${pct}%`;
    progressText.textContent = `${pct}%`;
  });

  try {
    const tempPath = await invoke<string>("generate_animation", { config });
    lastTempPath = tempPath;
    lastFormat = format;

    // Mostrar preview del resultado (imagen o video según formato)
    showResultPreview(tempPath, format);

    showStatus("success", "Animación generada. Puedes guardarla o regenerar.");
    saveBtn.hidden = false;
    progressFill.style.width = "100%";
    progressText.textContent = "100%";
  } catch (err) {
    showStatus("error", `Error: ${String(err)}`);
    progressBar.hidden = true;
  } finally {
    generateBtn.disabled = false;
    generateBtn.textContent = "Generar animación";
    if (unlistenProgress) { unlistenProgress(); unlistenProgress = null; }
  }
}

function showResultPreview(path: string, format: ExportFormat) {
  resetPreview();
  const src = convertFileSrc(path) + `?t=${Date.now()}`;
  if (format === "gif") {
    previewImg.src = src;
    previewImg.hidden = false;
  } else {
    videoPreview.src = src;
    videoPreview.hidden = false;
  }
}

function resetPreview() {
  previewImg.hidden = true;
  previewImg.src = "";
  videoPreview.hidden = true;
  videoPreview.src = "";
  videoPreview.pause();
}

// ---------- Guardar como ----------
saveBtn.addEventListener("click", async () => {
  if (!lastTempPath) return;
  const info = FORMAT_INFO[lastFormat];

  const destination = await save({
    title: "Guardar animación como…",
    defaultPath: `animacion.${info.ext}`,
    filters: [{ name: info.label, extensions: [info.ext] }],
  });
  if (!destination) return;

  try {
    await invoke("save_animation", { source: lastTempPath, destination });
    lastTempPath = null;
    saveBtn.hidden = true;
    showStatus("success", `Guardado en: ${destination}`, true);
    lastOutputPath = destination;
  } catch (err) {
    showStatus("error", `No se pudo guardar: ${String(err)}`);
  }
});

// ---------- Reveal (sin cambios) ----------
let lastOutputPath: string | null = null;
revealBtn.addEventListener("click", async () => {
  if (!lastOutputPath) return;
  try { await revealItemInDir(lastOutputPath); }
  catch (e) { showStatus("error", `No se pudo abrir carpeta: ${String(e)}`); }
});

// ---------- Helpers (igual que antes) ----------
function showStatus(kind: "success" | "error", message: string, reveal = false) {
  statusEl.hidden = false;
  statusEl.className = `status ${kind}`;
  statusText.textContent = message;
  revealBtn.hidden = !reveal;
}
function hideStatus() {
  statusEl.hidden = true;
  revealBtn.hidden = true;
}
function clampInt(v: string, min: number, max: number, fb: number) {
  const n = parseInt(v, 10);
  if (Number.isNaN(n)) return fb;
  return Math.min(max, Math.max(min, n));
}
function clampFloat(v: string, min: number, max: number, fb: number) {
  const n = parseFloat(v);
  if (Number.isNaN(n)) return fb;
  return Math.min(max, Math.max(min, n));
}