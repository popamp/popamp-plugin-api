//! The calls between Popamp and its plug-ins, shared by the player and by
//! plug-ins written in Rust so both sides are checked by the compiler.
//!
//! A plug-in is an [Extism](https://extism.org) module. Every call passes
//! JSON: the input is the JSON of the type named at each call, and so is
//! the output. A call fails by returning an Extism error; its message is
//! shown in the title display.
//!
//! A `source` plug-in exports:
//!
//! | Export | Input | Output |
//! |---|---|---|
//! | [`calls::API_VERSION`] | none | [`Version`] |
//! | [`calls::EXPAND`] | a location (`String`) | `Option<Vec<Track>>`; `None` when it is one track |
//! | [`calls::DESCRIBE`] | a location | `Option<TrackMeta>`; `None` when it has none to give |
//! | [`calls::OPEN`] | a location | [`Play`] |
//!
//! Which locations a source takes is written in its manifest, so the
//! player can tell without calling it; a source always takes the
//! locations that start with its id and a colon (`radio:jazz/96064`).
//!
//! A source with a `[library]` table in its manifest (API 2.0) is a
//! catalog: an entry of its own in the library's tree, like the folders,
//! which also exports:
//!
//! | Export | Input | Output |
//! |---|---|---|
//! | [`calls::BROWSE`] | [`Browse`] | [`Contents`] |
//!
//! `browse` of the empty node is the top of the catalog. Its contents are
//! folders and tracks; a folder whose `contents` are there is already
//! opened, so a catalog can give its whole tree in one answer (it is
//! asked to, with `whole`, when the user ticked that), and otherwise
//! gives one level and is asked for a folder's when the user opens it.
//! Long contents come in parts: `more` names where the next part
//! starts, and comes back in the next `browse` of the same node. Its
//! tracks play through `open`, like any of the source's.
//!
//! A `dsp` plug-in changes the decoded sound, block by block, and exports:
//!
//! | Export | Input | Output |
//! |---|---|---|
//! | [`calls::API_VERSION`] | none | [`Version`] |
//! | [`calls::RESET`] | [`Format`] | none |
//! | [`calls::PROCESS`] | a block, raw bytes | the block changed, raw bytes |
//!
//! `reset` comes before the first block and again when a track starts,
//! the position jumps or the rate changes: whatever the plug-in keeps
//! from earlier blocks (a filter's state, a delay line) starts afresh.
//! A block is interleaved stereo 32-bit float samples, little-endian, of
//! any length; the answer must be as long. Blocks are not JSON, and
//! `process` must be quick: one that takes longer than half the block's
//! playing time is played unchanged, and so is one that fails.
//!
//! A `visual` plug-in draws to the sound with its own WGSL shaders, may
//! ask for no permissions, and exports:
//!
//! | Export | Input | Output |
//! |---|---|---|
//! | [`calls::API_VERSION`] | none | [`Version`] |
//! | [`calls::SCENE`] | none | the scene, JSON |
//! | [`calls::FRAME`] | the frame's numbers, raw bytes | the scene's `data_bytes` bytes, raw |
//!
//! The plug-in says what to draw and the player makes every GPU call; the
//! scene's fields and the shaders' bindings are in Popamp's
//! `docs/plugins.md`. `frame` is needed only by a scene with `data_bytes`
//! above 0, and is called once per frame. Its input is 32-bit
//! little-endian floats: `time`, `dt`, `width`, `height`, 1024 samples of
//! the wave, then 512 spectrum levels from 0 (silence) to 1 (full scale).
//!
//! A `decoder` plug-in (API 1.1) plays local files of the extensions its
//! manifest lists, may ask for no permissions, and exports:
//!
//! | Export | Input | Output |
//! |---|---|---|
//! | [`calls::API_VERSION`] | none | [`Version`] |
//! | [`calls::OPEN_FILE`] | [`FileInfo`] | [`Stream`] |
//! | [`calls::DECODE`] | none | the next block, raw bytes; none at the end |
//! | [`calls::SEEK`] | the position in ms (`u64`) | the position reached (`u64`) |
//!
//! The plug-in reads the one file it was given through [`host::INPUT`],
//! and no other. Each file played has an instance of its own, so the
//! plug-in may keep the open file's state in statics; `open_file` comes
//! first, and an instance that only describes a file gets nothing more.
//! A block is interleaved stereo 32-bit float samples, little-endian, at
//! the stream's `rate`, of any length; an empty one ends the track.
//!
//! A `broadcast` plug-in (API 1.2) sends what the player plays to a
//! server, such as an internet radio station, and exports:
//!
//! | Export | Input | Output |
//! |---|---|---|
//! | [`calls::API_VERSION`] | none | [`Version`] |
//! | [`calls::START`] | none | none |
//! | [`calls::FEED`] | a [`Feed`], raw bytes | none |
//! | [`calls::TRACK`] | the new track's [`TrackMeta`] | none |
//! | [`calls::STOP`] | none | none |
//!
//! `start` comes when the user turns it on and `stop` when it is turned
//! off; a `start` that fails shows its error and stays off. Between them
//! `feed` brings what the player plays, after the equalizer and the `dsp`
//! plug-ins and before the volume, at the rate of the track: it changes
//! from track to track. While the player is stopped or paused it brings
//! silence at the same pace, so the server is never left without data.
//! `track` comes with every new track. All of these run on a thread of
//! their own, which the player never waits for.
//!
//! It reaches its server through [`host::STREAM_OPEN`] and the other
//! `stream` functions, at an address the user allowed, and may keep a
//! little data between runs with [`host::STATE_GET`] and
//! [`host::STATE_SET`].
//!
//! A `panel` plug-in (API 1.3) listens to what the player does and shows
//! what it found in a panel the player draws. It names the events it
//! wants in its manifest (`[events] listen`, see [`Event`]), and exports
//! a handler for each, plus `on_load` and `on_timer` if it wants them:
//!
//! | Export | Input | When |
//! |---|---|---|
//! | [`calls::API_VERSION`] | none | [`Version`] |
//! | [`calls::ON_LOAD`] | none | once, after it is turned on or its settings change |
//! | [`calls::ON_TRACK`] | [`NowPlaying`] | a new track is heard, and once on load if one plays |
//! | [`calls::ON_STATE`] | [`StateChange`] | play, pause, stop |
//! | [`calls::ON_SEEK`] | [`Seek`] | the user moved the position |
//! | [`calls::ON_TIMER`] | [`Timer`] | a timer it set with [`host::TIMER`] ran out |
//! | [`calls::ON_COMMAND`] | [`PanelCommand`] | a button of its panel bound to `plugin:<command>` was pressed |
//!
//! None of them answers anything. They run one at a time on a thread of
//! the plug-in's own, and a plug-in keeps what it needs in its own memory
//! between them. Of each kind only the newest waits: three skips in a row
//! bring one `on_track`, for the last track. What a handler shows goes
//! out with [`host::PUBLISH`] and is shown when it returns, unless the
//! track changed meanwhile: then it is dropped, so a slow site never puts
//! the last song's words over this one's.
//!
//! A panel plug-in that names `beside = ["lrc"]` among its permissions
//! may keep what it found in a file beside the track, named after it
//! (`Song.lrc` beside `Song.flac`), so it need not search for it again:
//! [`host::BESIDE_READ`] reads that file and [`host::BESIDE_WRITE`]
//! writes it. Only the kinds of [`BESIDE_KINDS`] may be written, only for
//! a track that is a local file, and only for the track the plug-in heard
//! last: a slow site never writes the last song's words beside this one.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;
use std::str::FromStr;

