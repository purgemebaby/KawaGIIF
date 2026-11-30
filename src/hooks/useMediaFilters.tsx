import { useMemo, useState } from 'react';
import TagManager from '../components/tags/TagManager';
import {
	DEFAULT_FILTERS,
	filterMedia,
	toggleTagFilter,
	type MediaFilters,
} from '../lib/mediaFilter';
import type { MediaItem } from '../lib/media';

/**
 * Filter state for a list of media: the filters, the filtered items, and the tag manager (`tagManager`, to render
 * where it belongs, like `useImportFlow`'s dialogs), opened with `openTags`.
 */
export function useMediaFilters(items: MediaItem[]) {
	const [filters, setFilters] = useState<MediaFilters>(DEFAULT_FILTERS);
	const [managingTags, setManagingTags] = useState(false);
	const filtered = useMemo(() => filterMedia(items, filters), [items, filters]);
	const tagManager = managingTags && (
		<TagManager
			activeFilters={filters.tags}
			onToggleFilter={(tag) => setFilters((prev) => toggleTagFilter(prev, tag))}
			onClose={() => setManagingTags(false)}
		/>
	);
	return {
		filters,
		setFilters,
		filtered,
		openTags: () => setManagingTags(true),
		tagManager,
	};
}
