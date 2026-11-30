/* What travels through Discord, kept apart from the SDK so it can be tested:

- The meme list the host publishes on its own lobby member's metadata: `[[short id, name, kind, preview hash], …]`.
  Discord caps metadata at 1000 characters, so the list keeps the memes that fit, in the memeboard's own order (play
  counts would reorder it on every fire and spend the lobby-update budget).
- The fire message a guest sends (`kg1:fire:<id>`).
- Previews: tiny JPEGs the host sends as lobby messages (`kg1:thumbs:` + `id-hash:base64` entries joined by `;`), packed
  so each message carries as many as fit in Discord's 2000 characters. Guests list what they already have (`has`, on
  their member metadata) so a host never sends the same preview twice. */
use serde::Serialize;
use uuid::Uuid;

/** Room left for the meme list inside the member metadata (the other keys and their values take the rest of 1000). */
pub const LIST_BUDGET: usize = 850;
/** Room for the `has` list a guest joins with. */
pub const HAS_BUDGET: usize = 900;
/** A meme's name as friends see it, cut to this many characters. */
pub const NAME_CHARS: usize = 32;
/** Discord's cap on a lobby message. */
pub const MESSAGE_MAX: usize = 2000;
const FIRE_PREFIX: &str = "kg1:fire:";
const THUMBS_PREFIX: &str = "kg1:thumbs:";
const SHORT_ID_LEN: usize = 8;
const HASH_LEN: usize = 4;

/** The first 8 hex digits of a meme's id: short enough for the list, and a clash among one board's memes is unlikely. */
pub fn short_id(id: &Uuid) -> String { id.simple().to_string()[..SHORT_ID_LEN].to_owned() }

fn is_hex(text: &str, len: usize) -> bool { text.len() == len && text.bytes().all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()) }

/** The lobby message that asks the host to fire a meme. */
pub fn fire_message(short: &str) -> String { format!("{FIRE_PREFIX}{short}") }

/** The short id a lobby message asks to fire, or `None` for anything else (chat text, another version, junk). */
pub fn parse_fire(content: &str) -> Option<&str> {
    let short = content.strip_prefix(FIRE_PREFIX)?;
    is_hex(short, SHORT_ID_LEN).then_some(short)
}

/** What a meme shows, for the card friends see before its preview arrives. */
#[derive(Serialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "snake_case")]
pub enum Kind { Gif, Image, Video, Audio }
impl Kind {
    fn letter(self) -> &'static str {
        match self { Kind::Gif => "g", Kind::Image => "i", Kind::Video => "v", Kind::Audio => "a" }
    }
    fn from_letter(letter: &str) -> Self {
        match letter { "g" => Kind::Gif, "v" => Kind::Video, "a" => Kind::Audio, _ => Kind::Image }
    }
}

/** A meme the host shares, as `memeboard::share_list` gives it. `hash` names its current preview (empty: none). */
pub struct ShareSource { pub id: Uuid, pub name: String, pub kind: Kind, pub hash: String }

/** One meme as friends see it. */
#[derive(Serialize, Clone, PartialEq, Debug)]
pub struct SharedMeme { pub id: String, pub name: String, pub kind: Kind, pub hash: String }
impl SharedMeme {
    /// The key its preview is stored and sent under.
    pub fn thumb_key(&self) -> Option<String> { (!self.hash.is_empty()).then(|| format!("{}-{}", self.id, self.hash)) }
}

/** A 4-hex FNV-1a hash of a preview, so a changed picture gets a new key. */
pub fn preview_hash(bytes: &[u8]) -> String {
    let hash = bytes.iter().fold(0x811c_9dc5_u32, |h, b| (h ^ u32::from(*b)).wrapping_mul(0x0100_0193));
    format!("{:04x}", (hash ^ (hash >> 16)) & 0xffff)
}

