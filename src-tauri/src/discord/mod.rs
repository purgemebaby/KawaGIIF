/** Memes fired from a Discord call ("Party"). Friends in the call click a meme in their KawaGIIF and it plays on ours,
 exactly as its hotkey would (same cooldown, memory check and "memes at once"); the sound reaches the call through
 VB-Cable. It runs on the Discord Social SDK, with no server of our own:

 - The host publishes a lobby (its meme list on its own member's metadata) and a Rich Presence with a Join button.
 - A friend joins through that button, or from our Party screen (a join request the host answers). Their KawaGIIF joins
   the lobby and reads the list; the host sends tiny previews of the memes as lobby messages.
 - Each click is one lobby message (`kg1:fire:<id>`). The host fires it only for people it allowed who are in the same
   voice call (when Discord tells us who is; otherwise the allowlist alone decides).

 Until Discord grants "Comms Access", lobby messages and lobby creates/joins are capped at 100 per 2 h for the whole
 app, so fires and previews are the only messages. One thread owns the SDK client; commands reach it through a channel
 and SDK callbacks come back to it as events. */
mod client;
mod ffi;
mod preview;
pub mod protocol;
mod store;

use serde::Serialize;
use std::collections::{HashMap, HashSet};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Listener, Manager, State};

use crate::error::{AppError, AppResult};
use crate::memeboard;
use crate::window_manager;
use client::{Client, Friend, Invite, Presence, UserInfo, PARTY_MAX};
use ffi::{CallResult, Tokens};
use preview::PreviewCache;
use protocol::{Kind, ShareSource, SharedMeme};
use store::{DiscordStore, Permission, Person, ThumbCache};

/* Personal Note for me:
- The SDK only calls back from inside `RunCallbacks`, on the thread that calls it. So every closure handed to the SDK
  just sends an `Event` down a channel, and the loop handles events with the whole session at hand: no locks, no
  callback re-entering the session. Events never leave this thread, so they may hold SDK handles (`Invite`).
- tauri::Listener: lets Rust listen to the same events the frontend gets (here, `memeboard-changed`).
*/

/** A callback that sends the event built from its arguments to the session's thread (where the SDK calls it anyway). */
macro_rules! forward {
    ($events:expr, |$($arg:pat_param),*| $event:expr) => {{
        let events = $events.clone();
        move |$($arg),*| { let _ = events.send($event); }
    }};
}

/** The app's id in the Discord Developer Portal ("KawaGIIF"). Public by nature: it goes in every request. */
const APP_ID: u64 = 1_576_302_937_846_583_326;
/** How often the loop pumps the SDK. */
const TICK: Duration = Duration::from_millis(16);
/** The least time between two rewrites of the lobby's meme list: each one spends from the lobby-update budget. */
const REPUBLISH_EVERY: Duration = Duration::from_secs(60);
/** A second click on the same meme within this is dropped, so a double click doesn't spend two messages. */
const SEND_DEBOUNCE: Duration = Duration::from_secs(1);
/** How long a fresh guest waits for the host's meme list to reach it before giving up on the join. */
const JOIN_WAIT: Duration = Duration::from_secs(8);
/** How often the friends list is read again (statuses and presences change without telling us every time). */
const FRIENDS_EVERY: Duration = Duration::from_secs(20);
/** The least time between two reads of the friends list when Discord reports changes. */
const FRIENDS_SOON: Duration = Duration::from_secs(2);
/** How long a join request we sent waits for the host's go-ahead. */
const REQUEST_WAIT: Duration = Duration::from_secs(300);
/** Friends shown at most (online first). */
const MAX_FRIENDS: usize = 150;
/** Discord's "invalid grant" family: the saved refresh token is no good any more. */
const AUTH_REFUSED: [i32; 2] = [400, 401];
/** The meme-list format the host writes; guests read this and round 11's "1". */
const LIST_VERSION: &str = "2";



// What the frontend sees
#[derive(Serialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    /// No SDK in this build, or the app isn't registered with Discord yet.
    #[default]
    Unavailable,
    LoggedOut,
    Authorizing,
    Connecting,
    Ready,
    Error,
}

#[derive(Serialize, Clone, PartialEq, Debug)]
pub struct PersonView { pub id: String, pub name: String, pub avatar: String }
impl From<&Person> for PersonView {
    fn from(p: &Person) -> Self { Self { id: p.id.to_string(), name: p.name.clone(), avatar: p.avatar.clone() } }
}
impl From<&UserInfo> for PersonView {
    fn from(u: &UserInfo) -> Self { Self { id: u.id.to_string(), name: u.name.clone(), avatar: u.avatar.clone() } }
}

