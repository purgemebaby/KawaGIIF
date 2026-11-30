import { useCallback, useEffect, useMemo, useState } from 'react';
import { invoke } from '../lib/ipc';
import { notifyError } from '../lib/notify';
import { loadConfig } from '../lib/config';
import { announceShowMascot } from '../lib/mascot';
import { announceNavAnimations } from '../lib/navAnimations';
import { onLanguageChanged } from '../lib/language';
import { useTauriEvent } from '../hooks/useTauriEvent';
import { useScreenTransitions } from '../hooks/useScreenTransitions';
import { useZoomShortcuts } from '../hooks/useZoomShortcuts';
import { useErrorToast } from '../hooks/useErrorToast';
import { LibraryProvider } from '../context/LibraryProvider';
import { t } from '../i18n';
import BrandBar from '../components/BrandBar';
import { SCREENS, type Screen } from '../components/navItems';
import HomeScreen from '../components/HomeScreen';
import StorageScreen from '../components/StorageScreen';
import EditorScreen from '../components/EditorScreen';
import SettingsScreen from '../components/SettingsScreen';
import MemeboardScreen from '../components/memeboard/MemeboardScreen';
import PartyScreen from '../components/party/PartyScreen';
import LoadingScreen from '../components/LoadingScreen';
import Toast from '../components/ui/Toast';
import Modal, { MODAL_ROOT_ID } from '../components/ui/Modal';
import './ControlApp.css';

type PendingExit = { kind: 'navigate'; screen: Screen } | { kind: 'hide' };

// Dev only: `?boot=0` skips the loading screen and `?screen=storage` opens a section, for headless screenshots.
const devParams = import.meta.env.DEV
	? new URLSearchParams(location.search)
	: null;
const DEV_SCREEN = SCREENS.find((id) => id === devParams?.get('screen'));

let hasBooted = devParams?.get('boot') === '0';

interface ScreenViewProps {
	id: Screen;
	quiet: boolean;
	booting: boolean;
	onNavigate: (screen: Screen) => void;
}

function ScreenView({ id, quiet, booting, onNavigate }: ScreenViewProps) {
	return (
		<>
			{id !== 'home' && <BrandBar onNavigate={onNavigate} />}
			<div className="screen-slot">
				{id === 'home' && (
					<HomeScreen quiet={quiet} booting={booting} onNavigate={onNavigate} />
				)}
				{id === 'storage' && <StorageScreen />}
				{id === 'editor' && <EditorScreen />}
				{id === 'memeboard' && <MemeboardScreen />}
				{id === 'party' && <PartyScreen />}
				{id === 'settings' && <SettingsScreen />}
			</div>
		</>
	);
}

function ControlApp() {
	const [pendingExit, setPendingExit] = useState<PendingExit | null>(null);
	const [booting, setBooting] = useState(!hasBooted);
	// a language switch remounts the screens (keyed below), so every string is read again
	const [language, setLanguage] = useState(() => document.documentElement.lang);

	useEffect(() => onLanguageChanged(setLanguage), []);

	// one request for the whole window
	const configPromise = useMemo(loadConfig, []);

	useEffect(() => {
		configPromise.then((c) => {
			announceShowMascot(c.show_mascot ?? true);
			announceNavAnimations(c.nav_animations ?? true);
		});
	}, [configPromise]);

	// what the UI needs before it's usable. The loading bar advances as each one finishes
	const bootSteps = useMemo(
		() => [
			configPromise,
			invoke('list_media'),
			invoke('list_placed_items'),
			document.fonts.ready,
		],
		[configPromise],
	);

	const { layers, stageClass, stageRef, contentRef, navigate, destination } =
		useScreenTransitions(DEV_SCREEN ?? 'home');
	const zoomToast = useZoomShortcuts(configPromise);
	const error = useErrorToast();

	const runExit = useCallback(
		(exit: PendingExit) => {
			if (exit.kind === 'hide') {
				invoke('hide_control_window');
				return;
			}
			navigate(exit.screen);
		},
		[navigate],
	);

	const requestExit = useCallback(
		async (exit: PendingExit) => {
			if (destination() !== 'editor') {
				runExit(exit);
				return;
			}
			const dirty = await invoke<boolean>('has_unsaved_changes');
			if (dirty) {
				setPendingExit(exit);
			} else {
				runExit(exit);
			}
		},
		[runExit, destination],
	);

	useTauriEvent('close-requested', () => requestExit({ kind: 'hide' }));
	// a friend's Discord Join: their memes show in the Memeboard
	useTauriEvent('discord-open', () =>
		requestExit({ kind: 'navigate', screen: 'party' }),
	);

	const resolveExit = async (action: 'save' | 'discard') => {
		if (!pendingExit) return;
		try {
			if (action === 'save') {
				await invoke('save_template');
			} else {
				await invoke('discard_template_changes');
			}
		} catch (e) {
			// Keep the guard open: leaving would drop unsaved work.
			notifyError(e);
			return;
		}
		const exit = pendingExit;
		setPendingExit(null);
		runExit(exit);
	};

	return (
		<LibraryProvider>
			<div className="control-shell">
				{booting && (
					<LoadingScreen
						steps={bootSteps}
						onDone={() => {
							hasBooted = true;
							setBooting(false);
							invoke('show_boot_overlays');
						}}
					/>
				)}

				<main className="control-content" ref={contentRef}>
					<div ref={stageRef} className={stageClass}>
						{layers.map(({ id, quiet, inert, style }) => (
							<div
								key={id}
								className="screen-layer"
								data-screen={id}
								style={style}
								inert={inert}
							>
								<ScreenView
									key={`${id}:${language}`}
									id={id}
									quiet={quiet}
									booting={booting}
									onNavigate={(next) =>
										requestExit({ kind: 'navigate', screen: next })
									}
								/>
							</div>
						))}
					</div>
				</main>

				{pendingExit && (
					<Modal
						title={t.editor.exitGuard.title}
						confirmLabel={t.common.save}
						onCancel={() => setPendingExit(null)}
						onConfirm={() => resolveExit('save')}
						extraActions={
							<button
								type="button"
								className="kg-btn kg-btn--danger"
								onClick={() => resolveExit('discard')}
							>
								{t.common.discard}
							</button>
						}
					>
						<p className="modal-body">{t.editor.exitGuard.body}</p>
					</Modal>
				)}

				<div id={MODAL_ROOT_ID} />

				{zoomToast !== null && <Toast>{Math.round(zoomToast * 100)} %</Toast>}

				{error.message !== null && (
					<Toast tone="error" onDismiss={error.dismiss}>
						{error.message}
					</Toast>
				)}
			</div>
		</LibraryProvider>
	);
}

export default ControlApp;
