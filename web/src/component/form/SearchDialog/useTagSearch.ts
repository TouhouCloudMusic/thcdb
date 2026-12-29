import { useQuery } from "@tanstack/solid-query"
import type { Tag } from "@thc/api"
import { TagQueryOption } from "@thc/query"
import type { Accessor } from "solid-js"
import { createMemo } from "solid-js"

import { filterSearchItems, useSearchTerm } from "./useSearchTerm"

type TagFilter = ((tag: Tag) => boolean) | undefined

export function useTagSearch(filter: Accessor<TagFilter>) {
	const { searchKeyword, onInput, searchTerm, reset } = useSearchTerm()
	const tagsQuery = useQuery(() => ({
		...TagQueryOption.findByKeyword(searchTerm()),
		placeholderData: (previous) => filterSearchItems(previous, filter()),
		enabled: Boolean(searchTerm()),
	}))

	const items = createMemo(
		() => filterSearchItems(tagsQuery.data, filter()) ?? [],
	)
	return { searchKeyword, onInput, items, reset }
}
