import { t } from '../i18n';
import type { MediaEffects } from '../hooks/useMediaEffects';
import SettingsToggle from './settings/SettingsToggle';

/**
 * "Remove green screen", ticked by what detection found until the user decides (choosing what was detected goes back
 * to following detection, `null`, so only a real override is stored), and "Sticker outline".
 */
function MediaEffectsToggles({
	effects,
	sticker,
	onChromaChange,
	onStickerChange,
}: {
	effects: MediaEffects;
	sticker: boolean;
	onChromaChange: (setting: boolean | null) => void;
	onStickerChange: (on: boolean) => void;
}) {
	const strings = t.mediaEffects;
	const hint =
		effects.detected === null
			? undefined
			: effects.detected
				? strings.detected
				: strings.notDetected;
	return (
		<>
			<SettingsToggle
				checked={effects.keyed}
				text={{ label: strings.chroma, hint }}
				onChange={(on) => onChromaChange(on === effects.detected ? null : on)}
			/>
			<SettingsToggle
				checked={sticker}
				text={{ label: strings.sticker, hint: strings.stickerHint }}
				onChange={onStickerChange}
			/>
		</>
	);
}

export default MediaEffectsToggles;
