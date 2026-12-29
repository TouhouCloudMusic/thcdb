import { debounce } from "@thc/toolkit"
import { createMemo, createSignal } from "solid-js"

export function useSearchTerm(options?: { trim: boolean }) {
	const [searchKeyword, setSearchKeyword] = createSignal("")
	const onInput = debounce(300, setSearchKeyword)

	const searchTerm = createMemo(() => {
		const keyword =
			options?.trim === false ? searchKeyword() : searchKeyword().trim()
		return keyword.length > 1 ? keyword : ""
	})

	return {
		searchKeyword,
		onInput,
		searchTerm,
		reset: () => setSearchKeyword(""),
	}
}

export function filterSearchItems<T>(
	items: T[] | undefined,
	filter: ((item: T) => boolean) | undefined,
) {
	return filter ? items?.filter(filter) : items
}