/// The API version this crate describes.
pub const VERSION: Version = Version { major: 2, minor: 0 };

/// Names of the functions a plug-in exports.
pub mod calls {
    pub const API_VERSION: &str = "api_version";
    pub const EXPAND: &str = "expand";
    pub const DESCRIBE: &str = "describe";
    pub const OPEN: &str = "open";
    pub const BROWSE: &str = "browse";
    pub const RESET: &str = "reset";
    pub const PROCESS: &str = "process";
    pub const SCENE: &str = "scene";
    pub const FRAME: &str = "frame";
    pub const OPEN_FILE: &str = "open_file";
    pub const DECODE: &str = "decode";
    pub const SEEK: &str = "seek";
    pub const START: &str = "start";
    pub const FEED: &str = "feed";
    pub const TRACK: &str = "track";
    pub const STOP: &str = "stop";
    pub const ON_LOAD: &str = "on_load";
    pub const ON_TRACK: &str = "on_track";
    pub const ON_STATE: &str = "on_state";
    pub const ON_SEEK: &str = "on_seek";
    pub const ON_TIMER: &str = "on_timer";
    pub const ON_COMMAND: &str = "on_command";
}

/// Names of the functions the player gives plug-ins.
pub mod host {
    /// Runs a command written in the manifest's `exec`:
    /// [`super::ExecRequest`] in, [`super::ExecOutput`] out.
    pub const EXEC: &str = "popamp_exec";
    /// The time now, as milliseconds since 1970-01-01 UTC: no input, a
    /// `u64` out. Plug-ins have no clock of their own.
    pub const NOW: &str = "popamp_now";
    /// An HTTP(S) request to an address of the manifest's `net`:
    /// [`super::HttpRequest`] in, [`super::HttpResponse`] out.
    pub const HTTP: &str = "popamp_http";
    /// What a folder holds: its path as a `String` in, [`super::Listing`]
    /// out. An empty path lists the folders the user allowed.
    pub const LIST: &str = "popamp_list";
    /// A piece of a file in those folders: [`super::ReadRequest`] in,
    /// [`super::FileData`] out.
    pub const READ: &str = "popamp_read";
    /// A piece of the file a decoder plays: [`super::Range`] in, its
    /// bytes out, raw, fewer at the end of the file. Only for `decoder`
    /// plug-ins; for any other, or a file that cannot be read, the call
    /// fails.
    pub const INPUT: &str = "popamp_input";
    /// A connection to a server the user allowed under the manifest's
    /// `stream`: [`super::StreamOpen`] in, [`super::Opened`] out. Only for
    /// `broadcast` plug-ins. It answers at once and connects in the
    /// background: writes are kept meanwhile, and a server that cannot be
    /// reached comes as the error of a later write or read.
    pub const STREAM_OPEN: &str = "popamp_stream_open";
    /// Sends on a connection: the handle as 4 bytes, little-endian, then
    /// the data, raw; [`super::Sent`] out. It never waits: the player
    /// keeps up to 96 KiB (2 s at 384 kbps) and takes less when that is full.
    pub const STREAM_WRITE: &str = "popamp_stream_write";
    /// What the server sent since the last read: the handle (`u32`) in,
    /// [`super::Received`] out, at most 64 KiB. It never waits.
    pub const STREAM_READ: &str = "popamp_stream_read";
    /// Closes a connection: the handle (`u32`) in, none out.
    pub const STREAM_CLOSE: &str = "popamp_stream_close";
    /// What the plug-in kept with [`STATE_SET`]: none in, that JSON out;
    /// `{}` when it kept nothing.
    pub const STATE_GET: &str = "popamp_state_get";
    /// Keeps any JSON value until the next run: the value in, none out. At
    /// most [`super::STATE_MAX`] bytes; a longer one fails the call and
    /// what was kept stays.
    pub const STATE_SET: &str = "popamp_state_set";
    /// Ends the station once the call that asks returns: why, as a
    /// `String`, in; none out. The player shows why to the user. It is not
    /// a failure, so the plug-in stays on: a server that hangs up or
    /// refuses the password ends the broadcast this way. Only for
    /// `broadcast` plug-ins; for any other the call fails.
    pub const OFF_AIR: &str = "popamp_off_air";
    /// Sets what the plug-in shows: [`super::Publish`] in,
    /// [`super::Done`] out. Kept until the handler returns and shown then;
    /// a later publish in the same call overrides an earlier one word by
    /// word. A text longer than [`super::TEXT_MAX`] characters, more than
    /// [`super::LINES_MAX`] lines or a value outside 0.0 to 1.0 is refused
    /// whole, saying which, and the plug-in may go on. Only during a
    /// handler of a panel plug-in.
    pub const PUBLISH: &str = "popamp_publish";
    /// Sets a timer: [`super::SetTimer`] in, [`super::Done`] out. A timer
    /// with the same id is replaced. At least [`super::TIMER_MIN_MS`], and
    /// only for a plug-in that exports [`super::calls::ON_TIMER`].
    pub const TIMER: &str = "popamp_timer";
    /// Cancels a timer: [`super::Timer`] in, [`super::Done`] out; no
    /// timer, no harm.
    pub const CANCEL_TIMER: &str = "popamp_cancel_timer";
    /// The file of a kind beside a track: [`super::Beside`] in,
    /// [`super::BesideText`] out, with no text when there is none. Only
    /// for a panel plug-in whose manifest names that kind under `beside`.
    pub const BESIDE_READ: &str = "popamp_beside_read";
    /// Writes the file of a kind beside a track, in place of what it held:
    /// [`super::BesideWrite`] in, [`super::Done`] out. At most
    /// [`super::BESIDE_MAX`] bytes, and only by the rules of `BESIDE_READ`.
    pub const BESIDE_WRITE: &str = "popamp_beside_write";
}