/** Someone allowed to fire our memes: in any call, or only once approved in each new call (`approved`: for this one). */
#[derive(Serialize, Clone, PartialEq, Debug)]
#[serde(rename_all = "camelCase")]
pub struct AllowedView { #[serde(flatten)] pub person: PersonView, pub each_call: bool, pub approved: bool }

/** Someone waiting for a decision. `in_call`: whether they're in our voice call (`None` when Discord won't say). */
#[derive(Serialize, Clone, PartialEq, Debug)]
#[serde(rename_all = "camelCase")]
pub struct RequestView { #[serde(flatten)] pub person: PersonView, pub in_call: Option<bool>, pub asks_to_join: bool }

#[derive(Serialize, Clone, PartialEq, Debug)]
#[serde(rename_all = "camelCase")]
pub struct FriendView {
    #[serde(flatten)]
    pub person: PersonView,
    pub online: bool,
    /// Sharing a memeboard right now (their KawaGIIF presence has a party), so we can ask to join it.
    pub sharing: bool,
    pub in_call: bool,
    /// We asked to join their memeboard and are waiting for their answer.
    pub requested: bool,
    pub joined: bool,
}

/** One of a friend's memes, with its preview as a data URL once the host sent it. */
#[derive(Serialize, Clone, PartialEq, Debug)]
pub struct GuestMemeView { pub id: String, pub name: String, pub kind: Kind, pub thumb: Option<String> }

/** A friend's memeboard we joined: whose it is and the memes it offers. */
#[derive(Serialize, Clone, PartialEq, Debug)]
pub struct GuestView { pub lobby: String, pub host: PersonView, pub memes: Vec<GuestMemeView> }

/** What we know about our own voice call. */
#[derive(Serialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "snake_case")]
pub enum VoiceView {
    /// Discord hasn't told us (a DM call, an older Discord, or no access): the allowlist alone decides.
    #[default]
    Unknown,
    /// We're not in a voice channel, so nobody can fire.
    None,
    Call,
}

/** The whole Party section, sent with every `discord-changed`. */
#[derive(Serialize, Clone, PartialEq, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct DiscordView {
    pub phase: Phase,
    pub user: Option<PersonView>,
    pub error: Option<String>,
    pub sharing: bool,
    /// Our lobby is up, so friends can join.
    pub hosting: bool,
    /// How many of our memes fit in the list friends see, and how many there are.
    pub shared: usize,
    pub total: usize,
    pub requests: Vec<RequestView>,
    pub allowed: Vec<AllowedView>,
    pub blocked: Vec<PersonView>,
    pub guests: Vec<GuestView>,
    pub friends: Vec<FriendView>,
    pub voice: VoiceView,
    /// Who else is in our voice call, when Discord tells us.
    pub call_members: Vec<PersonView>,
    /// A friend's Join is waiting for us to sign in, or a join is under way.
    pub join_waiting: bool,
}

/** A one-off message for a toast (`discord-notice`). */
#[derive(Serialize, Clone, Copy, Debug)]
#[serde(rename_all = "snake_case")]
enum Notice { Sent, RateLimited, SendFailed, JoinFailed, HostLeft, LoginFailed, HostFailed, RequestSent, RequestFailed }



#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Answer { Call, Always, Deny, Block }

enum Command {
    Login,
    Logout,
    SetSharing(bool),
    SetPermission(u64, Permission),
    Answer(u64, Answer),
    RequestJoin(u64),
    Fire(u64, String),
    Leave(u64),
    ListChanged,
}

enum Event {
    Status(i32, i32),
    Authorized(CallResult, String, String, String),
    Tokens(CallResult, Tokens, bool),
    TokenUpdated(CallResult),
    Revoked,
    JoinSecret(String),
    HostLobby(CallResult, u64),
    GuestLobby(CallResult, u64, String),
    Message(u64),
    MemberAdded(u64, u64),
    MemberRemoved(u64, u64),
    LobbyUpdated(u64),
    LobbyDeleted(u64),
    Sent(CallResult),
    PreviewsSent(CallResult),
    FriendsChanged,
    VoiceChannel(u64),
    VoiceMembers(u64, CallResult, Option<Vec<u64>>),
    VoiceMemberAdded(u64, u64),
    VoiceMemberRemoved(u64, u64),
    Invite(Invite),
    InviteAccepted(CallResult, String),
    JoinRequestSent(u64, CallResult),
}

/** The commands' end of the Discord thread, plus the last view it published. */
pub struct DiscordState { commands: Option<Sender<Command>>, view: Arc<Mutex<DiscordView>> }
impl DiscordState {
    fn send(&self, command: Command) -> AppResult<()> {
        self.commands.as_ref().ok_or(AppError::DiscordUnavailable)?.send(command).map_err(|_| AppError::DiscordUnavailable)
    }
}

/** Loads the SDK and starts the Discord thread. Called once from setup; without the DLL it only reports "unavailable". */
pub fn start(app: &AppHandle) -> DiscordState {
    let view = Arc::new(Mutex::new(DiscordView::default()));
    let sdk_loaded = APP_ID != 0 && ffi::load(app.path().resource_dir().ok()).is_some();
    if !sdk_loaded { return DiscordState { commands: None, view }; }

    let (commands, inbox) = mpsc::channel();
    let to_thread = commands.clone();
    app.listen("memeboard-changed", move |_| { let _ = to_thread.send(Command::ListChanged); });
    let handle = app.clone();
    let shared_view = view.clone();
    let _ = std::thread::Builder::new()
        .name("kawagiif-discord".into())
        .spawn(move || Session::new(handle, shared_view).run(inbox));
    DiscordState { commands: Some(commands), view }
}



/** Our lobby, as host. */
struct Hosting {
    lobby: Option<u64>,
    /// The list last written to the lobby, when, and whether a newer one is waiting for `REPUBLISH_EVERY`.
    published: String,
    published_at: Instant,
    stale: bool,
    /// The previews each member already got (sent to them, or listed in their `has`), so none goes twice.
    previews_sent: HashMap<u64, HashSet<String>>,
    /// Discord said "too many": no more previews this session (fires matter more).
    previews_paused: bool,
}

/** A friend's lobby we joined. */
struct Guest { lobby: u64, secret: String, host: Person, memes: Vec<SharedMeme> }

/** A lobby we joined as a guest whose meme list hasn't reached us yet. */
struct Joining { lobby: u64, secret: String, since: Instant }

/** Someone waiting for our decision; `invite` is their join request, when they asked from the app. */
struct Request { person: Person, invite: Option<Invite> }

/** Our own voice call, as the Discord client reports it. */
enum Voice { Unknown, NoCall, Call { channel: u64, members: Option<HashSet<u64>> } }

struct Session {
    app: AppHandle,
    client: Client,
    events: Sender<Event>,
    inbox: Option<Receiver<Event>>,
    shared_view: Arc<Mutex<DiscordView>>,
    store: DiscordStore,
    thumbs: ThumbCache,
    previews: PreviewCache,
    phase: Phase,
    error: Option<String>,
    user: Option<UserInfo>,
    refresh: Option<String>,
    hosting: Option<Hosting>,
    guests: Vec<Guest>,
    joining: Vec<Joining>,
    requests: Vec<Request>,
    pending_join: Option<String>,
    /// Each-call people approved for the current call, and which call that is (the voice channel; 0 = this session).
    approved: HashSet<u64>,
    approved_call: u64,
    voice: Voice,
    friends: Vec<Friend>,
    friends_read_at: Instant,
    friends_stale: bool,
    /// Friends we asked to join, and when.
    join_requests: HashMap<u64, Instant>,
    last_sent: HashMap<(u64, String), Instant>,
    /// Our shared memes' previews (`key`, base64), and how many memes made the list out of how many.
    list_previews: Vec<(String, String)>,
    list_counts: (usize, usize),
}

impl Session {
    fn new(app: AppHandle, shared_view: Arc<Mutex<DiscordView>>) -> Self {
        let (events, inbox) = mpsc::channel();
        let session = Self {
            app,
            client: Client::new(APP_ID),
            events,
            inbox: Some(inbox),
            shared_view,
            store: DiscordStore::load(),
            thumbs: ThumbCache::load(),
            previews: PreviewCache::default(),
            phase: Phase::LoggedOut,
            error: None,
            user: None,
            refresh: store::load_refresh_token(),
            hosting: None,
            guests: Vec::new(),
            joining: Vec::new(),
            requests: Vec::new(),
            pending_join: None,
            approved: HashSet::new(),
            approved_call: 0,
            voice: Voice::Unknown,
            friends: Vec::new(),
            friends_read_at: Instant::now(),
            friends_stale: false,
            join_requests: HashMap::new(),
            last_sent: HashMap::new(),
            list_previews: Vec::new(),
            list_counts: (0, 0),
        };
        session.register_callbacks();
        session
    }

