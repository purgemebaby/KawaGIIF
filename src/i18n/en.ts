export const en = {
	app: {
		name: 'KawaGIIF',
	},

	nav: {
		home: 'Home',
		storage: 'Library',
		editor: 'Editor',
		memeboard: 'Memeboard',
		party: 'Party',
		settings: 'Settings',
		backHome: 'Back to Home',
		title: 'Main navigation',
	},

	common: {
		loading: 'Loading…',
		cancel: 'Cancel',
		save: 'Save',
		discard: 'Discard',
		apply: 'Apply',
		delete: 'Delete',
		dismiss: 'Dismiss',
	},

	errors: {
		generic: (detail: string) => `Something went wrong: ${detail}`,
		// Boot report; only the parts above zero are joined.
		overlaysSkipped: (missing: number, notPlaced: number, poolSize: number) => {
			const parts: string[] = [];
			if (missing > 0)
				parts.push(
					`${missing} saved animation${missing === 1 ? '' : 's'} skipped: file${missing === 1 ? '' : 's'} not found.`,
				);
			if (notPlaced > 0)
				parts.push(
					`${notPlaced} animation${notPlaced === 1 ? '' : 's'} didn't fit. Raise “Simultaneous animations” in Settings (now ${poolSize}).`,
				);
			return parts.join(' ');
		},
	},

	home: {
		minimizeToTray: 'Minimize to tray',
		panic: {
			button: 'Remove windows',
		},
	},

	update: {
		title: (version: string) => `New update (●´ω｀●) v${version}`,
		install: 'Update',
		installing: 'Updating…',
		dismiss: 'Dismiss',
	},

	storage: {
		play: 'Play',
		pause: 'Pause',
		title: 'Library',
		import: 'Import files',
		empty: "No files match the filters ┐('~`;)┌",
		emptyLibrary: 'Nothing here yet o(╥﹏╥)o',
		emptyHint: 'Import media to start filling your desktop.',
		emptyFilteredHint: 'Try another search, or clear the filters.',
		rejected: (names: string[]) =>
			`Not imported (the content does not match the extension): ${names.join(', ')}`,
		tooLarge: (names: string[]) =>
			`Not imported (too big to show safely): ${names.join(', ')}`,
		dropSkipped: (names: string[]) =>
			`Not imported (not a GIF, video or image): ${names.join(', ')}`,
		dropHint: 'Drop to import',
		search: 'Search by name…',
		types: {
			all: 'All',
			gif: 'GIF',
			mp4: 'MP4',
			webm: 'WEBM',
			jpeg: 'JPEG',
			png: 'PNG',
			webp: 'WEBP',
			svg: 'SVG',
			mp3: 'MP3',
			wav: 'WAV',
			ogg: 'OGG',
		},
		tabs: {
			visual: 'Images & videos',
			audio: 'Audio',
		},
		sort: {
			label: 'Sort',
			nameAsc: 'Name A-Z',
			nameDesc: 'Name Z-A',
			dateNew: 'Newest first',
			dateOld: 'Oldest first',
		},
		largeImport: {
			title: 'Large file',
			fileEntry: (name: string, size: string) => `“${name}” (${size})`,
			body: (list: string, total: string) =>
				`You're about to import ${list}. Together they take ${total} on disk, and KawaGIIF keeps its own copy of each file. Continue?`,
			confirm: 'Import anyway',
		},
		replaceImport: {
			title: 'Replace files?',
			body: 'These files are already in your library. Replace them with the new version? Tags and placed animations are kept.',
			confirm: 'Replace',
			skip: 'Skip',
		},
		renameHint: 'Double-click to rename',
		renameLabel: 'File name',
		missingFile: 'File missing',
		missingFileHint:
			'This file was deleted from the media folder. Delete the entry or import the file again.',
		select: {
			start: 'Select',
			all: 'Select all',
			done: 'Done',
			count: (n: number) => `${n} selected`,
			delete: (n: number) => `Delete (${n})`,
			tags: (n: number) => `Tags (${n})`,
			toggle: (name: string) => `Select “${name}”`,
		},
		deleteConfirm: {
			title: (name: string, count: number) =>
				count === 1 ? `Delete “${name}”?` : `Delete ${count} files?`,
			body: (count: number) =>
				count === 1
					? 'KawaGIIF will remove it from your library and delete only its own copy.'
					: 'KawaGIIF will remove them from your library and delete only its own copies.',
			placed: (count: number) =>
				count === 1
					? "It's showing on your desktop right now and will disappear from there too."
					: 'Some of them are showing on your desktop right now and will disappear from there too.',
			keep: 'Keep',
			confirm: (count: number) =>
				count === 1 ? 'Delete' : `Delete ${count} files`,
		},
	},

	tags: {
		label: 'Tags',
		none: 'No tags',
		add: 'Add a tag',
		edit: 'Edit tags',
		remove: (tag: string) => `Remove tag ${tag}`,
		manage: 'Tags',
		manageEmpty: 'There are no tags in the library yet.',
		search: 'Search tags…',
		noMatches: "No tags match your search ┐('~`;)┌",
		useAsFilter: 'Use as filter',
		filtering: 'Filtering',
		removeFilter: (tag: string) => `Stop filtering by “${tag}”`,
		clearFilters: 'Clear filters',
		usedBy: (n: number) => (n === 1 ? '1 file' : `${n} files`),
		rename: 'Rename',
		deleteTitle: (tag: string) => `Delete the tag “${tag}”?`,
		deleteBody: (n: number) =>
			`It will be removed from ${n === 1 ? '1 file' : `${n} files`}. The files themselves are not deleted.`,
		bulk: {
			placeholder: 'Filter or create a tag',
			hint: 'Click a tag to add it to every selected file, or remove it from all.',
		},
	},

	editor: {
		undo: 'Undo',
		save: 'Save',
		panels: {
			storage: 'Storage',
			control: 'Control',
			edit: 'Edit',
			collapse: (title: string) => `Collapse ${title}`,
			expand: (title: string) => `Expand ${title}`,
			resizeStorage: 'Drag to resize Storage',
		},
		sidebarEmpty: 'Import files on the Library first (≧◡≦).',
		sidebarHint: 'Drag it onto the desktop to place it',
		sidebarNoMatches: 'No files match the search.',
		canvasHint: 'Drag an animation from Storage onto the desktop to place it.',
		placedTitle: 'Placed',
		placedEmpty: "You haven't placed any animations yet.",
		removeItem: 'Remove from desktop',
		saveConfirm: {
			title: 'Apply the changes?',
			added: (n: number) => `${n} added`,
			moved: (n: number) => `${n} moved or resized`,
			removed: (n: number) => `${n} removed`,
			noChanges: 'There are no pending changes.',
		},
		undoConfirm: {
			title: 'Discard all changes?',
			body: 'The desktop will go back to how it was the last time you saved. Any changes made since then will be lost.',
			confirm: 'Discard changes',
		},
		exitGuard: {
			title: 'You have unsaved changes',
			body: 'If you leave the editor now, the desktop will go back to how it was the last time you saved.',
		},
	},

	mediaEffects: {
		chroma: 'Remove green screen',
		detected: 'A green background was detected.',
		notDetected: 'No green background was detected.',
		sticker: 'Sticker outline',
		stickerHint: 'A white border around the picture, like a sticker.',
	},

	properties: {
		empty: 'Select an animation on the desktop to edit its properties.',
		opacity: 'Opacity',
		speed: 'Speed',
		rotation: 'Rotation',
		reset: 'Reset',
		resetOne: (label: string) => `Reset ${label}`,
		resetHint:
			'Sets the size, angle, speed and opacity back to how the animation was placed. Its position stays the same.',
	},

	memeboard: {
		title: 'Memeboard',
		newMeme: 'New meme',
		defaultName: (n: number) => `Meme ${n}`,
		stopAll: 'Stop all',
		stopHint: (key: string) => `Stops every meme. Shortcut: ${key}`,
		empty: 'No memes yet (｡•́︿•̀｡)',
		emptyHint:
			'Pair an image, GIF or video with a sound, pick how it moves and give it a shortcut.',
		gameNote:
			'Visuals show over windowed and borderless games. Over exclusive fullscreen only the sound plays.',
		rejected: (reason: string) => `The meme didn't play: ${reason}`,
		tabs: {
			memes: 'Memes',
			podium: 'Podium',
		},
		card: {
			test: 'Play',
			edit: 'Edit',
			delete: 'Delete',
			noHotkey: 'No shortcut',
			conflict: 'Another app already uses this shortcut',
			onlySound: 'Sound only',
			enlarge: 'See it bigger',
			closeHint: 'Click anywhere or press Esc to close',
			deleteConfirm: {
				title: (name: string) => `Delete "${name}"?`,
				body: 'The meme goes, its image and sound stay in the library.',
				confirm: 'Delete meme',
			},
		},
		editor: {
			titleNew: 'New meme',
			titleEdit: 'Edit meme',
			name: 'Name',
			visual: 'Multimedia',
			sound: 'Sound',
			none: 'None',
			animation: 'Animation',
			from: 'Comes in from',
			anchor: 'Appears at',
			options: 'Animation options',
			playback: 'General configuration',
			monitor: 'Monitor',
			monitorName: (name: string, w: number, h: number) =>
				`${name} (${w}×${h})`,
			size: 'Size',
			motionSpeed: 'Animation speed',
			playbackSpeed: 'Playback speed',
			time: 'Time',
			timeInfo: (maxSeconds: number) =>
				`How long the meme lasts, ${maxSeconds} s at most. By default as long as its sound. A longer time repeats it.`,
			volume: 'Volume',
			xAt: 'X',
			yAt: 'Y',
			positionAt: 'Position',
			randomAt: 'Random position',
			pxOf: (px: number, of: number) => `${px} px of ${of}`,
			hotkey: 'Shortcut',
			hotkeyPlaceholder: 'Click and press the keys',
			hotkeyListening: 'Press the keys…',
			hotkeyClear: 'Remove shortcut',
			hotkeyHint:
				'Use Ctrl + AltGr (or Ctrl + Alt) with a key, or Win with a number.',
			hotkeyWinNote:
				'While a meme has it, Win + this number no longer opens that pinned taskbar app.',
			preview: 'Preview',
			save: 'Save meme',
			needsMedia: 'Pick an image or a sound first.',
		},
		behaviour: {
			cooldown: 'Meme cooldown',
			noWait: 'None',
			refire: 'If you press it while it plays',
			refires: {
				restart: 'Start over',
				stack: 'Add another on top',
				ignore: 'Ignore the press',
			},
			stackLimited:
				'The Memeboard settings allow only 1 meme at a time (Memes at once), so each press replaces the last one. Raise it there to stack.',
			pitch: 'Random pitch on each play',
			pitchRange: 'Variation',
		},
		styles: {
			load: 'Load a saved style…',
			none: 'No saved styles yet',
			saveCurrent: 'Save style',
			name: 'Style name',
			save: 'Save',
			delete: 'Delete this style',
		},
		options: {
			popIn: 'Pop in time',
			popOut: 'Pop out time',
			intensity: 'Intensity',
			dvdColors: 'Change colour on each bounce',
			partyCount: 'Pop-ups',
			partyMix: 'Made of',
			partyMixes: { random: 'Random memes', same: 'Copies of this meme' },
			bounceHeight: 'Hop height',
			bounceHop: 'Hop time',
			bounceSquash: 'Squash on landing',
			partyInfo:
				'Tiny pop-ups all over the screen: your saved memes at random, or copies of this one. Its sound plays as usual.',
			corner: 'Corner',
			margin: 'Margin from the edges',
			comboStep: 'Flames grow every',
			comboHits: (n: number) => `${n} presses`,
			comboInfo:
				'How long the combo lasts after the last press. Each press within this time adds one, up to 99; without one, the flames die down and the meme fades out.',
		},
		infoLabel: 'More info',
		animations: {
			pop: 'Pop',
			static: 'Still',
			dvd_bounce: 'DVD bounce',
			bounce: 'Bounce',
			shake: 'Shake',
			cross: 'Cross the screen',
			fall: 'Fall',
			path: 'Recorded path',
			party: 'Party',
			combo: 'Combo',
		},
		corners: {
			top_left: 'Top left',
			top_right: 'Top right',
			bottom_left: 'Bottom left',
			bottom_right: 'Bottom right',
		},
		sides: {
			left: 'Left',
			right: 'Right',
			top: 'Top',
			bottom: 'Bottom',
			random: 'Random',
		},
		anchors: {
			cursor: 'Cursor',
			center: 'Centre',
			random: 'Random',
			fixed: 'Exact spot',
		},
		spot: {
			title: 'Click where you want it to appear',
			coords: (x: number, y: number) => `${x} × ${y} px`,
			done: 'Use this spot',
			choose: 'Choose on the screen',
			at: (x: number, y: number) => `At ${x} × ${y} px`,
		},
		trim: {
			play: 'Play the part',
			pause: 'Pause',
			bigger: 'See it bigger',
			smaller: 'Back to the editor',
			start: 'Start of the part',
			end: 'End of the part',
			range: (from: string, to: string) => `${from} – ${to} · `,
			whole: 'Play the whole video',
		},
		refusals: {
			invalid: "That key can't be a shortcut.",
			needs_modifier:
				'Add more modifiers: letters and numbers need two of Ctrl, Alt and Shift.',
			reserved: 'Windows or other apps rely on that shortcut.',
			duplicate: 'Another meme or the Stop all shortcut already uses it.',
			limit: 'All 10 shortcuts are taken.',
		},
		path: {
			draw: 'Hold the click on the preview and move to draw the path.',
			clear: 'Delete path',
			points: (n: number) => `${n} points`,
			none: 'No path drawn yet.',
		},
		podium: {
			empty: 'Play a few memes and the most used ones climb here.',
			plays: (n: number) => (n === 1 ? '1 play' : `${n} plays`),
		},
		settings: {
			section: 'Memeboard',
			output: {
				label: 'Sound output',
				hint: 'Pick a virtual cable (VB-Cable) to send memes to a voice chat as your microphone. Both keeps them on your speakers too.',
				default: 'Default speakers',
				both: (name: string) => `Speakers + ${name}`,
			},
			volume: { label: 'Meme volume' },
			concurrent: {
				label: 'Memes at once',
				hint: 'Up to 10, if the memory allows it.',
			},
			stopHotkey: {
				label: 'Stop all shortcut',
				hint: 'Stops every sound and clears the screen.',
			},
		},
	},

	party: {
		title: 'Party',
		unavailable: 'Party needs the Discord build of KawaGIIF.',
		hero: {
			title: 'Let your call fire memes on your screen',
			pitch:
				'Connect Discord and friends in your voice call pick memes from your Memeboard. You decide who can.',
			steps: [
				'Turn on sharing and stay in a voice call',
				'Friends join from your Discord profile or their Party',
				'They pick a meme, it pops on your screen and the call hears it',
			],
			connect: 'Connect with Discord',
			connecting: 'Waiting for Discord…',
			retry: 'Try again',
			joinWaiting: 'A friend invited you: connect to join.',
		},
		connectedAs: (name: string) => `Connected as ${name}`,
		signOut: 'Sign out',
		yours: 'Your party',
		sharing: {
			label: 'Let friends fire my memes',
			hint: 'Friends in your voice call join and pick a meme.',
		},
		sharingInfo:
			'The sound reaches the call through the Memeboard sound output (pick VB-Cable). The image is only seen if you share your screen.',
		sharedCount: (shown: number, total: number) =>
			`${shown} of ${total} memes fit in the list friends see.`,
		limitNote: 'For now Discord limits how many memes can be fired.',
		voice: {
			call: 'In your call',
			none: "You're not in a voice call, so nobody can fire right now.",
		},
		requests: 'Asking to fire your memes',
		inCall: 'in your call',
		notInCall: 'not in your call',
		asksToJoin: 'wants to join',
		answers: {
			call: 'This call',
			always: 'Always',
			deny: 'Deny',
			block: 'Block',
		},
		answerHints: {
			call: "Allowed in this call; they'll ask again in the next one.",
			always: 'Allowed in any call with you.',
			deny: 'Not now. They can ask again.',
			block: "They can't ask again.",
		},
		allowed: 'Allowed',
		blocked: 'Blocked',
		modes: { eachCall: 'Ask for permission', always: 'Always' },
		modeHint:
			'Click to switch between asking for permission in every new call and always allowed.',
		approvedNow: 'Approved for this call',
		forget: (name: string) => `Forget ${name}`,
		unknownUser: (id: string) => `User …${id.slice(-4)}`,
		nobody: 'Nobody yet.',
		joined: 'Joined memeboards',
		joinedEmpty:
			"Join a friend's memeboard from their Discord profile, or ask to join from your friends list.",
		boardOf: (name: string) => `${name}'s memes`,
		fireHint: 'Click a meme to fire it on their screen.',
		boardEmpty: 'They have no memes yet.',
		leave: 'Leave',
		friends: 'Friends',
		friendsEmpty: 'Your Discord friends show up here.',
		sharingNow: 'Sharing memes',
		online: 'Online',
		offline: 'Offline',
		askToJoin: 'Ask to join',
		asked: 'Asked',
		joinedBadge: 'Joined',
		offlineCount: (n: number) => `${n} offline`,
		kinds: { gif: 'GIF', image: 'Image', video: 'Video', audio: 'Sound only' },
		notices: {
			sent: 'Sent',
			rate_limited:
				"Discord's limit for KawaGIIF was reached. Try again later.",
			send_failed: "Couldn't send it.",
			join_failed: "Couldn't join that memeboard.",
			host_left: 'Your friend stopped sharing their memes.',
			login_failed: "Couldn't sign in with Discord.",
			host_failed: "Couldn't open your memeboard on Discord.",
			request_sent: 'Asked to join. Waiting for their answer.',
			request_failed: "Couldn't ask to join.",
		},
	},

	settings: {
		title: 'Settings',
		sections: {
			startup: { title: 'Startup' },
			library: { title: 'Library' },
			appearance: { title: 'Appearance' },
			motion: { title: 'Motion' },
			performance: { title: 'Performance' },
		},
		launchOnStartup: {
			label: 'Start with Windows',
			hint: 'Launch KawaGIIF automatically when the computer starts.',
		},
		startMinimized: {
			label: 'Start minimized to tray',
			hint: "Don't show the control panel at startup.",
		},
		poolSize: {
			label: 'Simultaneous animations',
			hint:
				'KawaGIIF reserves 1 window per animation at startup. ' +
				'You can raise it to place more (between 1-20). ' +
				'Takes effect after restarting the app.',
		},
		confirmDelete: {
			label: 'Confirm before deleting files',
			hint: "Ask before removing a file from library. Only KawaGIIF's copy is deleted, never your original.",
		},
		openFolder: {
			label: 'App folder',
			hint: 'Open the folder with your library, media and settings file.',
			button: 'Open folder',
		},
		language: {
			label: 'Language',
			hint: 'The window reloads to switch language.',
		},
		font: {
			label: 'Interface font',
			hint: 'Font and text size of the whole app. The title and the loading screen keep their own font.',
			systemDefault: 'System default',
			search: 'Search fonts',
			noMatches: 'No fonts match',
			sizeLabel: 'Text size',
			sizes: {
				small: 'Small',
				default: 'Default',
				large: 'Large',
				larger: 'Larger',
			},
		},
		zoom: {
			label: 'Interface zoom',
			hint:
				'Make everything bigger or smaller. ' +
				'Shortcuts: Ctrl + plus, Ctrl + minus, Ctrl + 0 to reset, ' +
				'or Ctrl + mouse wheel.',
			zoomIn: 'Zoom in',
			zoomOut: 'Zoom out',
			reset: 'Reset',
		},
		navAnimations: {
			label: 'Navigation animations',
			hint: 'Screens switch instantly and the mascot holds still when this option is turned off.',
		},
		version: (version: string) => `KawaGIIF v${version}`,
		showMascot: {
			label: 'Show mascot',
			hint: 'The chibi in Home, Settings, the Editor and the empty Library.',
		},
		loadingIndicator: {
			label: 'Loading animation',
			hint: 'Replace the default asset that walks along the loading bar with your own GIF, PNG or JPEG. Recommended: square, 68x68 px.',
			choose: 'Choose image…',
			reset: 'Reset to default',
			filter: 'Image',
			warning:
				'This image is large or not square. It will be scaled down to fit, so it may look small or blurry.',
		},
		ram: {
			label: 'Memory',
			system: 'System memory',
			app: (mb: number) => `KawaGIIF uses about ${mb} MB (estimated)`,
		},
	},
} as const;

/** The shape every language fills in: same keys as `en`, plain strings instead of literals. */
type Widen<T> = T extends string
	? string
	: T extends (...args: infer A) => string
		? (...args: A) => string
		: { readonly [K in keyof T]: Widen<T[K]> };
export type Strings = Widen<typeof en>;
