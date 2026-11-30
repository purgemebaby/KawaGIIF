import { useEffect, useState } from 'react';
import { detectGreenScreen } from '../lib/chromaKey';
import { effectsClass, ensureMediaEffects } from '../lib/mediaEffects';
import type { MediaType } from '../lib/media';

export interface MediaEffects {
	/** Whether the picture looks like a green screen; null until it's known (or for no picture). */
	detected: boolean | null;
	keyed: boolean;
	/** The class for the media element: its filters, or nothing. */
	className: string | undefined;
}

/**
 * The effects one picture wears: green-screen keying (the user's `chromaSetting` when there is one, otherwise what
 * detection finds) and the sticker outline.
 */
export function useMediaEffects(
	url: string | null,
	mediaType: MediaType | null,
	chromaSetting: boolean | null | undefined,
	sticker = false,
): MediaEffects {
	const [detected, setDetected] = useState<boolean | null>(null);

	useEffect(() => {
		setDetected(null);
		if (!url || !mediaType) return;
		let current = true;
		detectGreenScreen(url, mediaType).then((green) => {
			if (current) setDetected(green);
		});
		return () => {
			current = false;
		};
	}, [url, mediaType]);

	const keyed = chromaSetting ?? detected === true;
	useEffect(() => {
		if (keyed || sticker) ensureMediaEffects();
	}, [keyed, sticker]);
	return { detected, keyed, className: effectsClass(keyed, sticker) };
}
