import { useLingui } from "@lingui/solid/macro"
import { useQuery } from "@tanstack/solid-query"
import type { Artist, ArtistCommonFilter } from "@thc/api"
import { ArtistQueryOption } from "@thc/query"
import type { JSX } from "solid-js"

import { EntitySearchDialog } from "./EntitySearchDialog"
import { filterSearchItems, useSearchTerm } from "./useSearchTerm"

type ArtistSearchDialogProps = {
	onSelect: (artist: Artist) => void
	disabled?: boolean
	queryFilter?: ArtistCommonFilter
	filter?: (artist: Artist) => boolean
	icon: JSX.Element
}

export function ArtistSearchDialog(
	props: ArtistSearchDialogProps,
): JSX.Element {
	const { t } = useLingui()
	const { searchKeyword, onInput, searchTerm } = useSearchTerm()

	const artistsQuery = useQuery(() => ({
		...ArtistQueryOption.findByKeyword(searchTerm(), props.queryFilter),
		placeholderData: (previous) => filterSearchItems(previous, props.filter),
		enabled: !props.disabled && Boolean(searchTerm()),
	}))

	return (
		<EntitySearchDialog
			{...props}
			title={t`Search Artist`}
			value={searchKeyword()}
			onInput={onInput}
			items={artistsQuery.isSuccess ? artistsQuery.data : []}
			label={(artist) => artist.name}
		/>
	)
}
