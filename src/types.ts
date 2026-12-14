export type ExportFormat = "gif" | "mp4" | "webm";

export interface AnimationConfig {
  input_path: string;
  format: ExportFormat;
  use_color: boolean;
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