// A guess at whether a picture has a green-screen background (the filter that keys it out is in mediaEffects.ts).
import { isVideoType, type MediaType } from './media';

/** Side of the tiny canvas the first frame is read from. */
const PROBE_SIDE = 48;
/** Share of the border that must be green for the picture to count as a green screen. */
const GREEN_SHARE = 0.55;

function isGreen(r: number, g: number, b: number): boolean {
	return g > 80 && g > r * 1.3 + 12 && g > b * 1.3 + 12;
}

/** Whether most of the picture's outer ring of pixels is green. */
function borderIsGreen(source: CanvasImageSource): boolean {
	const canvas = document.createElement('canvas');
	canvas.width = PROBE_SIDE;
	canvas.height = PROBE_SIDE;
	const context = canvas.getContext('2d', { willReadFrequently: true });
	if (!context) return false;
	context.drawImage(source, 0, 0, PROBE_SIDE, PROBE_SIDE);
	const { data } = context.getImageData(0, 0, PROBE_SIDE, PROBE_SIDE);
	let green = 0;
	let total = 0;
	for (let y = 0; y < PROBE_SIDE; y++) {
		// every pixel of the top and bottom rows, only the two ends of the others
		const step = y === 0 || y === PROBE_SIDE - 1 ? 1 : PROBE_SIDE - 1;
		for (let x = 0; x < PROBE_SIDE; x += step) {
			const i = (y * PROBE_SIDE + x) * 4;
			total++;
			if (isGreen(data[i], data[i + 1], data[i + 2])) green++;
		}
	}
	return green / total >= GREEN_SHARE;
}

function firstFrame(
	url: string,
	mediaType: MediaType,
): Promise<CanvasImageSource> {
	return new Promise((resolve, reject) => {
		if (isVideoType(mediaType)) {
			const video = document.createElement('video');
			video.crossOrigin = 'anonymous';
			video.muted = true;
			video.preload = 'auto';
			video.onloadeddata = () => resolve(video);
			video.onerror = reject;
			video.src = url;
			return;
		}
		const image = new Image();
		image.crossOrigin = 'anonymous';
		image.onload = () => resolve(image);
		image.onerror = reject;
		image.src = url;
	});
}

const detected = new Map<string, Promise<boolean>>();

/** Whether the media at `url` looks like a green screen, worked out once per url and window. */
export function detectGreenScreen(
	url: string,
	mediaType: MediaType,
): Promise<boolean> {
	let result = detected.get(url);
	if (!result) {
		result = firstFrame(url, mediaType)
			.then(borderIsGreen)
			.catch(() => false);
		detected.set(url, result);
	}
	return result;
}
