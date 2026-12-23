use std::cell::RefCell;

use exports::sunbird::plugin::ui_handler::Event;
use sunbird::plugin::{
   discord::get as discord_get,
   host::{
      defer,
      now,
      sleep,
   },
   http::{
      Method as HttpMethod,
      Request as HttpRequest,
      fetch as http_fetch,
   },
   json::Value as JsonValue,
   storage,
   types::{
      Icon,
      Place,
   },
   ui::{
      Align,
      Button,
      ButtonStyle,
      Component,
      Dialog,
      DialogSize,
      FloatingPanel,
      Image,
      Input,
      InputStyle,
      Mounted,
      Node,
      PanelHeight,
      PanelWidth,
      Select,
      SelectEntry,
      Slider,
      Space,
      Stack,
      Text,
      TextStyle,
      UiError,
      mount,
      open_dialog,
      open_floating_panel,
      open_page,
      set_floating_panel,
      toast,
   },
};
use sunbird_sdk::Slot;

const SPOTIFY_API: &str = "https://api.spotify.com/v1";

// Fixed UI tags
const TAG_POLL_LOOP: u32 = 1;
const TAG_VOL_COMMIT: u32 = 2;
const TAG_SEEK_COMMIT: u32 = 3;
const TAG_LOAD_LISTS: u32 = 4;
const TAG_LOAD_TRACKS: u32 = 5;
const TAG_LOAD_LYRICS: u32 = 6;
const TAG_ACTION_CMD: u32 = 7;
const TAG_SEARCH_REQ: u32 = 8;

const TAG_HEADER_BTN: u32 = 100;
const TAG_PANEL_ROOT: u32 = 101;
const TAG_TABS: u32 = 102;
const TAG_SHUFFLE: u32 = 103;
const TAG_PREV: u32 = 104;
const TAG_PLAY_PAUSE: u32 = 105;
const TAG_NEXT: u32 = 106;
const TAG_REPEAT: u32 = 107;
const TAG_MUTE: u32 = 108;
const TAG_SEEK_SLIDER: u32 = 109;
const TAG_VOL_SLIDER: u32 = 110;
const TAG_BACK_LISTS: u32 = 111;
const TAG_REFRESH_LISTS: u32 = 112;
const TAG_TOGGLE_VOL: u32 = 113;
const TAG_SEARCH_INPUT: u32 = 114;
const TAG_SEARCH_BTN: u32 = 115;
const TAG_SEARCH_CLEAR: u32 = 116;
const TAG_STATIC: u32 = 199;

// Dynamic row tag ranges
const TAG_PLAYLIST_BASE: u32 = 10_000;
const TAG_TRACK_BASE: u32 = 20_000;
const TAG_SEARCH_TRACK_BASE: u32 = 30_000;
const TAG_SEARCH_ALBUM_BASE: u32 = 40_000;

// SVG Icons
const ICON_SPOTIFY: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path fill="#1db954" d="M12 2a10 10 0 100 20 10 10 0 000-20zm4.59 14.42a.62.62 0 01-.85.21c-2.34-1.43-5.29-1.75-8.76-.96a.62.62 0 11-.28-1.22c3.8-.87 7.06-.5 9.68 1.12.29.18.39.56.21.85zm1.22-2.73a.78.78 0 01-1.07.26c-2.68-1.65-6.77-2.13-9.94-1.17a.78.78 0 11-.45-1.5c3.62-1.1 8.12-.57 11.2 1.33.36.22.48.7.26 1.08zm.1-2.83C14.7 8.95 9.39 8.77 6.32 9.7a.94.94 0 11-.55-1.79c3.52-1.07 9.39-.86 13.09 1.33a.94.94 0 01-.95 1.62z"/></svg>"##;
const ICON_SHUFFLE: &str = r#"<svg viewBox="0 0 24 24" xmlns="http://www.w3.org/2000/svg"><path fill="currentColor" d="M10.59 9.17 5.41 4 4 5.41l5.17 5.17 1.42-1.41zM14.5 4l2.04 2.04L4 18.59 5.41 20 17.96 7.46 20 9.5V4h-5.5zm.33 9.41-1.41 1.41 3.13 3.13L14.5 20H20v-5.5l-2.04 2.04-3.13-3.13z"/></svg>"#;
const ICON_PREV: &str = r#"<svg viewBox="0 0 24 24" xmlns="http://www.w3.org/2000/svg"><path fill="currentColor" d="M6 6h2v12H6zm3.5 6 8.5 6V6z"/></svg>"#;
const ICON_NEXT: &str = r#"<svg viewBox="0 0 24 24" xmlns="http://www.w3.org/2000/svg"><path fill="currentColor" d="M16 6h2v12h-2zM6 18l8.5-6L6 6z"/></svg>"#;
const ICON_PLAY: &str = r#"<svg viewBox="0 0 24 24" xmlns="http://www.w3.org/2000/svg"><path fill="currentColor" d="M8 5v14l11-7z"/></svg>"#;
const ICON_PAUSE: &str = r#"<svg viewBox="0 0 24 24" xmlns="http://www.w3.org/2000/svg"><path fill="currentColor" d="M6 5h4v14H6zm8 0h4v14h-4z"/></svg>"#;
const ICON_REPEAT: &str = r#"<svg viewBox="0 0 24 24" xmlns="http://www.w3.org/2000/svg"><path fill="currentColor" d="M7 7h10v3l4-4-4-4v3H5v6h2V7zm10 10H7v-3l-4 4 4 4v-3h12v-6h-2v4z"/></svg>"#;
const ICON_REPEAT_ONE: &str = r#"<svg viewBox="0 0 24 24" xmlns="http://www.w3.org/2000/svg"><path fill="currentColor" d="M7 7h10v3l4-4-4-4v3H5v6h2V7zm10 10H7v-3l-4 4 4 4v-3h12v-6h-2v4zm-4-2V9h-1l-2 1v1h1.5v4H13z"/></svg>"#;
const ICON_VOLUME: &str = r#"<svg viewBox="0 0 24 24" xmlns="http://www.w3.org/2000/svg"><path fill="currentColor" d="M3 9v6h4l5 5V4L7 9H3zm13.5 3A4.5 4.5 0 0014 7.97v8.05c1.48-.73 2.5-2.25 2.5-4.02z"/></svg>"#;

#[derive(Clone, Copy, PartialEq, Eq, sunbird_sdk::Choice)]
enum DisplayMode {
   #[choice(value = "floating", label = "Floating panel (movable)")]
   Floating,
   #[choice(value = "dialog", label = "Dialog popup (blocks background scroll)")]
   Dialog,
   #[choice(value = "page", label = "Full page (no background scroll)")]
   Page,
}

#[derive(Clone, Copy, PartialEq, Eq, sunbird_sdk::Choice)]
enum ButtonLocation {
   #[choice(value = "account-bar", label = "Account bar (bottom left)")]
   AccountBar,
   #[choice(value = "header", label = "Header toolbar (top right)")]
   Header,
   #[choice(value = "composer", label = "Message box (composer)")]
   MessageBox,
}

#[derive(sunbird_sdk::Settings)]
struct Options {
   #[setting(
      key = "buttonLocation",
      title = "Toggle button location",
      description = "Where to place the Spotify Panel toggle button",
      default = ButtonLocation::AccountBar
   )]
   button_location: ButtonLocation,
   #[setting(
      key = "displayMode",
      title = "Display mode",
      description = "Switch between Floating panel, Dialog popup (stops background scroll), or Full page",
      default = DisplayMode::Floating
   )]
   display_mode: DisplayMode,
   #[setting(
      key = "width",
      title = "Panel width (px)",
      description = "Width of the right-side Spotify panel",
      default = 360.0
   )]
   width: f64,
   #[setting(
      key = "height",
      title = "Panel max height (px)",
      description = "Maximum height of the Spotify panel",
      default = 980.0
   )]
   height: f64,
   #[setting(
      key = "posX",
      title = "Dock X position (px)",
      description = "Horizontal position from the left edge (default sits over the Members list on 1920px screens)",
      default = 1540.0
   )]
   pos_x: f64,
   #[setting(
      key = "posY",
      title = "Dock Y position (px)",
      description = "Vertical position from the top edge (below Discord titlebar)",
      default = 40.0
   )]
   pos_y: f64,
   #[setting(
      key = "autoOpen",
      title = "Open panel on startup",
      description = "Automatically open the Spotify panel when Discord starts",
      default = true
   )]
   auto_open: bool,
   #[setting(
      key = "lyrics",
      title = "Fetch synced lyrics",
      description = "Loads synced lyrics from lrclib.net",
      default = true
   )]
   lyrics: bool,
   #[setting(
      key = "nativeHeaderIcon",
      title = "Use Discord native panel icon in header",
      description = "Switches the header button from the green Spotify SVG to Discord's native PanelOpen/PanelClosed icon",
      default = false
   )]
   native_header_icon: bool,
}

fn slot_for(loc: ButtonLocation) -> Slot {
   match loc {
      ButtonLocation::AccountBar => Slot::AccountActions,
      ButtonLocation::Header => Slot::HeaderActions,
      ButtonLocation::MessageBox => Slot::ComposerActions,
   }
}

fn header_btn_component(active: bool) -> Component {
   let opts = Options::load();
   let icon = if opts.button_location == ButtonLocation::Header && opts.native_header_icon {
      Icon::Mana(if active { "PanelOpen" } else { "PanelClosed" }.to_owned())
   } else {
      Icon::Svg(ICON_SPOTIFY.to_owned())
   };
   Component::Button(Button {
      label: "Spotify Panel".to_owned(),
      icon: Some(icon),
      style: ButtonStyle::Icon,
      active,
      disabled: false,
   })
}

fn remount_toggle_btn() -> Result<(), String> {
   let (loc, active) = STATE.with_borrow_mut(|s| {
      s.header_btn = None;
      (Options::load().button_location, s.panel_open)
   });
   let btn_node = Node::create(TAG_HEADER_BTN, &header_btn_component(active))
      .map_err(|e| e.name().to_owned())?;
   let _ = btn_node.set_active_color(Some(0x1D_B954));
   let mounted = mount(slot_for(loc).name(), &btn_node).map_err(|e| e.name().to_owned())?;
   STATE.with_borrow_mut(|s| {
      s.header_btn = Some((btn_node, mounted));
      s.mounted_loc = Some(loc);
   });
   Ok(())
}

#[derive(Clone, Debug, PartialEq)]
struct PlayerState {
   id: String,
   uri: String,
   kind: String,
   name: String,
   artists: String,
   album: String,
   image: Option<String>,
   duration_ms: u64,
   progress_ms: u64,
   ts_ms: u64,
   playing: bool,
   shuffle: bool,
   repeat: String,
   context_uri: Option<String>,
   volume: Option<i64>,
}

impl PlayerState {
   fn current_pos(&self) -> u64 {
      let base = if self.playing {
         self.progress_ms.saturating_add(now().saturating_sub(self.ts_ms))
      } else {
         self.progress_ms
      };
      if self.duration_ms > 0 {
         base.min(self.duration_ms)
      } else {
         base
      }
   }
}

#[derive(Clone, Debug)]
struct LyricLine {
   time_ms: u64,
   text: String,
}