    /// Every SDK callback becomes an `Event`. They must be set before `Connect`, or a Join that launched us is lost.
    fn register_callbacks(&self) {
        self.client.on_status(forward!(self.events, |status, error| Event::Status(status, error)));
        self.client.on_join(forward!(self.events, |secret| Event::JoinSecret(secret)));
        self.client.on_message(forward!(self.events, |id| Event::Message(id)));
        self.client.on_member_added(forward!(self.events, |lobby, member| Event::MemberAdded(lobby, member)));
        self.client.on_member_removed(forward!(self.events, |lobby, member| Event::MemberRemoved(lobby, member)));
        self.client.on_lobby_updated(forward!(self.events, |lobby| Event::LobbyUpdated(lobby)));
        self.client.on_lobby_deleted(forward!(self.events, |lobby| Event::LobbyDeleted(lobby)));
        self.client.on_relationship_changed(forward!(self.events, |_| Event::FriendsChanged));
        self.client.on_user_updated(forward!(self.events, |_| Event::FriendsChanged));
        self.client.on_voice_channel(forward!(self.events, |channel| Event::VoiceChannel(channel)));
        self.client.on_voice_member_added(forward!(self.events, |channel, user| Event::VoiceMemberAdded(channel, user)));
        self.client.on_voice_member_removed(forward!(self.events, |channel, user| Event::VoiceMemberRemoved(channel, user)));
        self.client.on_invite(forward!(self.events, |invite| Event::Invite(invite)));
        self.client.register_launch_command();
    }

    fn run(mut self, commands: Receiver<Command>) {
        let Some(inbox) = self.inbox.take() else { return; };
        self.refresh_list();
        if let Some(refresh) = self.refresh.clone() { self.sign_in_with(&refresh); }
        self.publish_view();
        loop {
            Client::run_callbacks();
            let mut changed = false;
            while let Ok(event) = inbox.try_recv() { self.on_event(event); changed = true; }
            loop {
                match commands.try_recv() {
                    Ok(command) => { self.on_command(command); changed = true; }
                    Err(mpsc::TryRecvError::Empty) => break,
                    Err(mpsc::TryRecvError::Disconnected) => return,
                }
            }
            changed |= self.republish_if_due();
            changed |= self.check_joining();
            changed |= self.read_friends_if_due();
            if changed { self.publish_view(); }
            std::thread::sleep(TICK);
        }
    }

    fn me(&self) -> u64 { self.user.as_ref().map_or(0, |u| u.id) }

    fn notice(&self, notice: Notice) { let _ = self.app.emit("discord-notice", notice); }

    fn fail(&mut self, message: String) {
        self.phase = Phase::Error;
        self.error = Some(message);
    }

    fn host_lobby(&self) -> Option<u64> { self.hosting.as_ref().and_then(|h| h.lobby) }

    /// Name and avatar for someone: the SDK's user if it knows them, else what we stored.
    fn person(&self, id: u64) -> Person {
        if let Some(user) = self.client.user(id) { return Person::new(id, user.name, user.avatar); }
        self.store.person(id).cloned().unwrap_or_else(|| Person::new(id, String::new(), String::new()))
    }



    // Sign in
    fn sign_in_with(&mut self, refresh: &str) {
        self.phase = Phase::Connecting;
        self.client.refresh_token(refresh, forward!(self.events, |result, tokens| Event::Tokens(result, tokens, true)));
    }

    fn login(&mut self) {
        if matches!(self.phase, Phase::Authorizing | Phase::Connecting | Phase::Ready) { return; }
        self.error = None;
        if let Some(refresh) = self.refresh.clone() { return self.sign_in_with(&refresh); }
        self.phase = Phase::Authorizing;
        self.client.authorize(forward!(self.events, |result, code, redirect, verifier| Event::Authorized(result, code, redirect, verifier)));
    }

    fn logout(&mut self) {
        self.stop_hosting();
        self.leave_all();
        self.requests.clear();
        if let Some(refresh) = self.refresh.take() {
            self.client.revoke_token(&refresh, forward!(self.events, |_| Event::Revoked));
        } else {
            self.client.disconnect();
        }
        store::forget_refresh_token();
        self.user = None;
        self.error = None;
        self.friends.clear();
        self.join_requests.clear();
        self.set_voice(Voice::Unknown);
        self.phase = Phase::LoggedOut;
    }

