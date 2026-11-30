/* A safe face over the SDK's `Discord_Client`, for the Discord thread only. Each method wraps one C call: it borrows the
strings it passes, boxes the closure as the callback's user data and drops every handle it gets back. Callbacks run later,
inside `run_callbacks`, on this same thread. */
use std::ffi::c_void;

use super::ffi::{self, sdk, CallResult, DString, HandleSpan, Opaque, OwnedProperties, Properties, Tokens, U64Span};

/** A lobby message, copied out of its handle. `lobby` is the lobby it was sent in (none for a direct message). */
pub struct Message { pub lobby: Option<u64>, pub author: u64, pub content: String }

/** Our Rich Presence: what friends see on our profile, and the party + secret that give it a Join button. */
pub struct Presence<'a> {
    pub details: &'a str,
    pub state: &'a str,
    pub party_id: &'a str,
    pub party_size: i32,
    pub party_max: i32,
    pub join_secret: &'a str,
}

/// Room shown on the Join button; Discord hides the button once a party is full.
pub const PARTY_MAX: i32 = 25;

/** A Discord user as we show them: id, display name and avatar url (Discord's default avatar when they have none). */
#[derive(Clone, Debug, Default)]
pub struct UserInfo { pub id: u64, pub name: String, pub avatar: String }

/** A Discord friend: who, whether they're online, and whether they're sharing a KawaGIIF memeboard right now. */
pub struct Friend { pub user: UserInfo, pub online: bool, pub sharing: bool }

/** An activity invite the SDK handed over; its handle is released when this is dropped. */
pub struct Invite(Opaque);
impl Invite {
    /// Who sent it, and whether it's a join request (`INVITE_JOIN_REQUEST`) or the go-ahead to join (`INVITE_JOIN`).
    pub fn sender_and_kind(&mut self) -> (u64, i32) {
        let sdk = sdk();
        unsafe { ((sdk.ActivityInvite_SenderId)(&mut self.0), (sdk.ActivityInvite_Type)(&mut self.0)) }
    }
}
impl Drop for Invite {
    fn drop(&mut self) { unsafe { (sdk().ActivityInvite_Drop)(&mut self.0) } }
}

/// Reads a user handle (which stays the caller's to drop).
/// SAFETY: `user` must be a live `Discord_UserHandle`.
unsafe fn read_user(user: *mut Opaque) -> UserInfo {
    let sdk = sdk();
    unsafe {
        UserInfo {
            id: (sdk.UserHandle_Id)(user),
            name: ffi::read_string(|out| (sdk.UserHandle_DisplayName)(user, out)),
            avatar: ffi::read_string(|out| (sdk.UserHandle_AvatarUrl)(user, ffi::AVATAR_PNG, ffi::AVATAR_PNG, out)),
        }
    }
}

pub struct Client { raw: Box<Opaque>, app_id: u64 }

/// Helper: the user data and free function of a callback closure.
fn boxed<F>(callback: F) -> (*mut c_void, ffi::FreeFn) { (ffi::user_data(callback), ffi::free_box::<F>) }

impl Client {
    pub fn new(app_id: u64) -> Self {
        let mut raw = Box::new(Opaque::null());
        // SAFETY: `raw` is a fresh `Discord_Client` slot that lives (boxed, so it never moves) as long as `Client`.
        unsafe {
            (sdk().Client_Init)(&mut *raw);
            (sdk().Client_SetApplicationId)(&mut *raw, app_id);
        }
        Self { raw, app_id }
    }

    fn ptr(&self) -> *mut Opaque { (&*self.raw as *const Opaque).cast_mut() }

    pub fn run_callbacks() { unsafe { (sdk().RunCallbacks)() } }

