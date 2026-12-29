import { useLingui } from "@lingui/solid/macro"
import { useQuery } from "@tanstack/solid-query"
import type { Song } from "@thc/api"
import { SongQueryOption } from "@thc/query"
import { id } from "@thc/toolkit"
import type { JSX } from "solid-js"

import { useReferenceFilter } from "~/component/form/reference"

import { EntitySearchDialog } from "./EntitySearchDialog"
import { useSearchTerm } from "./useSearchTerm"

type SongSearchDialogProps = {
	onSelect: (song: Song) => void
	disabled?: boolean
	filter?: (song: Song) => boolean
	icon: JSX.Element
}

export function SongSearchDialog(props: SongSearchDialogProps): JSX.Element {
	const { t } = useLingui()
	const filter = useReferenceFilter("songs", () => props.filter)
	const { searchKeyword, onInput, searchTerm } = useSearchTerm({ trim: false })

	const songsQuery = useQuery(() => ({
		...SongQueryOption.findByKeyword(searchTerm()),
		placeholderData: id,
		enabled: Boolean(searchTerm()),
	}))

	return (
		<EntitySearchDialog
			{...props}
			filter={filter}
			title={t`Search Song`}
			value={searchKeyword()}
			onInput={onInput}
			items={songsQuery.isSuccess ? songsQuery.data : []}
			label={(song) => song.title}
		/>
	)
}
