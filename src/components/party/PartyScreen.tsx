import { useState, type ReactNode } from 'react';
import { t } from '../../i18n';
import { invoke } from '../../lib/ipc';
import { notifyError } from '../../lib/notify';
import type {
	AllowedPerson,
	DiscordFriend,
	DiscordNotice,
	DiscordPermission,
	DiscordPerson,
	DiscordView,
	JoinedBoard,
	PartyRequest,
	RequestAnswer,
	SharedMeme,
} from '../../lib/discord';
import { useDiscord } from '../../hooks/useDiscord';
import { useMascotShown } from '../../hooks/useMascotShown';
import { useTauriEvent } from '../../hooks/useTauriEvent';
import SettingsSection from '../settings/SettingsSection';
import SettingsToggle from '../settings/SettingsToggle';
import InfoTip from '../ui/InfoTip';
import SketchIcon from '../ui/SketchIcon';
import Toast from '../ui/Toast';
import WizardMascot, { DiscordLogo } from '../mascot/WizardMascot';
import './PartyScreen.css';

const ERROR_TOAST_MS = 4000;
const INFO_TOAST_MS = 1800;

function personName(person: DiscordPerson): string {
	return person.name || t.party.unknownUser(person.id);
}

function run(command: string, args?: Record<string, unknown>) {
	invoke(command, args).catch(notifyError);
}

function setPermission(person: DiscordPerson, permission: DiscordPermission) {
	run('discord_set_permission', { userId: person.id, permission });
}

/** A round Discord avatar; the initial in a circle when there's none or it fails to load. */
function Avatar({
	person,
	size = 32,
}: {
	person: DiscordPerson;
	size?: number;
}) {
	const [failed, setFailed] = useState(false);
	const style = { width: size, height: size };
	if (!person.avatar || failed) {
		return (
			<span
				className="party-avatar party-avatar-initial"
				style={style}
				aria-hidden="true"
			>
				{personName(person).slice(0, 1).toUpperCase()}
			</span>
		);
	}
	return (
		<img
			className="party-avatar"
			style={style}
			src={person.avatar}
			alt=""
			loading="lazy"
			referrerPolicy="no-referrer"
			onError={() => setFailed(true)}
		/>
	);
}

/** Not connected (or connecting): the wizard with the Discord sign, the pitch and the connect button. */
function PartyHero({ view }: { view: DiscordView | null }) {
	const hero = t.party.hero;
	const showMascot = useMascotShown();
	const unavailable = !view || view.phase === 'unavailable';
	const busy = view?.phase === 'authorizing' || view?.phase === 'connecting';
	return (
		<section className="library-island party-hero">
			{showMascot && <WizardMascot board className="party-hero-wizard" />}
			<div className="party-hero-text">
				<h2 className="party-hero-title">{hero.title}</h2>
				<p className="party-hero-pitch">{hero.pitch}</p>
				<ol className="party-hero-steps">
					{hero.steps.map((step, i) => (
						<li key={i}>
							<span className="party-hero-step-number">{i + 1}</span>
							{step}
						</li>
					))}
				</ol>
				{unavailable ? (
					<p className="party-muted">{t.party.unavailable}</p>
				) : (
					<div className="party-hero-actions">
						<button
							type="button"
							className="kg-btn kg-btn--primary party-connect"
							disabled={busy}
							onClick={() => run('discord_login')}
						>
							<DiscordLogo className="party-connect-logo" />
							{busy
								? hero.connecting
								: view?.phase === 'error'
									? hero.retry
									: hero.connect}
						</button>
						{view?.joinWaiting && (
							<p className="party-muted">{hero.joinWaiting}</p>
						)}
						{view?.phase === 'error' && view.error && (
							<p className="party-error">{view.error}</p>
						)}
					</div>
				)}
			</div>
		</section>
	);
}

