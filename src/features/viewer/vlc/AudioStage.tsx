import { memo, useEffect, useRef } from "react";
import { Icon } from "../../../components/ui";
import { formatBytes } from "../formatters";
import { formatTimecode } from "../videoHelpers";
import type { VlcAudioEngine } from "./audioEngine";
import styles from "../VideoPlayer.module.css";

interface AudioStageProps {
  fileName: string;
  extension: string;
  sizeBytes: number;
  durationSec: number;
  playing: boolean;
  muted: boolean;
  playbackRate: number;
  audioEngine: VlcAudioEngine;
  onTogglePlay: () => void;
}

const BAR_COUNT = 28;

/**
 * Dedicated acoustic studio surface rendered when Vistra plays audio files,
 * visualizing real Web Audio FFT spectrum energy while playing.
 */
export const AudioStage = memo(function AudioStage({
  fileName,
  extension,
  sizeBytes,
  durationSec,
  playing,
  muted,
  playbackRate,
  audioEngine,
  onTogglePlay,
}: AudioStageProps) {
  const canvasRef = useRef<HTMLCanvasElement | null>(null);

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const ctx = canvas.getContext("2d");
    if (!ctx) return;

    const bins = new Uint8Array(64);
    let rafId = 0;

    const drawFrame = (ts: number) => {
      const w = canvas.width;
      const h = canvas.height;
      ctx.clearRect(0, 0, w, h);

      const hasLiveFft = playing && !muted && audioEngine.readFrequencyBars(bins);
      const barW = 6;
      const gap = (w - BAR_COUNT * barW) / (BAR_COUNT - 1);

      for (let i = 0; i < BAR_COUNT; i++) {
        let level = 0.14;
        if (playing && !muted) {
          if (hasLiveFft) {
            const binIdx = Math.min(bins.length - 1, Math.floor((i / BAR_COUNT) * 32));
            const mag = (bins[binIdx] ?? 0) / 255;
            level = Math.max(0.16, mag);
          } else {
            const wave = Math.sin(ts * 0.0055 + i * 0.48) * 0.5 + 0.5;
            level = 0.22 + wave * 0.55;
          }
        } else {
          // Calm architectural baseline when paused or muted
          const centerDist = Math.abs(i - (BAR_COUNT - 1) / 2) / (BAR_COUNT / 2);
          level = 0.16 + (1 - centerDist) * 0.2;
        }

        const barH = Math.max(6, Math.round(level * (h - 4)));
        const x = Math.round(i * (barW + gap));
        const y = Math.round((h - barH) / 2);
        ctx.fillStyle = playing && !muted ? "rgba(96, 165, 250, 0.88)" : "rgba(163, 169, 184, 0.36)";
        ctx.beginPath();
        ctx.roundRect(x, y, barW, barH, 3);
        ctx.fill();
      }

      if (playing && !muted) {
        rafId = window.requestAnimationFrame(drawFrame);
      }
    };

    drawFrame(performance.now());
    return () => {
      if (rafId !== 0) window.cancelAnimationFrame(rafId);
    };
  }, [audioEngine, playing, muted]);

  const metaParts = [extension.toUpperCase(), formatBytes(sizeBytes)];
  if (durationSec > 0) metaParts.push(formatTimecode(durationSec));
  if (Math.abs(playbackRate - 1) > 0.01) metaParts.push(`${playbackRate}×`);

  return (
    <div
      className={styles.audioStage}
      data-testid="audio-stage"
      onClick={onTogglePlay}
    >
      <div className={styles.audioDeckCard}>
        <div className={styles.audioHeadphonesRing}>
          <Icon name="headphones" size={32} />
        </div>
        <div className={styles.audioTrackTitle} title={fileName}>
          {fileName}
        </div>
        <div className={styles.audioTrackMeta}>{metaParts.join(" · ")}</div>
        <canvas
          ref={canvasRef}
          width={296}
          height={64}
          className={styles.audioSpectrum}
          data-testid="audio-visualizer"
          aria-hidden="true"
        />
      </div>
    </div>
  );
});
