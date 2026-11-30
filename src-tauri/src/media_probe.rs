/** Reads the real codec metadata of a file, beyond its magic bytes: an audio file must hold a track its codec can
 decode, and an MP4 or WebM must hold a video track. Returns the duration, size and audio facts the memeboard needs. */
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

use symphonia::core::codecs::{
    CodecType, DecoderOptions, CODEC_TYPE_MP3, CODEC_TYPE_NULL, CODEC_TYPE_PCM_ALAW, CODEC_TYPE_PCM_F32LE,
    CODEC_TYPE_PCM_F64LE, CODEC_TYPE_PCM_MULAW, CODEC_TYPE_PCM_S16LE, CODEC_TYPE_PCM_S24LE, CODEC_TYPE_PCM_S32LE,
    CODEC_TYPE_PCM_U8, CODEC_TYPE_VORBIS,
};
use symphonia::core::formats::FormatOptions;
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;

/** The audio formats the library accepts, by container. */
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AudioKind { Mp3, Wav, Ogg }
impl AudioKind {
    fn extension(self) -> &'static str {
        match self { Self::Mp3 => "mp3", Self::Wav => "wav", Self::Ogg => "ogg" }
    }
    /// Whether `codec` is what this container should carry: MP3 frames, PCM samples or Vorbis.
    fn accepts(self, codec: CodecType) -> bool {
        match self {
            Self::Mp3 => codec == CODEC_TYPE_MP3,
            Self::Ogg => codec == CODEC_TYPE_VORBIS,
            Self::Wav => WAV_CODECS.contains(&codec),
        }
    }
}

/** The sample formats a WAV file can hold: little-endian PCM, 8-bit unsigned, and the two telephony companders. */
const WAV_CODECS: [CodecType; 8] = [
    CODEC_TYPE_PCM_U8, CODEC_TYPE_PCM_S16LE, CODEC_TYPE_PCM_S24LE, CODEC_TYPE_PCM_S32LE,
    CODEC_TYPE_PCM_F32LE, CODEC_TYPE_PCM_F64LE, CODEC_TYPE_PCM_ALAW, CODEC_TYPE_PCM_MULAW,
];

/** What a probe learned about an audio file. */
#[derive(Debug, PartialEq)]
pub struct AudioInfo { pub duration_ms: u32 }

/** Probes `path` as `kind`: the container must parse, its default track must use the expected codec, and its first
 packet must decode. The duration comes from the frame count, or from summing every packet when the header lacks it
 (VBR MP3 without a Xing header). */
pub fn probe_audio(path: &Path, kind: AudioKind) -> Option<AudioInfo> {
    let source = MediaSourceStream::new(Box::new(File::open(path).ok()?), Default::default());
    let mut hint = Hint::new();
    hint.with_extension(kind.extension());
    let probed = symphonia::default::get_probe()
        .format(&hint, source, &FormatOptions::default(), &MetadataOptions::default()).ok()?;
    let mut format = probed.format;

    let track = format.default_track()?;
    let params = track.codec_params.clone();
    let track_id = track.id;
    if params.codec == CODEC_TYPE_NULL || !kind.accepts(params.codec) { return None; }
    let sample_rate = u64::from(params.sample_rate.filter(|rate| *rate > 0)?);

    let mut decoder = symphonia::default::get_codecs().make(&params, &DecoderOptions::default()).ok()?;
    let mut frames: u64 = 0;
    let mut decoded_one = false;
    while let Ok(packet) = format.next_packet() {
        if packet.track_id() != track_id { continue; }
        if !decoded_one {
            decoder.decode(&packet).ok()?;
            decoded_one = true;
            if params.n_frames.is_some() { break; }
        }
        frames += packet.dur;
    }
    if !decoded_one { return None; }

    let frames = params.n_frames.unwrap_or(frames);
    let duration_ms = u32::try_from(frames.saturating_mul(1000) / sample_rate).unwrap_or(u32::MAX);
    (duration_ms > 0).then_some(AudioInfo { duration_ms })
}



// MP4
const MAX_MOOV_BYTES: u64 = 64 * 1024 * 1024;