function RequestRow({ request }: { request: PartyRequest }) {
	const strings = t.party;
	const answer = (value: RequestAnswer) =>
		run('discord_answer_request', { userId: request.id, answer: value });
	const where =
		request.inCall === null
			? null
			: request.inCall
				? strings.inCall
				: strings.notInCall;
	return (
		<li className="party-request">
			<div className="party-person">
				<Avatar person={request} />
				<div className="party-person-text">
					<span className="party-person-name">{personName(request)}</span>
					<span className="party-person-meta">
						{[request.asksToJoin ? strings.asksToJoin : null, where]
							.filter(Boolean)
							.join(' · ')}
					</span>
				</div>
			</div>
			<div className="party-request-actions">
				{(['call', 'always', 'deny', 'block'] as const).map((value) => (
					<button
						key={value}
						type="button"
						title={strings.answerHints[value]}
						className={`kg-btn kg-btn--sm ${value === 'call' || value === 'always' ? 'kg-btn--primary' : 'kg-btn--secondary'}`}
						onClick={() => answer(value)}
					>
						{strings.answers[value]}
					</button>
				))}
			</div>
		</li>
	);
}

/** Someone you decided about: avatar and name, `children` (the allowed's mode), and × to forget them. */
function PersonChip({
	person,
	className = '',
	children,
}: {
	person: DiscordPerson;
	className?: string;
	children?: ReactNode;
}) {
	const forget = t.party.forget(personName(person));
	return (
		<li className={`party-chip ${className}`}>
			<Avatar person={person} size={24} />
			<span className="party-chip-name">{personName(person)}</span>
			{children}
			<button
				type="button"
				className="party-chip-x"
				aria-label={forget}
				title={forget}
				onClick={() => setPermission(person, 'forget')}
			>
				×
			</button>
		</li>
	);
}

function AllowedChip({ person }: { person: AllowedPerson }) {
	const strings = t.party;
	return (
		<PersonChip
			person={person}
			className={person.eachCall && !person.approved ? 'is-waiting' : ''}
		>
			<button
				type="button"
				className="party-mode"
				title={strings.modeHint}
				onClick={() =>
					setPermission(person, person.eachCall ? 'always' : 'each_call')
				}
			>
				{person.eachCall ? strings.modes.eachCall : strings.modes.always}
				{person.eachCall && person.approved && (
					<span
						className="party-mode-dot"
						title={strings.approvedNow}
						aria-label={strings.approvedNow}
					/>
				)}
			</button>
		</PersonChip>
	);
}

function Subsection({
	title,
	children,
}: {
	title: string;
	children: ReactNode;
}) {
	return (
		<div className="party-subsection">
			<h3>{title}</h3>
			{children}
		</div>
	);
}

/** Your side: sharing, the call, the requests and who may (or may not) fire your memes. */
function YourParty({ view }: { view: DiscordView }) {
	const strings = t.party;
	return (
		<SettingsSection
			title={strings.yours}
			icon={<SketchIcon name="wand" size={32} />}
		>
			<div className="party-sharing">
				<SettingsToggle
					checked={view.sharing}
					text={strings.sharing}
					onChange={(on) => run('discord_set_sharing', { on })}
				/>
				<InfoTip
					className="party-sharing-info"
					text={`${strings.sharingInfo} ${strings.limitNote}`}
					label={t.memeboard.infoLabel}
				/>
			</div>
			{view.sharing && view.shared < view.total && (
				<p className="party-muted">
					{strings.sharedCount(view.shared, view.total)}
				</p>
			)}

			{/* when Discord doesn't say who's in the call, nothing is shown: the allowed list decides quietly */}
			{view.voice !== 'unknown' && (
				<div className={`party-voice is-${view.voice}`}>
					{view.voice === 'call' ? (
						<>
							<span className="party-voice-label">{strings.voice.call}</span>
							<ul className="party-faces">
								{view.callMembers.map((person) => (
									<li key={person.id} title={personName(person)}>
										<Avatar person={person} size={28} />
									</li>
								))}
							</ul>
						</>
					) : (
						<span className="party-voice-label">{strings.voice.none}</span>
					)}
				</div>
			)}

			{view.requests.length > 0 && (
				<Subsection title={strings.requests}>
					<ul className="party-requests">
						{view.requests.map((request) => (
							<RequestRow key={request.id} request={request} />
						))}
					</ul>
				</Subsection>
			)}

			<Subsection title={strings.allowed}>
				{view.allowed.length === 0 ? (
					<p className="party-muted">{strings.nobody}</p>
				) : (
					<ul className="party-chips">
						{view.allowed.map((person) => (
							<AllowedChip key={person.id} person={person} />
						))}
					</ul>
				)}
			</Subsection>

			{view.blocked.length > 0 && (
				<Subsection title={strings.blocked}>
					<ul className="party-chips">
						{view.blocked.map((person) => (
							<PersonChip
								key={person.id}
								person={person}
								className="is-blocked"
							/>
						))}
					</ul>
				</Subsection>
			)}
		</SettingsSection>
	);
}