    fn on_tokens(&mut self, result: CallResult, tokens: Tokens, from_refresh: bool) {
        if !result.ok {
            let refused = !from_refresh || AUTH_REFUSED.contains(&result.status);
            if refused {
                // a refresh token Discord no longer takes: sign in again from scratch
                if from_refresh { store::forget_refresh_token(); self.refresh = None; }
                self.phase = Phase::LoggedOut;
                self.notice(Notice::LoginFailed);
            } else {
                self.fail(result.error);
            }
            return;
        }
        if let Err(error) = store::save_refresh_token(&tokens.refresh) { self.error = Some(error.to_string()); }
        self.refresh = Some(tokens.refresh);
        self.client.update_token(tokens.kind, &tokens.access, forward!(self.events, |result| Event::TokenUpdated(result)));
    }

    fn on_status(&mut self, status: i32, error: i32) {
        match status {
            ffi::STATUS_READY => {
                self.user = Some(self.client.current_user());
                self.phase = Phase::Ready;
                self.error = None;
                self.read_friends();
                if self.store.sharing && self.hosting.is_none() { self.start_hosting(); }
                if let Some(secret) = self.pending_join.take() { self.join(secret); }
            }
            ffi::STATUS_DISCONNECTED if error != 0 && self.refresh.is_some() => self.fail(format!("Discord connection lost ({error})")),
            ffi::STATUS_DISCONNECTED => {}
            _ if self.phase == Phase::Ready => self.phase = Phase::Connecting,
            _ => {}
        }
    }



    // Our voice call
    /// Whether `user` is in our voice call; `None` when Discord doesn't tell us who is.
    fn in_call(&self, user: u64) -> Option<bool> {
        match &self.voice {
            Voice::Unknown | Voice::Call { members: None, .. } => None,
            Voice::NoCall => Some(false),
            Voice::Call { members: Some(members), .. } => Some(members.contains(&user)),
        }
    }

    fn set_voice(&mut self, voice: Voice) {
        if let Voice::Call { channel, .. } = self.voice { self.client.unsubscribe_voice(channel); }
        self.voice = voice;
        // "each call" approvals belong to one call: a new channel (or none) asks again
        let call = match self.voice { Voice::Call { channel, .. } => channel, _ => 0 };
        if call != self.approved_call {
            self.approved.clear();
            self.approved_call = call;
        }
    }

    fn on_voice_channel(&mut self, channel: u64) {
        if matches!(self.voice, Voice::Call { channel: current, .. } if current == channel) { return; }
        if channel == 0 { return self.set_voice(Voice::NoCall); }
        self.set_voice(Voice::Call { channel, members: None });
        self.client.voice_members(channel, forward!(self.events, |result, members| Event::VoiceMembers(channel, result, members)));
        self.client.subscribe_voice(channel, move |result| {
            if !result.ok { eprintln!("[kawagiif] discord: voice channel {channel} not followed ({}): {}", result.status, result.error); }
        });
    }

    fn on_voice_members(&mut self, channel: u64, result: CallResult, members: Option<Vec<u64>>) {
        if !result.ok { eprintln!("[kawagiif] discord: voice channel {channel} members unknown ({}): {}", result.status, result.error); }
        if let Voice::Call { channel: current, members: known } = &mut self.voice {
            if *current == channel { *known = members.filter(|_| result.ok).map(|m| m.into_iter().collect()); }
        }
    }

    fn on_voice_member(&mut self, channel: u64, user: u64, joined: bool) {
        if let Voice::Call { channel: current, members: Some(members) } = &mut self.voice {
            if *current != channel { return; }
            if joined { members.insert(user); } else { members.remove(&user); }
        }
    }



    // Host: our lobby
    fn start_hosting(&mut self) {
        self.store.ensure_lobby_ids();
        self.store.save();
        let list = self.refresh_list();
        self.write_lobby(&list);
        self.hosting = Some(Hosting {
            lobby: None,
            published: list,
            published_at: Instant::now(),
            stale: false,
            previews_sent: HashMap::new(),
            previews_paused: false,
        });
    }

    /// Creates our lobby, or rewrites its metadata if it already exists (the same secret always names the same lobby).
    fn write_lobby(&self, list: &str) {
        let host = self.me().to_string();
        let total = self.list_counts.1.to_string();
        let metadata = [("v", LIST_VERSION), ("host", host.as_str()), ("memes", list), ("total", total.as_str())];
        self.client.create_or_join_lobby(&self.store.lobby_secret, &metadata, &metadata, forward!(self.events, |result, lobby| Event::HostLobby(result, lobby)));
    }

    fn stop_hosting(&mut self) {
        let Some(hosting) = self.hosting.take() else { return; };
        if let Some(lobby) = hosting.lobby { self.client.leave_lobby(lobby, |_| {}); }
        self.client.clear_presence();
    }

    fn on_host_lobby(&mut self, result: CallResult, lobby: u64) {
        if !result.ok {
            eprintln!("[kawagiif] discord: lobby refused ({}): {}", result.status, result.error);
            self.hosting = None;
            self.notice(if result.rate_limited() { Notice::RateLimited } else { Notice::HostFailed });
            return;
        }
        let Some(hosting) = self.hosting.as_mut() else { return; };
        hosting.lobby = Some(lobby);
        // members who joined while we were away still need a decision, or their previews
        for member in self.client.lobby_member_ids(lobby) { self.welcome(lobby, member); }
        self.update_presence();
    }

    fn update_presence(&self) {
        let Some(lobby) = self.host_lobby() else { return; };
        let members = self.client.lobby_member_ids(lobby).len().max(1) as i32;
        let total = self.list_counts.1;
        let state = if total == 1 { "1 meme".to_owned() } else { format!("{total} memes") };
        let presence = Presence {
            details: "Memeboard",
            state: &state,
            party_id: &self.store.party_id,
            party_size: members.min(PARTY_MAX),
            party_max: PARTY_MAX,
            join_secret: &self.store.lobby_secret,
        };
        self.client.update_presence(&presence, |result| {
            if !result.ok { eprintln!("[kawagiif] discord: rich presence refused ({}): {}", result.status, result.error); }
        });
    }

    /// Whether `user` may fire right now: `Some(true)` yes, `Some(false)` never (blocked, or not in our call),
    /// `None` not yet (they need our approval).
    fn may_fire(&self, user: u64) -> Option<bool> {
        let away = self.in_call(user) == Some(false);
        match self.store.permission(user) {
            Permission::Blocked => Some(false),
            _ if away => Some(false),
            Permission::Always => Some(true),
            Permission::EachCall if self.approved.contains(&user) => Some(true),
            Permission::EachCall | Permission::Unknown => None,
        }
    }