/** What the `moov` box of an MP4 says. */
#[derive(Debug, PartialEq)]
pub struct Mp4Info { pub duration_ms: u32, pub width: u32, pub height: u32, pub has_audio: bool }

/** Reads the `moov` box of an MP4 (wherever it sits) and returns its duration, the size of its video track and
 whether it carries a sound track. `None` when there is no `moov` or no video track. */
pub fn probe_mp4(path: &Path) -> Option<Mp4Info> {
    let mut file = File::open(path).ok()?;
    let len = file.metadata().ok()?.len();
    let moov = find_top_level_box(&mut file, len, *b"moov")?;
    parse_moov(&moov)
}

/** Walks the top-level boxes of `file` and returns the body of the first one named `name`. */
fn find_top_level_box(file: &mut File, len: u64, name: [u8; 4]) -> Option<Vec<u8>> {
    let mut pos = 0u64;
    while pos + 8 <= len {
        file.seek(SeekFrom::Start(pos)).ok()?;
        let mut header = [0u8; 16];
        file.read_exact(&mut header[..8]).ok()?;
        let mut size = u64::from(u32::from_be_bytes(header[..4].try_into().ok()?));
        let mut header_len = 8;
        if size == 1 {
            file.read_exact(&mut header[8..]).ok()?;
            size = u64::from_be_bytes(header[8..].try_into().ok()?);
            header_len = 16;
        } else if size == 0 {
            size = len - pos;
        }
        if size < header_len || pos + size > len { return None; }
        if header[4..8] == name {
            let body_len = size - header_len;
            if body_len > MAX_MOOV_BYTES { return None; }
            let mut body = vec![0u8; usize::try_from(body_len).ok()?];
            file.read_exact(&mut body).ok()?;
            return Some(body);
        }
        pos += size;
    }
    None
}

/** Iterates the child boxes of `data` as `(name, body)`, stopping at the first malformed one. */
fn children(data: &[u8]) -> impl Iterator<Item = ([u8; 4], &[u8])> {
    let mut pos = 0usize;
    std::iter::from_fn(move || {
        let header = data.get(pos..pos + 8)?;
        let size = u32::from_be_bytes(header[..4].try_into().ok()?) as usize;
        let name: [u8; 4] = header[4..8].try_into().ok()?;
        if size < 8 { return None; }
        let body = data.get(pos + 8..pos + size)?;
        pos += size;
        Some((name, body))
    })
}

fn child<'a>(data: &'a [u8], name: &[u8; 4]) -> Option<&'a [u8]> {
    children(data).find(|(n, _)| n == name).map(|(_, body)| body)
}

fn be_u16(data: &[u8], at: usize) -> Option<u16> { Some(u16::from_be_bytes(data.get(at..at + 2)?.try_into().ok()?)) }
fn be_u32(data: &[u8], at: usize) -> Option<u32> { Some(u32::from_be_bytes(data.get(at..at + 4)?.try_into().ok()?)) }
fn be_u64(data: &[u8], at: usize) -> Option<u64> { Some(u64::from_be_bytes(data.get(at..at + 8)?.try_into().ok()?)) }

/** Movie duration in ms from `mvhd`, whose field widths depend on its version byte. */
fn mvhd_duration_ms(mvhd: &[u8]) -> Option<u32> {
    let (timescale, duration) = match mvhd.first()? {
        1 => (be_u32(mvhd, 20)?, be_u64(mvhd, 24)?),
        _ => (be_u32(mvhd, 12)?, u64::from(be_u32(mvhd, 16)?)),
    };
    if timescale == 0 { return None; }
    u32::try_from(duration.saturating_mul(1000) / u64::from(timescale)).ok()
}