/** One of a friend's memes: its preview (or a glyph for its kind until the host sends it) and its name. */
function MemeTile({ board, meme }: { board: JoinedBoard; meme: SharedMeme }) {
	const strings = t.party;
	return (
		<button
			type="button"
			className="party-meme"
			title={`${meme.name} · ${strings.kinds[meme.kind]}`}
			onClick={() =>
				run('discord_fire_remote', { lobbyId: board.lobby, memeId: meme.id })
			}
		>
			<span className={`party-meme-thumb is-${meme.kind}`}>
				{meme.thumb ? (
					<img src={meme.thumb} alt="" draggable={false} />
				) : (
					<SketchIcon
						name={
							meme.kind === 'audio'
								? 'cassette'
								: meme.kind === 'video'
									? 'play'
									: 'image'
						}
						size={28}
					/>
				)}
				<span className="party-meme-kind">{strings.kinds[meme.kind]}</span>
			</span>
			<span className="party-meme-name">{meme.name}</span>
		</button>
	);
}

function JoinedBoards({ boards }: { boards: JoinedBoard[] }) {
	const strings = t.party;
	return (
		<SettingsSection
			title={strings.joined}
			icon={<SketchIcon name="laugh" size={32} />}
		>
			{boards.length === 0 ? (
				<p className="party-muted party-empty">{strings.joinedEmpty}</p>
			) : (
				<div className="party-boards">
					{boards.map((board) => (
						<article key={board.lobby} className="party-board">
							<header className="party-board-header">
								<Avatar person={board.host} size={36} />
								<div className="party-person-text">
									<span className="party-person-name">
										{strings.boardOf(personName(board.host))}
									</span>
									<span className="party-person-meta">{strings.fireHint}</span>
								</div>
								<button
									type="button"
									className="kg-btn kg-btn--secondary kg-btn--sm"
									onClick={() => run('discord_leave', { lobbyId: board.lobby })}
								>
									{strings.leave}
								</button>
							</header>
							{board.memes.length === 0 ? (
								<p className="party-muted">{strings.boardEmpty}</p>
							) : (
								<div className="party-memes">
									{board.memes.map((meme) => (
										<MemeTile key={meme.id} board={board} meme={meme} />
									))}
								</div>
							)}
						</article>
					))}
				</div>
			)}
		</SettingsSection>
	);
}

