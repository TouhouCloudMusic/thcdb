import { useLingui } from "@lingui/solid/macro"
import { useQuery } from "@tanstack/solid-query"
import type { Artist, ArtistCommonFilter } from "@thc/api"
import { ArtistQueryOption } from "@thc/query"
import { id } from "@thc/toolkit"
import type { JSX } from "solid-js"

import { useReferenceFilter } from "~/component/form/reference"

import { EntitySearchDialog } from "./EntitySearchDialog"
import { useSearchTerm } from "./useSearchTerm"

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
	const filter = useReferenceFilter("artists", () => props.filter)
	const { searchKeyword, onInput, searchTerm } = useSearchTerm()

	const artistsQuery = useQuery(() => ({
		...ArtistQueryOption.findByKeyword(searchTerm(), props.queryFilter),
		placeholderData: id,
		enabled: !props.disabled && Boolean(searchTerm()),
	}))

	return (
		<EntitySearchDialog
			{...props}
			filter={filter}
			title={t`Search Artist`}
			value={searchKeyword()}
			onInput={onInput}
			items={artistsQuery.isSuccess ? artistsQuery.data : []}
			label={(artist) => artist.name}
		/>
	)
}