    /// A lobby member arrived: ask about them, or send them the previews they lack.
    fn welcome(&mut self, lobby: u64, member: u64) {
        if member == self.me() { return; }
        if let Some(user) = self.client.member_user(lobby, member) {
            if self.store.refresh_person(member, &user.name, &user.avatar) { self.store.save(); }
        }
        match self.store.permission(member) {
            Permission::Blocked => {}
            Permission::Always => self.send_previews(lobby, member),
            Permission::EachCall if self.approved.contains(&member) => self.send_previews(lobby, member),
            Permission::EachCall | Permission::Unknown => self.ask_about(member, None),
        }
    }

    /// Someone becomes a request (once). A join request from the app (`invite`) is kept until we answer it.
    fn ask_about(&mut self, user: u64, invite: Option<Invite>) {
        if user == self.me() { return; }
        if let Some(request) = self.requests.iter_mut().find(|r| r.person.id == user) {
            if let Some(invite) = invite {
                request.invite = Some(invite);
            }
            return;
        }
        let person = self.person(user);
        self.requests.push(Request { person, invite });
    }

    fn answer(&mut self, user: u64, answer: Answer) {
        let request = self.requests.iter().position(|r| r.person.id == user).map(|i| self.requests.remove(i));
        let person = request.as_ref().map_or_else(|| self.person(user), |r| r.person.clone());
        match answer {
            Answer::Call => {
                // someone new allowed for this call becomes an "each call" person; an "always" one stays so
                if self.store.permission(user) != Permission::Always { self.store.set_permission(person, Permission::EachCall); }
                self.approved.insert(user);
            }
            Answer::Always => self.store.set_permission(person, Permission::Always),
            Answer::Block => self.store.set_permission(person, Permission::Blocked),
            Answer::Deny => {}
        }
        self.store.save();
        let allowed = matches!(answer, Answer::Call | Answer::Always);
        if let Some(invite) = request.and_then(|r| r.invite) {
            if allowed { self.client.reply_join_request(invite, |_| {}); }
        }
        if allowed {
            if let Some(lobby) = self.host_lobby() {
                if self.client.lobby_member_ids(lobby).contains(&user) { self.send_previews(lobby, user); }
            }
        }
    }

    fn set_permission(&mut self, user: u64, permission: Permission) {
        let person = self.store.person(user).cloned().unwrap_or_else(|| self.person(user));
        if let Some(i) = self.requests.iter().position(|r| r.person.id == user) {
            self.requests.remove(i);
        }
        self.store.set_permission(person, permission);
        self.store.save();
    }

    /// A friend asked (from their app) to join our memeboard.
    fn on_join_request(&mut self, sender: u64, invite: Invite) {
        if self.host_lobby().is_none() { return; }
        match self.store.permission(sender) {
            Permission::Blocked => {}
            Permission::Always => self.client.reply_join_request(invite, |_| {}),
            Permission::EachCall if self.approved.contains(&sender) => self.client.reply_join_request(invite, |_| {}),
            Permission::EachCall | Permission::Unknown => self.ask_about(sender, Some(invite)),
        }
    }

    fn on_message(&mut self, message_id: u64) {
        let Some(message) = self.client.message(message_id) else { return; };
        let Some(lobby) = message.lobby else { return; };
        if message.author == self.me() { return; }
        if self.host_lobby() == Some(lobby) {
            let Some(short) = protocol::parse_fire(&message.content) else { return; };
            match self.may_fire(message.author) {
                Some(true) => memeboard::fire_short_in_background(&self.app, short),
                Some(false) => {}
                None => self.ask_about(message.author, None),
            }
            return;
        }
        // a friend's previews, from that friend only
        let Some(guest) = self.guests.iter().find(|g| g.lobby == lobby && g.host.id == message.author) else { return; };
        let Some(previews) = protocol::parse_thumbs(&message.content) else { return; };
        let secret = guest.secret.clone();
        if self.thumbs.insert(&secret, previews) { self.thumbs.save(); }
    }

    /// Recomputes the list friends see (with previews) and returns it encoded.
    fn refresh_list(&mut self) -> String {
        let items = memeboard::share_list(&self.app);
        let mut previews = Vec::new();
        let sources: Vec<ShareSource> = items.into_iter().map(|item| {
            let preview = item.picture.as_deref().and_then(|p| self.previews.get(p));
            let hash = preview.as_deref().map(|p| protocol::preview_hash(p.as_bytes())).unwrap_or_default();
            if let Some(preview) = preview { previews.push((format!("{}-{hash}", protocol::short_id(&item.id)), preview)); }
            ShareSource { id: item.id, name: item.name, kind: item.kind, hash }
        }).collect();
        let (encoded, kept) = protocol::encode_list(&sources);
        let kept_keys: HashSet<String> = protocol::decode_list(&encoded).iter().filter_map(SharedMeme::thumb_key).collect();
        previews.retain(|(key, _)| kept_keys.contains(key));
        self.list_previews = previews;
        self.list_counts = (kept, sources.len());
        encoded
    }

    /// Called on every `memeboard-changed`; only a different list (a meme added, renamed, re-pictured) marks it stale.
    fn on_list_changed(&mut self) {
        let list = self.refresh_list();
        if let Some(hosting) = self.hosting.as_mut() {
            if hosting.published != list { hosting.stale = true; }
        }
    }

    fn republish_if_due(&mut self) -> bool {
        let due = self.hosting.as_ref().is_some_and(|h| h.stale && h.lobby.is_some() && h.published_at.elapsed() >= REPUBLISH_EVERY);
        if !due { return false; }
        let list = self.refresh_list();
        self.write_lobby(&list);
        if let Some(hosting) = self.hosting.as_mut() {
            hosting.published = list;
            hosting.published_at = Instant::now();
            hosting.stale = false;
        }
        // allowed members get the previews of what changed
        if let Some(lobby) = self.host_lobby() {
            for member in self.client.lobby_member_ids(lobby) {
                if self.may_fire(member) == Some(true) { self.send_previews(lobby, member); }
            }
        }
        true
    }