fn parse_moov(moov: &[u8]) -> Option<Mp4Info> {
    let duration_ms = mvhd_duration_ms(child(moov, b"mvhd")?)?;
    let mut video: Option<(u32, u32)> = None;
    let mut has_audio = false;
    for (_, trak) in children(moov).filter(|(name, _)| name == b"trak") {
        let Some(handler) = child(trak, b"mdia").and_then(|mdia| child(mdia, b"hdlr")).and_then(|h| h.get(8..12)) else { continue; };
        match handler {
            b"soun" => has_audio = true,
            b"vide" if video.is_none() => {
                // tkhd ends with width and height as 16.16 fixed point
                let tkhd = child(trak, b"tkhd")?;
                let end = tkhd.len().checked_sub(8)?;
                video = Some((be_u32(tkhd, end)? >> 16, be_u32(tkhd, end + 4)? >> 16));
            }
            _ => {}
        }
    }
    let (width, height) = video?;
    Some(Mp4Info { duration_ms, width, height, has_audio })
}


// WebM
/** How much of a WebM is read: its header and track list come before the first frames. */
const WEBM_HEAD_BYTES: u64 = 4 * 1024 * 1024;
const EBML: u32 = 0x1A45_DFA3;
const DOC_TYPE: u32 = 0x4282;
const SEGMENT: u32 = 0x1853_8067;
const INFO: u32 = 0x1549_A966;
const TIMESTAMP_SCALE: u32 = 0x2A_D7B1;
const DURATION: u32 = 0x4489;
const TRACKS: u32 = 0x1654_AE6B;
const TRACK_ENTRY: u32 = 0xAE;
const TRACK_TYPE: u32 = 0x83;
const CODEC_ID: u32 = 0x86;
const VIDEO: u32 = 0xE0;
const PIXEL_WIDTH: u32 = 0xB0;
const PIXEL_HEIGHT: u32 = 0xBA;
/** The video codecs WebView2 plays from a WebM; VP8 and VP9 can carry transparency. */
const WEBM_VIDEO_CODECS: [&[u8]; 3] = [b"V_VP8", b"V_VP9", b"V_AV1"];

/** What the header of a WebM says. The duration is missing in some live recordings. */
#[derive(Debug, PartialEq)]
pub struct WebmInfo { pub duration_ms: Option<u32>, pub width: u32, pub height: u32 }

/** Reads the header of a WebM: its document type must be `webm` and it must hold a VP8, VP9 or AV1 video track. */
pub fn probe_webm(path: &Path) -> Option<WebmInfo> {
    let mut head = Vec::new();
    File::open(path).ok()?.take(WEBM_HEAD_BYTES).read_to_end(&mut head).ok()?;
    parse_webm(&head)
}

fn parse_webm(data: &[u8]) -> Option<WebmInfo> {
    let mut top = elements(data);
    let header = top.next().filter(|(id, _)| *id == EBML)?.1;
    if ebml_child(header, DOC_TYPE)? != b"webm" { return None; }
    let segment = top.find(|(id, _)| *id == SEGMENT)?.1;
    let duration_ms = ebml_child(segment, INFO).and_then(webm_duration_ms);
    let tracks = ebml_child(segment, TRACKS)?;
    let (width, height) = elements(tracks).filter(|(id, _)| *id == TRACK_ENTRY).find_map(|(_, entry)| {
        if ebml_uint(ebml_child(entry, TRACK_TYPE)?)? != 1 { return None; }
        let codec = ebml_child(entry, CODEC_ID)?.split(|b| *b == 0).next()?;
        if !WEBM_VIDEO_CODECS.contains(&codec) { return None; }
        let video = ebml_child(entry, VIDEO)?;
        let side = |id| ebml_child(video, id).and_then(ebml_uint).and_then(|v| u32::try_from(v).ok());
        Some((side(PIXEL_WIDTH)?, side(PIXEL_HEIGHT)?))
    })?;
    Some(WebmInfo { duration_ms, width, height })
}

/** Reads an EBML variable-length number at `at` as (value, length). Element ids keep their length marker bit. */
fn vint(data: &[u8], at: usize, keep_marker: bool) -> Option<(u64, usize)> {
    let first = *data.get(at)?;
    let len = first.leading_zeros() as usize + 1;
    if len > 8 { return None; }
    let lead = if keep_marker { first } else { first & (0xFF_u16 >> len) as u8 };
    let value = data.get(at + 1..at + len)?.iter().fold(u64::from(lead), |acc, b| acc << 8 | u64::from(*b));
    Some((value, len))
}