/// The most bytes of JSON [`host::STATE_SET`] keeps.
pub const STATE_MAX: usize = 256 * 1024;

/// Keys of the plug-in configuration the player sets, besides the
/// plug-in's own settings (keyed as in its manifest).
pub mod config {
    /// The user's HTTP proxy, `[user:pass@]host:port`; empty for none.
    pub const PROXY: &str = "popamp.proxy";
}

/// `MAJOR.MINOR`. Minor versions only add calls or optional fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Version {
    pub major: u16,
    pub minor: u16,
}

impl Version {
    /// True when a player of this version loads a plug-in built for `plugin`.
    pub fn loads(self, plugin: Version) -> bool {
        self.major == plugin.major && plugin.minor <= self.minor
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}", self.major, self.minor)
    }
}

impl FromStr for Version {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, String> {
        let bad = || format!("bad API version {s:?}, expected MAJOR.MINOR");
        let (major, minor) = s.split_once('.').ok_or_else(bad)?;
        Ok(Version { major: major.parse().map_err(|_| bad())?, minor: minor.parse().map_err(|_| bad())? })
    }
}

impl Serialize for Version {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for Version {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        String::deserialize(d)?.parse().map_err(serde::de::Error::custom)
    }
}

/// What the blocks a `dsp` plug-in gets next are like.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Format {
    /// Frames per second. There are always two channels.
    pub rate: u32,
}

/// Reads a block of [`calls::PROCESS`]; trailing bytes short of a sample
/// are dropped.
pub fn samples_of(bytes: &[u8]) -> Vec<f32> {
    bytes.as_chunks::<4>().0.iter().map(|b| f32::from_le_bytes(*b)).collect()
}

/// Writes a block of [`calls::PROCESS`].
pub fn bytes_of(samples: &[f32]) -> Vec<u8> {
    samples.iter().flat_map(|s| s.to_le_bytes()).collect()
}

