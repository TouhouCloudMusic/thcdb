import { createContext, useContext } from "solid-js"

import type { Reference } from "~/domain/shared/reference"
import type { CorrectionEditReferences, ReferenceType } from "~/hey-api"

type Group = keyof CorrectionEditReferences

export const REFERENCE_TYPES = {
	artists: "Artist",
	roles: "CreditRole",
	labels: "Label",
	events: "Event",
	songs: "Song",
	tags: "Tag",
	languages: "Language",
} satisfies Record<Group, ReferenceType>

export const ReferenceContext = createContext<{
	isInvalid: (group: Group, id: number) => boolean
	count: () => number
}>()

export function useInvalidReferenceCount() {
	const context = useContext(ReferenceContext)
	return () => context?.count() ?? 0
}

export function useReferenceInvalidity() {
	const context = useContext(ReferenceContext)
	return (group: Group, id: number) => context?.isInvalid(group, id) ?? false
}

export function useReferenceFilter<T extends { id: number }>(
	group: Group,
	filter?: () => ((item: T) => boolean) | undefined,
) {
	const isInvalid = useReferenceInvalidity()
	return (item: T) => !isInvalid(group, item.id) && (filter?.()?.(item) ?? true)
}

export function useValidReference<T extends { id: number }>(
	group: Group,
	read: () => Reference<T> | undefined,
) {
	const isInvalid = useReferenceInvalidity()
	return () => {
		const value = read()
		if (value && value.kind !== "Unresolved" && !isInvalid(group, value.id))
			return value
	}
}