/** The EBML elements laid out in `data` as (id, body). An element of unknown size (a live recording's segment), or
 one running past the end of what was read, is cut at the end of `data`. */
fn elements(data: &[u8]) -> impl Iterator<Item = (u32, &[u8])> {
    let mut pos = 0usize;
    std::iter::from_fn(move || {
        let (id, id_len) = vint(data, pos, true)?;
        let (size, size_len) = vint(data, pos + id_len, false)?;
        let start = pos + id_len + size_len;
        let unknown = size == (1u64 << (7 * size_len)) - 1;
        let end = if unknown { data.len() } else { start.saturating_add(usize::try_from(size).ok()?).min(data.len()) };
        let body = data.get(start..end)?;
        pos = end;
        Some((u32::try_from(id).ok()?, body))
    })
}

fn ebml_child(data: &[u8], id: u32) -> Option<&[u8]> {
    elements(data).find(|(child, _)| *child == id).map(|(_, body)| body)
}

fn ebml_uint(body: &[u8]) -> Option<u64> {
    (body.len() <= 8).then(|| body.iter().fold(0u64, |acc, b| acc << 8 | u64::from(*b)))
}

/** The segment's duration in ms: a float counted in `TimestampScale` nanoseconds (1 ms unless it says otherwise). */
fn webm_duration_ms(info: &[u8]) -> Option<u32> {
    let scale = ebml_child(info, TIMESTAMP_SCALE).and_then(ebml_uint).unwrap_or(1_000_000);
    let duration = ebml_child(info, DURATION)?;
    let ticks = match duration.len() {
        4 => f64::from(f32::from_be_bytes(duration.try_into().ok()?)),
        8 => f64::from_be_bytes(duration.try_into().ok()?),
        _ => return None,
    };
    let ms = (ticks * scale as f64 / 1e6).round();
    (ms.is_finite() && ms > 0.0).then(|| ms.min(f64::from(u32::MAX)) as u32)
}


// APNG
/** What an animated PNG's chunks say: its frame count and the length of one loop. */
#[derive(Debug, PartialEq)]
pub struct ApngInfo { pub frames: u32, pub duration_ms: u32 }

/** Walks the chunks of a PNG without decoding them: `Some` when an `acTL` chunk before the image data marks it
 animated (APNG) with more than one frame. Each `fcTL` adds its frame's delay (a zero denominator means 1/100 s). */
pub fn probe_apng(path: &Path) -> Option<ApngInfo> {
    let mut file = std::io::BufReader::new(File::open(path).ok()?);
    file.seek(SeekFrom::Start(8)).ok()?;
    let mut frames = None;
    let mut duration_ms = 0u32;
    let mut head = [0u8; 8];
    while file.read_exact(&mut head).is_ok() {
        let len = be_u32(&head, 0)?;
        let kind = &head[4..8];
        if kind == b"IEND" || (kind == b"IDAT" && frames.is_none()) { break; }
        let mut body = Vec::new();
        if (kind == b"acTL" || kind == b"fcTL") && len <= 64 {
            body.resize(len as usize, 0);
            file.read_exact(&mut body).ok()?;
            file.seek_relative(4).ok()?;
        } else {
            file.seek_relative(i64::from(len) + 4).ok()?;
        }
        match kind {
            b"acTL" => frames = Some(be_u32(&body, 0)?),
            b"fcTL" => {
                let delay = u32::from(be_u16(&body, 20)?);
                let per_second = match be_u16(&body, 22)? { 0 => 100, den => u32::from(den) };
                duration_ms = duration_ms.saturating_add(delay * 1000 / per_second);
            }
            _ => {}
        }
    }
    frames.filter(|n| *n > 1).map(|frames| ApngInfo { frames, duration_ms })
}



#[cfg(test)]
mod tests {
    use super::*;

