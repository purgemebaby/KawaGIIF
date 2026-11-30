import { useEffect, useState } from 'react';
import { invoke } from '../lib/ipc';
import { notifyError } from '../lib/notify';
import type { DiscordView } from '../lib/discord';
import { useTauriEvent } from './useTauriEvent';

/** The Discord section as Rust sees it; `discord-changed` carries every update. */
export function useDiscord(): DiscordView | null {
	const [view, setView] = useState<DiscordView | null>(null);

	useEffect(() => {
		invoke<DiscordView>('discord_status').then(setView).catch(notifyError);
	}, []);
	useTauriEvent<DiscordView>('discord-changed', setView);

	return view;
}
