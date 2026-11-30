/* The slice of the Discord Social SDK's C API (`cdiscord.h`) this app uses, loaded from `discord_partner_sdk.dll` at
runtime. Loading it late (libloading) instead of linking it means a build without the DLL still compiles and runs, with
the Discord section off. Every type mirrors the header: handles are one opaque pointer, strings are pointer + length
(not NUL-terminated), and each async call takes a callback, a function that frees its user data, and the user data. */
use std::ffi::c_void;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/* Personal Note for me:
- extern "C" fn: a function with the C calling convention, the only one a C library can call or be called with.
- #[repr(C)]: lays a struct out exactly as C would, so it can cross the FFI boundary.
- libloading::Library: a DLL opened at runtime. Its functions are looked up by name and stay valid while it is loaded,
  which is why the library lives inside `Sdk` next to them.
- A generic `extern "C" fn trampoline<F>` gets one copy per closure type, so each callback calls its own closure.
*/



/** `Discord_String`: borrowed bytes going in, SDK-owned bytes (freed with `Discord_Free`) coming out. */
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DString { pub ptr: *mut u8, pub size: usize }
impl DString {
    pub const EMPTY: Self = Self { ptr: std::ptr::null_mut(), size: 0 };

    /// Points at `text` without copying; only valid while `text` lives.
    pub fn borrow(text: &str) -> Self { Self { ptr: text.as_ptr().cast_mut(), size: text.len() } }
}

/** Every SDK object (`Discord_Client`, `Discord_Activity`, a handle…) is a struct holding one opaque pointer. */
#[repr(C)]
pub struct Opaque { pub opaque: *mut c_void }
impl Opaque {
    pub fn null() -> Self { Self { opaque: std::ptr::null_mut() } }
}

/** `Discord_Properties`: a string → string map as two parallel arrays. */
#[repr(C)]
pub struct Properties { pub size: usize, pub keys: *mut DString, pub values: *mut DString }

/** `Discord_UInt64Span`. */
#[repr(C)]
pub struct U64Span { pub ptr: *mut u64, pub size: usize }

/** A span of handles (`Discord_RelationshipHandleSpan`, `Discord_DiscordClientGuildVoiceMemberSpan`): each element is
one opaque handle the caller owns, and the array itself is freed with `Discord_Free`. */
#[repr(C)]
pub struct HandleSpan { pub ptr: *mut Opaque, pub size: usize }

pub type FreeFn = unsafe extern "C" fn(*mut c_void);
pub type ResultCb = unsafe extern "C" fn(*mut Opaque, *mut c_void);
pub type AuthorizationCb = unsafe extern "C" fn(*mut Opaque, DString, DString, *mut c_void);
pub type TokenCb = unsafe extern "C" fn(*mut Opaque, DString, DString, i32, i32, DString, *mut c_void);
pub type StatusCb = unsafe extern "C" fn(i32, i32, i32, *mut c_void);
pub type LobbyCb = unsafe extern "C" fn(*mut Opaque, u64, *mut c_void);
pub type SendCb = unsafe extern "C" fn(*mut Opaque, u64, *mut c_void);
pub type IdCb = unsafe extern "C" fn(u64, *mut c_void);
pub type MemberCb = unsafe extern "C" fn(u64, u64, *mut c_void);
pub type StringCb = unsafe extern "C" fn(DString, *mut c_void);
pub type RelationshipCb = unsafe extern "C" fn(u64, bool, *mut c_void);
pub type SnapshotCb = unsafe extern "C" fn(*mut Opaque, *mut Opaque, *mut c_void);
pub type InviteCb = unsafe extern "C" fn(*mut Opaque, *mut c_void);
pub type AcceptCb = unsafe extern "C" fn(*mut Opaque, DString, *mut c_void);