    /// One MP4 box: big-endian size, name, body.
    fn bx(name: &[u8; 4], body: &[u8]) -> Vec<u8> {
        [&(body.len() as u32 + 8).to_be_bytes()[..], name, body].concat()
    }
    fn mvhd_v0(timescale: u32, duration: u32) -> Vec<u8> {
        [&[0u8; 12][..], &timescale.to_be_bytes(), &duration.to_be_bytes(), &[0u8; 80]].concat()
    }
    fn hdlr(handler: &[u8; 4]) -> Vec<u8> { [&[0u8; 8][..], handler, &[0u8; 12]].concat() }
    fn tkhd(width: u32, height: u32) -> Vec<u8> {
        [&[0u8; 76][..], &(width << 16).to_be_bytes(), &(height << 16).to_be_bytes()].concat()
    }
    fn build_moov(with_sound: bool) -> Vec<u8> {
        let video = bx(b"trak", &[bx(b"tkhd", &tkhd(640, 360)), bx(b"mdia", &bx(b"hdlr", &hdlr(b"vide")))].concat());
        let sound = bx(b"trak", &bx(b"mdia", &bx(b"hdlr", &hdlr(b"soun"))));
        let mut moov = [bx(b"mvhd", &mvhd_v0(1000, 2500)), video].concat();
        if with_sound { moov.extend(sound); }
        moov
    }
    /// A mono 16-bit PCM WAV of `frames` silent samples.
    fn pcm_wav(rate: u32, frames: u32) -> Vec<u8> {
        let data_len = frames * 2;
        let fmt = [&1u16.to_le_bytes()[..], &1u16.to_le_bytes(), &rate.to_le_bytes(), &(rate * 2).to_le_bytes(),
            &2u16.to_le_bytes(), &16u16.to_le_bytes()].concat();
        [&b"RIFF"[..], &(36 + data_len).to_le_bytes(), b"WAVE", b"fmt ", &16u32.to_le_bytes(), &fmt,
            b"data", &data_len.to_le_bytes(), &vec![0u8; data_len as usize]].concat()
    }

    /// One EBML element whose body is under 127 bytes: id bytes, a one-byte size, body.
    fn el(id: &[u8], body: &[u8]) -> Vec<u8> { [id, &[0x80 | body.len() as u8], body].concat() }
    fn webm(doc_type: &[u8], codec: &[u8]) -> Vec<u8> {
        let info = el(&[0x15, 0x49, 0xA9, 0x66], &[el(&[0x2A, 0xD7, 0xB1], &[0x0F, 0x42, 0x40]), el(&[0x44, 0x89], &2500f32.to_be_bytes())].concat());
        let sound = el(&[0xAE], &[el(&[0x83], &[2]), el(&[0x86], b"A_OPUS")].concat());
        let video = el(&[0xAE], &[el(&[0x83], &[1]), el(&[0x86], codec), el(&[0xE0], &[el(&[0xB0], &[0x02, 0x80]), el(&[0xBA], &[0x01, 0x68])].concat())].concat());
        let tracks = el(&[0x16, 0x54, 0xAE, 0x6B], &[sound, video].concat());
        // the segment of a live recording: unknown size
        let segment = [&[0x18, 0x53, 0x80, 0x67, 0x01, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF][..], &info, &tracks].concat();
        [el(&[0x1A, 0x45, 0xDF, 0xA3], &el(&[0x42, 0x82], doc_type)), segment].concat()
    }

    /// One PNG chunk: big-endian length, type, body, and a CRC the walk doesn't check.
    fn chunk(kind: &[u8; 4], body: &[u8]) -> Vec<u8> { [&(body.len() as u32).to_be_bytes()[..], kind, body, &[0; 4]].concat() }
    fn fctl(delay: u16, per_second: u16) -> Vec<u8> {
        chunk(b"fcTL", &[&[0u8; 20][..], &delay.to_be_bytes(), &per_second.to_be_bytes(), &[0, 0]].concat())
    }
    fn png_file(name: &str, chunks: &[Vec<u8>]) -> Option<ApngInfo> {
        let path = std::env::temp_dir().join(name);
        let ihdr = chunk(b"IHDR", &[0u8; 13]);
        std::fs::write(&path, [&b"\x89PNG\r\n\x1a\n"[..], &ihdr, &chunks.concat(), &chunk(b"IEND", &[])].concat()).unwrap();
        let info = probe_apng(&path);
        let _ = std::fs::remove_file(&path);
        info
    }