    /// Sends `member` the previews they don't have yet, packed into as few lobby messages as fit.
    fn send_previews(&mut self, lobby: u64, member: u64) {
        let has: HashSet<String> = self.client.member_metadata(lobby, member)
            .and_then(|meta| meta.into_iter().find(|(k, _)| k == "has").map(|(_, v)| protocol::decode_has(&v)))
            .unwrap_or_default()
            .into_iter()
            .collect();
        let Some(hosting) = self.hosting.as_mut().filter(|h| !h.previews_paused) else { return; };
        let sent = hosting.previews_sent.entry(member).or_default();
        let missing: Vec<(String, String)> =
            self.list_previews.iter().filter(|(key, _)| !has.contains(key) && !sent.contains(key)).cloned().collect();
        if missing.is_empty() { return; }
        // a lobby message reaches everyone in it: they all have these now
        let keys: Vec<String> = missing.iter().map(|(key, _)| key.clone()).collect();
        for present in self.client.lobby_member_ids(lobby) { hosting.previews_sent.entry(present).or_default().extend(keys.iter().cloned()); }
        hosting.previews_sent.entry(member).or_default().extend(keys);
        for message in protocol::thumbs_messages(&missing) {
            self.client.send_lobby_message(lobby, &message, forward!(self.events, |result| Event::PreviewsSent(result)));
        }
    }



    // Guest: friends' lobbies
    fn on_join_secret(&mut self, secret: String) {
        if secret == self.store.lobby_secret { return; } // our own Join button
        window_manager::show_control(&self.app);
        let _ = self.app.emit("discord-open", ());
        if self.phase == Phase::Ready { self.join(secret); } else { self.pending_join = Some(secret); }
    }

    fn join(&mut self, secret: String) {
        let busy = self.guests.iter().any(|g| g.secret == secret) || self.joining.iter().any(|j| j.secret == secret);
        if busy { return; }
        // tell the host which previews we already hold, so it doesn't spend messages on them
        let has = protocol::encode_has(&self.thumbs.keys(&secret));
        let joined = secret.clone();
        self.client.create_or_join_lobby(&secret, &[], &[("has", has.as_str())], forward!(self.events, |result, lobby| Event::GuestLobby(result, lobby, joined.clone())));
    }

    fn on_guest_lobby(&mut self, result: CallResult, lobby: u64, secret: String) {
        if !result.ok {
            self.notice(if result.rate_limited() { Notice::RateLimited } else { Notice::JoinFailed });
            return;
        }
        if self.host_lobby() == Some(lobby) || self.guests.iter().any(|g| g.lobby == lobby) { return; }
        // right after joining, the host's list may not have reached us yet: wait for it instead of failing
        match self.read_guest(lobby, &secret) {
            Some(guest) => self.guests.push(guest),
            None => self.joining.push(Joining { lobby, secret, since: Instant::now() }),
        }
    }

    /// Retries reading just-joined lobbies; after `JOIN_WAIT` without a KawaGIIF meme list, leaves them.
    fn check_joining(&mut self) -> bool {
        let mut changed = false;
        for joining in std::mem::take(&mut self.joining) {
            if let Some(guest) = self.read_guest(joining.lobby, &joining.secret) {
                self.guests.push(guest);
                changed = true;
            } else if joining.since.elapsed() >= JOIN_WAIT {
                eprintln!("[kawagiif] discord: joined lobby has no KawaGIIF meme list, leaving it");
                self.client.leave_lobby(joining.lobby, |_| {});
                self.notice(Notice::JoinFailed);
                changed = true;
            } else {
                self.joining.push(joining);
            }
        }
        changed
    }

    /// Reads a friend's lobby: its host and meme list. `None` if no member publishes a KawaGIIF list (yet).
    fn read_guest(&self, lobby: u64, secret: &str) -> Option<Guest> {
        let metadata = self.kawagiif_metadata(lobby)?;
        let get = |key: &str| metadata.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str());
        let host: u64 = get("host")?.parse().ok()?;
        let memes = protocol::decode_list(get("memes").unwrap_or("[]"));
        let user = self.client.member_user(lobby, host).unwrap_or_default();
        Some(Guest { lobby, secret: secret.to_owned(), host: Person::new(host, user.name, user.avatar), memes })
    }

    /// The host's list: on the host's own member (any join wipes the lobby's), or the lobby's for round-11 hosts.
    fn kawagiif_metadata(&self, lobby: u64) -> Option<Vec<(String, String)>> {
        let is_ours = |meta: &Vec<(String, String)>| meta.iter().any(|(k, v)| k == "v" && (v == LIST_VERSION || v == "1"));
        let members = self.client.lobby_member_ids(lobby).into_iter().filter(|&id| id != self.me());
        members
            .filter_map(|id| self.client.member_metadata(lobby, id))
            .find(is_ours)
            .or_else(|| self.client.lobby_metadata(lobby).filter(is_ours))
    }

    fn leave(&mut self, lobby: u64) {
        let before = self.guests.len() + self.joining.len();
        self.guests.retain(|g| g.lobby != lobby);
        self.joining.retain(|j| j.lobby != lobby);
        if self.guests.len() + self.joining.len() != before { self.client.leave_lobby(lobby, |_| {}); }
    }

    fn leave_all(&mut self) {
        let lobbies: Vec<u64> = self.guests.iter().map(|g| g.lobby).chain(self.joining.iter().map(|j| j.lobby)).collect();
        for lobby in lobbies { self.leave(lobby); }
    }

    fn fire_remote(&mut self, lobby: u64, short: String) {
        if !self.guests.iter().any(|g| g.lobby == lobby) { return; }
        let key = (lobby, short.clone());
        if self.last_sent.get(&key).is_some_and(|at| at.elapsed() < SEND_DEBOUNCE) { return; }
        self.last_sent.insert(key, Instant::now());
        self.client.send_lobby_message(lobby, &protocol::fire_message(&short), forward!(self.events, |result| Event::Sent(result)));
    }