#[derive(Clone, Debug)]
struct PlaylistEntry {
   kind: PlaylistKind,
   name: String,
   image: Option<String>,
   total: u64,
}

#[derive(Clone, Debug)]
enum PlaylistKind {
   Liked,
   Playlist { id: String, uri: String },
}

#[derive(Clone, Debug)]
struct TrackEntry {
   uri: String,
   name: String,
   artists: String,
   image: Option<String>,
}

#[derive(Clone, Debug)]
struct AlbumEntry {
   uri: String,
   name: String,
   artists: String,
   total_tracks: u64,
   image: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
   Player,
   Lyrics,
   Playlists,
}

impl Tab {
   fn as_str(self) -> &'static str {
      match self {
         Self::Player => "player",
         Self::Lyrics => "lyrics",
         Self::Playlists => "playlists",
      }
   }

   fn from_str(s: &str) -> Self {
      match s {
         "lyrics" => Self::Lyrics,
         "playlists" => Self::Playlists,
         _ => Self::Player,
      }
   }
}

#[derive(Clone, PartialEq, Eq)]
enum ListView {
   Lists,
   Tracks,
}

enum PendingAction {
   TogglePlay,
   Next,
   Prev,
   Shuffle,
   Repeat,
   MuteToggle,
   PlayTrack(usize),
   PlaySearchTrack(usize),
   PlayAlbum(usize),
}

struct PanelHandles {
   _mounted: Mounted,
   mode: DisplayMode,
   root: Node,
   player_slot: Node,
   lyrics_slot: Node,
   playlists_slot: Node,
   body: Node,
   lyrics_body: Option<Node>,
   playlists_body: Option<Node>,
   // Cached live nodes for smooth in-place updates on Player section
   cover_node: Option<Node>,
   title_node: Option<Node>,
   sub_node: Option<Node>,
   time_label: Option<Node>,
   seek_slider: Option<Node>,
   vol_label: Option<Node>,
   vol_slider: Option<Node>,
   lyric_preview: Option<Node>,
   btn_shuffle: Option<Node>,
   btn_play: Option<Node>,
   btn_repeat: Option<Node>,
   btn_mute: Option<Node>,
   last_cover_url: String,
   built_tab: Option<Tab>,
   built_list_view: Option<ListView>,
   built_lists_ver: u64,
   built_tracks_ver: u64,
   built_search_ver: u64,
   built_lyrics_ver: u64,
   built_cur_track: String,
   built_lyric_idx: Option<usize>,
}

struct State {
   alive: bool,
   header_btn: Option<(Node, Mounted)>,
   mounted_loc: Option<ButtonLocation>,
   panel: Option<PanelHandles>,
   panel_open: bool,
   show_volume: bool,
   saved_pos: Option<(f32, f32)>,
   tab: Tab,
   list_view: ListView,

   token: Option<String>,
   token_exp_ms: u64,
   no_spotify: bool,
   last_error: String,

   player: Option<PlayerState>,
   next_poll_ms: u64,

   // Optimistic locks to prevent slider bounce (e.g. 60 -> 100 -> 60 -> 100)
   pending_vol: Option<(i64, u64)>,
   pending_seek: Option<(u64, u64, u64)>,
   vol_drag_until: u64,
   seek_drag_until: u64,
   vol_seq: u64,
   seek_seq: u64,
   pending_vol_target: i64,
   pending_seek_target: u64,
   premute_vol: i64,

   lyrics_track_id: String,
   lyrics_loading: bool,
   lyrics_lines: Vec<LyricLine>,
   lyrics_ver: u64,

   lists: Vec<PlaylistEntry>,
   lists_loading: bool,
   lists_loaded: bool,
   lists_ver: u64,

   active_list_name: String,
   active_list_uri: Option<String>,
   tracks: Vec<TrackEntry>,
   tracks_loading: bool,
   tracks_ver: u64,

   search_query: String,
   search_loading: bool,
   search_ver: u64,
   search_tracks: Vec<TrackEntry>,
   search_albums: Vec<AlbumEntry>,
   search_error: String,

   pending_action: Option<PendingAction>,
}

impl Default for State {
   fn default() -> Self {
      Self {
         alive: true,
         header_btn: None,
         mounted_loc: None,
         panel: None,
         panel_open: false,
         show_volume: true,
         saved_pos: None,
         tab: Tab::Player,
         list_view: ListView::Lists,
         token: None,
         token_exp_ms: 0,
         no_spotify: false,
         last_error: String::new(),
         player: None,
         next_poll_ms: 0,
         pending_vol: None,
         pending_seek: None,
         vol_drag_until: 0,
         seek_drag_until: 0,
         vol_seq: 0,
         seek_seq: 0,
         pending_vol_target: 0,
         pending_seek_target: 0,
         premute_vol: 50,
         lyrics_track_id: String::new(),
         lyrics_loading: false,
         lyrics_lines: Vec::new(),
         lyrics_ver: 0,
         lists: Vec::new(),
         lists_loading: false,
         lists_loaded: false,
         lists_ver: 0,
         active_list_name: String::new(),
         active_list_uri: None,
         tracks: Vec::new(),
         tracks_loading: false,
         tracks_ver: 0,
         search_query: String::new(),
         search_loading: false,
         search_ver: 0,
         search_tracks: Vec::new(),
         search_albums: Vec::new(),
         search_error: String::new(),
         pending_action: None,
      }
   }
}

thread_local! {
   static STATE: RefCell<State> = RefCell::new(State::default());
}

// ---- Formatting & encoding helpers ----

fn fmt_ms(ms: u64) -> String {
   let secs = ms / 1000;
   format!("{}:{:02}", secs / 60, secs % 60)
}

fn truncate(s: &str, max_chars: usize) -> String {
   let count = s.chars().count();
   if count <= max_chars {
      return s.to_owned();
   }
   let mut out: String = s.chars().take(max_chars.saturating_sub(1)).collect();
   out.push('…');
   out
}

fn url_encode(s: &str) -> String {
   let mut out = String::with_capacity(s.len());
   for b in s.bytes() {
      match b {
         b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
            out.push(b as char);
         },
         _ => out.push_str(&format!("%{b:02X}")),
      }
   }
   out
}

fn json_escape(s: &str) -> String {
   let mut out = String::with_capacity(s.len() + 2);
   out.push('"');
   for c in s.chars() {
      match c {
         '"' => out.push_str("\\\""),
         '\\' => out.push_str("\\\\"),
         '\n' => out.push_str("\\n"),
         '\r' => out.push_str("\\r"),
         '\t' => out.push_str("\\t"),
         c => out.push(c),
      }
   }
   out.push('"');
   out
}

fn pick_image(val: Option<&JsonValue>) -> Option<String> {
   let arr = val?.items();
   if arr.is_empty() {
      return None;
   }
   // Prefer medium/small image <= 300px, fallback to first or last
   for item in &arr {
      if let Some(w) = item.get("width").and_then(|v| v.unsigned())
         && w <= 300
         && w >= 64
         && let Some(u) = item.get("url").and_then(|v| v.text())
      {
         return Some(u);
      }
   }
   arr.first()
      .and_then(|item| item.get("url"))
      .and_then(|v| v.text())
}

fn pick_large_image(val: Option<&JsonValue>) -> Option<String> {
   let arr = val?.items();
   if arr.is_empty() {
      return None;
   }
   // Prefer ~300px artwork (4x smaller than 640px, loads much faster for 180px display)
   for item in &arr {
      if let Some(w) = item.get("width").and_then(|v| v.unsigned())
         && (200..=350).contains(&w)
         && let Some(u) = item.get("url").and_then(|v| v.text())
      {
         return Some(u);
      }
   }
   for item in &arr {
      if let Some(w) = item.get("width").and_then(|v| v.unsigned())
         && (150..=640).contains(&w)
         && let Some(u) = item.get("url").and_then(|v| v.text())
      {
         return Some(u);
      }
   }
   arr.first()
      .and_then(|item| item.get("url"))
      .and_then(|v| v.text())
}

fn parse_lrc(text: &str) -> Vec<LyricLine> {
   let mut out = Vec::new();
   for raw in text.lines() {
      let mut rest = raw.trim();
      let mut times = Vec::new();
      while rest.starts_with('[') {
         let Some(end) = rest.find(']') else {
            break;
         };
         let tag = &rest[1..end];
         if let Some((m_str, s_str)) = tag.split_once(':')
            && let (Ok(mins), Ok(secs)) = (m_str.parse::<f64>(), s_str.parse::<f64>())
         {
            let ms = ((mins * 60.0 + secs) * 1000.0).round() as u64;
            times.push(ms);
         }
         rest = &rest[end + 1..];
      }
      let words = rest.trim().to_owned();
      for t in times {
         out.push(LyricLine {
            time_ms: t,
            text: words.clone(),
         });
      }
   }
   out.sort_by_key(|l| l.time_ms);
   out
}

fn current_lyric_index(lines: &[LyricLine], pos_ms: u64) -> Option<usize> {
   if lines.is_empty() {
      return None;
   }
   let mut lo = 0usize;
   let mut hi = lines.len();
   while lo < hi {
      let mid = (lo + hi) / 2;
      if lines[mid].time_ms <= pos_ms {
         lo = mid + 1;
      } else {
         hi = mid;
      }
   }
   lo.checked_sub(1)
}

fn load_saved_pos() -> Option<(f32, f32)> {
   let raw = storage::get("panel_pos")?;
   let (x, y) = raw.split_once(',')?;
   Some((x.parse().ok()?, y.parse().ok()?))
}

fn save_pos(x: f32, y: f32) {
   let _ = storage::set("panel_pos", &format!("{x},{y}"));
}

// ---- Spotify API ----

async fn get_token(force: bool) -> Result<String, String> {
   if !force {
      let cached = STATE.with_borrow(|s| {
         if let Some(t) = &s.token
            && now() < s.token_exp_ms
         {
            Some(t.clone())
         } else {
            None
         }
      });
      if let Some(t) = cached {
         return Ok(t);
      }
   }

   let conns = discord_get("/users/@me/connections".to_string())
      .await
      .map_err(|e| format!("connections error: {e:?}"))?;
   if conns.status != 200 {
      return Err(format!("connections HTTP {}", conns.status));
   }
   let parsed = JsonValue::parse(&conns.body).ok_or("invalid connections JSON")?;
   let mut spotify_id = None;
   for item in parsed.items() {
      let is_sp = item.get("type").and_then(|v| v.text()).as_deref() == Some("spotify");
      let revoked = item.get("revoked").and_then(|v| v.boolean()).unwrap_or(false);
      if is_sp && !revoked {
         spotify_id = item.get("id").and_then(|v| v.text());
         break;
      }
   }
   let Some(sp_id) = spotify_id else {
      STATE.with_borrow_mut(|s| s.no_spotify = true);
      return Err("No Spotify account linked in Discord".to_owned());
   };
   STATE.with_borrow_mut(|s| s.no_spotify = false);

   let token_res = discord_get(format!("/users/@me/connections/spotify/{sp_id}/access-token"))
      .await
      .map_err(|e| format!("token error: {e:?}"))?;
   if token_res.status != 200 {
      return Err(format!("access token HTTP {}", token_res.status));
   }
   let body = JsonValue::parse(&token_res.body).ok_or("invalid token JSON")?;
   let access = body
      .get("access_token")
      .and_then(|v| v.text())
      .ok_or("missing access_token")?;
   STATE.with_borrow_mut(|s| {
      s.token = Some(access.clone());
      s.token_exp_ms = now() + 50 * 60_000;
   });
   Ok(access)
}