function FriendRow({ friend }: { friend: DiscordFriend }) {
	const strings = t.party;
	const status = friend.sharing
		? strings.sharingNow
		: friend.online
			? strings.online
			: strings.offline;
	return (
		<li className={`party-friend${friend.online ? '' : ' is-offline'}`}>
			<div className="party-person">
				<span className="party-avatar-wrap">
					<Avatar person={friend} />
					<span
						className={`party-status${friend.online ? ' is-online' : ''}`}
					/>
				</span>
				<div className="party-person-text">
					<span className="party-person-name">{personName(friend)}</span>
					<span className="party-person-meta">
						{status}
						{friend.inCall && (
							<span className="party-badge">{strings.inCall}</span>
						)}
					</span>
				</div>
			</div>
			{friend.joined ? (
				<span className="party-badge is-joined">{strings.joinedBadge}</span>
			) : friend.sharing ? (
				<button
					type="button"
					className="kg-btn kg-btn--primary kg-btn--sm"
					disabled={friend.requested}
					onClick={() => run('discord_request_join', { userId: friend.id })}
				>
					{friend.requested ? strings.asked : strings.askToJoin}
				</button>
			) : null}
		</li>
	);
}

function Friends({ friends }: { friends: DiscordFriend[] }) {
	const strings = t.party;
	const [showOffline, setShowOffline] = useState(false);
	const online = friends.filter((f) => f.online || f.sharing);
	const offline = friends.filter((f) => !f.online && !f.sharing);
	return (
		<SettingsSection
			title={strings.friends}
			icon={<SketchIcon name="sparkles" size={32} />}
		>
			{friends.length === 0 ? (
				<p className="party-muted">{strings.friendsEmpty}</p>
			) : (
				<ul className="party-friends">
					{online.map((friend) => (
						<FriendRow key={friend.id} friend={friend} />
					))}
					{offline.length > 0 && (
						<li>
							<button
								type="button"
								className="party-offline-toggle"
								aria-expanded={showOffline}
								onClick={() => setShowOffline((shown) => !shown)}
							>
								{showOffline ? '▾' : '▸'} {strings.offlineCount(offline.length)}
							</button>
						</li>
					)}
					{showOffline &&
						offline.map((friend) => (
							<FriendRow key={friend.id} friend={friend} />
						))}
				</ul>
			)}
		</SettingsSection>
	);
}

/** The Party section: memes fired from a Discord call, both ways. */
function PartyScreen() {
	const view = useDiscord();
	const showMascot = useMascotShown();
	const [error, setError] = useState<string | null>(null);
	const [info, setInfo] = useState<string | null>(null);

	useTauriEvent<DiscordNotice>('discord-notice', (notice) => {
		const text = t.party.notices[notice];
		if (notice === 'sent' || notice === 'request_sent') {
			setInfo(text);
			window.setTimeout(() => setInfo(null), INFO_TOAST_MS);
			return;
		}
		setError(text);
		window.setTimeout(() => setError(null), ERROR_TOAST_MS);
	});

	const strings = t.party;
	const connected = view?.phase === 'ready';
	return (
		<div className="party-screen">
			<div className="storage-header">
				<h1>{strings.title}</h1>
				{connected && view.user && (
					<div className="storage-header-actions party-me">
						<Avatar person={view.user} size={30} />
						<span className="party-muted">
							{strings.connectedAs(personName(view.user))}
						</span>
						<button
							type="button"
							className="kg-btn kg-btn--secondary kg-btn--sm"
							onClick={() => run('discord_logout')}
						>
							{strings.signOut}
						</button>
					</div>
				)}
			</div>

			{connected ? (
				<div className="party-layout">
					<div className="party-column">
						<YourParty view={view} />
					</div>
					<div className="party-column party-column-wide">
						<JoinedBoards boards={view.guests} />
					</div>
					<div className="party-column">
						<Friends friends={view.friends} />
					</div>
				</div>
			) : (
				<PartyHero view={view} />
			)}
			{connected && showMascot && <WizardMascot className="party-wizard" />}

			{error && (
				<Toast tone="error" onDismiss={() => setError(null)}>
					{error}
				</Toast>
			)}
			{info && <Toast>{info}</Toast>}
		</div>
	);
}

export default PartyScreen;
