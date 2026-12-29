import { useQuery } from "@tanstack/solid-query"
import type { Tag } from "@thc/api"
import { TagQueryOption } from "@thc/query"
import { id } from "@thc/toolkit"
import type { Accessor } from "solid-js"
import { createMemo } from "solid-js"

import { useReferenceFilter } from "~/component/form/reference"

import { useSearchTerm } from "./useSearchTerm"

type TagFilter = ((tag: Tag) => boolean) | undefined

export function useTagSearch(filter: Accessor<TagFilter>) {
	const { searchKeyword, onInput, searchTerm, reset } = useSearchTerm()
	const tagsQuery = useQuery(() => ({
		...TagQueryOption.findByKeyword(searchTerm()),
		placeholderData: id,
		enabled: Boolean(searchTerm()),
	}))

	const isAvailable = useReferenceFilter("tags", filter)
	const items = createMemo(() => tagsQuery.data?.filter(isAvailable) ?? [])
	return { searchKeyword, onInput, items, reset }
}