async fn spotify_api(
   method: HttpMethod,
   path: &str,
   body: Option<String>,
) -> Result<(u16, Option<JsonValue>), String> {
   for attempt in 0..2 {
      let token = get_token(attempt > 0).await?;
      let mut headers = vec![("Authorization".to_owned(), format!("Bearer {token}"))];
      if body.is_some() {
         headers.push(("Content-Type".to_owned(), "application/json".to_owned()));
      }
      let res = http_fetch(HttpRequest {
         method,
         url: format!("{SPOTIFY_API}{path}"),
         headers,
         body: body.as_ref().map(|b| b.as_bytes().to_vec()),
      })
      .await
      .map_err(|e| format!("http error: {e:?}"))?;
      if res.status == 401 && attempt == 0 {
         continue;
      }
      let json = if res.status == 204 || res.body.is_empty() {
         None
      } else {
         std::str::from_utf8(&res.body)
            .ok()
            .and_then(JsonValue::parse)
      };
      return Ok((res.status, json));
   }
   Err("Spotify rejected the token".to_owned())
}

fn explain_status(status: u16, data: Option<&JsonValue>) -> String {
   let reason = data
      .and_then(|d| d.get("error"))
      .and_then(|e| e.get("reason").or_else(|| e.get("message")))
      .and_then(|v| v.text())
      .unwrap_or_default();
   if status == 403 && reason.to_lowercase().contains("premium") {
      return "Spotify Premium is required to control playback".to_owned();
   }
   if status == 404 && reason.to_lowercase().contains("device") {
      return "No active Spotify device. Start a song first.".to_owned();
   }
   if status == 429 {
      return "Spotify rate limit hit, slow down".to_owned();
   }
   if reason.is_empty() {
      format!("Spotify error {status}")
   } else {
      format!("Spotify error {status}: {reason}")
   }
}

async fn poll_player() {
   let res = spotify_api(HttpMethod::Get, "/me/player?additional_types=episode", None).await;
   let mut need_lyrics = false;
   match res {
      Ok((204, _)) | Ok((_, None)) => {
         STATE.with_borrow_mut(|s| {
            s.player = None;
            s.last_error.clear();
            s.next_poll_ms = now() + 8_000;
         });
      },
      Ok((429, _)) => {
         STATE.with_borrow_mut(|s| s.next_poll_ms = now() + 25_000);
      },
      Ok((status, Some(data))) if !(200..300).contains(&status) => {
         let msg = explain_status(status, Some(&data));
         STATE.with_borrow_mut(|s| {
            s.last_error = msg;
            s.next_poll_ms = now() + 12_000;
         });
      },
      Ok((_, Some(d))) => {
         let Some(item) = d.get("item") else {
            STATE.with_borrow_mut(|s| {
               s.player = None;
               s.next_poll_ms = now() + 8_000;
            });
            return;
         };
         let id = item
            .get("id")
            .or_else(|| item.get("uri"))
            .or_else(|| item.get("name"))
            .and_then(|v| v.text())
            .unwrap_or_default();
         let uri = item.get("uri").and_then(|v| v.text()).unwrap_or_default();
         let kind = item
            .get("type")
            .and_then(|v| v.text())
            .unwrap_or_else(|| "track".to_owned());
         let name = item
            .get("name")
            .and_then(|v| v.text())
            .unwrap_or_else(|| "Unknown".to_owned());
         let artists = item
            .get("artists")
            .map(|a| {
               a.items()
                  .into_iter()
                  .filter_map(|x| x.get("name").and_then(|n| n.text()))
                  .collect::<Vec<_>>()
                  .join(", ")
            })
            .filter(|s| !s.is_empty())
            .or_else(|| {
               item.get("show")
                  .and_then(|sh| sh.get("name"))
                  .and_then(|n| n.text())
            })
            .unwrap_or_default();
         let album_obj = item.get("album");
         let album = album_obj
            .as_ref()
            .and_then(|a| a.get("name"))
            .and_then(|v| v.text())
            .unwrap_or_default();
         let image = album_obj
            .as_ref()
            .and_then(|a| a.get("images"))
            .as_ref().and_then(|imgs| pick_large_image(Some(imgs)));
         let duration_ms = item.get("duration_ms").and_then(|v| v.unsigned()).unwrap_or(0);
         let mut progress_ms = d.get("progress_ms").and_then(|v| v.unsigned()).unwrap_or(0);
         let mut ts_ms = now();
         let playing = d.get("is_playing").and_then(|v| v.boolean()).unwrap_or(false);
         let shuffle = d.get("shuffle_state").and_then(|v| v.boolean()).unwrap_or(false);
         let repeat = d
            .get("repeat_state")
            .and_then(|v| v.text())
            .unwrap_or_else(|| "off".to_owned());
         let context_uri = d
            .get("context")
            .and_then(|c| c.get("uri"))
            .and_then(|v| v.text());
         let mut volume = d
            .get("device")
            .and_then(|dev| dev.get("volume_percent"))
            .and_then(|v| v.integer());

         STATE.with_borrow_mut(|s| {
            let t = now();
            // Apply optimistic volume lock
            if let Some((target_v, until)) = s.pending_vol {
               if t < until {
                  if let Some(real_v) = volume
                     && (real_v - target_v).abs() <= 2
                  {
                     s.pending_vol = None;
                  } else {
                     volume = Some(target_v);
                  }
               } else {
                  s.pending_vol = None;
               }
            }
            // Apply optimistic seek lock
            if let Some((target_ms, set_at, until)) = s.pending_seek {
               if t < until {
                  let expected = if playing {
                     target_ms.saturating_add(t.saturating_sub(set_at))
                  } else {
                     target_ms
                  };
                  let expected = if duration_ms > 0 {
                     expected.min(duration_ms)
                  } else {
                     expected
                  };
                  if progress_ms.abs_diff(expected) <= 3000 {
                     s.pending_seek = None;
                  } else {
                     progress_ms = expected;
                     ts_ms = t;
                  }
               } else {
                  s.pending_seek = None;
               }
            }

            let changed = s.player.as_ref().map(|p| p.id.as_str()) != Some(id.as_str());
            s.player = Some(PlayerState {
               id: id.clone(),
               uri,
               kind,
               name,
               artists,
               album,
               image,
               duration_ms,
               progress_ms,
               ts_ms,
               playing,
               shuffle,
               repeat,
               context_uri,
               volume,
            });
            s.last_error.clear();
            let gap = if playing { 3_500 } else { 7_000 };
            s.next_poll_ms = t + gap;
            if changed && Options::load().lyrics {
               need_lyrics = true;
            }
         });
      },
      Err(err) => {
         STATE.with_borrow_mut(|s| {
            s.last_error = err;
            s.next_poll_ms = now() + (if s.no_spotify { 20_000 } else { 10_000 });
         });
      },
   }
   if need_lyrics {
      defer(TAG_LOAD_LYRICS, 0);
   }
}

async fn load_lyrics() {
   let target = STATE.with_borrow_mut(|s| {
      let p = s.player.as_ref()?;
      if p.kind != "track" || s.lyrics_track_id == p.id {
         return None;
      }
      s.lyrics_track_id = p.id.clone();
      s.lyrics_loading = true;
      s.lyrics_lines.clear();
      s.lyrics_ver += 1;
      Some((
         p.id.clone(),
         p.name.clone(),
         p.artists.split(',').next().unwrap_or("").trim().to_owned(),
         p.album.clone(),
         (p.duration_ms / 1000) as i64,
      ))
   });
   let Some((track_id, name, artist, album, dur_s)) = target else {
      return;
   };

   let mut q = format!(
      "track_name={}&artist_name={}&duration={dur_s}",
      url_encode(&name),
      url_encode(&artist)
   );
   if !album.is_empty() {
      q.push_str("&album_name=");
      q.push_str(&url_encode(&album));
   }
   let headers = vec![("User-Agent".to_owned(), "SunbirdSpotifyPanel/0.1".to_owned())];
   let mut synced: Option<String> = None;

   if let Ok(res) = http_fetch(HttpRequest {
      method: HttpMethod::Get,
      url: format!("https://lrclib.net/api/get?{q}"),
      headers: headers.clone(),
      body: None,
   })
   .await
      && res.status == 200
      && let Ok(text) = std::str::from_utf8(&res.body)
      && let Some(json) = JsonValue::parse(text)
   {
      synced = json.get("syncedLyrics").and_then(|v| v.text());
   }

   if synced.is_none()
      && let Ok(res) = http_fetch(HttpRequest {
         method: HttpMethod::Get,
         url: format!(
            "https://lrclib.net/api/search?q={}",
            url_encode(&format!("{name} {artist}"))
         ),
         headers,
         body: None,
      })
      .await
      && res.status == 200
      && let Ok(text) = std::str::from_utf8(&res.body)
      && let Some(json) = JsonValue::parse(text)
   {
      let mut best: Option<(i64, String)> = None;
      for item in json.items() {
         let Some(s_txt) = item.get("syncedLyrics").and_then(|v| v.text()) else {
            continue;
         };
         let d = item.get("duration").and_then(|v| v.number()).unwrap_or(0.0).round() as i64;
         let diff = (d - dur_s).abs();
         if diff <= 6 && best.as_ref().is_none_or(|(bd, _)| diff < *bd) {
            best = Some((diff, s_txt));
         }
      }
      synced = best.map(|(_, s)| s);
   }

   let parsed_lines = synced.map(|s| parse_lrc(&s)).unwrap_or_default();
   STATE.with_borrow_mut(|s| {
      if s.lyrics_track_id == track_id {
         s.lyrics_lines = parsed_lines;
         s.lyrics_loading = false;
         s.lyrics_ver += 1;
      }
   });
   render_panel(false);
}

async fn load_playlists() {
   let should = STATE.with_borrow_mut(|s| {
      if s.lists_loading {
         return false;
      }
      s.lists_loading = true;
      s.lists_ver += 1;
      true
   });
   if !should {
      return;
   }
   render_panel(false);

   let mut entries = vec![PlaylistEntry {
      kind: PlaylistKind::Liked,
      name: "Liked Songs".to_owned(),
      image: None,
      total: 0,
   }];

   let mut offset = 0u64;
   while offset < 150 {
      let Ok((200, Some(data))) = spotify_api(
         HttpMethod::Get,
         &format!("/me/playlists?limit=50&offset={offset}"),
         None,
      )
      .await
      else {
         break;
      };
      let Some(items) = data.get("items").map(|v| v.items()) else {
         break;
      };
      if items.is_empty() {
         break;
      }
      for p in &items {
         let (Some(id), Some(uri)) = (
            p.get("id").and_then(|v| v.text()),
            p.get("uri").and_then(|v| v.text()),
         ) else {
            continue;
         };
         let name = p
            .get("name")
            .and_then(|v| v.text())
            .unwrap_or_else(|| "Playlist".to_owned());
         let image = pick_image(p.get("images").as_ref());
         let total = p
            .get("tracks")
            .and_then(|t| t.get("total"))
            .and_then(|v| v.unsigned())
            .unwrap_or(0);
         entries.push(PlaylistEntry {
            kind: PlaylistKind::Playlist { id, uri },
            name,
            image,
            total,
         });
      }
      if data.get("next").and_then(|v| v.text()).is_none() {
         break;
      }
      offset += 50;
   }

   STATE.with_borrow_mut(|s| {
      s.lists = entries;
      s.lists_loading = false;
      s.lists_loaded = true;
      s.lists_ver += 1;
   });
   render_panel(false);
}