    /// Asks a friend (from our app) to let us into their memeboard; their go-ahead arrives as an invite.
    fn request_join(&mut self, user: u64) {
        if self.guests.iter().any(|g| g.host.id == user) { return; }
        self.join_requests.insert(user, Instant::now());
        self.client.request_join(user, forward!(self.events, |result| Event::JoinRequestSent(user, result)));
    }

    fn on_invite(&mut self, mut invite: Invite) {
        let (sender, kind) = invite.sender_and_kind();
        match kind {
            ffi::INVITE_JOIN_REQUEST => self.on_join_request(sender, invite),
            // the go-ahead to join a friend we asked; other invites aren't ours to act on
            ffi::INVITE_JOIN if self.join_requests.get(&sender).is_some_and(|at| at.elapsed() < REQUEST_WAIT) => {
                self.join_requests.remove(&sender);
                self.client.accept_invite(invite, forward!(self.events, |result, secret| Event::InviteAccepted(result, secret)));
            }
            _ => {}
        }
    }



    // Friends
    fn read_friends(&mut self) {
        let mut friends = self.client.friends();
        friends.sort_by_key(|f| (!(f.sharing && self.in_call(f.user.id) == Some(true)), !f.sharing, !f.online, f.user.name.to_lowercase()));
        friends.truncate(MAX_FRIENDS);
        let mut refreshed = false;
        for friend in &friends { refreshed |= self.store.refresh_person(friend.user.id, &friend.user.name, &friend.user.avatar); }
        if refreshed { self.store.save(); }
        self.friends = friends;
        self.friends_read_at = Instant::now();
        self.friends_stale = false;
    }

    fn read_friends_if_due(&mut self) -> bool {
        if self.phase != Phase::Ready { return false; }
        let since = self.friends_read_at.elapsed();
        let due = since >= FRIENDS_EVERY || (self.friends_stale && since >= FRIENDS_SOON);
        if due { self.read_friends(); }
        due
    }



    fn on_command(&mut self, command: Command) {
        match command {
            Command::Login => self.login(),
            Command::Logout => self.logout(),
            Command::SetSharing(on) => {
                self.store.sharing = on;
                self.store.save();
                if !on { self.stop_hosting(); } else if self.phase == Phase::Ready && self.hosting.is_none() { self.start_hosting(); }
            }
            Command::SetPermission(id, permission) => self.set_permission(id, permission),
            Command::Answer(id, answer) => self.answer(id, answer),
            Command::RequestJoin(id) => self.request_join(id),
            Command::Fire(lobby, short) => self.fire_remote(lobby, short),
            Command::Leave(lobby) => self.leave(lobby),
            Command::ListChanged => self.on_list_changed(),
        }
    }

    fn on_event(&mut self, event: Event) {
        match event {
            Event::Status(status, error) => self.on_status(status, error),
            Event::Authorized(result, code, redirect, verifier) => {
                if !result.ok {
                    self.phase = Phase::LoggedOut;
                    self.notice(Notice::LoginFailed);
                    return;
                }
                self.phase = Phase::Connecting;
                self.client.get_token(&code, &verifier, &redirect, forward!(self.events, |result, tokens| Event::Tokens(result, tokens, false)));
            }
            Event::Tokens(result, tokens, from_refresh) => self.on_tokens(result, tokens, from_refresh),
            Event::TokenUpdated(result) => {
                if result.ok { self.client.connect(); } else { self.fail(result.error); }
            }
            Event::Revoked => self.client.disconnect(),
            Event::JoinSecret(secret) => self.on_join_secret(secret),
            Event::HostLobby(result, lobby) => self.on_host_lobby(result, lobby),
            Event::GuestLobby(result, lobby, secret) => self.on_guest_lobby(result, lobby, secret),
            Event::Message(id) => self.on_message(id),
            Event::MemberAdded(lobby, member) => {
                if self.host_lobby() == Some(lobby) {
                    self.welcome(lobby, member);
                    self.update_presence();
                }
            }
            Event::MemberRemoved(lobby, member) => {
                if self.host_lobby() == Some(lobby) {
                    self.update_presence();
                    if let Some(hosting) = self.hosting.as_mut() { hosting.previews_sent.remove(&member); }
                }
                let host_left = self.guests.iter().any(|g| g.lobby == lobby && g.host.id == member);
                if host_left { self.leave(lobby); self.notice(Notice::HostLeft); }
            }
            Event::LobbyUpdated(lobby) => {
                if let Some(i) = self.guests.iter().position(|g| g.lobby == lobby) {
                    let secret = self.guests[i].secret.clone();
                    if let Some(fresh) = self.read_guest(lobby, &secret) { self.guests[i] = fresh; }
                }
            }
            Event::LobbyDeleted(lobby) => {
                if self.guests.iter().any(|g| g.lobby == lobby) {
                    self.guests.retain(|g| g.lobby != lobby);
                    self.notice(Notice::HostLeft);
                }
                if let Some(hosting) = self.hosting.as_mut().filter(|h| h.lobby == Some(lobby)) { hosting.lobby = None; }
            }
            Event::Sent(result) => {
                let notice = if result.ok { Notice::Sent } else if result.rate_limited() { Notice::RateLimited } else { Notice::SendFailed };
                self.notice(notice);
            }
            Event::PreviewsSent(result) => {
                if !result.ok {
                    eprintln!("[kawagiif] discord: previews not sent ({}): {}", result.status, result.error);
                    if let Some(hosting) = self.hosting.as_mut().filter(|_| result.rate_limited()) { hosting.previews_paused = true; }
                }
            }
            Event::FriendsChanged => self.friends_stale = true,
            Event::VoiceChannel(channel) => self.on_voice_channel(channel),
            Event::VoiceMembers(channel, result, members) => self.on_voice_members(channel, result, members),
            Event::VoiceMemberAdded(channel, user) => self.on_voice_member(channel, user, true),
            Event::VoiceMemberRemoved(channel, user) => self.on_voice_member(channel, user, false),
            Event::Invite(invite) => self.on_invite(invite),
            Event::InviteAccepted(result, secret) => {
                if result.ok { self.on_join_secret(secret); } else { self.notice(Notice::JoinFailed); }
            }
            Event::JoinRequestSent(user, result) => {
                if result.ok { self.notice(Notice::RequestSent); } else {
                    eprintln!("[kawagiif] discord: join request refused ({}): {}", result.status, result.error);
                    self.join_requests.remove(&user);
                    self.notice(if result.rate_limited() { Notice::RateLimited } else { Notice::RequestFailed });
                }
            }
        }
    }

