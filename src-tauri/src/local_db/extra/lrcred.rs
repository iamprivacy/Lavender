//! lrc.red, the step of the extra-source ladder after Apple Music.
//!
//! A public lyrics site with a documented, keyless JSON API (lrc.red/api;
//! recorded responses in `tests/fixtures/lrcred/`):
//!
//! - `GET /search.json?q=<query>` gives `hits[]` with `isrc`, `title`,
//!   `artist`, `album` and `duration`, the length in seconds with
//!   milliseconds. The search is fuzzy (a query for one song also offers
//!   tribute and live uploads), so every hit goes through the matcher; a
//!   nonsense query answers with no hits.
//! - `GET /s/<ISRC>.ttml` gives the lyrics as TTML in Apple Music's dialect
//!   (`super::super::word_sync::ttml`): timed spans per word where the site
//!   has them, timed lines otherwise, and untimed lines for a song it has no
//!   timing for (`timing="None"`), which are plain lyrics. An unknown ISRC
//!   answers 404, read here as "no lyrics", not as trouble with the site.
//!
//! lrc.red's API asks every app for a User-Agent with a link and an email
//! address to reach its maintainer (bulk traffic without one may be blocked),
//! so this client alone adds `CONTACT` to the fork's user agent. It names
//! the app, never the user, and is the same for every install.
//!
//! The requests carry that user agent and the site as referer and are
//! capped at one search plus three lyric fetches per track. The ISRC goes
//! into the URL path, so one that is not plain letters and digits is never
//! asked for. As with the other sources, a track is never marked
//! instrumental from here.

use std::sync::LazyLock;
use std::time::Duration;

use serde::Deserialize;

use super::lrc::{self, Lyrics};
use super::{first_answer, pick, Candidate, ExtraNote, ExtraSource, HttpStatus, MatchRule};
use crate::local_db::tolerant::{Matcher, TrackRequest};
use crate::local_db::word_sync::{lyricsfile, ttml};
use crate::lrclib::get::RawResponse;

pub const SEARCH_URL: &str = "https://lrc.red/search.json";
pub const LYRICS_BASE: &str = "https://lrc.red/s/";
const REFERER: &str = "https://lrc.red/";
/// Where lrc.red can reach Lavender's maintainer.
pub const CONTACT: &str = "lavender@iamprivacy.me";
/// Lyric fetches per track, best candidates first.
pub const LYRIC_FETCH_LIMIT: usize = 3;

#[derive(Debug, Deserialize)]
struct SearchResponse {
    #[serde(default, deserialize_with = "super::lenient_list")]
    hits: Vec<Hit>,
}

#[derive(Debug, Deserialize)]
pub struct Hit {
    pub isrc: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub artist: String,
    #[serde(default, deserialize_with = "super::lenient_option")]
    pub album: Option<String>,
    /// Seconds.
    #[serde(default, deserialize_with = "super::lenient_option")]
    pub duration: Option<f64>,
}

impl Hit {
    pub fn candidate(&self) -> Candidate {
        Candidate {
            id: self.isrc.clone(),
            name: self.title.clone(),
            artist_name: self.artist.trim().to_owned(),
            album_name: self
                .album
                .as_ref()
                .map(|album| album.trim().to_owned())
                .filter(|name| !name.is_empty()),
            duration: self.duration.unwrap_or(0.0),
            edition: None,
        }
    }
}

/// An ISRC is twelve letters and digits; anything else is not put into a URL.
pub fn valid_isrc(isrc: &str) -> bool {
    (1..=20).contains(&isrc.len()) && isrc.bytes().all(|byte| byte.is_ascii_alphanumeric())
}

/// The hits of a search answer, without those whose ISRC is not usable.
pub fn parse_search(json: &str) -> anyhow::Result<Vec<Hit>> {
    let response: SearchResponse = serde_json::from_str(json)?;
    Ok(response
        .hits
        .into_iter()
        .filter(|hit| valid_isrc(&hit.isrc))
        .collect())
}

/// Reads a TTML answer for `candidate`: synced lyrics when it has timed
/// lines, else its untimed lines as plain lyrics when those are accepted.
pub fn answer(
    xml: &str,
    candidate: &Candidate,
    rule: MatchRule,
    album_matched: bool,
    allow_plain: bool,
) -> Option<(RawResponse, ExtraNote)> {
    let note = |plain, word_synced| ExtraNote {
        source: ExtraSource::LrcRed,
        rule,
        album_matched,
        plain,
        word_synced,
        masked: false,
        timing: None,
    };
    if let Some(lines) = ttml::lines(xml) {
        let raw = lyricsfile::to_response(&lines, candidate)?;
        return Some((raw, note(false, lyricsfile::has_words(&lines))));
    }
    if !allow_plain {
        return None;
    }
    let text = ttml::plain(xml)?;
    Some((
        lrc::to_response(Lyrics::Plain(text), candidate),
        note(true, false),
    ))
}