async fn load_tracks_for(idx: usize) {
   let entry = STATE.with_borrow(|s| s.lists.get(idx).cloned());
   let Some(entry) = entry else {
      return;
   };
   STATE.with_borrow_mut(|s| {
      s.list_view = ListView::Tracks;
      s.active_list_name = entry.name.clone();
      s.active_list_uri = match &entry.kind {
         PlaylistKind::Liked => None,
         PlaylistKind::Playlist { uri, .. } => Some(uri.clone()),
      };
      s.tracks.clear();
      s.tracks_loading = true;
      s.tracks_ver += 1;
   });
   render_panel(false);

   let mut out = Vec::new();
   match entry.kind {
      PlaylistKind::Liked => {
         let mut off = 0u64;
         while off < 100 {
            let Ok((200, Some(data))) = spotify_api(
               HttpMethod::Get,
               &format!("/me/tracks?limit=50&offset={off}"),
               None,
            )
            .await
            else {
               break;
            };
            let Some(items) = data.get("items").map(|v| v.items()) else {
               break;
            };
            if items.is_empty() {
               break;
            }
            for it in &items {
               let Some(t) = it.get("track") else { continue };
               if let Some(te) = parse_track(&t) {
                  out.push(te);
               }
            }
            if data.get("next").and_then(|v| v.text()).is_none() {
               break;
            }
            off += 50;
         }
      },
      PlaylistKind::Playlist { id, .. } => {
         let mut off = 0u64;
         while off < 200 {
            let Ok((200, Some(data))) = spotify_api(
               HttpMethod::Get,
               &format!(
                  "/playlists/{id}/tracks?limit=100&offset={off}&fields=items(track(uri,name,artists(name),album(images))),next"
               ),
               None,
            )
            .await
            else {
               break;
            };
            let Some(items) = data.get("items").map(|v| v.items()) else {
               break;
            };
            if items.is_empty() {
               break;
            }
            for it in &items {
               let Some(t) = it.get("track") else { continue };
               if let Some(te) = parse_track(&t) {
                  out.push(te);
               }
            }
            if data.get("next").and_then(|v| v.text()).is_none() {
               break;
            }
            off += 100;
         }
      },
   }

   STATE.with_borrow_mut(|s| {
      s.tracks = out;
      s.tracks_loading = false;
      s.tracks_ver += 1;
   });
   render_panel(false);
}

fn parse_track(t: &JsonValue) -> Option<TrackEntry> {
   let uri = t.get("uri").and_then(|v| v.text())?;
   let name = t
      .get("name")
      .and_then(|v| v.text())
      .unwrap_or_else(|| "Unknown".to_owned());
   let artists = t
      .get("artists")
      .map(|a| {
         a.items()
            .into_iter()
            .filter_map(|x| x.get("name").and_then(|n| n.text()))
            .collect::<Vec<_>>()
            .join(", ")
      })
      .unwrap_or_default();
   let image = t
      .get("album")
      .and_then(|a| a.get("images"))
      .as_ref().and_then(|imgs| pick_image(Some(imgs)));
   Some(TrackEntry {
      uri,
      name,
      artists,
      image,
   })
}

async fn run_search() {
   let query = STATE.with_borrow(|s| s.search_query.trim().to_owned());
   if query.is_empty() {
      STATE.with_borrow_mut(|s| {
         s.search_loading = false;
         s.search_tracks.clear();
         s.search_albums.clear();
         s.search_error.clear();
         s.search_ver += 1;
      });
      render_panel(false);
      return;
   }

   STATE.with_borrow_mut(|s| {
      s.search_loading = true;
      s.search_error.clear();
      s.search_ver += 1;
   });
   render_panel(false);

   let path = format!("/search?q={}&type=track,album&limit=5", url_encode(&query));
   let res = spotify_api(HttpMethod::Get, &path, None).await;
   match res {
      Ok((st, Some(data))) if (200..300).contains(&st) => {
         let mut tracks = Vec::new();
         if let Some(t_arr) = data.get("tracks").and_then(|t| t.get("items")) {
            for item in t_arr.items() {
               if let Some(t) = parse_track(&item) {
                  tracks.push(t);
               }
            }
         }
         let mut albums = Vec::new();
         if let Some(a_arr) = data.get("albums").and_then(|a| a.get("items")) {
            for item in a_arr.items() {
               let Some(uri) = item.get("uri").and_then(|x| x.text()) else { continue };
               let name = item
                  .get("name")
                  .and_then(|x| x.text())
                  .unwrap_or_else(|| "Album".to_owned());
               let artists = item
                  .get("artists")
                  .map(|a| {
                     a.items()
                        .into_iter()
                        .filter_map(|x| x.get("name").and_then(|n| n.text()))
                        .collect::<Vec<_>>()
                        .join(", ")
                  })
                  .unwrap_or_default();
               let total_tracks = item
                  .get("total_tracks")
                  .and_then(|x| x.number())
                  .map(|n| n.max(0.0) as u64)
                  .unwrap_or(0);
               let image = pick_image(item.get("images").as_ref());
               albums.push(AlbumEntry {
                  uri,
                  name,
                  artists,
                  total_tracks,
                  image,
               });
            }
         }
         STATE.with_borrow_mut(|s| {
            s.search_tracks = tracks;
            s.search_albums = albums;
            s.search_loading = false;
            s.search_error.clear();
            s.search_ver += 1;
         });
      },
      Ok((st, data)) => {
         let msg = explain_status(st, data.as_ref());
         STATE.with_borrow_mut(|s| {
            s.search_loading = false;
            s.search_error = msg;
            s.search_ver += 1;
         });
      },
      Err(err) => {
         STATE.with_borrow_mut(|s| {
            s.search_loading = false;
            s.search_error = err;
            s.search_ver += 1;
         });
      },
   }
   render_panel(false);
}

async fn run_action(act: PendingAction) {
   let res = match act {
      PendingAction::TogglePlay => {
         // Already flipped optimistically in ui_event; send the target state!
         let want_playing = STATE.with_borrow(|s| s.player.as_ref().is_some_and(|p| p.playing));
         let path = if want_playing {
            "/me/player/play"
         } else {
            "/me/player/pause"
         };
         spotify_api(HttpMethod::Put, path, None).await
      },
      PendingAction::Next => spotify_api(HttpMethod::Post, "/me/player/next", None).await,
      PendingAction::Prev => spotify_api(HttpMethod::Post, "/me/player/previous", None).await,
      PendingAction::Shuffle => {
         // Already flipped optimistically in ui_event; send the target state!
         let on = STATE.with_borrow(|s| s.player.as_ref().is_some_and(|p| p.shuffle));
         spotify_api(HttpMethod::Put, &format!("/me/player/shuffle?state={on}"), None).await
      },
      PendingAction::Repeat => {
         // Already advanced optimistically in ui_event; send the target state!
         let next = STATE.with_borrow(|s| {
            s.player
               .as_ref()
               .map(|p| p.repeat.clone())
               .unwrap_or_else(|| "off".to_owned())
         });
         spotify_api(HttpMethod::Put, &format!("/me/player/repeat?state={next}"), None).await
      },
      PendingAction::MuteToggle => {
         let (target, prev) = STATE.with_borrow_mut(|s| {
            let cur = s.player.as_ref().and_then(|p| p.volume).unwrap_or(0);
            let target = if cur > 0 {
               s.premute_vol = cur;
               0
            } else {
               s.premute_vol.max(10)
            };
            s.pending_vol = Some((target, now() + 4_500));
            if let Some(p) = &mut s.player {
               p.volume = Some(target);
            }
            (target, cur)
         });
         let r = spotify_api(
            HttpMethod::Put,
            &format!("/me/player/volume?volume_percent={target}"),
            None,
         )
         .await;
         if matches!(r, Ok((st, _)) if !(200..300).contains(&st)) || r.is_err() {
            STATE.with_borrow_mut(|s| {
               s.pending_vol = None;
               if let Some(p) = &mut s.player {
                  p.volume = Some(prev);
               }
            });
         }
         r
      },
      PendingAction::PlayTrack(idx) => {
         let payload = STATE.with_borrow(|s| {
            let t = s.tracks.get(idx)?;
            if let Some(ctx) = &s.active_list_uri {
               Some(format!(
                  "{{\"context_uri\":{},\"offset\":{{\"uri\":{}}}}}",
                  json_escape(ctx),
                  json_escape(&t.uri)
               ))
            } else {
               let uris: Vec<String> = s
                  .tracks
                  .iter()
                  .skip(idx)
                  .take(50)
                  .map(|x| json_escape(&x.uri))
                  .collect();
               Some(format!("{{\"uris\":[{}]}}", uris.join(",")))
            }
         });
         if let Some(body) = payload {
            spotify_api(HttpMethod::Put, "/me/player/play", Some(body)).await
         } else {
            return;
         }
      },
      PendingAction::PlaySearchTrack(idx) => {
         let payload = STATE.with_borrow(|s| {
            let t = s.search_tracks.get(idx)?;
            Some(format!("{{\"uris\":[{}]}}", json_escape(&t.uri)))
         });
         if let Some(body) = payload {
            spotify_api(HttpMethod::Put, "/me/player/play", Some(body)).await
         } else {
            return;
         }
      },
      PendingAction::PlayAlbum(idx) => {
         let payload = STATE.with_borrow(|s| {
            let a = s.search_albums.get(idx)?;
            Some(format!("{{\"context_uri\":{}}}", json_escape(&a.uri)))
         });
         if let Some(body) = payload {
            spotify_api(HttpMethod::Put, "/me/player/play", Some(body)).await
         } else {
            return;
         }
      },
   };

   if let Ok((st, ref data)) = res
      && !(200..300).contains(&st)
   {
      toast(&explain_status(st, data.as_ref()));
   } else if let Err(err) = res {
      toast(&format!("Spotify: {err}"));
   }
   sleep(250).await;
   poll_player().await;
   STATE.with_borrow_mut(|s| s.next_poll_ms = now() + 1_200);
   render_panel(false);
}

// ---- UI Building ----

fn stack(gap: Space, align: Align) -> Stack {
   Stack {
      gap,
      align,
      wrap: false,
   }
}

fn txt(value: String, style: TextStyle, color: Option<u32>) -> Result<Node, UiError> {
   Node::create(TAG_STATIC, &Component::Text(Text { value, style, color }))
}