// values from the header's enums
pub const STATUS_DISCONNECTED: i32 = 0;
pub const STATUS_READY: i32 = 3;
pub const ACTIVITY_PLAYING: i32 = 0;
pub const PLATFORM_DESKTOP: i32 = 1;
pub const PARTY_PUBLIC: i32 = 1;
pub const HTTP_TOO_MANY_REQUESTS: i32 = 429;
pub const AVATAR_PNG: i32 = 2;
pub const RELATIONSHIP_FRIEND: i32 = 1;
pub const STATUS_OFFLINE: i32 = 1;
pub const STATUS_INVISIBLE: i32 = 5;
pub const STATUS_UNKNOWN: i32 = 7;
pub const INVITE_JOIN: i32 = 1;
pub const INVITE_JOIN_REQUEST: i32 = 5;



/** Declares the `Sdk` struct (one field per C function, named as in the header without `Discord_`) and its loader. */
macro_rules! sdk_functions {
    ($($name:ident: fn($($arg:ty),*) $(-> $ret:ty)?;)*) => {
        #[allow(non_snake_case)]
        pub struct Sdk {
            _library: libloading::Library,
            $(pub $name: unsafe extern "C" fn($($arg),*) $(-> $ret)?,)*
        }
        impl Sdk {
            /// SAFETY: `library` must be the Discord Social SDK, whose functions have exactly these signatures.
            #[allow(non_snake_case)]
            unsafe fn from_library(library: libloading::Library) -> Result<Self, libloading::Error> {
                $(
                    let $name = *unsafe {
                        library.get::<unsafe extern "C" fn($($arg),*) $(-> $ret)?>(concat!("Discord_", stringify!($name), "\0").as_bytes())
                    }?;
                )*
                Ok(Self { _library: library, $($name,)* })
            }
        }
    };
}