/** The memes that fit the metadata budget, encoded as `[[id, name, kind, hash], …]`, and how many of `memes` that is. */
pub fn encode_list(memes: &[ShareSource]) -> (String, usize) {
    let mut kept: Vec<[String; 4]> = Vec::new();
    let mut encoded = String::from("[]");
    let mut seen: Vec<String> = Vec::new();
    for meme in memes {
        let short = short_id(&meme.id);
        if seen.contains(&short) { continue; }
        let cut: String = meme.name.trim().chars().take(NAME_CHARS).collect();
        kept.push([short.clone(), cut, meme.kind.letter().to_owned(), meme.hash.clone()]);
        let candidate = serde_json::to_string(&kept).unwrap_or_default();
        if candidate.len() > LIST_BUDGET {
            kept.pop();
            break;
        }
        seen.push(short);
        encoded = candidate;
    }
    (encoded, kept.len())
}

/** Reads a list `encode_list` wrote (or round 11's `[[id, name], …]`); junk gives an empty list. */
pub fn decode_list(encoded: &str) -> Vec<SharedMeme> {
    serde_json::from_str::<Vec<Vec<String>>>(encoded)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|entry| {
            let id = entry.first()?.clone();
            if !is_hex(&id, SHORT_ID_LEN) { return None; }
            let field = |i: usize| entry.get(i).cloned().unwrap_or_default();
            let hash = Some(field(3)).filter(|h| is_hex(h, HASH_LEN)).unwrap_or_default();
            Some(SharedMeme { id, name: field(1), kind: Kind::from_letter(&field(2)), hash })
        })
        .collect()
}

/** Packs previews (`key`, base64) into as few `kg1:thumbs:` messages as fit; one too big for a message is skipped. */
pub fn thumbs_messages(thumbs: &[(String, String)]) -> Vec<String> {
    let mut messages: Vec<String> = Vec::new();
    let mut current = String::new();
    for (key, data) in thumbs {
        let entry = format!("{key}:{data}");
        if THUMBS_PREFIX.len() + entry.len() > MESSAGE_MAX { continue; }
        // the `;` that joins it to the message so far
        let joined = usize::from(!current.is_empty());
        if THUMBS_PREFIX.len() + current.len() + joined + entry.len() > MESSAGE_MAX {
            messages.push(format!("{THUMBS_PREFIX}{}", std::mem::take(&mut current)));
        }
        if !current.is_empty() { current.push(';'); }
        current.push_str(&entry);
    }
    if !current.is_empty() { messages.push(format!("{THUMBS_PREFIX}{current}")); }
    messages
}

/** The previews in a `kg1:thumbs:` message, or `None` if it isn't one. Malformed entries are dropped. */
pub fn parse_thumbs(content: &str) -> Option<Vec<(String, String)>> {
    let body = content.strip_prefix(THUMBS_PREFIX)?;
    Some(
        body.split(';')
            .filter_map(|entry| {
                let (key, data) = entry.split_once(':')?;
                let (id, hash) = key.split_once('-')?;
                let base64_ok = !data.is_empty() && data.bytes().all(|b| b.is_ascii_alphanumeric() || b"+/=".contains(&b));
                (is_hex(id, SHORT_ID_LEN) && is_hex(hash, HASH_LEN) && base64_ok).then(|| (key.to_owned(), data.to_owned()))
            })
            .collect(),
    )
}

/** The preview keys a guest already holds, as its member metadata carries them (cut to the budget). */
pub fn encode_has(keys: &[String]) -> String {
    let mut out = String::new();
    for key in keys {
        if out.len() + key.len() + 1 > HAS_BUDGET { break; }
        if !out.is_empty() { out.push(','); }
        out.push_str(key);
    }
    out
}

pub fn decode_has(encoded: &str) -> Vec<String> { encoded.split(',').filter(|k| !k.is_empty()).map(str::to_owned).collect() }



#[cfg(test)]
mod tests {
    use super::*;

    fn source(name: &str, kind: Kind) -> ShareSource { ShareSource { id: Uuid::new_v4(), name: name.to_owned(), kind, hash: "1a2b".into() } }