    pub fn on_status<F: FnMut(i32, i32) + 'static>(&self, callback: F) {
        let (data, free) = boxed(callback);
        unsafe { (sdk().Client_SetStatusChangedCallback)(self.ptr(), ffi::on_status::<F>, free, data) }
    }

    pub fn on_join<F: FnMut(String) + 'static>(&self, callback: F) {
        let (data, free) = boxed(callback);
        unsafe { (sdk().Client_SetActivityJoinCallback)(self.ptr(), ffi::on_string::<F>, free, data) }
    }

    pub fn on_message<F: FnMut(u64) + 'static>(&self, callback: F) {
        let (data, free) = boxed(callback);
        unsafe { (sdk().Client_SetMessageCreatedCallback)(self.ptr(), ffi::on_id::<F>, free, data) }
    }

    pub fn on_member_added<F: FnMut(u64, u64) + 'static>(&self, callback: F) {
        let (data, free) = boxed(callback);
        unsafe { (sdk().Client_SetLobbyMemberAddedCallback)(self.ptr(), ffi::on_member::<F>, free, data) }
    }

    pub fn on_member_removed<F: FnMut(u64, u64) + 'static>(&self, callback: F) {
        let (data, free) = boxed(callback);
        unsafe { (sdk().Client_SetLobbyMemberRemovedCallback)(self.ptr(), ffi::on_member::<F>, free, data) }
    }

    pub fn on_lobby_updated<F: FnMut(u64) + 'static>(&self, callback: F) {
        let (data, free) = boxed(callback);
        unsafe { (sdk().Client_SetLobbyUpdatedCallback)(self.ptr(), ffi::on_id::<F>, free, data) }
    }

    pub fn on_lobby_deleted<F: FnMut(u64) + 'static>(&self, callback: F) {
        let (data, free) = boxed(callback);
        unsafe { (sdk().Client_SetLobbyDeletedCallback)(self.ptr(), ffi::on_id::<F>, free, data) }
    }

    pub fn on_relationship_changed<F: FnMut(u64) + Clone + 'static>(&self, callback: F) {
        let (data, free) = boxed(callback.clone());
        unsafe { (sdk().Client_SetRelationshipCreatedCallback)(self.ptr(), ffi::on_relationship::<F>, free, data) }
        let (data, free) = boxed(callback);
        unsafe { (sdk().Client_SetRelationshipDeletedCallback)(self.ptr(), ffi::on_relationship::<F>, free, data) }
    }

    pub fn on_user_updated<F: FnMut(u64) + 'static>(&self, callback: F) {
        let (data, free) = boxed(callback);
        unsafe { (sdk().Client_SetUserUpdatedCallback)(self.ptr(), ffi::on_id::<F>, free, data) }
    }

    /// The voice channel our Discord client is in (0 = none), whenever it changes.
    pub fn on_voice_channel<F: FnMut(u64) + 'static>(&self, callback: F) {
        let (data, free) = boxed(callback);
        unsafe { (sdk().Client_SetDiscordClientVoiceChannelSelectedCallback)(self.ptr(), ffi::on_id::<F>, free, data) }
    }

    pub fn on_voice_member_added<F: FnMut(u64, u64) + 'static>(&self, callback: F) {
        let (data, free) = boxed(callback);
        unsafe { (sdk().Client_SetDiscordClientGuildVoiceMemberAddedCallback)(self.ptr(), ffi::on_member::<F>, free, data) }
    }

    pub fn on_voice_member_removed<F: FnMut(u64, u64) + 'static>(&self, callback: F) {
        let (data, free) = boxed(callback);
        unsafe { (sdk().Client_SetDiscordClientGuildVoiceMemberRemovedCallback)(self.ptr(), ffi::on_member::<F>, free, data) }
    }

    /// Activity invites reaching us: a friend asking to join our party, or the go-ahead to join theirs.
    pub fn on_invite<F: FnMut(Invite) + 'static>(&self, mut callback: F) {
        self.set_invite_callback(move |raw: Opaque| callback(Invite(raw)));
    }

    /// Named generic so the trampoline and free function are built for the closure's own type.
    fn set_invite_callback<F: FnMut(Opaque) + 'static>(&self, callback: F) {
        let (data, free) = boxed(callback);
        unsafe { (sdk().Client_SetActivityInviteCreatedCallback)(self.ptr(), ffi::on_invite::<F>, free, data) }
    }

    /// Tells Discord how to start KawaGIIF when a friend clicks Join while it isn't running (empty = this exe).
    pub fn register_launch_command(&self) -> bool {
        unsafe { (sdk().Client_RegisterLaunchCommand)(self.ptr(), self.app_id, DString::EMPTY) }
    }



    // Sign in
    /**
     * Opens Discord's consent screen (the Discord client's overlay, or the browser) with PKCE. The callback gets the
     * result, the code, the redirect uri and the verifier `get_token` needs with them.
     */
    pub fn authorize<F: FnMut(CallResult, String, String, String) + 'static>(&self, mut callback: F) {
        let sdk = sdk();
        let mut verifier = Opaque::null();
        let mut challenge = Opaque::null();
        let mut args = Opaque::null();
        let scopes = ffi::read_string(|out| unsafe { (sdk.Client_GetDefaultCommunicationScopes)(out) });
        // SAFETY: each object is created here, handed by pointer to calls that copy what they need, and dropped below.
        let verifier_text = unsafe {
            (sdk.Client_CreateAuthorizationCodeVerifier)(self.ptr(), &mut verifier);
            (sdk.AuthorizationCodeVerifier_Challenge)(&mut verifier, &mut challenge);
            let text = ffi::read_string(|out| (sdk.AuthorizationCodeVerifier_Verifier)(&mut verifier, out));
            (sdk.AuthorizationArgs_Init)(&mut args);
            (sdk.AuthorizationArgs_SetClientId)(&mut args, self.app_id);
            (sdk.AuthorizationArgs_SetScopes)(&mut args, DString::borrow(&scopes));
            (sdk.AuthorizationArgs_SetCodeChallenge)(&mut args, &mut challenge);
            text
        };
        let on_done = move |result: CallResult, code: String, redirect: String| callback(result, code, redirect, verifier_text.clone());
        self.call_authorize(&mut args, on_done);
        unsafe {
            (sdk.AuthorizationArgs_Drop)(&mut args);
            (sdk.AuthorizationCodeChallenge_Drop)(&mut challenge);
            (sdk.AuthorizationCodeVerifier_Drop)(&mut verifier);
        }
    }

    /// Named generic so the trampoline and free function are built for the closure's own type.
    fn call_authorize<F: FnMut(CallResult, String, String) + 'static>(&self, args: *mut Opaque, callback: F) {
        let (data, free) = boxed(callback);
        unsafe { (sdk().Client_Authorize)(self.ptr(), args, ffi::on_authorization::<F>, free, data) }
    }

    pub fn get_token<F: FnMut(CallResult, Tokens) + 'static>(&self, code: &str, verifier: &str, redirect: &str, callback: F) {
        let (data, free) = boxed(callback);
        unsafe {
            (sdk().Client_GetToken)(
                self.ptr(), self.app_id, DString::borrow(code), DString::borrow(verifier), DString::borrow(redirect),
                ffi::on_token::<F>, free, data,
            )
        }
    }

    pub fn refresh_token<F: FnMut(CallResult, Tokens) + 'static>(&self, refresh: &str, callback: F) {
        let (data, free) = boxed(callback);
        unsafe { (sdk().Client_RefreshToken)(self.ptr(), self.app_id, DString::borrow(refresh), ffi::on_token::<F>, free, data) }
    }

    pub fn revoke_token<F: FnMut(CallResult) + 'static>(&self, token: &str, callback: F) {
        let (data, free) = boxed(callback);
        unsafe { (sdk().Client_RevokeToken)(self.ptr(), self.app_id, DString::borrow(token), ffi::on_result::<F>, free, data) }
    }

    pub fn update_token<F: FnMut(CallResult) + 'static>(&self, kind: i32, access: &str, callback: F) {
        let (data, free) = boxed(callback);
        unsafe { (sdk().Client_UpdateToken)(self.ptr(), kind, DString::borrow(access), ffi::on_result::<F>, free, data) }
    }

    pub fn connect(&self) { unsafe { (sdk().Client_Connect)(self.ptr()) } }

    pub fn disconnect(&self) { unsafe { (sdk().Client_Disconnect)(self.ptr()) } }

    /// Our own Discord user.
    pub fn current_user(&self) -> UserInfo {
        let sdk = sdk();
        let mut user = Opaque::null();
        // SAFETY: the handle is written here and dropped below.
        unsafe {
            (sdk.Client_GetCurrentUser)(self.ptr(), &mut user);
            let info = read_user(&mut user);
            (sdk.UserHandle_Drop)(&mut user);
            info
        }
    }

    /// Any user the SDK knows about (friends, lobby members, people in our voice channel).
    pub fn user(&self, id: u64) -> Option<UserInfo> {
        let sdk = sdk();
        let mut user = Opaque::null();
        // SAFETY: the handle is only read when the SDK filled it, and dropped right after.
        unsafe {
            if !(sdk.Client_GetUser)(self.ptr(), id, &mut user) { return None; }
            let info = read_user(&mut user);
            (sdk.UserHandle_Drop)(&mut user);
            Some(info).filter(|i| i.id != 0)
        }
    }

    /// Our Discord friends, with whether each one is sharing a memeboard (their KawaGIIF presence has a party).
    pub fn friends(&self) -> Vec<Friend> {
        let sdk = sdk();
        let mut span = HandleSpan { ptr: std::ptr::null_mut(), size: 0 };
        unsafe { (sdk.Client_GetRelationships)(self.ptr(), &mut span) };
        // SAFETY: each relationship handle is ours: read, then dropped; so are the user and activity handles inside.
        ffi::take_handles(span, |relationship| unsafe {
            let is_friend = (sdk.RelationshipHandle_DiscordRelationshipType)(relationship) == ffi::RELATIONSHIP_FRIEND;
            let mut user = Opaque::null();
            let friend = (is_friend && (sdk.RelationshipHandle_User)(relationship, &mut user)).then(|| {
                let info = read_user(&mut user);
                let status = (sdk.UserHandle_Status)(&mut user);
                let mut activity = Opaque::null();
                let sharing = (sdk.UserHandle_GameActivity)(&mut user, &mut activity) && {
                    let mut party = Opaque::null();
                    let has_party = (sdk.Activity_Party)(&mut activity, &mut party);
                    if has_party { (sdk.ActivityParty_Drop)(&mut party); }
                    (sdk.Activity_Drop)(&mut activity);
                    has_party
                };
                (sdk.UserHandle_Drop)(&mut user);
                let online = ![ffi::STATUS_OFFLINE, ffi::STATUS_INVISIBLE, ffi::STATUS_UNKNOWN].contains(&status);
                Friend { user: info, online, sharing }
            });
            (sdk.RelationshipHandle_Drop)(relationship);
            friend
        }).into_iter().flatten().collect()
    }



    // Lobbies
    /**
     * Creates the lobby `secret` names or joins it, writing the lobby's and our own member's metadata. Any join
     * overwrites the lobby's metadata (a guest's too), which is why the host keeps its list on its own member.
     */
    pub fn create_or_join_lobby<F: FnMut(CallResult, u64) + 'static>(
        &self, secret: &str, lobby_meta: &[(&str, &str)], member_meta: &[(&str, &str)], callback: F,
    ) {
        let (data, free) = boxed(callback);
        let lobby = OwnedProperties::new(lobby_meta);
        let member = OwnedProperties::new(member_meta);
        unsafe {
            (sdk().Client_CreateOrJoinLobbyWithMetadata)(
                self.ptr(), DString::borrow(secret), lobby.as_arg(), member.as_arg(), ffi::on_lobby::<F>, free, data,
            )
        }
    }

    pub fn leave_lobby<F: FnMut(CallResult) + 'static>(&self, lobby_id: u64, callback: F) {
        let (data, free) = boxed(callback);
        unsafe { (sdk().Client_LeaveLobby)(self.ptr(), lobby_id, ffi::on_result::<F>, free, data) }
    }

    /// Runs `read` on the lobby's handle, if this client knows the lobby.
    fn with_lobby<T>(&self, lobby_id: u64, read: impl FnOnce(*mut Opaque) -> T) -> Option<T> {
        let sdk = sdk();
        let mut lobby = Opaque::null();
        // SAFETY: the handle is only used inside `read` and dropped right after.
        unsafe {
            if !(sdk.Client_GetLobbyHandle)(self.ptr(), lobby_id, &mut lobby) { return None; }
            let value = read(&mut lobby);
            (sdk.LobbyHandle_Drop)(&mut lobby);
            Some(value)
        }
    }

    pub fn lobby_metadata(&self, lobby_id: u64) -> Option<Vec<(String, String)>> {
        self.with_lobby(lobby_id, |lobby| {
            let mut props = Properties { size: 0, keys: std::ptr::null_mut(), values: std::ptr::null_mut() };
            unsafe { (sdk().LobbyHandle_Metadata)(lobby, &mut props) };
            ffi::take_properties(props)
        })
    }

    pub fn lobby_member_ids(&self, lobby_id: u64) -> Vec<u64> {
        self.with_lobby(lobby_id, |lobby| {
            let mut span = U64Span { ptr: std::ptr::null_mut(), size: 0 };
            unsafe { (sdk().LobbyHandle_LobbyMemberIds)(lobby, &mut span) };
            if span.ptr.is_null() { return Vec::new(); }
            // SAFETY: the SDK wrote `size` ids at `ptr`, which it hands over to be freed.
            let ids = unsafe { std::slice::from_raw_parts(span.ptr, span.size) }.to_vec();
            unsafe { (sdk().Free)(span.ptr.cast()) };
            ids
        }).unwrap_or_default()
    }

    /// A lobby member's own metadata (set when they created or joined the lobby).
    pub fn member_metadata(&self, lobby_id: u64, member_id: u64) -> Option<Vec<(String, String)>> {
        let sdk = sdk();
        self.with_lobby(lobby_id, |lobby| unsafe {
            let mut member = Opaque::null();
            if !(sdk.LobbyHandle_GetLobbyMemberHandle)(lobby, member_id, &mut member) { return None; }
            let mut props = Properties { size: 0, keys: std::ptr::null_mut(), values: std::ptr::null_mut() };
            (sdk.LobbyMemberHandle_Metadata)(&mut member, &mut props);
            (sdk.LobbyMemberHandle_Drop)(&mut member);
            Some(ffi::take_properties(props))
        }).flatten()
    }

    /// A lobby member as a user (name and avatar), when Discord has sent their user yet.
    pub fn member_user(&self, lobby_id: u64, member_id: u64) -> Option<UserInfo> {
        let sdk = sdk();
        self.with_lobby(lobby_id, |lobby| unsafe {
            let mut member = Opaque::null();
            if !(sdk.LobbyHandle_GetLobbyMemberHandle)(lobby, member_id, &mut member) { return None; }
            let mut user = Opaque::null();
            let info = (sdk.LobbyMemberHandle_User)(&mut member, &mut user).then(|| {
                let info = read_user(&mut user);
                (sdk.UserHandle_Drop)(&mut user);
                info
            });
            (sdk.LobbyMemberHandle_Drop)(&mut member);
            info.filter(|i| !i.name.is_empty())
        }).flatten()
    }

    pub fn send_lobby_message<F: FnMut(CallResult) + 'static>(&self, lobby_id: u64, text: &str, mut callback: F) {
        self.call_send(lobby_id, text, move |result: CallResult, _message_id: u64| callback(result));
    }

    fn call_send<F: FnMut(CallResult, u64) + 'static>(&self, lobby_id: u64, text: &str, callback: F) {
        let (data, free) = boxed(callback);
        unsafe { (sdk().Client_SendLobbyMessage)(self.ptr(), lobby_id, DString::borrow(text), ffi::on_lobby::<F>, free, data) }
    }

    pub fn message(&self, message_id: u64) -> Option<Message> {
        let sdk = sdk();
        let mut handle = Opaque::null();
        // SAFETY: the handle is read and dropped here.
        unsafe {
            if !(sdk.Client_GetMessageHandle)(self.ptr(), message_id, &mut handle) { return None; }
            let mut lobby = Opaque::null();
            let lobby_id = (sdk.MessageHandle_Lobby)(&mut handle, &mut lobby).then(|| {
                let id = (sdk.LobbyHandle_Id)(&mut lobby);
                (sdk.LobbyHandle_Drop)(&mut lobby);
                id
            });
            let message = Message {
                lobby: lobby_id,
                author: (sdk.MessageHandle_AuthorId)(&mut handle),
                content: ffi::read_string(|out| (sdk.MessageHandle_Content)(&mut handle, out)),
            };
            (sdk.MessageHandle_Drop)(&mut handle);
            Some(message)
        }
    }



    // Rich Presence
    pub fn update_presence<F: FnMut(CallResult) + 'static>(&self, presence: &Presence, callback: F) {
        let sdk = sdk();
        // no art asset: Discord shows the app icon, and naming an asset the portal lacks makes it refuse the whole presence
        let (mut activity, mut party, mut secrets) = (Opaque::null(), Opaque::null(), Opaque::null());
        let mut details = DString::borrow(presence.details);
        let mut state = DString::borrow(presence.state);
        let (data, free) = boxed(callback);
        // SAFETY: the activity copies its parts and strings when they're set; all three are dropped after the call.
        unsafe {
            (sdk.Activity_Init)(&mut activity);
            (sdk.Activity_SetType)(&mut activity, ffi::ACTIVITY_PLAYING);
            (sdk.Activity_SetDetails)(&mut activity, &mut details);
            (sdk.Activity_SetState)(&mut activity, &mut state);
            (sdk.ActivityParty_Init)(&mut party);
            (sdk.ActivityParty_SetId)(&mut party, DString::borrow(presence.party_id));
            (sdk.ActivityParty_SetCurrentSize)(&mut party, presence.party_size);
            (sdk.ActivityParty_SetMaxSize)(&mut party, presence.party_max);
            // public: people in the same voice channel can join without being our Discord friends (the allowlist decides)
            (sdk.ActivityParty_SetPrivacy)(&mut party, ffi::PARTY_PUBLIC);
            (sdk.Activity_SetParty)(&mut activity, &mut party);
            (sdk.ActivitySecrets_Init)(&mut secrets);
            (sdk.ActivitySecrets_SetJoin)(&mut secrets, DString::borrow(presence.join_secret));
            (sdk.Activity_SetSecrets)(&mut activity, &mut secrets);
            (sdk.Activity_SetSupportedPlatforms)(&mut activity, ffi::PLATFORM_DESKTOP);
            (sdk.Client_UpdateRichPresence)(self.ptr(), &mut activity, ffi::on_result::<F>, free, data);
            (sdk.ActivitySecrets_Drop)(&mut secrets);
            (sdk.ActivityParty_Drop)(&mut party);
            (sdk.Activity_Drop)(&mut activity);
        }
    }

    pub fn clear_presence(&self) { unsafe { (sdk().Client_ClearRichPresence)(self.ptr()) } }



    // Voice channel (the Discord client's own call)
    /// The members of a guild voice channel; `None` when Discord won't say (a DM call, or no access).
    pub fn voice_members<F: FnMut(CallResult, Option<Vec<u64>>) + 'static>(&self, channel: u64, callback: F) {
        let (data, free) = boxed(callback);
        unsafe { (sdk().Client_GetDiscordClientGuildVoiceChannel)(self.ptr(), channel, ffi::on_snapshot::<F>, free, data) }
    }

    pub fn subscribe_voice<F: FnMut(CallResult) + 'static>(&self, channel: u64, callback: F) {
        let (data, free) = boxed(callback);
        unsafe { (sdk().Client_SubscribeDiscordClientGuildVoiceChannel)(self.ptr(), channel, ffi::on_result::<F>, free, data) }
    }

    pub fn unsubscribe_voice(&self, channel: u64) {
        unsafe { (sdk().Client_UnsubscribeDiscordClientGuildVoiceChannel)(self.ptr(), channel) }
    }



    // Joining from the app: ask a friend to join their party, and answer such requests
    pub fn request_join<F: FnMut(CallResult) + 'static>(&self, user_id: u64, callback: F) {
        let (data, free) = boxed(callback);
        unsafe { (sdk().Client_SendActivityJoinRequest)(self.ptr(), user_id, ffi::on_result::<F>, free, data) }
    }

    /// Lets the friend who asked to join in (they get an invite to accept).
    pub fn reply_join_request<F: FnMut(CallResult) + 'static>(&self, mut invite: Invite, callback: F) {
        let (data, free) = boxed(callback);
        unsafe { (sdk().Client_SendActivityJoinRequestReply)(self.ptr(), &mut invite.0, ffi::on_result::<F>, free, data) }
    }

    /// Accepts an invite: the callback gets the party's join secret.
    pub fn accept_invite<F: FnMut(CallResult, String) + 'static>(&self, mut invite: Invite, callback: F) {
        let (data, free) = boxed(callback);
        unsafe { (sdk().Client_AcceptActivityInvite)(self.ptr(), &mut invite.0, ffi::on_accept::<F>, free, data) }
    }
}