fn icon_btn(tag: u32, label: &str, svg: &str, active: bool) -> Result<Node, UiError> {
   Node::create(
      tag,
      &Component::Button(Button {
         label: label.to_owned(),
         icon: Some(Icon::Svg(svg.to_owned())),
         style: ButtonStyle::Icon,
         active,
         disabled: false,
      }),
   )
}

fn build_tabs(selected: Tab) -> Result<Node, UiError> {
   Node::create_tabs(
      TAG_TABS,
      &Select {
         entries: vec![
            SelectEntry {
               value: "player".to_owned(),
               label: "Player".to_owned(),
            },
            SelectEntry {
               value: "lyrics".to_owned(),
               label: "Lyrics".to_owned(),
            },
            SelectEntry {
               value: "playlists".to_owned(),
               label: "Playlists".to_owned(),
            },
         ],
         selected: Some(selected.as_str().to_owned()),
      },
   )
}

fn panel_opts() -> FloatingPanel {
   let opts = Options::load();
   let w = opts.width.clamp(280.0, 620.0) as f32;
   let h = opts.height.clamp(420.0, 1400.0) as f32;
   let x = opts.pos_x.max(0.0) as f32;
   let y = opts.pos_y.max(0.0) as f32;
   FloatingPanel {
      at: Some((x, y)),
      minimized: false,
      drag_anywhere: false,
      minimizable: true,
      closable: true,
      max_height: PanelHeight::Fixed(h),
      width: PanelWidth::Fixed(w),
      min_width: Some(280.0),
      max_width: Some(620.0),
   }
}

fn clear_children(node: &Node, _old: Option<()>) {
   // Sunbird updates cleanly by rebuilding `body` node inside `root`.
   let _ = node;
}

fn open_panel() {
   let Ok(root) = Node::create(TAG_PANEL_ROOT, &Component::Column(stack(Space::Sm, Align::Stretch)))
   else {
      return;
   };
   let Ok(player_slot) = Node::create(TAG_STATIC, &Component::Column(stack(Space::Sm, Align::Stretch)))
   else {
      return;
   };
   let Ok(lyrics_slot) = Node::create(TAG_STATIC, &Component::Column(stack(Space::Xs, Align::Stretch)))
   else {
      return;
   };
   let Ok(playlists_slot) = Node::create(TAG_STATIC, &Component::Column(stack(Space::Sm, Align::Stretch)))
   else {
      return;
   };
   let Ok(div1) = Node::create(TAG_STATIC, &Component::Divider) else {
      return;
   };
   let Ok(div2) = Node::create(TAG_STATIC, &Component::Divider) else {
      return;
   };
   let Ok(body) = Node::create(TAG_STATIC, &Component::Column(stack(Space::None, Align::Stretch)))
   else {
      return;
   };
   root.insert(&player_slot, None);
   root.insert(&div1, None);
   root.insert(&lyrics_slot, None);
   root.insert(&div2, None);
   root.insert(&playlists_slot, None);

   let mode = Options::load().display_mode;
   let need_lists = STATE.with_borrow(|s| !s.lists_loaded);
   let mounted_res = match mode {
      DisplayMode::Floating => open_floating_panel("Spotify", panel_opts(), &root, None),
      DisplayMode::Dialog => open_dialog(
         &Dialog {
            title: "Spotify".to_owned(),
            subtitle: None,
            size: DialogSize::Medium,
         },
         &root,
         None,
      ),
      DisplayMode::Page => open_page("Spotify", &root),
   };
   match mounted_res {
      Ok(mounted) => {
         STATE.with_borrow_mut(|s| {
            s.panel_open = true;
            s.panel = Some(PanelHandles {
               _mounted: mounted,
               mode,
               root,
               player_slot,
               lyrics_slot,
               playlists_slot,
               body,
               lyrics_body: None,
               playlists_body: None,
               cover_node: None,
               title_node: None,
               sub_node: None,
               time_label: None,
               seek_slider: None,
               vol_label: None,
               vol_slider: None,
               lyric_preview: None,
               btn_shuffle: None,
               btn_play: None,
               btn_repeat: None,
               btn_mute: None,
               last_cover_url: String::new(),
               built_tab: None,
               built_list_view: None,
               built_lists_ver: u64::MAX,
               built_tracks_ver: u64::MAX,
               built_search_ver: u64::MAX,
               built_lyrics_ver: u64::MAX,
               built_cur_track: String::new(),
               built_lyric_idx: None,
            });
            if let Some((btn, _)) = &s.header_btn {
               let _ = btn.update(&header_btn_component(true));
            }
         });
         render_panel(true);
         if need_lists {
            defer(TAG_LOAD_LISTS, 0);
         }
      },
      Err(err) => {
         toast(&format!("Could not open Spotify panel: {}", err.name()));
      },
   }
}

fn close_panel() {
   STATE.with_borrow_mut(|s| {
      s.panel_open = false;
      s.panel = None;
      if let Some((btn, _)) = &s.header_btn {
         let _ = btn.update(&header_btn_component(false));
      }
   });
}

fn swap_body(p: &mut PanelHandles, new_body: Node) {
   // Replace player slot in place without disturbing lyrics/playlists order.
   let before = Some(&p.player_slot);
   let _ = before;
   let _ = p.body.update(&Component::Column(stack(Space::None, Align::Stretch)));
   p.player_slot.remove(&p.body);
   p.player_slot.insert(&new_body, None);
   p.body = new_body;
}

fn swap_lyrics(p: &mut PanelHandles, new_node: Node) {
   if let Some(old) = p.lyrics_body.take() {
      p.lyrics_slot.remove(&old);
   }
   p.lyrics_slot.insert(&new_node, None);
   p.lyrics_body = Some(new_node);
}

fn swap_playlists(p: &mut PanelHandles, new_node: Node) {
   if let Some(old) = p.playlists_body.take() {
      p.playlists_slot.remove(&old);
   }
   p.playlists_slot.insert(&new_node, None);
   p.playlists_body = Some(new_node);
}

fn render_panel(force: bool) {
   let (list_view, lists_ver, tracks_ver, search_ver, lyrics_ver, cur_track, lyric_idx, open) =
      STATE.with_borrow(|s| {
         let pos = s.player.as_ref().map_or(0, PlayerState::current_pos);
         let cur_id = s
            .player
            .as_ref()
            .map(|p| p.id.clone())
            .unwrap_or_default();
         let lidx = current_lyric_index(&s.lyrics_lines, pos);
         (
            s.list_view.clone(),
            s.lists_ver,
            s.tracks_ver,
            s.search_ver,
            s.lyrics_ver,
            cur_id,
            lidx,
            s.panel_open,
         )
      });
   if !open {
      return;
   }

   render_player_tab(force, cur_track.clone(), lyric_idx);
   render_lyrics_tab(force, lyrics_ver, lyric_idx);
   render_playlists_tab(force, list_view, lists_ver, tracks_ver, search_ver, cur_track);
}