    fn view(&self) -> DiscordView {
        let guest_memes = |guest: &Guest| guest.memes.iter().map(|meme| GuestMemeView {
            id: meme.id.clone(),
            name: meme.name.clone(),
            kind: meme.kind,
            thumb: meme.thumb_key().and_then(|key| self.thumbs.get(&guest.secret, &key)).map(|data| format!("data:image/jpeg;base64,{data}")),
        }).collect();
        let me = self.me();
        let call_members = match &self.voice {
            Voice::Call { members: Some(members), .. } => {
                let mut people: Vec<PersonView> = members.iter().filter(|&&id| id != me).map(|&id| PersonView::from(&self.person(id))).collect();
                people.sort_by_key(|p| p.name.to_lowercase());
                people
            }
            _ => Vec::new(),
        };
        DiscordView {
            phase: self.phase,
            user: self.user.as_ref().map(PersonView::from),
            error: self.error.clone(),
            sharing: self.store.sharing,
            hosting: self.host_lobby().is_some(),
            shared: self.list_counts.0,
            total: self.list_counts.1,
            requests: self.requests.iter().map(|r| RequestView {
                person: PersonView::from(&r.person),
                in_call: self.in_call(r.person.id),
                asks_to_join: r.invite.is_some(),
            }).collect(),
            allowed: self.store.allowed.iter().map(|p| AllowedView {
                person: PersonView::from(p),
                each_call: p.each_call,
                approved: !p.each_call || self.approved.contains(&p.id),
            }).collect(),
            blocked: self.store.blocked.iter().map(PersonView::from).collect(),
            guests: self.guests.iter().map(|g| GuestView { lobby: g.lobby.to_string(), host: PersonView::from(&g.host), memes: guest_memes(g) }).collect(),
            friends: self.friends.iter().map(|f| FriendView {
                person: PersonView::from(&f.user),
                online: f.online,
                sharing: f.sharing,
                in_call: self.in_call(f.user.id) == Some(true),
                requested: self.join_requests.get(&f.user.id).is_some_and(|at| at.elapsed() < REQUEST_WAIT),
                joined: self.guests.iter().any(|g| g.host.id == f.user.id),
            }).collect(),
            voice: match self.voice { Voice::Unknown | Voice::Call { members: None, .. } => VoiceView::Unknown, Voice::NoCall => VoiceView::None, Voice::Call { .. } => VoiceView::Call },
            call_members,
            join_waiting: self.pending_join.is_some() || !self.joining.is_empty(),
        }
    }

    /// Stores the view for `discord_status` and sends it to the frontend when it changed.
    fn publish_view(&self) {
        let view = self.view();
        let mut shared = self.shared_view.lock().unwrap_or_else(PoisonError::into_inner);
        if *shared == view { return; }
        *shared = view.clone();
        drop(shared);
        let _ = self.app.emit("discord-changed", view);
    }
}



// Commands
fn parse_id(id: &str) -> AppResult<u64> { id.parse().map_err(|_| AppError::Discord(format!("bad id {id}"))) }

#[tauri::command]
pub fn discord_status(state: State<DiscordState>) -> DiscordView {
    state.view.lock().unwrap_or_else(PoisonError::into_inner).clone()
}

#[tauri::command]
pub fn discord_login(state: State<DiscordState>) -> AppResult<()> { state.send(Command::Login) }

#[tauri::command]
pub fn discord_logout(state: State<DiscordState>) -> AppResult<()> { state.send(Command::Logout) }

#[tauri::command]
pub fn discord_set_sharing(state: State<DiscordState>, on: bool) -> AppResult<()> { state.send(Command::SetSharing(on)) }

/// `permission`: "always", "each_call", "block" or "forget".
#[tauri::command]
pub fn discord_set_permission(state: State<DiscordState>, user_id: String, permission: String) -> AppResult<()> {
    let permission = match permission.as_str() {
        "always" => Permission::Always,
        "each_call" => Permission::EachCall,
        "block" => Permission::Blocked,
        "forget" => Permission::Unknown,
        other => return Err(AppError::Discord(format!("unknown permission {other}"))),
    };
    state.send(Command::SetPermission(parse_id(&user_id)?, permission))
}

/// `answer` to a request: "call" (this call only), "always", "deny" or "block".
#[tauri::command]
pub fn discord_answer_request(state: State<DiscordState>, user_id: String, answer: String) -> AppResult<()> {
    let answer = match answer.as_str() {
        "call" => Answer::Call,
        "always" => Answer::Always,
        "deny" => Answer::Deny,
        "block" => Answer::Block,
        other => return Err(AppError::Discord(format!("unknown answer {other}"))),
    };
    state.send(Command::Answer(parse_id(&user_id)?, answer))
}

#[tauri::command]
pub fn discord_request_join(state: State<DiscordState>, user_id: String) -> AppResult<()> {
    state.send(Command::RequestJoin(parse_id(&user_id)?))
}

#[tauri::command]
pub fn discord_fire_remote(state: State<DiscordState>, lobby_id: String, meme_id: String) -> AppResult<()> {
    if protocol::parse_fire(&protocol::fire_message(&meme_id)).is_none() {
        return Err(AppError::Discord(format!("bad meme id {meme_id}")));
    }
    state.send(Command::Fire(parse_id(&lobby_id)?, meme_id))
}

#[tauri::command]
pub fn discord_leave(state: State<DiscordState>, lobby_id: String) -> AppResult<()> { state.send(Command::Leave(parse_id(&lobby_id)?)) }
