import { useLayoutEffect, useState, type RefObject } from 'react';

/** The content box of the element behind `ref`, [width, height] in px, kept current as it resizes. */
export function useBoxSize(
	ref: RefObject<HTMLElement | null>,
): [number, number] {
	const [box, setBox] = useState<[number, number]>([0, 0]);

	useLayoutEffect(() => {
		const el = ref.current;
		if (!el) return;
		const observer = new ResizeObserver(([entry]) =>
			setBox([entry.contentRect.width, entry.contentRect.height]),
		);
		observer.observe(el);
		return () => observer.disconnect();
	}, [ref]);

	return box;
}