sdk_functions! {
    Alloc: fn(usize) -> *mut c_void;
    Free: fn(*mut c_void);
    FreeProperties: fn(Properties);
    RunCallbacks: fn();

    Client_Init: fn(*mut Opaque);
    Client_SetApplicationId: fn(*mut Opaque, u64);
    Client_GetDefaultCommunicationScopes: fn(*mut DString);
    Client_SetStatusChangedCallback: fn(*mut Opaque, StatusCb, FreeFn, *mut c_void);
    Client_Connect: fn(*mut Opaque);
    Client_Disconnect: fn(*mut Opaque);
    Client_GetCurrentUser: fn(*mut Opaque, *mut Opaque);
    Client_RegisterLaunchCommand: fn(*mut Opaque, u64, DString) -> bool;
    Client_SetActivityJoinCallback: fn(*mut Opaque, StringCb, FreeFn, *mut c_void);

    Client_CreateAuthorizationCodeVerifier: fn(*mut Opaque, *mut Opaque);
    AuthorizationCodeVerifier_Drop: fn(*mut Opaque);
    AuthorizationCodeVerifier_Challenge: fn(*mut Opaque, *mut Opaque);
    AuthorizationCodeVerifier_Verifier: fn(*mut Opaque, *mut DString);
    AuthorizationCodeChallenge_Drop: fn(*mut Opaque);
    AuthorizationArgs_Init: fn(*mut Opaque);
    AuthorizationArgs_Drop: fn(*mut Opaque);
    AuthorizationArgs_SetClientId: fn(*mut Opaque, u64);
    AuthorizationArgs_SetScopes: fn(*mut Opaque, DString);
    AuthorizationArgs_SetCodeChallenge: fn(*mut Opaque, *mut Opaque);
    Client_Authorize: fn(*mut Opaque, *mut Opaque, AuthorizationCb, FreeFn, *mut c_void);
    Client_GetToken: fn(*mut Opaque, u64, DString, DString, DString, TokenCb, FreeFn, *mut c_void);
    Client_RefreshToken: fn(*mut Opaque, u64, DString, TokenCb, FreeFn, *mut c_void);
    Client_RevokeToken: fn(*mut Opaque, u64, DString, ResultCb, FreeFn, *mut c_void);
    Client_UpdateToken: fn(*mut Opaque, i32, DString, ResultCb, FreeFn, *mut c_void);

    ClientResult_Drop: fn(*mut Opaque);
    ClientResult_Successful: fn(*mut Opaque) -> bool;
    ClientResult_Error: fn(*mut Opaque, *mut DString);
    ClientResult_Status: fn(*mut Opaque) -> i32;

    UserHandle_Drop: fn(*mut Opaque);
    UserHandle_Id: fn(*mut Opaque) -> u64;
    UserHandle_DisplayName: fn(*mut Opaque, *mut DString);

    Activity_Init: fn(*mut Opaque);
    Activity_Drop: fn(*mut Opaque);
    Activity_SetType: fn(*mut Opaque, i32);
    Activity_SetState: fn(*mut Opaque, *mut DString);
    Activity_SetDetails: fn(*mut Opaque, *mut DString);
    Activity_SetParty: fn(*mut Opaque, *mut Opaque);
    Activity_SetSecrets: fn(*mut Opaque, *mut Opaque);
    Activity_SetSupportedPlatforms: fn(*mut Opaque, i32);
    ActivityParty_Init: fn(*mut Opaque);
    ActivityParty_Drop: fn(*mut Opaque);
    ActivityParty_SetId: fn(*mut Opaque, DString);
    ActivityParty_SetCurrentSize: fn(*mut Opaque, i32);
    ActivityParty_SetMaxSize: fn(*mut Opaque, i32);
    ActivityParty_SetPrivacy: fn(*mut Opaque, i32);
    ActivitySecrets_Init: fn(*mut Opaque);
    ActivitySecrets_Drop: fn(*mut Opaque);
    ActivitySecrets_SetJoin: fn(*mut Opaque, DString);
    Client_UpdateRichPresence: fn(*mut Opaque, *mut Opaque, ResultCb, FreeFn, *mut c_void);
    Client_ClearRichPresence: fn(*mut Opaque);

    Client_CreateOrJoinLobbyWithMetadata: fn(*mut Opaque, DString, Properties, Properties, LobbyCb, FreeFn, *mut c_void);
    Client_LeaveLobby: fn(*mut Opaque, u64, ResultCb, FreeFn, *mut c_void);
    Client_GetLobbyHandle: fn(*mut Opaque, u64, *mut Opaque) -> bool;
    LobbyHandle_Drop: fn(*mut Opaque);
    LobbyHandle_Metadata: fn(*mut Opaque, *mut Properties);
    LobbyHandle_LobbyMemberIds: fn(*mut Opaque, *mut U64Span);
    LobbyHandle_GetLobbyMemberHandle: fn(*mut Opaque, u64, *mut Opaque) -> bool;
    LobbyMemberHandle_Drop: fn(*mut Opaque);
    LobbyMemberHandle_User: fn(*mut Opaque, *mut Opaque) -> bool;
    LobbyMemberHandle_Metadata: fn(*mut Opaque, *mut Properties);
    Client_SetLobbyMemberAddedCallback: fn(*mut Opaque, MemberCb, FreeFn, *mut c_void);
    Client_SetLobbyMemberRemovedCallback: fn(*mut Opaque, MemberCb, FreeFn, *mut c_void);
    Client_SetLobbyUpdatedCallback: fn(*mut Opaque, IdCb, FreeFn, *mut c_void);
    Client_SetLobbyDeletedCallback: fn(*mut Opaque, IdCb, FreeFn, *mut c_void);

    Client_SendLobbyMessage: fn(*mut Opaque, u64, DString, SendCb, FreeFn, *mut c_void);
    Client_SetMessageCreatedCallback: fn(*mut Opaque, IdCb, FreeFn, *mut c_void);
    Client_GetMessageHandle: fn(*mut Opaque, u64, *mut Opaque) -> bool;
    MessageHandle_Drop: fn(*mut Opaque);
    MessageHandle_AuthorId: fn(*mut Opaque) -> u64;
    MessageHandle_Lobby: fn(*mut Opaque, *mut Opaque) -> bool;
    LobbyHandle_Id: fn(*mut Opaque) -> u64;
    MessageHandle_Content: fn(*mut Opaque, *mut DString);

    UserHandle_AvatarUrl: fn(*mut Opaque, i32, i32, *mut DString);
    UserHandle_Status: fn(*mut Opaque) -> i32;
    UserHandle_GameActivity: fn(*mut Opaque, *mut Opaque) -> bool;
    Activity_Party: fn(*mut Opaque, *mut Opaque) -> bool;
    Client_GetUser: fn(*mut Opaque, u64, *mut Opaque) -> bool;
    Client_GetRelationships: fn(*mut Opaque, *mut HandleSpan);
    RelationshipHandle_Drop: fn(*mut Opaque);
    RelationshipHandle_User: fn(*mut Opaque, *mut Opaque) -> bool;
    RelationshipHandle_DiscordRelationshipType: fn(*mut Opaque) -> i32;
    Client_SetRelationshipCreatedCallback: fn(*mut Opaque, RelationshipCb, FreeFn, *mut c_void);
    Client_SetRelationshipDeletedCallback: fn(*mut Opaque, RelationshipCb, FreeFn, *mut c_void);
    Client_SetUserUpdatedCallback: fn(*mut Opaque, IdCb, FreeFn, *mut c_void);

    Client_SetDiscordClientVoiceChannelSelectedCallback: fn(*mut Opaque, IdCb, FreeFn, *mut c_void);
    Client_GetDiscordClientGuildVoiceChannel: fn(*mut Opaque, u64, SnapshotCb, FreeFn, *mut c_void);
    Client_SubscribeDiscordClientGuildVoiceChannel: fn(*mut Opaque, u64, ResultCb, FreeFn, *mut c_void);
    Client_UnsubscribeDiscordClientGuildVoiceChannel: fn(*mut Opaque, u64);
    Client_SetDiscordClientGuildVoiceMemberAddedCallback: fn(*mut Opaque, MemberCb, FreeFn, *mut c_void);
    Client_SetDiscordClientGuildVoiceMemberRemovedCallback: fn(*mut Opaque, MemberCb, FreeFn, *mut c_void);
    DiscordClientGuildVoiceSnapshot_Members: fn(*mut Opaque, *mut HandleSpan);
    DiscordClientGuildVoiceSnapshot_Drop: fn(*mut Opaque);
    DiscordClientGuildVoiceMember_UserId: fn(*mut Opaque) -> u64;
    DiscordClientGuildVoiceMember_Drop: fn(*mut Opaque);

    Client_SendActivityJoinRequest: fn(*mut Opaque, u64, ResultCb, FreeFn, *mut c_void);
    Client_SetActivityInviteCreatedCallback: fn(*mut Opaque, InviteCb, FreeFn, *mut c_void);
    Client_SendActivityJoinRequestReply: fn(*mut Opaque, *mut Opaque, ResultCb, FreeFn, *mut c_void);
    Client_AcceptActivityInvite: fn(*mut Opaque, *mut Opaque, AcceptCb, FreeFn, *mut c_void);
    ActivityInvite_Drop: fn(*mut Opaque);
    ActivityInvite_SenderId: fn(*mut Opaque) -> u64;
    ActivityInvite_Type: fn(*mut Opaque) -> i32;
}

