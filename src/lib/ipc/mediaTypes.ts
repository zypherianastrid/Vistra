import type { PhotoItem } from "./library";

export const IMAGE_EXTENSIONS = [
  "jpg",
  "jpeg",
  "jpe",
  "jfif",
  "png",
  "apng",
  "webp",
  "avif",
  "aviv",
  "gif",
  "svg",
  "bmp",
  "dib",
  "tif",
  "tiff",
  "ico",
  "tga",
  "qoi",
] as const;

export const VIDEO_EXTENSIONS = [
  "mp4",
  "m4v",
  "webm",
  "mkv",
  "mov",
  "avi",
  "wmv",
  "flv",
  "ogv",
  "3gp",
  "ts",
  "mts",
  "m2ts",
  "mpg",
  "mpeg",
] as const;

export const AUDIO_EXTENSIONS = [
  "mp3",
  "wav",
  "flac",
  "aac",
  "m4a",
  "m4b",
  "m4p",
  "m4r",
  "ogg",
  "oga",
  "opus",
  "wma",
  "weba",
  "mka",
  "aiff",
  "aif",
  "aifc",
  "alac",
  "ape",
  "wv",
  "wvc",
  "mpc",
  "dsf",
  "dff",
  "ac3",
  "eac3",
  "dts",
  "dtshd",
  "tta",
  "tak",
  "spx",
  "ra",
  "ram",
  "amr",
  "awb",
  "caf",
  "au",
  "snd",
  "voc",
  "gsm",
  "3ga",
  "mp1",
  "mp2",
  "mpa",
  "mid",
  "midi",
  "rmi",
  "mod",
  "xm",
  "it",
  "s3m",
  "kar",
] as const;

const VIDEO_EXT_SET = new Set<string>(VIDEO_EXTENSIONS);
const AUDIO_EXT_SET = new Set<string>(AUDIO_EXTENSIONS);

function normalizeExt(ext: string): string {
  return ext.trim().toLowerCase().replace(/^\./, "");
}

export function isVideoExtension(ext: string): boolean {
  return VIDEO_EXT_SET.has(normalizeExt(ext));
}

export function isAudioExtension(ext: string): boolean {
  return AUDIO_EXT_SET.has(normalizeExt(ext));
}

export function isVideoItem(item: Pick<PhotoItem, "extension">): boolean {
  return isVideoExtension(item.extension);
}

export function isAudioItem(item: Pick<PhotoItem, "extension">): boolean {
  return isAudioExtension(item.extension);
}

export function isPlayableMediaItem(item: Pick<PhotoItem, "extension">): boolean {
  return isVideoExtension(item.extension) || isAudioExtension(item.extension);
}

export function makeVideoPosterDataUri(ext: string): string {
  const label = (ext || "VIDEO").toUpperCase();
  const svg = `<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 320 240'><defs><linearGradient id='v' x1='0' y1='0' x2='1' y2='1'><stop offset='0' stop-color='#1A2438'/><stop offset='1' stop-color='#2B4162'/></linearGradient></defs><rect width='320' height='240' fill='url(#v)'/><circle cx='160' cy='110' r='34' fill='rgba(255,255,255,0.16)' stroke='rgba(255,255,255,0.65)' stroke-width='3'/><polygon points='150,94 182,110 150,126' fill='#FFFFFF'/><text x='160' y='182' text-anchor='middle' font-family='Segoe UI,Arial,sans-serif' font-size='18' font-weight='600' fill='rgba(255,255,255,0.85)'>${label}</text></svg>`;
  return `data:image/svg+xml;utf8,${encodeURIComponent(svg)}`;
}

export function makeAudioPosterDataUri(ext: string): string {
  const label = (ext || "AUDIO").toUpperCase();
  const svg = `<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 320 240'><defs><linearGradient id='a' x1='0' y1='0' x2='1' y2='1'><stop offset='0' stop-color='#11141C'/><stop offset='1' stop-color='#1B2333'/></linearGradient></defs><rect width='320' height='240' fill='url(#a)'/><circle cx='160' cy='104' r='34' fill='rgba(76,141,255,0.14)' stroke='rgba(147,197,253,0.55)' stroke-width='2.5'/><rect x='145' y='98' width='6' height='14' rx='3' fill='#93C5FD'/><rect x='157' y='88' width='6' height='32' rx='3' fill='#FFFFFF'/><rect x='169' y='94' width='6' height='20' rx='3' fill='#93C5FD'/><text x='160' y='178' text-anchor='middle' font-family='Segoe UI,Arial,sans-serif' font-size='17' font-weight='600' fill='rgba(238,240,245,0.88)'>${label}</text></svg>`;
  return `data:image/svg+xml;utf8,${encodeURIComponent(svg)}`;
}
