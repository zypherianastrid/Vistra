# Vistra All-Audio-Format Support Implementation Plan

**Goal:** Add comprehensive audio file support (**52 audio formats**, bringing Vistra to **85 supported native formats**: 18 image + 15 video + 52 audio) across Rust indexing, MIME/range streaming, duration probing, `.lrc` lyrics parsing, Windows file associations, Gallery filtering/cards, and a calm studio Audio Stage inside the media player reusing Vistra's VLC 10-Band EQ & DSP engine.

## Steps

1. **Rust Backend (`src-tauri/`)**
   - `src-tauri/src/library/indexer.rs`: Add `SUPPORTED_AUDIO_EXTENSIONS` (52 formats), `is_supported_audio`, update `is_supported_media`, and unit-test all 52 audio formats.
   - `src-tauri/src/protocol.rs`: Map audio extensions to `audio/*` MIME types, allow `206 Partial Content` streaming for audio, bypass raster thumbnail generation for audio, and test range streaming on `.wav`/`.mp3`.
   - `src-tauri/src/library/thumbnail.rs`: Bypass video/image thumbnail decoding for audio files.
   - `src-tauri/src/metadata/mod.rs`: Add pure-Rust duration probers (`WAV` RIFF, `FLAC` STREAMINFO, `MP4/M4A/M4B/AAC` `mvhd`, `MKA/WebA` EBML, `Ogg/Opus` tail granule, `MP3` frame/Xing) and unit tests.
   - `src-tauri/src/library/subtitle.rs`: Add `.lrc` synchronized lyrics parsing & loading alongside `.srt`/`.vtt`/`.ass`/`.ssa` + unit test.
   - `src-tauri/src/library/file_assoc.rs`, `src-tauri/tauri.conf.json`, `src-tauri/nsis/hooks.nsh`: Add `AUDIO_FORMATS` (`52`), update Windows registry & NSIS hooks (`85` formats total).

2. **Frontend & Audio Player UI (`src/`)**
   - `src/lib/ipc/mediaTypes.ts`: Add `AUDIO_EXTENSIONS`, `isAudioExtension`, `isAudioItem`, `makeAudioPosterDataUri`.
   - `src/stores/libraryStore.ts` & `src/lib/ipc/libraryAdapter.ts`: Extend `MediaTypeFilter` with `"audio"`, add playable `DEMO_WAV_DATA_URI` and 3 mock audio tracks.
   - `src/components/ui/Icon.tsx`, `src/features/gallery/*`: Add `Audio` filter chip, audio extension filters, crisp audio tile placeholders & duration badges, selection unit & toolbar guards.
   - `src/components/layout/AppShell.tsx`, `src/features/viewer/*`, `src/features/settings/SettingsView.tsx`: Render dedicated studio Audio Stage with Web Audio `AnalyserNode` spectrum, synced `.lrc` lyrics, VLC 10-Band EQ/DSP/Speed/A-B Loop/Bookmarks, Info Panel metadata, codec fallback card, and `85`-format Settings association summary.

3. **Verification & Tests**
   - Update affected tests (`test_bugfixes_tahap8_file_assoc.py`, `test_tahap12_pagination_and_accent.py`, `test_tahap14_viewer_floating_filter_sidebar.py`) and create `tests/test_vistra_audio.py`.
   - Run `py_compile`, `cargo test`, `npm run typecheck`, `npm run lint`, `npm run build`, and Playwright test suites.
