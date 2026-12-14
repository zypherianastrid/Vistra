use std::fs::File;
use std::io::{BufReader, Read, Seek, SeekFrom};
use std::path::Path;
use std::time::UNIX_EPOCH;

use chrono::NaiveDateTime;
use exif::{In, Tag, Value};

use crate::error::AppResult;

#[derive(Debug, Clone)]
pub struct ExtractedMetadata {
    pub size_bytes: u64,
    pub width: u32,
    pub height: u32,
    pub orientation: u8,
    pub taken_at: i64,
    pub modified_at: i64,
    pub duration_ms: Option<i64>,
    pub camera_make: Option<String>,
    pub camera_model: Option<String>,
    pub lens_model: Option<String>,
    pub iso: Option<u32>,
    pub aperture: Option<String>,
    pub shutter_speed: Option<String>,
    pub focal_length: Option<String>,
    pub gps_lat: Option<f64>,
    pub gps_lng: Option<f64>,
}

fn system_time_to_ms(time: std::time::SystemTime) -> i64 {
    time.duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

fn clean_exif_ascii(value: &Value) -> Option<String> {
    if let Value::Ascii(ref vec) = value {
        let joined: String = vec
            .iter()
            .filter_map(|bytes| std::str::from_utf8(bytes).ok())
            .collect::<Vec<_>>()
            .join(" ");
        let trimmed = joined.trim().trim_matches('\0').to_string();
        if !trimmed.is_empty() {
            return Some(trimmed);
        }
    }
    None
}

fn parse_exif_datetime_ms(text: &str) -> Option<i64> {
    let clean = text.trim().trim_matches('\0');
    NaiveDateTime::parse_from_str(clean, "%Y:%m:%d %H:%M:%S")
        .ok()
        .map(|dt| dt.and_utc().timestamp_millis())
}

fn parse_gps_coord(value: &Value, ref_dir: Option<&str>) -> Option<f64> {
    if let Value::Rational(ref parts) = value {
        if parts.len() >= 3 {
            let deg = parts[0].to_f64();
            let min = parts[1].to_f64();
            let sec = parts[2].to_f64();
            let mut decimal = deg + min / 60.0 + sec / 3600.0;
            if matches!(ref_dir, Some("S" | "W")) {
                decimal = -decimal;
            }
            if decimal.is_finite() {
                return Some(decimal);
            }
        }
    }
    None
}

fn format_rational_f64(value: &Value) -> Option<f64> {
    match value {
        Value::Rational(parts) if !parts.is_empty() => {
            let v = parts[0].to_f64();
            if v.is_finite() {
                Some(v)
            } else {
                None
            }
        }
        _ => None,
    }
}

fn parse_svg_num(raw: &str) -> Option<u32> {
    let clean: String = raw
        .trim()
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    clean
        .parse::<f64>()
        .ok()
        .filter(|v| *v > 0.0 && *v <= 32768.0)
        .map(|v| v.round() as u32)
}

fn extract_svg_attr(tag: &str, attr: &str) -> Option<String> {
    let needle_dq = format!("{attr}=\"");
    let needle_sq = format!("{attr}='");
    if let Some(pos) = tag.find(&needle_dq) {
        let rest = &tag[pos + needle_dq.len()..];
        if let Some(end) = rest.find('"') {
            return Some(rest[..end].to_string());
        }
    }
    if let Some(pos) = tag.find(&needle_sq) {
        let rest = &tag[pos + needle_sq.len()..];
        if let Some(end) = rest.find('\'') {
            return Some(rest[..end].to_string());
        }
    }
    None
}

fn parse_svg_dimensions(path: &Path) -> (u32, u32) {
    let Ok(mut file) = File::open(path) else {
        return (512, 512);
    };
    let mut buf = vec![0u8; 16384];
    let n = file.read(&mut buf).unwrap_or(0);
    let head = String::from_utf8_lossy(&buf[..n]);
    let Some(svg_start) = head.find("<svg") else {
        return (512, 512);
    };
    let after_start = &head[svg_start..];
    let svg_tag = match after_start.find('>') {
        Some(end) => &after_start[..end],
        None => after_start,
    };

    if let (Some(w_raw), Some(h_raw)) = (
        extract_svg_attr(svg_tag, "width"),
        extract_svg_attr(svg_tag, "height"),
    ) {
        if let (Some(w), Some(h)) = (parse_svg_num(&w_raw), parse_svg_num(&h_raw)) {
            return (w, h);
        }
    }

    if let Some(vb) = extract_svg_attr(svg_tag, "viewBox") {
        let nums: Vec<f64> = vb
            .split(|c: char| c.is_whitespace() || c == ',')
            .filter(|s| !s.is_empty())
            .filter_map(|s| s.parse::<f64>().ok())
            .collect();
        if nums.len() >= 4 && nums[2] > 0.0 && nums[3] > 0.0 {
            return (
                nums[2].round().clamp(1.0, 32768.0) as u32,
                nums[3].round().clamp(1.0, 32768.0) as u32,
            );
        }
    }

    (512, 512)
}

fn parse_avif_ispe_dimensions(path: &Path) -> Option<(u32, u32)> {
    let mut file = File::open(path).ok()?;
    let mut buf = vec![0u8; 65536];
    let n = file.read(&mut buf).ok()?;
    let data = &buf[..n];
    if data.len() < 16 {
        return None;
    }
    for pos in 0..=data.len() - 16 {
        if &data[pos..pos + 4] == b"ispe" {
            // ispe fullbox layout: 4 bytes tag ('ispe') + 4 bytes version/flags + u32 width + u32 height
            let w =
                u32::from_be_bytes([data[pos + 8], data[pos + 9], data[pos + 10], data[pos + 11]]);
            let h = u32::from_be_bytes([
                data[pos + 12],
                data[pos + 13],
                data[pos + 14],
                data[pos + 15],
            ]);
            if (1..=32768).contains(&w) && (1..=32768).contains(&h) {
                return Some((w, h));
            }
        }
    }
    None
}

fn probe_mp4_mvhd_duration_ms(path: &Path) -> Option<i64> {
    let mut file = File::open(path).ok()?;
    let file_len = file.metadata().ok()?.len();
    let mut offset = 0u64;
    let mut header = [0u8; 8];
    let mut boxes_seen = 0usize;

    while offset + 8 <= file_len && boxes_seen < 64 {
        boxes_seen += 1;
        file.seek(SeekFrom::Start(offset)).ok()?;
        file.read_exact(&mut header).ok()?;
        let size32 = u32::from_be_bytes([header[0], header[1], header[2], header[3]]) as u64;
        let box_type = &header[4..8];
        let (box_size, header_len) = if size32 == 1 {
            let mut ext = [0u8; 8];
            file.read_exact(&mut ext).ok()?;
            (u64::from_be_bytes(ext), 16u64)
        } else if size32 == 0 {
            (file_len.saturating_sub(offset), 8u64)
        } else {
            (size32, 8u64)
        };
        if box_size < header_len {
            break;
        }
        if box_type == b"moov" {
            let mut inner_off = offset + header_len;
            let moov_end = (offset + box_size).min(file_len);
            let mut inner_seen = 0usize;
            while inner_off + 8 <= moov_end && inner_seen < 64 {
                inner_seen += 1;
                file.seek(SeekFrom::Start(inner_off)).ok()?;
                file.read_exact(&mut header).ok()?;
                let isize32 =
                    u32::from_be_bytes([header[0], header[1], header[2], header[3]]) as u64;
                let (ibox_size, iheader_len) = if isize32 == 1 {
                    let mut ext = [0u8; 8];
                    file.read_exact(&mut ext).ok()?;
                    (u64::from_be_bytes(ext), 16u64)
                } else if isize32 == 0 {
                    (moov_end.saturating_sub(inner_off), 8u64)
                } else {
                    (isize32, 8u64)
                };
                if ibox_size < iheader_len {
                    break;
                }
                if &header[4..8] == b"mvhd" && ibox_size >= iheader_len + 20 {
                    let mut buf = [0u8; 32];
                    let to_read = (ibox_size - iheader_len).min(32) as usize;
                    file.read_exact(&mut buf[..to_read]).ok()?;
                    let version = buf[0];
                    if version == 0 && to_read >= 20 {
                        let timescale =
                            u32::from_be_bytes([buf[12], buf[13], buf[14], buf[15]]) as u64;
                        let dur = u32::from_be_bytes([buf[16], buf[17], buf[18], buf[19]]) as u64;
                        if timescale > 0 && dur > 0 {
                            return Some(((dur as u128 * 1000) / timescale as u128) as i64);
                        }
                    } else if version == 1 && to_read >= 32 {
                        let timescale =
                            u32::from_be_bytes([buf[20], buf[21], buf[22], buf[23]]) as u64;
                        let dur = u64::from_be_bytes([
                            buf[24], buf[25], buf[26], buf[27], buf[28], buf[29], buf[30], buf[31],
                        ]);
                        if timescale > 0 && dur > 0 {
                            return Some(((dur as u128 * 1000) / timescale as u128) as i64);
                        }
                    }
                    return None;
                }
                inner_off = inner_off.saturating_add(ibox_size);
            }
            break;
        }
        offset = offset.saturating_add(box_size);
    }
    None
}

fn read_ebml_id<R: Read>(r: &mut R) -> Option<u32> {
    let mut b0 = [0u8; 1];
    r.read_exact(&mut b0).ok()?;
    let first = b0[0];
    if first == 0 {
        return None;
    }
    let len = first.leading_zeros() as usize + 1;
    if len > 4 {
        return None;
    }
    let mut val = u32::from(first);
    for _ in 1..len {
        let mut bn = [0u8; 1];
        r.read_exact(&mut bn).ok()?;
        val = (val << 8) | u32::from(bn[0]);
    }
    Some(val)
}

fn read_ebml_size<R: Read>(r: &mut R) -> Option<(u64, bool)> {
    let mut b0 = [0u8; 1];
    r.read_exact(&mut b0).ok()?;
    let first = b0[0];
    if first == 0 {
        return None;
    }
    let len = first.leading_zeros() as usize + 1;
    if len > 8 {
        return None;
    }
    let mask = if len == 8 { 0 } else { (1u8 << (8 - len)) - 1 };
    let mut val = u64::from(first & mask);
    let mut all_ones = u64::from(mask);
    for _ in 1..len {
        let mut bn = [0u8; 1];
        r.read_exact(&mut bn).ok()?;
        val = (val << 8) | u64::from(bn[0]);
        all_ones = (all_ones << 8) | 0xFF;
    }
    Some((val, val == all_ones))
}

fn probe_mkv_duration_ms(path: &Path) -> Option<i64> {
    let mut file = BufReader::new(File::open(path).ok()?);
    let mut elems = 0usize;
    let mut in_segment = false;
    while elems < 256 {
        elems += 1;
        let id = read_ebml_id(&mut file)?;
        let (sz, unk) = read_ebml_size(&mut file)?;
        if id == 0x1A45_DFA3 {
            if !unk {
                file.seek(SeekFrom::Current(sz as i64)).ok()?;
            }
            continue;
        }
        if id == 0x1853_8067 {
            in_segment = true;
            continue;
        }
        if !in_segment {
            break;
        }
        if id == 0x1549_A966 && !unk && sz <= 1024 * 1024 {
            let mut buf = vec![0u8; sz as usize];
            file.read_exact(&mut buf).ok()?;
            let mut pos = 0usize;
            let mut scale_ns = 1_000_000u64;
            let mut raw_dur = None;
            while pos < buf.len() {
                let mut slice = &buf[pos..];
                let before = slice.len();
                let Some(eid) = read_ebml_id(&mut slice) else {
                    break;
                };
                let Some((esz, eunk)) = read_ebml_size(&mut slice) else {
                    break;
                };
                pos += before - slice.len();
                if eunk || pos + (esz as usize) > buf.len() {
                    break;
                }
                let body = &buf[pos..pos + (esz as usize)];
                pos += esz as usize;
                if eid == 0x2AD7_B1 && !body.is_empty() && body.len() <= 8 {
                    let mut v = 0u64;
                    for &b in body {
                        v = (v << 8) | u64::from(b);
                    }
                    if v > 0 {
                        scale_ns = v;
                    }
                } else if eid == 0x4489 {
                    raw_dur = match body.len() {
                        4 => Some(f64::from(f32::from_be_bytes([
                            body[0], body[1], body[2], body[3],
                        ]))),
                        8 => Some(f64::from_be_bytes([
                            body[0], body[1], body[2], body[3], body[4], body[5], body[6], body[7],
                        ])),
                        _ => None,
                    };
                }
            }
            if let Some(d) = raw_dur.filter(|d| d.is_finite() && *d > 0.0) {
                return Some(((d * (scale_ns as f64)) / 1_000_000.0).round() as i64);
            }
            return None;
        }
        if id == 0x1F43_B675 || unk {
            break;
        }
        file.seek(SeekFrom::Current(sz as i64)).ok()?;
    }
    None
}

fn probe_wav_duration_ms(path: &Path) -> Option<i64> {
    let mut f = File::open(path).ok()?;
    let mut header = [0u8; 12];
    f.read_exact(&mut header).ok()?;
    if &header[0..4] != b"RIFF" || &header[8..12] != b"WAVE" {
        return None;
    }
    let mut byte_rate: Option<u32> = None;
    let mut data_size: Option<u32> = None;
    let mut chunk_hdr = [0u8; 8];
    for _ in 0..64 {
        if f.read_exact(&mut chunk_hdr).is_err() {
            break;
        }
        let cid = &chunk_hdr[0..4];
        let csize = u32::from_le_bytes(chunk_hdr[4..8].try_into().ok()?);
        if cid == b"fmt " && csize >= 12 {
            let mut fmt_buf = vec![0u8; csize.min(64) as usize];
            f.read_exact(&mut fmt_buf).ok()?;
            byte_rate = Some(u32::from_le_bytes(fmt_buf[8..12].try_into().ok()?));
            let rem = csize as i64 - fmt_buf.len() as i64;
            let pad = (csize & 1) as i64;
            if rem + pad > 0 {
                f.seek(SeekFrom::Current(rem + pad)).ok()?;
            }
        } else if cid == b"data" {
            data_size = Some(csize);
            break;
        } else {
            let skip = i64::from(csize) + i64::from(csize & 1);
            if f.seek(SeekFrom::Current(skip)).is_err() {
                break;
            }
        }
        if byte_rate.is_some() && data_size.is_some() {
            break;
        }
    }
    let (br, ds) = (byte_rate?, data_size?);
    if br == 0 {
        return None;
    }
    i64::try_from((u64::from(ds) * 1000) / u64::from(br)).ok()
}

fn probe_flac_duration_ms(path: &Path) -> Option<i64> {
    let mut f = File::open(path).ok()?;
    let mut buf = [0u8; 42];
    f.read_exact(&mut buf).ok()?;
    if &buf[0..4] != b"fLaC" {
        return None;
    }
    let block_type = buf[4] & 0x7F;
    if block_type != 0 {
        return None;
    }
    // STREAMINFO begins at byte 8 (34 bytes); sample_rate at +10 (20 bits), total_samples at +13 (36 bits)
    let si = &buf[8..42];
    let sample_rate =
        (u32::from(si[10]) << 12) | (u32::from(si[11]) << 4) | (u32::from(si[12]) >> 4);
    let total_samples = ((u64::from(si[13] & 0x0F)) << 32)
        | (u64::from(si[14]) << 24)
        | (u64::from(si[15]) << 16)
        | (u64::from(si[16]) << 8)
        | u64::from(si[17]);
    if sample_rate == 0 || total_samples == 0 {
        return None;
    }
    i64::try_from((total_samples * 1000) / u64::from(sample_rate)).ok()
}

fn probe_ogg_duration_ms(path: &Path, is_opus: bool) -> Option<i64> {
    let mut f = File::open(path).ok()?;
    let file_len = f.metadata().ok()?.len();
    let mut head = vec![0u8; (file_len.min(4096)) as usize];
    f.read_exact(&mut head).ok()?;
    let mut sample_rate: u64 = if is_opus { 48_000 } else { 44_100 };
    if !is_opus {
        if let Some(pos) = head.windows(7).position(|w| w == b"\x01vorbis") {
            if pos + 16 <= head.len() {
                let sr = u32::from_le_bytes(head[pos + 12..pos + 16].try_into().ok()?);
                if sr > 0 {
                    sample_rate = u64::from(sr);
                }
            }
        }
    }
    let tail_size = file_len.min(65_536) as usize;
    f.seek(SeekFrom::Start(file_len - tail_size as u64)).ok()?;
    let mut tail = vec![0u8; tail_size];
    f.read_exact(&mut tail).ok()?;
    let pos = tail.windows(4).rposition(|w| w == b"OggS")?;
    if pos + 14 > tail.len() {
        return None;
    }
    let granule = u64::from_le_bytes(tail[pos + 6..pos + 14].try_into().ok()?);
    if granule == 0 || granule == u64::MAX {
        return None;
    }
    i64::try_from((granule * 1000) / sample_rate).ok()
}

fn probe_mp3_duration_ms(path: &Path) -> Option<i64> {
    let mut f = File::open(path).ok()?;
    let file_len = f.metadata().ok()?.len();
    let mut head10 = [0u8; 10];
    f.read_exact(&mut head10).ok()?;
    let start_offset = if &head10[0..3] == b"ID3" {
        let sz = ((u64::from(head10[6] & 0x7F)) << 21)
            | ((u64::from(head10[7] & 0x7F)) << 14)
            | ((u64::from(head10[8] & 0x7F)) << 7)
            | u64::from(head10[9] & 0x7F);
        10 + sz
    } else {
        0
    };
    if start_offset >= file_len {
        return None;
    }
    f.seek(SeekFrom::Start(start_offset)).ok()?;
    let read_len = (file_len - start_offset).min(16_384) as usize;
    let mut buf = vec![0u8; read_len];
    f.read_exact(&mut buf).ok()?;

    const MPEG1_BITRATES: [u32; 16] = [
        0, 32, 40, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320, 0,
    ];
    const MPEG2_BITRATES: [u32; 16] = [
        0, 8, 16, 24, 32, 40, 48, 56, 64, 80, 96, 112, 128, 144, 160, 0,
    ];
    for i in 0..buf.len().saturating_sub(4) {
        if buf[i] == 0xFF && (buf[i + 1] & 0xE0) == 0xE0 {
            let ver = (buf[i + 1] >> 3) & 0x03;
            let layer = (buf[i + 1] >> 1) & 0x03;
            let br_idx = (buf[i + 2] >> 4) as usize;
            let sr_idx = ((buf[i + 2] >> 2) & 0x03) as usize;
            if ver == 1 || layer == 0 || br_idx == 0 || br_idx == 15 || sr_idx == 3 {
                continue;
            }
            let kbps = if ver == 3 {
                MPEG1_BITRATES[br_idx]
            } else {
                MPEG2_BITRATES[br_idx]
            };
            if kbps == 0 {
                continue;
            }
            let audio_bytes = file_len.saturating_sub(start_offset + i as u64);
            let ms = (audio_bytes * 8) / u64::from(kbps);
            return i64::try_from(ms).ok();
        }
    }
    None
}

/// Parses video container duration (in milliseconds) for MP4/MOV/M4V/3GP and MKV/WebM headers.
pub fn probe_video_duration_ms(path: &Path) -> Option<i64> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();
    match ext.as_str() {
        "mp4" | "m4v" | "mov" | "3gp" => probe_mp4_mvhd_duration_ms(path),
        "mkv" | "webm" => probe_mkv_duration_ms(path),
        _ => None,
    }
}