    #[test]
    fn fire_messages_round_trip_and_junk_is_refused() {
        let id = Uuid::new_v4();
        let short = short_id(&id);
        assert_eq!(parse_fire(&fire_message(&short)), Some(short.as_str()));
        assert_eq!(parse_fire("hello"), None);
        assert_eq!(parse_fire("kg1:fire:1234567"), None);
        assert_eq!(parse_fire("kg1:fire:123456789"), None);
        assert_eq!(parse_fire("kg1:fire:ABCDEF12"), None);
        assert_eq!(parse_fire("kg2:fire:abcdef12"), None);
        assert_eq!(parse_fire("kg1:fire:abcdefgh"), None);
    }

    #[test]
    fn the_list_always_fits_the_budget() {
        let memes: Vec<ShareSource> = (0..50)
            .map(|i| source(&format!("Ñandú 🦤 \"meme\" número {i} con un nombre larguísimo de verdad"), Kind::Gif))
            .collect();
        let (encoded, kept) = encode_list(&memes);
        assert!(encoded.len() <= LIST_BUDGET);
        assert!(kept > 0 && kept < memes.len());
        let decoded = decode_list(&encoded);
        assert_eq!(decoded.len(), kept);
        assert!(decoded.iter().all(|m| m.name.chars().count() <= NAME_CHARS));
        assert_eq!(decoded[0].id, short_id(&memes[0].id));
        assert_eq!(decoded[0].kind, Kind::Gif);
        assert_eq!(decoded[0].thumb_key(), Some(format!("{}-1a2b", decoded[0].id)));
    }

    #[test]
    fn a_short_list_keeps_everything_in_order_and_old_lists_still_read() {
        let memes = vec![source("Saul", Kind::Video), source("  Party  ", Kind::Audio)];
        let (encoded, kept) = encode_list(&memes);
        assert_eq!(kept, 2);
        let decoded = decode_list(&encoded);
        let names: Vec<&str> = decoded.iter().map(|m| m.name.as_str()).collect();
        assert_eq!(names, ["Saul", "Party"]);
        assert_eq!(decoded[1].kind, Kind::Audio);
        assert!(decode_list("not json").is_empty());
        assert_eq!(encode_list(&[]), ("[]".to_owned(), 0));
        let old = decode_list(r#"[["abcdef12","Bruh"]]"#);
        assert_eq!((old[0].kind, old[0].thumb_key()), (Kind::Image, None));
    }

    #[test]
    fn thumbs_pack_into_messages_and_parse_back() {
        let data = "A".repeat(700);
        let thumbs: Vec<(String, String)> = (0..7).map(|i| (format!("{i:08x}-00ff"), data.clone())).collect();
        let messages = thumbs_messages(&thumbs);
        assert!(messages.iter().all(|m| m.len() <= MESSAGE_MAX));
        assert_eq!(messages.len(), 4); // two 715-char entries fit per message
        let back: Vec<(String, String)> = messages.iter().flat_map(|m| parse_thumbs(m).unwrap()).collect();
        assert_eq!(back, thumbs);
        assert!(thumbs_messages(&[("abcdef12-0000".into(), "A".repeat(MESSAGE_MAX))]).is_empty());
        assert_eq!(parse_thumbs("kg1:fire:abcdef12"), None);
        assert_eq!(parse_thumbs("kg1:thumbs:zz-00:AAAA;abcdef12-00ff:AA<>").unwrap(), Vec::new());
    }

    #[test]
    fn has_lists_fit_and_round_trip() {
        let keys: Vec<String> = (0..200).map(|i| format!("{i:08x}-abcd")).collect();
        let encoded = encode_has(&keys);
        assert!(encoded.len() <= HAS_BUDGET);
        let back = decode_has(&encoded);
        assert!(!back.is_empty() && back.iter().all(|k| keys.contains(k)));
        assert!(decode_has("").is_empty());
        assert_eq!(preview_hash(b"same"), preview_hash(b"same"));
        assert_ne!(preview_hash(b"one"), preview_hash(b"two"));
    }
}
