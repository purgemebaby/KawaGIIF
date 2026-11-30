// What a picture can wear on screen: green-screen keying and a sticker outline. Both are SVG filters, run by the GPU on
// img, video and canvas alike, added once to each window's document.

const CHROMA_CLASS = 'kg-chroma';
const STICKER_CLASS = 'kg-sticker';
const KEY_FILTER = 'kg-chroma-filter';
const STICKER_FILTER = 'kg-sticker-filter';
/** Width of the sticker outline, in CSS px. */
const STICKER_PX = 4;

/*
 Alpha = A + 1.5R - 3G + 1.5B: pure green (0, 1, 0) goes to -2 (clear), white, black, skin and hair stay at 1 or above,
 and a greenish edge pixel lands in between, which softens the cut. Green is also pulled a little towards the average
 of red and blue, so the green light spilled on the subject's edges doesn't glow.
*/
const KEY_MATRIX = '1 0 0 0 0  0.1 0.8 0.1 0 0  0 0 1 0 0  1.5 -3 1.5 1 0';

/* The sticker grows the picture's shape by STICKER_PX, paints it white and lays the picture back on top. */
const FILTERS = `
<filter id="${KEY_FILTER}" color-interpolation-filters="sRGB">
	<feColorMatrix type="matrix" values="${KEY_MATRIX}" />
</filter>
<filter id="${STICKER_FILTER}" x="-20%" y="-20%" width="140%" height="140%" color-interpolation-filters="sRGB">
	<feMorphology in="SourceAlpha" operator="dilate" radius="${STICKER_PX}" result="shape" />
	<feFlood flood-color="#fff" result="white" />
	<feComposite in="white" in2="shape" operator="in" result="outline" />
	<feMerge>
		<feMergeNode in="outline" />
		<feMergeNode in="SourceGraphic" />
	</feMerge>
</filter>`;

/*
 Keying runs first, so the outline follows the subject rather than the green screen's edge. The sticker's padding keeps
 the outline inside the element, which the overlay windows fit exactly.
*/
const STYLES = `
.${CHROMA_CLASS} { filter: url(#${KEY_FILTER}); }
.${STICKER_CLASS} { filter: url(#${STICKER_FILTER}); padding: ${STICKER_PX}px; box-sizing: border-box; }
.${CHROMA_CLASS}.${STICKER_CLASS} { filter: url(#${KEY_FILTER}) url(#${STICKER_FILTER}); }`;

/** Adds the filters to this window's document once. */
export function ensureMediaEffects() {
	if (document.getElementById(KEY_FILTER)) return;
	const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
	svg.setAttribute('aria-hidden', 'true');
	svg.style.cssText = 'position:absolute;width:0;height:0;overflow:hidden';
	svg.innerHTML = FILTERS;
	document.body.append(svg);
	const style = document.createElement('style');
	style.textContent = STYLES;
	document.head.append(style);
}

/** The class for a media element wearing these effects, or nothing. */
export function effectsClass(
	keyed: boolean,
	sticker: boolean,
): string | undefined {
	const names = [keyed && CHROMA_CLASS, sticker && STICKER_CLASS].filter(
		Boolean,
	);
	return names.length > 0 ? names.join(' ') : undefined;
}