const DLL_NAME: &str = "discord_partner_sdk.dll";

/** Where the DLL may be: the installed app's resources, next to the exe, and (debug builds) the git-ignored vendor folder. */
fn dll_candidates(resource_dir: Option<PathBuf>) -> Vec<PathBuf> {
    let mut paths: Vec<PathBuf> = resource_dir.into_iter().map(|dir| dir.join(DLL_NAME)).collect();
    if let Some(exe_dir) = std::env::current_exe().ok().as_deref().and_then(Path::parent) {
        paths.push(exe_dir.join(DLL_NAME));
    }
    #[cfg(debug_assertions)]
    paths.push(Path::new(env!("CARGO_MANIFEST_DIR")).join("vendor").join("discord").join(DLL_NAME));
    paths
}

static SDK: OnceLock<Option<Sdk>> = OnceLock::new();

/** Loads the SDK once; `None` when the DLL is missing or isn't the version this code expects (a function is absent). */
pub fn load(resource_dir: Option<PathBuf>) -> Option<&'static Sdk> {
    SDK.get_or_init(|| {
        dll_candidates(resource_dir).into_iter().filter(|path| path.is_file()).find_map(|path| {
            // SAFETY: the file is the Discord SDK by name; a different DLL lacking these exports fails the lookup instead.
            let loaded = unsafe { libloading::Library::new(&path).and_then(|library| Sdk::from_library(library)) };
            #[cfg(debug_assertions)]
            if let Err(error) = &loaded { eprintln!("[kawagiif] Discord SDK at {} not usable: {error}", path.display()); }
            loaded.ok()
        })
    }).as_ref()
}