/// One track: where it is, and its tags. As a line of the library file,
/// and as `expand` and a catalog's `browse` give tracks.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Track {
    pub location: String,
    #[serde(flatten)]
    pub meta: TrackMeta,
}

/// A track's tags and what reading it measured. Saved under the names
/// Vorbis comments and MusicBrainz Picard give them (`albumartist`,
/// `tracknumber`, `date`...), plus a few of Popamp's own (`length_ms`,
/// `bitrate` in kbit/s); a value that is not there is not written. Any
/// other key, such as one a plug-in sends, is kept in `extra` as it came.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TrackMeta {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub artist: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub album: Option<String>,
    #[serde(rename = "albumartist", skip_serializing_if = "Option::is_none")]
    pub album_artist: Option<String>,
    #[serde(rename = "date", skip_serializing_if = "Option::is_none")]
    pub year: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub genre: Option<String>,
    /// `3` or `3/12`.
    #[serde(rename = "tracknumber", skip_serializing_if = "Option::is_none")]
    pub track: Option<String>,
    /// `1` or `1/2`.
    #[serde(rename = "discnumber", skip_serializing_if = "Option::is_none")]
    pub disc: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub composer: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub length_ms: Option<u64>,
    #[serde(rename = "bitrate", skip_serializing_if = "Option::is_none")]
    pub bitrate_kbps: Option<u32>,
    #[serde(rename = "samplerate", skip_serializing_if = "Option::is_none")]
    pub sample_rate: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channels: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub codec: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub replaygain_track_gain: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub replaygain_album_gain: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub replaygain_track_peak: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub replaygain_album_peak: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bpm: Option<String>,
    #[serde(rename = "originaldate", skip_serializing_if = "Option::is_none")]
    pub original_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub grouping: Option<String>,
    #[serde(rename = "musicbrainz_trackid", skip_serializing_if = "Option::is_none")]
    pub musicbrainz_track_id: Option<String>,
    #[serde(rename = "bitspersample", skip_serializing_if = "Option::is_none")]
    pub bits_per_sample: Option<u32>,
    /// Every other key, as it came.
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// Input of [`calls::BROWSE`].
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Browse {
    /// The folder's `id`; empty for the top of the catalog.
    pub node: String,
    /// The whole tree under it, every folder opened.
    pub whole: bool,
    /// Where the part to give starts, as the last part's `more` said.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub more: Option<String>,
}

/// Output of [`calls::BROWSE`]: what a folder of a catalog holds.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Contents {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub folders: Vec<Folder>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tracks: Vec<Track>,
    /// There is more of it: what to ask for the next part with.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub more: Option<String>,
}

/// A folder of a catalog.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Folder {
    /// What to `browse` for its contents; unique in the catalog.
    pub id: String,
    pub title: String,
    /// What it holds, when it is given already.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contents: Option<Contents>,
}

/// How the player plays a track; the plug-in never handles audio.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
// One answer per track opened: its size does not matter, and a box would
// only make plug-ins harder to write.
#[allow(clippy::large_enum_variant)]
#[serde(tag = "kind", rename_all = "lowercase", deny_unknown_fields)]
pub enum Play {
    /// The player opens the URL like any HTTP stream, sending `headers`
    /// (a token a server wants, say).
    Http {
        url: String,
        #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
        headers: BTreeMap<String, String>,
    },
    /// The player runs the manifest's `command` with these values and
    /// plays what it writes to standard output: interleaved stereo 32-bit
    /// float samples, little-endian, at `rate`. A `{start}` in the command
    /// is the position, when the track opens and on every seek; it is
    /// there only if the track is `seekable`.
    Pipe {
        command: String,
        #[serde(default)]
        vars: BTreeMap<String, String>,
        rate: u32,
        seekable: bool,
        #[serde(default)]
        tags: TrackMeta,
    },
}

impl Play {
    /// A stream at `url`, asked for with no headers of the plug-in's.
    pub fn http(url: impl Into<String>) -> Play {
        Play::Http { url: url.into(), headers: BTreeMap::new() }
    }
}

/// Input of [`host::EXEC`]. Standard input is closed.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExecRequest {
    /// The `id` of a command in the manifest's `exec`.
    pub command: String,
    /// The values of the command's variables. One left out drops the part
    /// of the command it is in, if the manifest made that part optional.
    #[serde(default)]
    pub vars: BTreeMap<String, String>,
}

/// Output of [`host::EXEC`]. A command the manifest does not have, or a
/// value its variable's type refuses, fails the call itself.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExecOutput {
    /// Why the program did not run to its end: not found, or stopped
    /// because the call's time was up. The other fields are empty then.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// The exit code; `None` when the program was killed by a signal.
    pub status: Option<i32>,
    /// Standard output and error, as text (invalid UTF-8 is replaced).
    pub stdout: String,
    pub stderr: String,
}

/// Input of [`host::HTTP`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HttpRequest {
    pub method: String,
    /// `https://` or `http://`, at an address the manifest lists and the
    /// user left ticked. A port other than the usual one must be listed too.
    pub url: String,
    #[serde(default)]
    pub headers: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
}