fn render_player_tab(force: bool, _cur_track: String, lyric_idx: Option<usize>) {
   let need_rebuild = STATE.with_borrow(|s| {
      let Some(p) = &s.panel else { return false };
      force || p.built_tab != Some(Tab::Player)
   });

   if need_rebuild {
      let Ok(col) = Node::create(TAG_STATIC, &Component::Column(stack(Space::Sm, Align::Stretch)))
      else {
         return;
      };
      let snapshot = STATE.with_borrow(|s| (s.player.clone(), s.no_spotify, s.last_error.clone()));
      let (player_opt, no_sp, last_err) = snapshot;

      let cover_url = player_opt
         .as_ref()
         .and_then(|p| p.image.clone())
         .unwrap_or_default();
      let cover_node = if !cover_url.is_empty() {
         let center = Node::create(TAG_STATIC, &Component::Column(stack(Space::None, Align::Center)))
            .ok();
         let img = Node::create(
            TAG_STATIC,
            &Component::Image(Image {
               url: cover_url.clone(),
               width: 180,
               height: 180,
            }),
         )
         .ok();
         if let (Some(c), Some(i)) = (&center, &img) {
            c.insert(i, None);
            col.insert(c, None);
         }
         img
      } else {
         None
      };

      let title_text = if no_sp {
         "Link Spotify in Discord Settings".to_owned()
      } else if let Some(pl) = &player_opt {
         truncate(&pl.name, 34)
      } else if !last_err.is_empty() {
         "Spotify Unavailable".to_owned()
      } else {
         "Nothing playing".to_owned()
      };
      let sub_text = if let Some(pl) = &player_opt {
         if pl.album.is_empty() {
            truncate(&pl.artists, 40)
         } else {
            truncate(&format!("{} · {}", pl.artists, pl.album), 40)
         }
      } else if !last_err.is_empty() {
         truncate(&last_err, 52)
      } else {
         "Start playing a song on Spotify".to_owned()
      };

      let title_node = txt(title_text, TextStyle::Heading, None).ok();
      let sub_node = txt(sub_text, TextStyle::Muted, None).ok();
      if let Some(n) = &title_node {
         col.insert(n, None);
      }
      if let Some(n) = &sub_node {
         col.insert(n, None);
      }

      if let Ok(div) = Node::create(TAG_STATIC, &Component::Divider) {
         col.insert(&div, None);
      }

      // Time readout + interactive seek slider
      let (pos, dur, frac) = player_opt.as_ref().map_or((0, 0, 0.0f32), |pl| {
         let po = pl.current_pos();
         let du = pl.duration_ms;
         let f = if du > 0 {
            ((po as f64 / du as f64) * 100.0).clamp(0.0, 100.0) as f32
         } else {
            0.0
         };
         (po, du, f)
      });
      let time_label = txt(
         format!("{}  /  {}", fmt_ms(pos), fmt_ms(dur)),
         TextStyle::Label,
         None,
      )
      .ok();
      if let Some(n) = &time_label {
         col.insert(n, None);
      }
      let seek_slider = Node::create_slider(
         TAG_SEEK_SLIDER,
         &Slider {
            min: 0.0,
            max: 100.0,
            step: 1.0,
            value: frac,
            marks: Vec::new(),
         },
      )
      .ok();
      if let Some(n) = &seek_slider {
         col.insert(n, None);
      }

      // Playback transport controls
      let (playing, shuffle, repeat) = player_opt
         .as_ref()
         .map_or((false, false, "off".to_owned()), |pl| {
            (pl.playing, pl.shuffle, pl.repeat.clone())
         });
      let btn_shuffle = icon_btn(TAG_SHUFFLE, "Shuffle", ICON_SHUFFLE, shuffle).ok();
      let btn_prev = icon_btn(TAG_PREV, "Previous", ICON_PREV, false).ok();
      let btn_play = icon_btn(
         TAG_PLAY_PAUSE,
         if playing { "Pause" } else { "Play" },
         if playing { ICON_PAUSE } else { ICON_PLAY },
         playing,
      )
      .ok();
      let btn_next = icon_btn(TAG_NEXT, "Next", ICON_NEXT, false).ok();
      let btn_repeat = icon_btn(
         TAG_REPEAT,
         "Repeat",
         if repeat == "track" {
            ICON_REPEAT_ONE
         } else {
            ICON_REPEAT
         },
         repeat != "off",
      )
      .ok();
      let show_vol = STATE.with_borrow(|s| s.show_volume);
      let btn_vol_toggle = icon_btn(
         TAG_TOGGLE_VOL,
         if show_vol { "Hide Volume" } else { "Show Volume" },
         ICON_VOLUME,
         show_vol,
      )
      .ok();
      if let Ok(ctrl_wrap) = Node::create(
         TAG_STATIC,
         &Component::Column(stack(Space::None, Align::Center)),
      ) && let Ok(ctrl_row) = Node::create(
         TAG_STATIC,
         &Component::Row(stack(Space::Sm, Align::Center)),
      ) {
         for b in [
            &btn_shuffle,
            &btn_prev,
            &btn_play,
            &btn_next,
            &btn_repeat,
            &btn_vol_toggle,
         ] {
            if let Some(n) = b {
               ctrl_row.insert(n, None);
            }
         }
         ctrl_wrap.insert(&ctrl_row, None);
         col.insert(&ctrl_wrap, None);
      }

      let vol = player_opt.as_ref().and_then(|pl| pl.volume).unwrap_or(100);
      let (btn_mute, vol_label, vol_slider) = if show_vol {
         let bm = icon_btn(
            TAG_MUTE,
            if vol == 0 { "Unmute" } else { "Mute" },
            ICON_VOLUME,
            vol == 0,
         )
         .ok();
         let vl = txt(
            format!("Volume  {vol}%{}", if vol == 0 { " (muted)" } else { "" }),
            TextStyle::Label,
            None,
         )
         .ok();
         if let Ok(vr) = Node::create(TAG_STATIC, &Component::Row(stack(Space::Sm, Align::Center)))
         {
            if let Some(m) = &bm {
               vr.insert(m, None);
            }
            if let Some(lbl) = &vl {
               vr.insert(lbl, None);
            }
            col.insert(&vr, None);
         }
         let vs = Node::create_slider(
            TAG_VOL_SLIDER,
            &Slider {
               min: 0.0,
               max: 100.0,
               step: 1.0,
               value: vol as f32,
               marks: Vec::new(),
            },
         )
         .ok();
         if let Some(n) = &vs {
            col.insert(n, None);
         }
         (bm, vl, vs)
      } else {
         (None, None, None)
      };

      let lyric_preview: Option<Node> = None;

      STATE.with_borrow_mut(|s| {
         if let Some(p) = &mut s.panel {
            swap_body(p, col);
            p.cover_node = cover_node;
            p.title_node = title_node;
            p.sub_node = sub_node;
            p.time_label = time_label;
            p.seek_slider = seek_slider;
            p.vol_label = vol_label;
            p.vol_slider = vol_slider;
            p.lyric_preview = lyric_preview;
            p.btn_shuffle = btn_shuffle;
            p.btn_play = btn_play;
            p.btn_repeat = btn_repeat;
            p.btn_mute = btn_mute;
            p.last_cover_url = cover_url;
            p.built_tab = Some(Tab::Player);
         }
      });
      return;
   }

   // Fast in-place update without recreating sliders or flickering the album art!
   let t = now();
   STATE.with_borrow_mut(|s| {
      let player_opt = s.player.clone();
      let seek_locked = t < s.seek_drag_until;
      let vol_locked = t < s.vol_drag_until;
      let preview_text = lyric_idx
         .and_then(|i| s.lyrics_lines.get(i))
         .map(|l| l.text.clone())
         .unwrap_or_default();

      let Some(p) = &mut s.panel else { return };
      if let Some(pl) = &player_opt {
         // Rebuild if cover URL changed
         let new_url = pl.image.clone().unwrap_or_default();
         if new_url != p.last_cover_url {
            if let Some(cn) = &p.cover_node
               && !new_url.is_empty()
            {
               let _ = cn.update(&Component::Image(Image {
                  url: new_url.clone(),
                  width: 180,
                  height: 180,
               }));
               p.last_cover_url = new_url;
            }
         }
         if let Some(tn) = &p.title_node {
            let _ = tn.update(&Component::Text(Text {
               value: truncate(&pl.name, 34),
               style: TextStyle::Heading,
               color: None,
            }));
         }
         if let Some(sn) = &p.sub_node {
            let sub = if pl.album.is_empty() {
               truncate(&pl.artists, 40)
            } else {
               truncate(&format!("{} · {}", pl.artists, pl.album), 40)
            };
            let _ = sn.update(&Component::Text(Text {
               value: sub,
               style: TextStyle::Muted,
               color: None,
            }));
         }
         let pos = pl.current_pos();
         if let Some(tl) = &p.time_label {
            let _ = tl.update(&Component::Text(Text {
               value: format!("{}  /  {}", fmt_ms(pos), fmt_ms(pl.duration_ms)),
               style: TextStyle::Label,
               color: None,
            }));
         }
         if !seek_locked
            && let Some(ss) = &p.seek_slider
         {
            let frac = if pl.duration_ms > 0 {
               ((pos as f64 / pl.duration_ms as f64) * 100.0).clamp(0.0, 100.0) as f32
            } else {
               0.0
            };
            let _ = ss.update_slider(&Slider {
               min: 0.0,
               max: 100.0,
               step: 1.0,
               value: frac,
               marks: Vec::new(),
            });
         }
         let vol = pl.volume.unwrap_or(100);
         if let Some(vl) = &p.vol_label {
            let _ = vl.update(&Component::Text(Text {
               value: format!("Volume  {vol}%{}", if vol == 0 { " (muted)" } else { "" }),
               style: TextStyle::Label,
               color: None,
            }));
         }
         if !vol_locked
            && let Some(vs) = &p.vol_slider
         {
            let _ = vs.update_slider(&Slider {
               min: 0.0,
               max: 100.0,
               step: 1.0,
               value: vol as f32,
               marks: Vec::new(),
            });
         }
         if let Some(b) = &p.btn_shuffle {
            let _ = b.update(&Component::Button(Button {
               label: "Shuffle".to_owned(),
               icon: Some(Icon::Svg(ICON_SHUFFLE.to_owned())),
               style: ButtonStyle::Icon,
               active: pl.shuffle,
               disabled: false,
            }));
         }
         if let Some(b) = &p.btn_play {
            let _ = b.update(&Component::Button(Button {
               label: if pl.playing { "Pause" } else { "Play" }.to_owned(),
               icon: Some(Icon::Svg(
                  if pl.playing { ICON_PAUSE } else { ICON_PLAY }.to_owned(),
               )),
               style: ButtonStyle::Icon,
               active: pl.playing,
               disabled: false,
            }));
         }
         if let Some(b) = &p.btn_repeat {
            let _ = b.update(&Component::Button(Button {
               label: "Repeat".to_owned(),
               icon: Some(Icon::Svg(
                  if pl.repeat == "track" {
                     ICON_REPEAT_ONE
                  } else {
                     ICON_REPEAT
                  }
                  .to_owned(),
               )),
               style: ButtonStyle::Icon,
               active: pl.repeat != "off",
               disabled: false,
            }));
         }
         if let Some(b) = &p.btn_mute {
            let _ = b.update(&Component::Button(Button {
               label: if vol == 0 { "Unmute" } else { "Mute" }.to_owned(),
               icon: Some(Icon::Svg(ICON_VOLUME.to_owned())),
               style: ButtonStyle::Icon,
               active: vol == 0,
               disabled: false,
            }));
         }
      }
      if p.built_lyric_idx != lyric_idx
         && let Some(lp) = &p.lyric_preview
      {
         let _ = lp.update(&Component::Text(Text {
            value: preview_text,
            style: TextStyle::Muted,
            color: Some(0x58_65F2),
         }));
         p.built_lyric_idx = lyric_idx;
      }
   });
}

fn render_lyrics_tab(force: bool, lyrics_ver: u64, lyric_idx: Option<usize>) {
   let need = STATE.with_borrow(|s| {
      let Some(p) = &s.panel else { return false };
      force
         || p.lyrics_body.is_none()
         || p.built_lyrics_ver != lyrics_ver
         || p.built_lyric_idx != lyric_idx
   });
   if !need {
      return;
   }

   let Ok(col) = Node::create(
      TAG_STATIC,
      &Component::Column(stack(Space::Xs, Align::Stretch)),
   ) else {
      return;
   };

   if let Ok(hdr) = txt("LYRICS".to_owned(), TextStyle::Label, Some(0x1D_B954)) {
      col.insert(&hdr, None);
   }

   STATE.with_borrow(|s| {
      if s.lyrics_loading {
         if let Ok(n) = txt("Loading lyrics…".to_owned(), TextStyle::Muted, None) {
            col.insert(&n, None);
         }
      } else if s.lyrics_lines.is_empty() {
         if let Ok(n) = txt(
            "No synced lyrics found.".to_owned(),
            TextStyle::Muted,
            None,
         ) {
            col.insert(&n, None);
         }
      } else {
         let total = s.lyrics_lines.len();
         let center = lyric_idx.unwrap_or(0);
         let start = center.saturating_sub(2);
         let end = (start + 5).min(total);
         let start = end.saturating_sub(5);
         for i in start..end {
            let line = &s.lyrics_lines[i];
            let text = if line.text.is_empty() {
               "♪".to_owned()
            } else {
               truncate(&line.text, 52)
            };
            let is_cur = lyric_idx == Some(i);
            let style = if is_cur {
               TextStyle::Body
            } else {
               TextStyle::Muted
            };
            let color = if is_cur { Some(0x1D_B954) } else { None };
            if let Ok(n) = txt(text, style, color) {
               col.insert(&n, None);
            }
         }
      }
   });

   STATE.with_borrow_mut(|s| {
      if let Some(p) = &mut s.panel {
         swap_lyrics(p, col);
         p.built_lyrics_ver = lyrics_ver;
         p.built_lyric_idx = lyric_idx;
      }
   });
}