/** The loaded SDK. Only called by code that runs after `load` succeeded (the Discord thread and its callbacks). */
pub fn sdk() -> &'static Sdk { SDK.get().and_then(Option::as_ref).expect("the Discord SDK is used before it was loaded") }



/** Copies a string the SDK handed over and frees it, as the header asks for every returned string. */
pub fn take_string(value: DString) -> String {
    if value.ptr.is_null() { return String::new(); }
    // SAFETY: the SDK returned `size` valid bytes at `ptr`, which stay alive until the `Free` right after.
    let text = String::from_utf8_lossy(unsafe { std::slice::from_raw_parts(value.ptr, value.size) }).into_owned();
    unsafe { (sdk().Free)(value.ptr.cast()) };
    text
}

/** Reads a string through an SDK getter that writes it into an out-parameter. */
pub fn read_string(getter: impl FnOnce(*mut DString)) -> String {
    let mut out: DString = DString::EMPTY;
    getter(&mut out);
    take_string(out)
}

/** A `Discord_Properties` allocated with the SDK's allocator, as its own C++ wrapper does; freed on drop. */
pub struct OwnedProperties(pub Properties);
impl OwnedProperties {
    pub fn new(pairs: &[(&str, &str)]) -> Self {
        let sdk = sdk();
        let size = pairs.len();
        // SAFETY: `Alloc` returns room for `size` strings in each array; each string gets its own SDK buffer below.
        let keys = unsafe { (sdk.Alloc)(size.max(1) * std::mem::size_of::<DString>()) }.cast::<DString>();
        let values = unsafe { (sdk.Alloc)(size.max(1) * std::mem::size_of::<DString>()) }.cast::<DString>();
        for (i, (key, value)) in pairs.iter().enumerate() {
            unsafe {
                keys.add(i).write(sdk_copy(key));
                values.add(i).write(sdk_copy(value));
            }
        }
        Self(Properties { size, keys, values })
    }

    /// Hands the map to an SDK call, which takes it by value (a bitwise copy; this one still frees it).
    pub fn as_arg(&self) -> Properties { Properties { size: self.0.size, keys: self.0.keys, values: self.0.values } }
}
impl Drop for OwnedProperties {
    fn drop(&mut self) {
        // SAFETY: every buffer came from `Alloc`, which is what `FreeProperties` releases.
        unsafe { (sdk().FreeProperties)(self.as_arg()) };
    }
}

