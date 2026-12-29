import { useLingui } from "@lingui/solid/macro"
import { useQuery } from "@tanstack/solid-query"
import type { Event } from "@thc/api"
import { EventQueryOption } from "@thc/query"
import { id } from "@thc/toolkit"
import type { JSX } from "solid-js"

import { useReferenceFilter } from "~/component/form/reference"

import { EntitySearchDialog } from "./EntitySearchDialog"
import { useSearchTerm } from "./useSearchTerm"

type Props = {
	onSelect: (event: Event) => void
	filter?: (entry: Event) => boolean
	disabled?: boolean
	icon: JSX.Element
}

export function EventSearchDialog(props: Props): JSX.Element {
	const { t } = useLingui()
	const filter = useReferenceFilter("events", () => props.filter)
	const { searchKeyword, onInput, searchTerm } = useSearchTerm()

	const eventsQuery = useQuery(() => ({
		...EventQueryOption.findByKeyword(searchTerm()),
		placeholderData: id,
		enabled: Boolean(searchTerm()),
	}))

	return (
		<EntitySearchDialog
			{...props}
			filter={filter}
			title={t`Search Event`}
			value={searchKeyword()}
			onInput={onInput}
			items={eventsQuery.data}
			label={(event) => event.name}
		/>
	)
}