/// Output of [`host::HTTP`]. A redirect is not followed: it comes back as
/// it is, and going there is a new request, to an address that is listed.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HttpResponse {
    /// Why there is no answer: the host is not allowed, no connection, an
    /// answer too long. The other fields are empty then.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    pub status: u16,
    /// Names in lowercase.
    #[serde(default)]
    pub headers: BTreeMap<String, String>,
    /// As text (invalid UTF-8 is replaced).
    #[serde(default)]
    pub body: String,
}

/// Output of [`host::LIST`].
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Listing {
    /// Why the folder cannot be listed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// Only what the plug-in may open.
    #[serde(default)]
    pub entries: Vec<Entry>,
}

/// A file or folder of a [`Listing`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub path: String,
    pub folder: bool,
    /// In bytes; 0 for a folder.
    pub size: u64,
}

/// Input of [`host::READ`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReadRequest {
    pub path: String,
    #[serde(default)]
    pub offset: u64,
    /// At most 1 MiB comes back, however many are asked for.
    pub length: u32,
}

/// Output of [`host::READ`]; less than was asked for at the end of a file.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FileData {
    /// Why the file cannot be read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(default)]
    pub data: Vec<u8>,
}

/// Input of [`calls::OPEN_FILE`]: the file to play, read through
/// [`host::INPUT`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FileInfo {
    /// Lowercase, without the dot: one of the manifest's extensions.
    pub extension: String,
    /// In bytes.
    pub size: u64,
}

/// Output of [`calls::OPEN_FILE`].
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stream {
    /// Frames per second of the blocks [`calls::DECODE`] gives.
    pub rate: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub length_ms: Option<u64>,
    /// True when [`calls::SEEK`] works.
    #[serde(default)]
    pub seekable: bool,
    /// The file's tags and properties: `channels` and `sample_rate` as the
    /// file has them, `codec` as the player shows it.
    #[serde(default)]
    pub tags: TrackMeta,
}

/// Input of [`host::INPUT`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Range {
    pub offset: u64,
    /// At most 1 MiB comes back, however many are asked for.
    pub length: u32,
}

/// Input of [`calls::FEED`]: blocks of the same length, interleaved
/// stereo 32-bit float samples.
///
/// As bytes: three 32-bit little-endian numbers, the rate, the frames of
/// each block and a mask of the blocks that follow (bit 0 the music),
/// then those blocks in the order of their bits, samples little-endian.
/// A later version may add blocks; the player sends only the blocks a
/// plug-in's API version knows.
#[derive(Debug, Clone, PartialEq)]
pub struct Feed {
    /// Frames per second; it changes from track to track.
    pub rate: u32,
    /// What the player plays, or silence while it is stopped or paused.
    pub music: Vec<f32>,
}

impl Feed {
    const MUSIC: u32 = 1;

    pub fn to_bytes(&self) -> Vec<u8> {
        let frames = (self.music.len() / 2) as u32;
        let mut out = Vec::with_capacity(12 + self.music.len() * 4);
        for n in [self.rate, frames, Self::MUSIC] {
            out.extend(n.to_le_bytes());
        }
        out.extend(bytes_of(&self.music[..frames as usize * 2]));
        out
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Feed, String> {
        let (head, rest) = bytes.split_at_checked(12).ok_or("a feed is shorter than its header")?;
        let [rate, frames, mask] = [0, 4, 8].map(|i| u32::from_le_bytes(head[i..i + 4].try_into().unwrap()));
        if mask & Self::MUSIC == 0 {
            return Err(format!("a feed without music (blocks {mask:#x})"));
        }
        let len = frames as usize * 8;
        let music = rest.get(..len).ok_or("a feed is shorter than its blocks")?;
        Ok(Feed { rate, music: samples_of(music) })
    }
}

/// Input of [`host::STREAM_OPEN`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StreamOpen {
    /// `host:port`, allowed by the user under the manifest's `stream`.
    pub address: String,
    /// True for TLS, with the server's certificate checked.
    #[serde(default)]
    pub tls: bool,
}

/// Output of [`host::STREAM_OPEN`].
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Opened {
    /// Why there is no connection: the address is not allowed, the server
    /// does not answer. `handle` is 0 then.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(default)]
    pub handle: u32,
}

/// Output of [`host::PUBLISH`], [`host::TIMER`], [`host::CANCEL_TIMER`]
/// and [`host::BESIDE_WRITE`].
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Done {
    /// Why nothing was done.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/// Output of [`host::STREAM_WRITE`].
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sent {
    /// Why the connection is gone; it takes nothing more, and is closed
    /// with [`host::STREAM_CLOSE`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// How many bytes were taken, from the start of the data.
    #[serde(default)]
    pub taken: u32,
}

/// Output of [`host::STREAM_READ`].
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Received {
    /// Why the connection is gone; what came before is still in `data`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// Possibly none.
    #[serde(default)]
    pub data: Vec<u8>,
}

/// The input of [`host::STREAM_WRITE`].
pub fn stream_write_bytes(handle: u32, data: &[u8]) -> Vec<u8> {
    let mut out = handle.to_le_bytes().to_vec();
    out.extend_from_slice(data);
    out
}

/// What a plug-in may listen to, as its manifest names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Event {
    Track,
    State,
    Seek,
}