/** A copy of `text` in an SDK-allocated buffer. */
fn sdk_copy(text: &str) -> DString {
    // SAFETY: `Alloc` returns at least `len` writable bytes (one when empty, so the pointer is never dangling).
    let ptr = unsafe { (sdk().Alloc)(text.len().max(1)) }.cast::<u8>();
    unsafe { std::ptr::copy_nonoverlapping(text.as_ptr(), ptr, text.len()) };
    DString { ptr, size: text.len() }
}

/** Reads a returned map into owned pairs, then frees it. */
pub fn take_properties(props: Properties) -> Vec<(String, String)> {
    let mut pairs = Vec::with_capacity(props.size);
    for i in 0..props.size {
        // SAFETY: the SDK filled `size` keys and values; they stay alive until `FreeProperties` below.
        let (key, value) = unsafe { (*props.keys.add(i), *props.values.add(i)) };
        pairs.push((borrowed_text(key), borrowed_text(value)));
    }
    unsafe { (sdk().FreeProperties)(props) };
    pairs
}

fn borrowed_text(value: DString) -> String {
    if value.ptr.is_null() { return String::new(); }
    // SAFETY: points into a map the caller still owns.
    String::from_utf8_lossy(unsafe { std::slice::from_raw_parts(value.ptr, value.size) }).into_owned()
}



/** The outcome of an async SDK call, copied out of its `Discord_ClientResult` (which is then dropped). */
#[derive(Debug, Clone)]
pub struct CallResult { pub ok: bool, pub status: i32, pub error: String }
impl CallResult {
    /// SAFETY: `result` is the pointer a callback received; the callback owns it, and this drops it.
    pub unsafe fn take(result: *mut Opaque) -> Self {
        let sdk = sdk();
        if result.is_null() { return Self { ok: false, status: 0, error: "no result".into() }; }
        let taken = unsafe {
            Self {
                ok: (sdk.ClientResult_Successful)(result),
                status: (sdk.ClientResult_Status)(result),
                error: read_string(|out| (sdk.ClientResult_Error)(result, out)),
            }
        };
        unsafe { (sdk.ClientResult_Drop)(result) };
        taken
    }

    pub fn rate_limited(&self) -> bool { self.status == HTTP_TOO_MANY_REQUESTS }
}



/** Boxes `callback` as the user data of an SDK call; `free_box::<F>` is the matching free function. */
pub fn user_data<F>(callback: F) -> *mut c_void { Box::into_raw(Box::new(callback)).cast() }

/// SAFETY: `data` was made by `user_data::<F>`; the SDK calls this once, when it releases the callback.
pub unsafe extern "C" fn free_box<F>(data: *mut c_void) { drop(unsafe { Box::from_raw(data.cast::<F>()) }); }

/// SAFETY (every trampoline below): `data` is a live `user_data::<F>` box, and the SDK calls these from `RunCallbacks`
/// on the Discord thread only, so the closure is never used from two threads.
pub unsafe extern "C" fn on_result<F: FnMut(CallResult)>(result: *mut Opaque, data: *mut c_void) {
    let callback = unsafe { &mut *data.cast::<F>() };
    callback(unsafe { CallResult::take(result) });
}

pub unsafe extern "C" fn on_authorization<F: FnMut(CallResult, String, String)>(
    result: *mut Opaque, code: DString, redirect_uri: DString, data: *mut c_void,
) {
    let callback = unsafe { &mut *data.cast::<F>() };
    let result = unsafe { CallResult::take(result) };
    callback(result, take_string(code), take_string(redirect_uri));
}

/** What a token exchange (`GetToken` / `RefreshToken`) returns. */
pub struct Tokens { pub access: String, pub refresh: String, pub kind: i32 }

pub unsafe extern "C" fn on_token<F: FnMut(CallResult, Tokens)>(
    result: *mut Opaque, access: DString, refresh: DString, kind: i32, _expires_in: i32, scopes: DString, data: *mut c_void,
) {
    let callback = unsafe { &mut *data.cast::<F>() };
    let result = unsafe { CallResult::take(result) };
    take_string(scopes);
    callback(result, Tokens { access: take_string(access), refresh: take_string(refresh), kind });
}

