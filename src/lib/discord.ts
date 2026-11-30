// Mirrors discord::DiscordView in Rust: the whole Party section, sent with every `discord-changed`.

type DiscordPhase =
	| 'unavailable'
	| 'logged_out'
	| 'authorizing'
	| 'connecting'
	| 'ready'
	| 'error';

/** A Discord user. The id is a string: it doesn't fit in a JS number. `avatar` is a CDN url (may be empty). */
export interface DiscordPerson {
	id: string;
	name: string;
	avatar: string;
}

/** Allowed in any call, or only once approved in each new call (`approved`: for the current one). */
export interface AllowedPerson extends DiscordPerson {
	eachCall: boolean;
	approved: boolean;
}

/** Someone waiting for a decision. `inCall` is null when Discord doesn't tell us who's in our call. */
export interface PartyRequest extends DiscordPerson {
	inCall: boolean | null;
	asksToJoin: boolean;
}

export interface DiscordFriend extends DiscordPerson {
	online: boolean;
	/** Sharing a memeboard right now, so we can ask to join it. */
	sharing: boolean;
	inCall: boolean;
	requested: boolean;
	joined: boolean;
}

type SharedMemeKind = 'gif' | 'image' | 'video' | 'audio';

/** A meme a friend shares, by its short id, with its preview once the host sent it. */
export interface SharedMeme {
	id: string;
	name: string;
	kind: SharedMemeKind;
	thumb: string | null;
}

/** A friend's memeboard we joined. */
export interface JoinedBoard {
	lobby: string;
	host: DiscordPerson;
	memes: SharedMeme[];
}

/** What Discord tells us about our own voice call. */
type VoiceState = 'unknown' | 'none' | 'call';

export interface DiscordView {
	phase: DiscordPhase;
	user: DiscordPerson | null;
	error: string | null;
	sharing: boolean;
	hosting: boolean;
	shared: number;
	total: number;
	requests: PartyRequest[];
	allowed: AllowedPerson[];
	blocked: DiscordPerson[];
	guests: JoinedBoard[];
	friends: DiscordFriend[];
	voice: VoiceState;
	callMembers: DiscordPerson[];
	joinWaiting: boolean;
}

/** One-off messages from Rust, shown as a toast (`discord-notice`). */
export type DiscordNotice =
	| 'sent'
	| 'rate_limited'
	| 'send_failed'
	| 'join_failed'
	| 'host_left'
	| 'login_failed'
	| 'host_failed'
	| 'request_sent'
	| 'request_failed';

export type DiscordPermission = 'always' | 'each_call' | 'block' | 'forget';

export type RequestAnswer = 'call' | 'always' | 'deny' | 'block';