/// The fork's user agent with `CONTACT` added inside its parentheses.
pub fn user_agent() -> String {
    let base = crate::local_db::dumps::user_agent();
    format!("{}; {CONTACT})", base.trim_end_matches(')'))
}

static CLIENT: LazyLock<Result<reqwest::Client, String>> = LazyLock::new(|| {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(10))
        .user_agent(user_agent())
        .build()
        .map_err(|error| error.to_string())
});

async fn fetch(url: reqwest::Url) -> anyhow::Result<String> {
    super::pace(ExtraSource::LrcRed).await;
    super::fetch_bounded(&CLIENT, url, REFERER).await
}

/// Searches for `query` (see `super::search_query`); the first page only.
pub async fn search(query: &str) -> anyhow::Result<Vec<Hit>> {
    let url = reqwest::Url::parse_with_params(SEARCH_URL, &[("q", query)])?;
    parse_search(&fetch(url).await?)
}

/// The TTML for `isrc`, or `None` when the site has no lyrics for it (404).
pub async fn lyrics(isrc: &str) -> anyhow::Result<Option<String>> {
    if !valid_isrc(isrc) {
        anyhow::bail!("not an ISRC: {isrc:?}");
    }
    let url = reqwest::Url::parse(&format!("{LYRICS_BASE}{isrc}.ttml"))?;
    match fetch(url).await {
        Ok(xml) => Ok(Some(xml)),
        Err(error)
            if error
                .downcast_ref::<HttpStatus>()
                .is_some_and(|status| status.0 == reqwest::StatusCode::NOT_FOUND) =>
        {
            Ok(None)
        }
        Err(error) => Err(error),
    }
}