pub unsafe extern "C" fn on_status<F: FnMut(i32, i32)>(status: i32, error: i32, _detail: i32, data: *mut c_void) {
    let callback = unsafe { &mut *data.cast::<F>() };
    callback(status, error);
}

pub unsafe extern "C" fn on_lobby<F: FnMut(CallResult, u64)>(result: *mut Opaque, lobby_id: u64, data: *mut c_void) {
    let callback = unsafe { &mut *data.cast::<F>() };
    callback(unsafe { CallResult::take(result) }, lobby_id);
}

pub unsafe extern "C" fn on_id<F: FnMut(u64)>(id: u64, data: *mut c_void) {
    let callback = unsafe { &mut *data.cast::<F>() };
    callback(id);
}

pub unsafe extern "C" fn on_member<F: FnMut(u64, u64)>(lobby_id: u64, member_id: u64, data: *mut c_void) {
    let callback = unsafe { &mut *data.cast::<F>() };
    callback(lobby_id, member_id);
}

pub unsafe extern "C" fn on_string<F: FnMut(String)>(value: DString, data: *mut c_void) {
    let callback = unsafe { &mut *data.cast::<F>() };
    callback(take_string(value));
}

pub unsafe extern "C" fn on_relationship<F: FnMut(u64)>(user_id: u64, _discord_side: bool, data: *mut c_void) {
    let callback = unsafe { &mut *data.cast::<F>() };
    callback(user_id);
}

/** A voice channel's members, read out of the snapshot the callback owns (which is then dropped). */
pub unsafe extern "C" fn on_snapshot<F: FnMut(CallResult, Option<Vec<u64>>)>(
    result: *mut Opaque, snapshot: *mut Opaque, data: *mut c_void,
) {
    let callback = unsafe { &mut *data.cast::<F>() };
    let result = unsafe { CallResult::take(result) };
    let members = (!snapshot.is_null()).then(|| unsafe {
        let sdk = sdk();
        let mut span = HandleSpan { ptr: std::ptr::null_mut(), size: 0 };
        (sdk.DiscordClientGuildVoiceSnapshot_Members)(snapshot, &mut span);
        let ids = take_handles(span, |member| {
            let id = (sdk.DiscordClientGuildVoiceMember_UserId)(member);
            (sdk.DiscordClientGuildVoiceMember_Drop)(member);
            id
        });
        (sdk.DiscordClientGuildVoiceSnapshot_Drop)(snapshot);
        ids
    });
    callback(result, members);
}

/** An activity invite the SDK hands over: we keep the handle (it's ours now) until it's answered or dropped. */
pub unsafe extern "C" fn on_invite<F: FnMut(Opaque)>(invite: *mut Opaque, data: *mut c_void) {
    let callback = unsafe { &mut *data.cast::<F>() };
    if invite.is_null() { return; }
    callback(Opaque { opaque: unsafe { (*invite).opaque } });
}

pub unsafe extern "C" fn on_accept<F: FnMut(CallResult, String)>(result: *mut Opaque, secret: DString, data: *mut c_void) {
    let callback = unsafe { &mut *data.cast::<F>() };
    let result = unsafe { CallResult::take(result) };
    callback(result, take_string(secret));
}

/** Runs `each` on every handle of a span (it owns them), then frees the array. */
pub fn take_handles<T>(span: HandleSpan, mut each: impl FnMut(*mut Opaque) -> T) -> Vec<T> {
    if span.ptr.is_null() { return Vec::new(); }
    // SAFETY: the SDK wrote `size` handles at `ptr`; each is used once by `each`, then the array goes back to `Free`.
    let values = (0..span.size).map(|i| each(unsafe { span.ptr.add(i) })).collect();
    unsafe { (sdk().Free)(span.ptr.cast()) };
    values
}