impl Event {
    /// The export the player calls for it.
    pub fn export(self) -> &'static str {
        match self {
            Event::Track => calls::ON_TRACK,
            Event::State => calls::ON_STATE,
            Event::Seek => calls::ON_SEEK,
        }
    }
}

/// The track that is heard now, for [`calls::ON_TRACK`]. It has the tags
/// and not where the track is: only a plug-in that may read files learns
/// its `location`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct NowPlaying {
    /// A new number for every track heard, also when one is played again.
    pub id: u64,
    pub title: Option<String>,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub length_ms: Option<u64>,
    /// True for a radio station and the like, which has no end.
    pub stream: bool,
    /// What the station says it plays; an `on_track` comes each time it
    /// changes.
    pub stream_title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PlayState {
    Playing,
    Paused,
    Stopped,
}

/// For [`calls::ON_STATE`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StateChange {
    pub state: PlayState,
}

/// For [`calls::ON_SEEK`]: the position the user moved to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Seek {
    pub ms: u64,
}

/// For [`calls::ON_COMMAND`]: one of the commands of the panel's `[words]`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PanelCommand {
    pub command: String,
}

/// A timer by its id: what [`calls::ON_TIMER`] gets and
/// [`host::CANCEL_TIMER`] takes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Timer {
    pub id: String,
}

/// For [`host::TIMER`]: `{"id": "fade", "after_ms": 500}` runs out once,
/// `{"id": "poll", "every_ms": 60000}` again and again.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetTimer {
    pub id: String,
    #[serde(flatten)]
    pub when: When,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum When {
    #[serde(rename = "after_ms")]
    After(u64),
    #[serde(rename = "every_ms")]
    Every(u64),
}

/// The shortest a timer may be.
pub const TIMER_MIN_MS: u64 = 100;
/// The most characters of a published text or line.
pub const TEXT_MAX: usize = 1000;
/// The most lines published under one word.
pub const LINES_MAX: usize = 5000;

/// The kinds of file a plug-in may keep beside a track, by their
/// extension: lyrics.
pub const BESIDE_KINDS: &[&str] = &["lrc"];
/// The most bytes of a file beside a track that is read or written.
pub const BESIDE_MAX: usize = 1 << 20;

/// For [`host::BESIDE_READ`]: the file of kind `ext` beside track `track`,
/// the [`NowPlaying::id`] it was heard as.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Beside {
    pub track: u64,
    pub ext: String,
}

/// Output of [`host::BESIDE_READ`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct BesideText {
    /// What the file holds; none when there is no such file.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Why it could not be read.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/// For [`host::BESIDE_WRITE`]: what the file of kind `ext` beside track
/// `track` is to hold.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BesideWrite {
    pub track: u64,
    pub ext: String,
    pub text: String,
}

/// What a plug-in shows, by the words its panel binds to; see
/// [`host::PUBLISH`]. A word left out keeps what it showed.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Publish {
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub texts: BTreeMap<String, String>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub flags: BTreeMap<String, bool>,
    /// From 0.0 to 1.0.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub values: BTreeMap<String, f32>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub lines: BTreeMap<String, Vec<Line>>,
}

impl Publish {
    pub fn text(mut self, word: &str, text: &str) -> Publish {
        self.texts.insert(word.into(), text.into());
        self
    }

    pub fn flag(mut self, word: &str, on: bool) -> Publish {
        self.flags.insert(word.into(), on);
        self
    }

    pub fn value(mut self, word: &str, value: f32) -> Publish {
        self.values.insert(word.into(), value);
        self
    }

    pub fn lines(mut self, word: &str, lines: Vec<Line>) -> Publish {
        self.lines.insert(word.into(), lines);
        self
    }

    /// Puts `later` over this, word by word.
    pub fn merge(&mut self, later: Publish) {
        self.texts.extend(later.texts);
        self.flags.extend(later.flags);
        self.values.extend(later.values);
        self.lines.extend(later.lines);
    }

    /// What is wrong with it, by the limits of [`host::PUBLISH`].
    pub fn check(&self) -> Result<(), String> {
        let long = |t: &str| t.chars().count() > TEXT_MAX;
        if let Some(word) = self.texts.iter().find(|(_, t)| long(t) || t.contains('\n')).map(|(w, _)| w) {
            return Err(format!("text {word:?} is not one line of at most {TEXT_MAX} characters"));
        }
        if let Some(word) = self.values.iter().find(|(_, v)| !(0.0..=1.0).contains(*v)).map(|(w, _)| w) {
            return Err(format!("value {word:?} is not from 0.0 to 1.0"));
        }
        for (word, lines) in &self.lines {
            if lines.len() > LINES_MAX {
                return Err(format!("lines {word:?} are more than {LINES_MAX}"));
            }
            if lines.iter().any(|l| long(&l.text) || l.text.contains('\n')) {
                return Err(format!("a line of {word:?} is not one line of at most {TEXT_MAX} characters"));
            }
        }
        Ok(())
    }
}