fn render_playlists_tab(
   force: bool,
   view: ListView,
   lists_ver: u64,
   tracks_ver: u64,
   search_ver: u64,
   cur_track_uri: String,
) {
   let need = STATE.with_borrow(|s| {
      let Some(p) = &s.panel else { return false };
      force
         || p.playlists_body.is_none()
         || p.built_list_view.as_ref() != Some(&view)
         || p.built_lists_ver != lists_ver
         || p.built_tracks_ver != tracks_ver
         || p.built_search_ver != search_ver
         || p.built_cur_track != cur_track_uri
   });
   if !need {
      return;
   }

   let Ok(col) = Node::create(TAG_STATIC, &Component::Column(stack(Space::Sm, Align::Stretch)))
   else {
      return;
   };

   match view {
      ListView::Lists => {
         // ── Search bar (songs & albums) ──
         let (cur_q, s_loading, has_results, s_err) = STATE.with_borrow(|s| {
            (
               s.search_query.clone(),
               s.search_loading,
               !s.search_tracks.is_empty() || !s.search_albums.is_empty(),
               s.search_error.clone(),
            )
         });
         if let Ok(srow) =
            Node::create(TAG_STATIC, &Component::Row(stack(Space::Xs, Align::Center)))
         {
            if let Ok(inp) = Node::create(
               TAG_SEARCH_INPUT,
               &Component::Input(Input {
                  initial: cur_q.clone(),
                  placeholder: "Search songs or albums…".to_owned(),
                  style: InputStyle::Search,
                  multiline: false,
               }),
            ) {
               srow.insert(&inp, None);
            }
            if let Ok(go) = Node::create(
               TAG_SEARCH_BTN,
               &Component::Button(Button {
                  label: "Go".to_owned(),
                  icon: None,
                  style: ButtonStyle::Primary,
                  active: false,
                  disabled: false,
               }),
            ) {
               srow.insert(&go, None);
            }
            if !cur_q.is_empty() || has_results || !s_err.is_empty() {
               if let Ok(clr) = Node::create(
                  TAG_SEARCH_CLEAR,
                  &Component::Button(Button {
                     label: "×".to_owned(),
                     icon: None,
                     style: ButtonStyle::Ghost,
                     active: false,
                     disabled: false,
                  }),
               ) {
                  srow.insert(&clr, None);
               }
            }
            col.insert(&srow, None);
         }

         if s_loading {
            if let Ok(n) = txt("Searching Spotify…".to_owned(), TextStyle::Muted, None) {
               col.insert(&n, None);
            }
         } else if !s_err.is_empty() {
            if let Ok(n) = txt(format!("Search error: {s_err}"), TextStyle::Muted, Some(0xFFFF_6E6E)) {
               col.insert(&n, None);
            }
         } else if has_results {
            if let Ok(sr_scroll) = Node::create(
               TAG_STATIC,
               &Component::Column(stack(Space::Xs, Align::Stretch)),
            ) {
               STATE.with_borrow(|s| {
                  if !s.search_tracks.is_empty() {
                     if let Ok(h) = txt("Songs".to_owned(), TextStyle::Label, Some(0xFF1D_B954)) {
                        sr_scroll.insert(&h, None);
                     }
                     for (i, t) in s.search_tracks.iter().enumerate() {
                        let Ok(row) = Node::create(
                           TAG_STATIC,
                           &Component::Row(stack(Space::Sm, Align::Center)),
                        ) else {
                           continue;
                        };
                        if let Some(url) = &t.image
                           && let Ok(img) = Node::create(
                              TAG_STATIC,
                              &Component::Image(Image {
                                 url: url.clone(),
                                 width: 40,
                                 height: 40,
                              }),
                           )
                        {
                           row.insert(&img, None);
                        }
                        if let Ok(meta) = Node::create(
                           TAG_STATIC,
                           &Component::Column(stack(Space::None, Align::Start)),
                        ) {
                           if let Ok(btn) = Node::create(
                              TAG_SEARCH_TRACK_BASE + i as u32,
                              &Component::Button(Button {
                                 label: truncate(&t.name, 26),
                                 icon: None,
                                 style: ButtonStyle::Ghost,
                                 active: false,
                                 disabled: false,
                              }),
                           ) {
                              meta.insert(&btn, None);
                           }
                           if let Ok(sub) = txt(truncate(&t.artists, 28), TextStyle::Muted, None) {
                              meta.insert(&sub, None);
                           }
                           row.insert(&meta, None);
                        }
                        sr_scroll.insert(&row, None);
                     }
                  }
                  if !s.search_albums.is_empty() {
                     if let Ok(h) = txt("Albums".to_owned(), TextStyle::Label, Some(0xFF1D_B954)) {
                        sr_scroll.insert(&h, None);
                     }
                     for (i, a) in s.search_albums.iter().enumerate() {
                        let Ok(row) = Node::create(
                           TAG_STATIC,
                           &Component::Row(stack(Space::Sm, Align::Center)),
                        ) else {
                           continue;
                        };
                        if let Some(url) = &a.image
                           && let Ok(img) = Node::create(
                              TAG_STATIC,
                              &Component::Image(Image {
                                 url: url.clone(),
                                 width: 40,
                                 height: 40,
                              }),
                           )
                        {
                           row.insert(&img, None);
                        }
                        if let Ok(meta) = Node::create(
                           TAG_STATIC,
                           &Component::Column(stack(Space::None, Align::Start)),
                        ) {
                           if let Ok(btn) = Node::create(
                              TAG_SEARCH_ALBUM_BASE + i as u32,
                              &Component::Button(Button {
                                 label: truncate(&a.name, 26),
                                 icon: None,
                                 style: ButtonStyle::Ghost,
                                 active: false,
                                 disabled: false,
                              }),
                           ) {
                              meta.insert(&btn, None);
                           }
                           let sub_txt = if a.total_tracks > 0 {
                              format!("{} • {} tracks", truncate(&a.artists, 20), a.total_tracks)
                           } else {
                              truncate(&a.artists, 28)
                           };
                           if let Ok(sub) = txt(sub_txt, TextStyle::Muted, None) {
                              meta.insert(&sub, None);
                           }
                           row.insert(&meta, None);
                        }
                        sr_scroll.insert(&row, None);
                     }
                  }
               });
               col.insert(&sr_scroll, None);
            }
         }

         if let Ok(hdr) =
            Node::create(TAG_STATIC, &Component::Row(stack(Space::Sm, Align::Center)))
         {
            if let Ok(t) = txt("Your playlists".to_owned(), TextStyle::Heading, None) {
               hdr.insert(&t, None);
            }
            if let Ok(rf) = Node::create(
               TAG_REFRESH_LISTS,
               &Component::Button(Button {
                  label: "Refresh".to_owned(),
                  icon: None,
                  style: ButtonStyle::Ghost,
                  active: false,
                  disabled: false,
               }),
            ) {
               hdr.insert(&rf, None);
            }
            col.insert(&hdr, None);
         }

         let Ok(scroll) = Node::create(
            TAG_STATIC,
            &Component::Column(stack(Space::Xs, Align::Stretch)),
         ) else {
            return;
         };

         STATE.with_borrow(|s| {
            if s.lists_loading && s.lists.is_empty() {
               if let Ok(n) = txt("Loading playlists…".to_owned(), TextStyle::Muted, None) {
                  scroll.insert(&n, None);
               }
            }
            for (i, e) in s.lists.iter().enumerate() {
               let Ok(row) = Node::create(
                  TAG_STATIC,
                  &Component::Row(stack(Space::Sm, Align::Center)),
               ) else {
                  continue;
               };
               if let Some(url) = &e.image
                  && let Ok(img) = Node::create(
                     TAG_STATIC,
                     &Component::Image(Image {
                        url: url.clone(),
                        width: 44,
                        height: 44,
                     }),
                  )
               {
                  row.insert(&img, None);
               }
               if let Ok(meta) = Node::create(
                  TAG_STATIC,
                  &Component::Column(stack(Space::None, Align::Start)),
               ) {
                  if let Ok(name_btn) = Node::create(
                     TAG_PLAYLIST_BASE + i as u32,
                     &Component::Button(Button {
                        label: truncate(&e.name, 28),
                        icon: None,
                        style: ButtonStyle::Ghost,
                        active: false,
                        disabled: false,
                     }),
                  ) {
                     meta.insert(&name_btn, None);
                  }
                  let sub = if e.total > 0 {
                     format!("{} songs", e.total)
                  } else {
                     "Saved songs".to_owned()
                  };
                  if let Ok(sub_n) = txt(sub, TextStyle::Muted, None) {
                     meta.insert(&sub_n, None);
                  }
                  row.insert(&meta, None);
               }
               scroll.insert(&row, None);
            }
         });
         col.insert(&scroll, None);
      },
      ListView::Tracks => {
         if let Ok(hdr) =
            Node::create(TAG_STATIC, &Component::Row(stack(Space::Sm, Align::Center)))
         {
            if let Ok(back) = Node::create(
               TAG_BACK_LISTS,
               &Component::Button(Button {
                  label: "< Back".to_owned(),
                  icon: None,
                  style: ButtonStyle::Ghost,
                  active: false,
                  disabled: false,
               }),
            ) {
               hdr.insert(&back, None);
            }
            let title = STATE.with_borrow(|s| truncate(&s.active_list_name, 22));
            if let Ok(t) = txt(title, TextStyle::Heading, None) {
               hdr.insert(&t, None);
            }
            col.insert(&hdr, None);
         }

         let Ok(scroll) = Node::create(
            TAG_STATIC,
            &Component::Scroll(sunbird::plugin::ui::Scroll {
               max_height: Some(470),
               columns: 1,
            }),
         ) else {
            return;
         };

         STATE.with_borrow(|s| {
            let playing_uri = s.player.as_ref().map(|p| p.uri.as_str()).unwrap_or("");
            if s.tracks_loading && s.tracks.is_empty() {
               if let Ok(n) = txt("Loading songs…".to_owned(), TextStyle::Muted, None) {
                  scroll.insert(&n, None);
               }
            }
            for (i, t) in s.tracks.iter().enumerate() {
               let is_cur = !playing_uri.is_empty() && t.uri == playing_uri;
               let Ok(row) = Node::create(
                  TAG_STATIC,
                  &Component::Row(stack(Space::Sm, Align::Center)),
               ) else {
                  continue;
               };
               if let Some(url) = &t.image
                  && let Ok(img) = Node::create(
                     TAG_STATIC,
                     &Component::Image(Image {
                        url: url.clone(),
                        width: 42,
                        height: 42,
                     }),
                  )
               {
                  row.insert(&img, None);
               }
               if let Ok(meta) = Node::create(
                  TAG_STATIC,
                  &Component::Column(stack(Space::None, Align::Start)),
               ) {
                  let col_accent = if is_cur { Some(0x58_65F2) } else { None };
                  if let Ok(n) = txt(truncate(&t.name, 24), TextStyle::Body, col_accent) {
                     meta.insert(&n, None);
                  }
                  if let Ok(a) = txt(truncate(&t.artists, 26), TextStyle::Muted, None) {
                     meta.insert(&a, None);
                  }
                  row.insert(&meta, None);
               }
               if let Ok(play_btn) = Node::create(
                  TAG_TRACK_BASE + i as u32,
                  &Component::Button(Button {
                     label: if is_cur { "Playing" } else { "Play" }.to_owned(),
                     icon: Some(Icon::Svg(ICON_PLAY.to_owned())),
                     style: ButtonStyle::Icon,
                     active: is_cur,
                     disabled: false,
                  }),
               ) {
                  row.insert(&play_btn, None);
               }
               scroll.insert(&row, None);
            }
         });
         col.insert(&scroll, None);
      },
   }

   STATE.with_borrow_mut(|s| {
      if let Some(p) = &mut s.panel {
         swap_playlists(p, col);
         p.built_list_view = Some(view);
         p.built_lists_ver = lists_ver;
         p.built_tracks_ver = tracks_ver;
         p.built_search_ver = search_ver;
         p.built_cur_track = cur_track_uri;
      }
   });
}

// ---- Plugin entry ----

struct SpotifyPanel;

#[sunbird_sdk::plugin(
   platform: "desktop",
   settings: Options,
   grants: [discord_read, http],
   description: "Full Spotify player with Floating/Dialog/Page display modes, search (songs & albums), album art, playlists with covers, synced lyrics, and anti-glitch sliders",
   version: "0.9.1",
   author: "SPIDER",
)]
impl Plugin for SpotifyPanel {
   async fn init() -> Result<(), String> {
      let saved = load_saved_pos();
      STATE.with_borrow_mut(|s| {
         s.saved_pos = saved;
      });
      remount_toggle_btn()?;

      if Options::load().auto_open {
         open_panel();
      }
      defer(TAG_POLL_LOOP, 0);
      Ok(())
   }