/// Parses audio container/header duration (in milliseconds) for common audio formats.
pub fn probe_audio_duration_ms(path: &Path) -> Option<i64> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();
    match ext.as_str() {
        "wav" => probe_wav_duration_ms(path),
        "flac" => probe_flac_duration_ms(path),
        "m4a" | "m4b" | "m4p" | "m4r" | "alac" | "aac" => probe_mp4_mvhd_duration_ms(path),
        "mka" | "weba" => probe_mkv_duration_ms(path),
        "opus" => probe_ogg_duration_ms(path, true),
        "ogg" | "oga" | "spx" => probe_ogg_duration_ms(path, false),
        "mp3" | "mp2" | "mp1" | "mpa" => probe_mp3_duration_ms(path),
        _ => None,
    }
}

/// Extracts dimensions, file timestamps, and EXIF metadata from an image path.
pub fn extract_metadata(path: &Path) -> AppResult<ExtractedMetadata> {
    let fs_meta = std::fs::metadata(path)?;
    let size_bytes = fs_meta.len();
    let modified_at = fs_meta.modified().map(system_time_to_ms).unwrap_or(0);

    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
        .unwrap_or_default();

    let is_video = crate::library::indexer::is_supported_video(path);
    let is_audio = crate::library::indexer::is_supported_audio(path);
    let (width, height) = if ext == "svg" {
        parse_svg_dimensions(path)
    } else if is_video || is_audio {
        (0, 0)
    } else {
        image::ImageReader::open(path)
            .ok()
            .and_then(|r| r.with_guessed_format().ok())
            .and_then(|r| r.into_dimensions().ok())
            .or_else(|| {
                if ext == "avif" || ext == "aviv" {
                    parse_avif_ispe_dimensions(path)
                } else {
                    None
                }
            })
            .unwrap_or((0, 0))
    };

    let mut result = ExtractedMetadata {
        size_bytes,
        width,
        height,
        orientation: 1,
        taken_at: modified_at,
        modified_at,
        duration_ms: if is_video {
            probe_video_duration_ms(path)
        } else if is_audio {
            probe_audio_duration_ms(path)
        } else {
            None
        },
        camera_make: None,
        camera_model: None,
        lens_model: None,
        iso: None,
        aperture: None,
        shutter_speed: None,
        focal_length: None,
        gps_lat: None,
        gps_lng: None,
    };

    if ext == "svg" || is_video || is_audio {
        return Ok(result);
    }

    if let Ok(file) = File::open(path) {
        let mut reader = BufReader::new(file);
        if let Ok(exif_data) = exif::Reader::new().read_from_container(&mut reader) {
            if let Some(field) = exif_data.get_field(Tag::Orientation, In::PRIMARY) {
                if let Some(v) = field.value.get_uint(0) {
                    if (1..=8).contains(&v) {
                        result.orientation = v as u8;
                    }
                }
            }

            if let Some(field) = exif_data.get_field(Tag::DateTimeOriginal, In::PRIMARY) {
                if let Some(text) = clean_exif_ascii(&field.value) {
                    if let Some(ms) = parse_exif_datetime_ms(&text) {
                        result.taken_at = ms;
                    }
                }
            }

            result.camera_make = exif_data
                .get_field(Tag::Make, In::PRIMARY)
                .and_then(|f| clean_exif_ascii(&f.value));

            result.camera_model = exif_data
                .get_field(Tag::Model, In::PRIMARY)
                .and_then(|f| clean_exif_ascii(&f.value));

            result.lens_model = exif_data
                .get_field(Tag::LensModel, In::PRIMARY)
                .and_then(|f| clean_exif_ascii(&f.value));

            if let Some(field) = exif_data.get_field(Tag::PhotographicSensitivity, In::PRIMARY) {
                result.iso = field.value.get_uint(0);
            }

            if let Some(field) = exif_data.get_field(Tag::FNumber, In::PRIMARY) {
                if let Some(fnum) = format_rational_f64(&field.value) {
                    result.aperture = Some(format!("f/{fnum:.1}"));
                }
            }

            if let Some(field) = exif_data.get_field(Tag::ExposureTime, In::PRIMARY) {
                result.shutter_speed =
                    Some(field.display_value().with_unit(&exif_data).to_string());
            }

            if let Some(field) = exif_data.get_field(Tag::FocalLength, In::PRIMARY) {
                if let Some(fl) = format_rational_f64(&field.value) {
                    result.focal_length = Some(format!("{fl:.0} mm"));
                }
            }

            let lat_ref = exif_data
                .get_field(Tag::GPSLatitudeRef, In::PRIMARY)
                .and_then(|f| clean_exif_ascii(&f.value));
            let lng_ref = exif_data
                .get_field(Tag::GPSLongitudeRef, In::PRIMARY)
                .and_then(|f| clean_exif_ascii(&f.value));

            result.gps_lat = exif_data
                .get_field(Tag::GPSLatitude, In::PRIMARY)
                .and_then(|f| parse_gps_coord(&f.value, lat_ref.as_deref()));
            result.gps_lng = exif_data
                .get_field(Tag::GPSLongitude, In::PRIMARY)
                .and_then(|f| parse_gps_coord(&f.value, lng_ref.as_deref()));
        }
    }

    // Swap stored display dimensions when EXIF orientation rotates 90/270 degrees
    if matches!(result.orientation, 5..=8) {
        std::mem::swap(&mut result.width, &mut result.height);
    }

    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::TempDir;

    #[test]
    fn probes_mp4_mvhd_duration_ms() {
        let dir = TempDir::new().unwrap();
        let mp4 = dir.path().join("sample.mp4");
        // Build minimal ftyp + moov(mvhd v0: timescale=1000, duration=5500 -> 5500ms)
        let mut mvhd = vec![0u8; 32];
        // version=0, flags=0 (4 bytes), creation/mod time (8 bytes)
        mvhd[12..16].copy_from_slice(&1000u32.to_be_bytes());
        mvhd[16..20].copy_from_slice(&5500u32.to_be_bytes());
        let mvhd_sz = (8 + mvhd.len()) as u32;
        let moov_sz = 8 + mvhd_sz;

        let mut f = File::create(&mp4).unwrap();
        f.write_all(&12u32.to_be_bytes()).unwrap();
        f.write_all(b"ftyp").unwrap();
        f.write_all(b"isom").unwrap();
        f.write_all(&moov_sz.to_be_bytes()).unwrap();
        f.write_all(b"moov").unwrap();
        f.write_all(&mvhd_sz.to_be_bytes()).unwrap();
        f.write_all(b"mvhd").unwrap();
        f.write_all(&mvhd).unwrap();

        assert_eq!(probe_video_duration_ms(&mp4), Some(5500));
    }

    #[test]
    fn probes_wav_and_flac_audio_duration_ms() {
        let dir = TempDir::new().unwrap();

        // WAV: byte_rate = 176400 (44.1kHz stereo 16-bit), data = 352800 bytes -> 2000ms
        let wav = dir.path().join("tone.wav");
        let mut wf = File::create(&wav).unwrap();
        wf.write_all(b"RIFF").unwrap();
        wf.write_all(&0u32.to_le_bytes()).unwrap();
        wf.write_all(b"WAVEfmt ").unwrap();
        wf.write_all(&16u32.to_le_bytes()).unwrap();
        let mut fmt = [0u8; 16];
        fmt[8..12].copy_from_slice(&176_400u32.to_le_bytes());
        wf.write_all(&fmt).unwrap();
        wf.write_all(b"data").unwrap();
        wf.write_all(&352_800u32.to_le_bytes()).unwrap();
        assert_eq!(probe_audio_duration_ms(&wav), Some(2000));

        // FLAC: STREAMINFO sample_rate=44100, total_samples=132300 -> 3000ms
        let flac = dir.path().join("master.flac");
        let mut ff = File::create(&flac).unwrap();
        ff.write_all(b"fLaC").unwrap();
        ff.write_all(&[0x80, 0x00, 0x00, 34]).unwrap(); // STREAMINFO header
        let mut si = [0u8; 34];
        let sr = 44_100u32;
        si[10] = ((sr >> 12) & 0xFF) as u8;
        si[11] = ((sr >> 4) & 0xFF) as u8;
        si[12] = ((sr & 0x0F) << 4) as u8;
        let samples = 132_300u64;
        si[13] = ((samples >> 32) & 0x0F) as u8;
        si[14..18].copy_from_slice(&(samples as u32).to_be_bytes());
        ff.write_all(&si).unwrap();
        assert_eq!(probe_audio_duration_ms(&flac), Some(3000));
    }
}