/// A line of text; with `at_ms`, lit from then until the next line's time.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Line {
    pub text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub at_ms: Option<u64>,
    /// When each word is sung, for karaoke: the lit part grows word by word.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub words: Vec<WordTime>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WordTime {
    pub at_ms: u64,
    /// In characters.
    pub len: u32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_player_loads_plugins_of_its_major_version_and_no_newer_minor() {
        let v = |s: &str| s.parse::<Version>().unwrap();
        assert!(v("1.2").loads(v("1.0")));
        assert!(v("1.2").loads(v("1.2")));
        assert!(!v("1.2").loads(v("1.3")));
        assert!(!v("2.0").loads(v("1.0")));
        for bad in ["1", "1.x", "", "1.0.0"] {
            assert!(bad.parse::<Version>().is_err(), "{bad}");
        }
        assert_eq!(serde_json::to_string(&v("1.0")).unwrap(), r#""1.0""#);
    }

    #[test]
    fn the_crate_version_is_the_api_version() {
        let crate_api = format!("{}.{}", env!("CARGO_PKG_VERSION_MAJOR"), env!("CARGO_PKG_VERSION_MINOR"));
        assert_eq!(crate_api, VERSION.to_string());
    }

    #[test]
    fn play_answers_read_as_the_documented_json() {
        let pipe: Play =
            serde_json::from_str(r#"{"kind":"pipe","command":"play","vars":{"url":"https://a"},"rate":48000,"seekable":true}"#).unwrap();
        assert_eq!(
            pipe,
            Play::Pipe {
                command: "play".into(),
                vars: BTreeMap::from([("url".to_string(), "https://a".to_string())]),
                rate: 48000,
                seekable: true,
                tags: TrackMeta::default()
            }
        );
        let http: Play = serde_json::from_str(r#"{"kind":"http","url":"http://a/b"}"#).unwrap();
        assert_eq!(http, Play::http("http://a/b"));
        assert!(serde_json::from_str::<Play>(r#"{"kind":"http","url":"u","extra":1}"#).is_err());
    }

    #[test]
    fn a_catalogs_contents_read_as_the_documented_json_and_a_track_as_a_library_line() {
        let json = r#"{"folders":[{"id":"jazz","title":"Jazz","contents":{"tracks":[{"location":"radio:jazz/1","title":"Smooth 24/7","country":"US"}]}},{"id":"rock","title":"Rock"}],"more":"40"}"#;
        let top: Contents = serde_json::from_str(json).unwrap();
        let opened = top.folders[0].contents.as_ref().unwrap();
        let station = &opened.tracks[0];
        assert_eq!((station.location.as_str(), station.meta.title.as_deref()), ("radio:jazz/1", Some("Smooth 24/7")));
        assert_eq!(station.meta.extra.get("country"), Some(&serde_json::Value::from("US")), "a key of its own is kept");
        assert_eq!(top.folders[1].contents, None, "a folder to open later");
        assert_eq!(serde_json::to_string(&top).unwrap(), json, "and written back the same");
        let browse: Browse = serde_json::from_str(r#"{"node":"rock","more":"40"}"#).unwrap();
        assert_eq!(browse, Browse { node: "rock".into(), whole: false, more: Some("40".into()) });
    }

    #[test]
    fn a_block_reads_back_as_written() {
        let block = [0.5, -1.0, 0.0, 0.25];
        let bytes = bytes_of(&block);
        assert_eq!(bytes[..4], 0.5f32.to_le_bytes());
        assert_eq!(samples_of(&bytes), block);
        assert_eq!(samples_of(&bytes[..6]), [0.5]);
        assert_eq!(serde_json::to_string(&Format { rate: 48000 }).unwrap(), r#"{"rate":48000}"#);
    }

    #[test]
    fn a_stream_reads_as_the_documented_json() {
        let s: Stream = serde_json::from_str(r#"{"rate":44100,"length_ms":1000,"seekable":true,"tags":{"codec":"APE"}}"#).unwrap();
        assert_eq!((s.rate, s.length_ms, s.seekable, s.tags.codec.as_deref()), (44100, Some(1000), true, Some("APE")));
        assert_eq!(serde_json::from_str::<Stream>(r#"{"rate":8000}"#).unwrap(), Stream { rate: 8000, ..Stream::default() });
        let info = FileInfo { extension: "ape".into(), size: 10 };
        assert_eq!(serde_json::to_string(&info).unwrap(), r#"{"extension":"ape","size":10}"#);
    }

    #[test]
    fn a_feed_reads_back_as_written() {
        let feed = Feed { rate: 44100, music: vec![0.5, -0.5, 0.25, 0.0] };
        let bytes = feed.to_bytes();
        assert_eq!(bytes[..12], [68, 172, 0, 0, 2, 0, 0, 0, 1, 0, 0, 0]);
        assert_eq!(Feed::from_bytes(&bytes).unwrap(), feed);
        let odd = Feed { rate: 8000, music: vec![1.0, 1.0, 1.0] };
        assert_eq!(Feed::from_bytes(&odd.to_bytes()).unwrap().music, [1.0, 1.0]);
        assert!(Feed::from_bytes(&bytes[..10]).is_err());
        assert!(Feed::from_bytes(&bytes[..bytes.len() - 1]).is_err());
        let mut later = bytes.clone();
        later[8] = 3;
        later.extend([0; 16]);
        assert_eq!(Feed::from_bytes(&later).unwrap(), feed, "a block it does not know is left out");
    }

    #[test]
    fn stream_calls_read_as_the_documented_json() {
        let open: StreamOpen = serde_json::from_str(r#"{"address":"radio.example:8000"}"#).unwrap();
        assert!(!open.tls);
        assert_eq!(serde_json::to_string(&Opened { error: None, handle: 3 }).unwrap(), r#"{"handle":3}"#);
        assert_eq!(serde_json::from_str::<Sent>(r#"{"error":"closed"}"#).unwrap().taken, 0);
        assert_eq!(stream_write_bytes(2, b"ab"), [2, 0, 0, 0, b'a', b'b']);
    }

    #[test]
    fn a_list_of_tracks_omits_what_is_unknown() {
        let t = Track { location: "x".into(), ..Default::default() };
        assert_eq!(serde_json::to_string(&Some(vec![t])).unwrap(), r#"[{"location":"x"}]"#);
        assert_eq!(serde_json::from_str::<Option<Vec<Track>>>("null").unwrap(), None);
    }

    #[test]
    fn events_read_as_the_documented_json() {
        let t: NowPlaying = serde_json::from_str(
            r#"{"id":42,"title":"Song","artist":"Band","album":"Album","length_ms":215000,"stream":false,"stream_title":null}"#,
        )
        .unwrap();
        assert_eq!((t.id, t.artist.as_deref(), t.location.as_deref()), (42, Some("Band"), None));
        assert!(!serde_json::to_string(&t).unwrap().contains("location"), "no location unless the plug-in may read files");
        assert_eq!(serde_json::to_string(&StateChange { state: PlayState::Paused }).unwrap(), r#"{"state":"paused"}"#);
        assert_eq!(serde_json::to_string(&Seek { ms: 61000 }).unwrap(), r#"{"ms":61000}"#);
        let reload: PanelCommand = serde_json::from_str(r#"{"command":"reload"}"#).unwrap();
        assert_eq!(reload, PanelCommand { command: "reload".into() });
        let listen: Vec<Event> = serde_json::from_str(r#"["track","seek"]"#).unwrap();
        assert_eq!(listen.iter().map(|e| e.export()).collect::<Vec<_>>(), ["on_track", "on_seek"]);
    }

    #[test]
    fn files_beside_a_track_read_as_the_documented_json() {
        let ask: Beside = serde_json::from_str(r#"{"track":42,"ext":"lrc"}"#).unwrap();
        assert_eq!(ask, Beside { track: 42, ext: "lrc".into() });
        let none: BesideText = serde_json::from_str("{}").unwrap();
        assert_eq!(none, BesideText::default());
        let write: BesideWrite = serde_json::from_str(r#"{"track":42,"ext":"lrc","text":"[00:01.00]Hi"}"#).unwrap();
        assert_eq!(write.text, "[00:01.00]Hi");
        assert!(BESIDE_KINDS.contains(&"lrc"));
    }

    #[test]
    fn a_timer_runs_out_once_or_again_and_again() {
        let once: SetTimer = serde_json::from_str(r#"{"id":"fade","after_ms":500}"#).unwrap();
        assert_eq!(once.when, When::After(500));
        let again: SetTimer = serde_json::from_str(r#"{"id":"poll","every_ms":60000}"#).unwrap();
        assert_eq!(again.when, When::Every(60000));
        assert!(serde_json::from_str::<SetTimer>(r#"{"id":"x"}"#).is_err());
        assert_eq!(serde_json::to_string(&once).unwrap(), r#"{"id":"fade","after_ms":500}"#);
    }

    #[test]
    fn a_publish_reads_as_the_documented_json_and_keeps_to_its_limits() {
        let p: Publish = serde_json::from_str(
            r#"{"texts":{"status":""},"lines":{"lyrics":[{"text":"First line","at_ms":12000},{"text":"Second","at_ms":15500,"words":[{"at_ms":15500,"len":6}]},{"text":""}]}}"#,
        )
        .unwrap();
        assert_eq!(p.lines["lyrics"][1].words, [WordTime { at_ms: 15500, len: 6 }]);
        assert_eq!(p.check(), Ok(()));
        assert!(Publish::default().value("v", 1.5).check().unwrap_err().contains("\"v\""));
        assert!(Publish::default().text("t", "a\nb").check().is_err());
        assert!(Publish::default().text("t", &"é".repeat(TEXT_MAX)).check().is_ok(), "characters, not bytes");
        assert!(Publish::default().lines("l", vec![Line::default(); LINES_MAX + 1]).check().is_err());
        let mut first = Publish::default().text("a", "1").text("b", "1");
        first.merge(Publish::default().text("b", "2"));
        assert_eq!(first, Publish::default().text("a", "1").text("b", "2"));
    }
}