    #[test]
    fn apng_counts_its_frames_and_delays() {
        let actl = chunk(b"acTL", &[&3u32.to_be_bytes()[..], &0u32.to_be_bytes()].concat());
        let frames = [actl, fctl(1, 10), chunk(b"IDAT", &[0; 32]), fctl(25, 0), chunk(b"fdAT", &[0; 32]), fctl(50, 1000), chunk(b"fdAT", &[0; 32])];
        assert_eq!(png_file("kg_probe_anim.png", &frames), Some(ApngInfo { frames: 3, duration_ms: 400 }));
    }

    #[test]
    fn still_png_is_not_animated() {
        assert_eq!(png_file("kg_probe_still.png", &[chunk(b"IDAT", &[0; 32])]), None);
        // an acTL after the image data doesn't count
        let late = chunk(b"acTL", &[&3u32.to_be_bytes()[..], &0u32.to_be_bytes()].concat());
        assert_eq!(png_file("kg_probe_late.png", &[chunk(b"IDAT", &[0; 32]), late]), None);
    }

    #[test]
    fn webm_with_a_vp9_track() {
        assert_eq!(parse_webm(&webm(b"webm", b"V_VP9")), Some(WebmInfo { duration_ms: Some(2500), width: 640, height: 360 }));
    }

    #[test]
    fn webm_without_a_playable_video_is_refused() {
        assert_eq!(parse_webm(&webm(b"matroska", b"V_VP9")), None);
        assert_eq!(parse_webm(&webm(b"webm", b"V_MPEG4/ISO/AVC")), None);
        assert_eq!(parse_webm(b"\x1A\x45\xDF\xA3junk"), None);
    }

    #[test]
    fn mp4_with_video_and_sound_tracks() {
        let moov = build_moov(true);
        assert_eq!(parse_moov(&moov), Some(Mp4Info { duration_ms: 2500, width: 640, height: 360, has_audio: true }));
    }

    #[test]
    fn mp4_without_video_track_is_refused() {
        let mvhd = bx(b"mvhd", &mvhd_v0(1000, 2500));
        let trak = bx(b"trak", &bx(b"mdia", &bx(b"hdlr", &hdlr(b"soun"))));
        assert_eq!(parse_moov(&[mvhd, trak].concat()), None);
    }

    #[test]
    fn mp4_file_with_moov_after_mdat() {
        let path = std::env::temp_dir().join("kg_probe_moov_last.mp4");
        let file = [bx(b"ftyp", b"isom\0\0\0\0"), bx(b"mdat", &[0u8; 64]), bx(b"moov", &build_moov(false))].concat();
        std::fs::write(&path, file).unwrap();
        let info = probe_mp4(&path);
        let _ = std::fs::remove_file(&path);
        assert_eq!(info.map(|i| (i.duration_ms, i.has_audio)), Some((2500, false)));
    }

    #[test]
    fn wav_with_pcm_samples_reports_its_duration() {
        let path = std::env::temp_dir().join("kg_probe_half_second.wav");
        std::fs::write(&path, pcm_wav(8000, 4000)).unwrap();
        let info = probe_audio(&path, AudioKind::Wav);
        let as_mp3 = probe_audio(&path, AudioKind::Mp3);
        let _ = std::fs::remove_file(&path);
        assert_eq!(info, Some(AudioInfo { duration_ms: 500 }));
        assert_eq!(as_mp3, None);
    }

    #[test]
    fn id3_header_over_junk_is_not_an_mp3() {
        let path = std::env::temp_dir().join("kg_probe_fake.mp3");
        let mut bytes = b"ID3\x04\x00\x00\x00\x00\x00\x00".to_vec();
        bytes.extend(std::iter::repeat_n(0x00u8, 4096));
        std::fs::write(&path, bytes).unwrap();
        let info = probe_audio(&path, AudioKind::Mp3);
        let _ = std::fs::remove_file(&path);
        assert_eq!(info, None);
    }
}