/// One search, then the lyrics of the best verified candidates until one has
/// usable lyrics. `Ok(None)` is an honest miss; `Err` is trouble talking to
/// the site (the search, or every lyric fetch).
pub async fn lookup(
    request: &TrackRequest<'_>,
    matcher: &Matcher,
    allow_plain: bool,
) -> anyhow::Result<Option<(RawResponse, ExtraNote)>> {
    let hits = search(&super::search_query(request.title, matcher)).await?;
    let candidates = hits.iter().map(Hit::candidate).collect();
    first_answer(
        pick(matcher, candidates),
        LYRIC_FETCH_LIMIT,
        matcher.edition(),
        |isrc: String| async move { lyrics(&isrc).await },
        |xml: &Option<String>, candidate, rule, album_matched| {
            answer(xml.as_deref()?, candidate, rule, album_matched, allow_plain)
        },
    )
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    const SEARCH_HELLO: &str = include_str!("../../../tests/fixtures/lrcred/search_hello.json");
    const SEARCH_DRAGONFLIES: &str =
        include_str!("../../../tests/fixtures/lrcred/search_dragonflies.json");
    const SEARCH_NONSENSE: &str =
        include_str!("../../../tests/fixtures/lrcred/search_nonsense.json");
    const HELLO: &str = include_str!("../../../tests/fixtures/lrcred/hello.ttml");
    const DRAGONFLIES: &str = include_str!("../../../tests/fixtures/lrcred/dragonflies.ttml");

    fn hello() -> TrackRequest<'static> {
        TrackRequest {
            title: "Hello",
            artist: "Adele",
            album: "25",
            album_artist: None,
            duration: 295.5,
            edition: Default::default(),
        }
    }

    fn dragonflies() -> TrackRequest<'static> {
        TrackRequest {
            title: "Dragonflies",
            artist: "Lifehouse",
            album: "Dragonflies",
            album_artist: None,
            duration: 244.7,
            edition: Default::default(),
        }
    }

    #[test]
    fn the_user_agent_names_the_app_its_link_and_a_contact() {
        let agent = user_agent();
        assert!(agent.starts_with("Lavender v"), "{agent}");
        assert!(
            agent.ends_with("(https://github.com/iamprivacy/Lavender; lavender@iamprivacy.me)"),
            "{agent}"
        );
    }

    #[test]
    fn search_answers_parse_into_candidates() {
        let hits = parse_search(SEARCH_HELLO).unwrap();
        assert_eq!(hits.len(), 24);
        let first = hits[0].candidate();
        assert_eq!(first.id, "GBBKS1500214");
        assert_eq!(first.name, "Hello");
        assert_eq!(first.artist_name, "Adele");
        assert_eq!(first.album_name.as_deref(), Some("25"));
        assert!((first.duration - 295.502).abs() < 1e-9);
        assert!(parse_search(SEARCH_NONSENSE).unwrap().is_empty());
        assert!(parse_search(r#"{"hits":null}"#).unwrap().is_empty());
        assert!(parse_search("not json").is_err());
    }

    #[test]
    fn odd_hits_and_unsafe_isrcs_are_skipped() {
        let json = r#"{"hits":[
            {"isrc":"GBBKS1500214","title":"Hello","artist":"Adele","duration":295.5},
            {"isrc":"../../etc","title":"Hello","artist":"Adele","duration":295.5},
            {"isrc":"","title":"Hello"},
            {"title":"No ISRC"},
            {"isrc":"USABC1234567","album":7,"duration":"295"}
        ]}"#;
        let ids: Vec<String> = parse_search(json)
            .unwrap()
            .into_iter()
            .map(|hit| hit.isrc)
            .collect();
        assert_eq!(ids, vec!["GBBKS1500214", "USABC1234567"]);
        assert!(!valid_isrc("GB/BKS1500214") && !valid_isrc("GBBKS1500214.ttml"));
    }

    #[test]
    fn the_album_recording_is_picked_and_tributes_refused() {
        let hits = parse_search(SEARCH_HELLO).unwrap();
        let matcher = Matcher::new(&hello()).unwrap();
        let picked = pick(&matcher, hits.iter().map(Hit::candidate).collect());
        let ids: Vec<&str> = picked
            .iter()
            .map(|(candidate, _, _)| candidate.id.as_str())
            .collect();
        assert_eq!(
            ids,
            vec!["GBBKS1500214"],
            "tribute acts and covers are refused"
        );
        assert_eq!(picked[0].1, MatchRule::FullArtist);
        assert!(picked[0].2, "the album matches too");

        let off = Matcher::new(&TrackRequest {
            duration: 280.0,
            ..hello()
        })
        .unwrap();
        assert!(
            pick(&off, hits.iter().map(Hit::candidate).collect()).is_empty(),
            "15 s off"
        );
    }

    #[test]
    fn word_synced_ttml_gives_a_lyricsfile() {
        let hits = parse_search(SEARCH_HELLO).unwrap();
        let candidate = hits[0].candidate();
        let (raw, note) = answer(HELLO, &candidate, MatchRule::FullArtist, true, false).unwrap();
        assert!(raw.has_word_sync);
        assert!(raw
            .lyricsfile
            .as_deref()
            .is_some_and(|file| file.contains("words:")));
        let synced = raw.synced_lyrics.unwrap();
        assert_eq!(synced.lines().count(), 3);
        assert!(synced.starts_with("[00:06.04] Hello, it's me"), "{synced}");
        assert_eq!(raw.album_name.as_deref(), Some("25"));
        assert_eq!(
            note.text(),
            "lrcred: same artist, title or album written differently; word-synced"
        );
    }

    #[test]
    fn untimed_ttml_is_plain_lyrics_only_with_the_switch() {
        let hits = parse_search(SEARCH_DRAGONFLIES).unwrap();
        let matcher = Matcher::new(&dragonflies()).unwrap();
        let picked = pick(&matcher, hits.iter().map(Hit::candidate).collect());
        assert_eq!(picked.len(), 1, "the EP release of the same recording");
        let (candidate, rule, album_matched) = &picked[0];
        assert!(answer(DRAGONFLIES, candidate, *rule, *album_matched, false).is_none());
        let (raw, note) = answer(DRAGONFLIES, candidate, *rule, *album_matched, true).unwrap();
        assert_eq!(
            raw.plain_lyrics.as_deref(),
            Some(
                "We split the world in half\nClose our eyes and breathe\nFall in the silver lining"
            )
        );
        assert!(raw.synced_lyrics.is_none() && raw.lyricsfile.is_none());
        assert!(note.plain && !note.word_synced);
    }

    #[test]
    fn a_ttml_without_lines_is_no_answer() {
        let candidate = parse_search(SEARCH_HELLO).unwrap()[0].candidate();
        assert!(answer(
            "<tt><body></body></tt>",
            &candidate,
            MatchRule::FullArtist,
            true,
            true
        )
        .is_none());
        assert!(answer("not xml", &candidate, MatchRule::FullArtist, true, true).is_none());
    }

    /// Talks to lrc.red. Run by hand: `cargo test -- --ignored lrcred`.
    #[test]
    #[ignore]
    fn lrcred_hello_is_reachable() {
        let runtime = tokio::runtime::Runtime::new().unwrap();
        let (hit, missing) = runtime.block_on(async {
            let request = hello();
            let matcher = Matcher::new(&request).unwrap();
            (
                lookup(&request, &matcher, false).await,
                lyrics("ZZZZ00000000").await,
            )
        });
        let (raw, note) = hit.unwrap().expect("lrc.red has Hello by Adele");
        assert!(raw.has_word_sync && raw.synced_lyrics.unwrap().lines().count() > 20);
        assert_eq!(note.source, ExtraSource::LrcRed);
        assert!(
            missing.unwrap().is_none(),
            "an unknown ISRC is no lyrics, not trouble"
        );
    }
}