   async fn deferred(tag: u32, id: u64) {
      match tag {
         TAG_POLL_LOOP => {
            while STATE.with_borrow(|s| s.alive) {
               let should_poll = STATE.with_borrow(|s| now() >= s.next_poll_ms);
               if should_poll {
                  poll_player().await;
               }
               render_panel(false);
               sleep(400).await;
            }
         },
         TAG_VOL_COMMIT => {
            sleep(300).await;
            let commit = STATE.with_borrow(|s| {
               if s.vol_seq == id {
                  Some(s.pending_vol_target)
               } else {
                  None
               }
            });
            if let Some(v) = commit {
               let r = spotify_api(
                  HttpMethod::Put,
                  &format!("/me/player/volume?volume_percent={v}"),
                  None,
               )
               .await;
               if let Ok((st, data)) = r
                  && !(200..300).contains(&st)
               {
                  STATE.with_borrow_mut(|s| s.pending_vol = None);
                  toast(&explain_status(st, data.as_ref()));
               }
               STATE.with_borrow_mut(|s| {
                  if s.vol_seq == id {
                     s.vol_drag_until = 0;
                  }
                  s.next_poll_ms = now() + 2_000;
               });
            }
         },
         TAG_SEEK_COMMIT => {
            sleep(350).await;
            let commit = STATE.with_borrow(|s| {
               if s.seek_seq == id {
                  Some(s.pending_seek_target)
               } else {
                  None
               }
            });
            if let Some(ms) = commit {
               let r = spotify_api(
                  HttpMethod::Put,
                  &format!("/me/player/seek?position_ms={ms}"),
                  None,
               )
               .await;
               if let Ok((st, data)) = r
                  && !(200..300).contains(&st)
               {
                  STATE.with_borrow_mut(|s| s.pending_seek = None);
                  toast(&explain_status(st, data.as_ref()));
               }
               STATE.with_borrow_mut(|s| {
                  if s.seek_seq == id {
                     s.seek_drag_until = 0;
                  }
                  s.next_poll_ms = now() + 2_000;
               });
            }
         },
         TAG_LOAD_LISTS => load_playlists().await,
         TAG_LOAD_TRACKS => load_tracks_for(id as usize).await,
         TAG_LOAD_LYRICS => load_lyrics().await,
         TAG_SEARCH_REQ => run_search().await,
         TAG_ACTION_CMD => {
            let act = STATE.with_borrow_mut(|s| s.pending_action.take());
            if let Some(a) = act {
               run_action(a).await;
            }
         },
         _ => {},
      }
   }

   async fn ui_event(tag: u32, event: Event, _place: Place) {
      match (tag, event) {
         (TAG_HEADER_BTN, Event::Press) => {
            let is_open = STATE.with_borrow(|s| s.panel_open);
            if is_open {
               close_panel();
            } else {
               open_panel();
               defer(TAG_POLL_LOOP, 0);
            }
         },
         (TAG_PANEL_ROOT, Event::Dismissed) => {
            close_panel();
         },
         (TAG_TABS, Event::Input(val)) => {
            let next_tab = Tab::from_str(&val);
            let need_lists = STATE.with_borrow_mut(|s| {
               s.tab = next_tab;
               next_tab == Tab::Playlists && !s.lists_loaded && !s.lists_loading
            });
            if need_lists {
               defer(TAG_LOAD_LISTS, 0);
            }
            render_panel(true);
         },
         (TAG_SHUFFLE, Event::Press) => {
            STATE.with_borrow_mut(|s| {
               if let Some(pl) = &mut s.player {
                  pl.shuffle = !pl.shuffle;
               }
               s.pending_action = Some(PendingAction::Shuffle);
            });
            render_panel(false);
            defer(TAG_ACTION_CMD, 0);
         },
         (TAG_PREV, Event::Press) => {
            STATE.with_borrow_mut(|s| s.pending_action = Some(PendingAction::Prev));
            defer(TAG_ACTION_CMD, 0);
         },
         (TAG_PLAY_PAUSE, Event::Press) => {
            STATE.with_borrow_mut(|s| {
               if let Some(pl) = &mut s.player {
                  pl.progress_ms = pl.current_pos();
                  pl.ts_ms = now();
                  pl.playing = !pl.playing;
               }
               s.pending_action = Some(PendingAction::TogglePlay);
            });
            render_panel(false);
            defer(TAG_ACTION_CMD, 0);
         },
         (TAG_NEXT, Event::Press) => {
            STATE.with_borrow_mut(|s| s.pending_action = Some(PendingAction::Next));
            defer(TAG_ACTION_CMD, 0);
         },
         (TAG_REPEAT, Event::Press) => {
            STATE.with_borrow_mut(|s| {
               if let Some(pl) = &mut s.player {
                  pl.repeat = match pl.repeat.as_str() {
                     "off" => "context",
                     "context" => "track",
                     _ => "off",
                  }
                  .to_owned();
               }
               s.pending_action = Some(PendingAction::Repeat);
            });
            render_panel(false);
            defer(TAG_ACTION_CMD, 0);
         },
         (TAG_TOGGLE_VOL, Event::Press) => {
            STATE.with_borrow_mut(|s| s.show_volume = !s.show_volume);
            render_panel(true);
         },
         (TAG_MUTE, Event::Press) => {
            STATE.with_borrow_mut(|s| s.pending_action = Some(PendingAction::MuteToggle));
            defer(TAG_ACTION_CMD, 0);
         },
         (TAG_VOL_SLIDER, Event::Input(raw)) => {
            let Ok(v) = raw.parse::<f64>() else { return };
            let val = v.round().clamp(0.0, 100.0) as i64;
            let seq = STATE.with_borrow_mut(|s| {
               let t = now();
               s.vol_seq += 1;
               s.pending_vol_target = val;
               s.pending_vol = Some((val, t + 5_000));
               s.vol_drag_until = t + 1_200;
               if let Some(p) = &mut s.player {
                  p.volume = Some(val);
               }
               if let Some(panel) = &s.panel
                  && let Some(vl) = &panel.vol_label
               {
                  let _ = vl.update(&Component::Text(Text {
                     value: format!("Volume  {val}%{}", if val == 0 { " (muted)" } else { "" }),
                     style: TextStyle::Label,
                     color: None,
                  }));
               }
               s.vol_seq
            });
            defer(TAG_VOL_COMMIT, seq);
         },
         (TAG_SEEK_SLIDER, Event::Input(raw)) => {
            let Ok(v) = raw.parse::<f64>() else { return };
            let seq = STATE.with_borrow_mut(|s| {
               let Some(p) = &mut s.player else { return None };
               let dur = p.duration_ms;
               let target = ((v.clamp(0.0, 100.0) / 100.0) * dur as f64)
                  .round() as u64;
               let target = target.min(dur.saturating_sub(500));
               let t = now();
               s.seek_seq += 1;
               s.pending_seek_target = target;
               s.pending_seek = Some((target, t, t + 5_000));
               s.seek_drag_until = t + 1_200;
               p.progress_ms = target;
               p.ts_ms = t;
               if let Some(panel) = &s.panel
                  && let Some(tl) = &panel.time_label
               {
                  let _ = tl.update(&Component::Text(Text {
                     value: format!("{}  /  {}", fmt_ms(target), fmt_ms(dur)),
                     style: TextStyle::Label,
                     color: None,
                  }));
               }
               Some(s.seek_seq)
            });
            if let Some(seq) = seq {
               defer(TAG_SEEK_COMMIT, seq);
            }
         },
         (TAG_BACK_LISTS, Event::Press) => {
            STATE.with_borrow_mut(|s| s.list_view = ListView::Lists);
            render_panel(true);
         },
         (TAG_REFRESH_LISTS, Event::Press) => {
            STATE.with_borrow_mut(|s| s.lists_loaded = false);
            defer(TAG_LOAD_LISTS, 0);
         },
         (t, Event::Press) if (TAG_PLAYLIST_BASE..TAG_TRACK_BASE).contains(&t) => {
            let idx = (t - TAG_PLAYLIST_BASE) as u64;
            defer(TAG_LOAD_TRACKS, idx);
         },
         (TAG_SEARCH_INPUT, Event::Input(val)) => {
            STATE.with_borrow_mut(|s| s.search_query = val);
         },
         (TAG_SEARCH_INPUT, Event::Submit(val)) => {
            STATE.with_borrow_mut(|s| s.search_query = val);
            defer(TAG_SEARCH_REQ, 0);
         },
         (TAG_SEARCH_BTN, Event::Press) => {
            defer(TAG_SEARCH_REQ, 0);
         },
         (TAG_SEARCH_CLEAR, Event::Press) => {
            STATE.with_borrow_mut(|s| {
               s.search_query.clear();
               s.search_loading = false;
               s.search_tracks.clear();
               s.search_albums.clear();
               s.search_error.clear();
               s.search_ver += 1;
            });
            render_panel(true);
         },
         (t, Event::Press) if (TAG_TRACK_BASE..TAG_SEARCH_TRACK_BASE).contains(&t) => {
            let idx = (t - TAG_TRACK_BASE) as usize;
            STATE.with_borrow_mut(|s| s.pending_action = Some(PendingAction::PlayTrack(idx)));
            defer(TAG_ACTION_CMD, 0);
         },
         (t, Event::Press) if (TAG_SEARCH_TRACK_BASE..TAG_SEARCH_ALBUM_BASE).contains(&t) => {
            let idx = (t - TAG_SEARCH_TRACK_BASE) as usize;
            STATE.with_borrow_mut(|s| s.pending_action = Some(PendingAction::PlaySearchTrack(idx)));
            defer(TAG_ACTION_CMD, 0);
         },
         (t, Event::Press) if t >= TAG_SEARCH_ALBUM_BASE => {
            let idx = (t - TAG_SEARCH_ALBUM_BASE) as usize;
            STATE.with_borrow_mut(|s| s.pending_action = Some(PendingAction::PlayAlbum(idx)));
            defer(TAG_ACTION_CMD, 0);
         },
         _ => {},
      }
   }

   async fn setting_changed(_key: OptionsKey, settings: Options) {
      let need_remount = STATE.with_borrow(|s| s.mounted_loc != Some(settings.button_location));
      if need_remount {
         let _ = remount_toggle_btn();
      } else {
         STATE.with_borrow(|s| {
            if let Some((btn, _)) = &s.header_btn {
               let _ = btn.update(&header_btn_component(s.panel_open));
            }
         });
      }
      let reopen = STATE.with_borrow(|s| {
         s.panel.as_ref().is_some_and(|p| p.mode != settings.display_mode)
      });
      if reopen {
         close_panel();
         open_panel();
      } else {
         STATE.with_borrow(|s| {
            if let Some(p) = &s.panel
               && p.mode == DisplayMode::Floating
            {
               let _ = set_floating_panel(&p._mounted, panel_opts());
            }
         });
      }
   }
}

#[allow(dead_code)]
fn _unused() {
   let _ = save_pos;
   let _ = build_tabs;
   let _ = clear_children;
}
