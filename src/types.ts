export type ExportFormat = "gif" | "mp4" | "webm";
export type AnimationStyle = "reveal" | "whiteboard" | "sweep" | "radial" | "sketch_and_fill";

export interface AnimationConfig {
  input_path: string;
  format: ExportFormat;
  style: AnimationStyle;
  use_color: boolean; // <-- Añadido
  fps: number;
  duration_seconds: number;
  threshold: number;
  invert: boolean;
  max_size: number;
  hold_final_seconds: number;
  seed: number;
}

export const FORMAT_INFO: Record<ExportFormat, { label: string; ext: string }> = {
  gif:  { label: "GIF animado",       ext: "gif"  },
  mp4:  { label: "Video MP4 (H.264)", ext: "mp4"  },
  webm: { label: "Video WebM (VP9)",  ext: "webm" },
};

export const STYLE_INFO: Record<AnimationStyle, string> = {
  reveal:          "Revelado progresivo",
  whiteboard:      "Pizarra dibujando (con lápiz)",
  sweep:           "Barrido descendente",
  radial:          "Radial desde el centro",
  sketch_and_fill: "Boceto + relleno (contornos primero)",
};