import { useLingui } from "@lingui/solid/macro"
import { useQuery } from "@tanstack/solid-query"
import type { Label } from "@thc/api"
import { LabelQueryOption } from "@thc/query"
import { id } from "@thc/toolkit"
import type { JSX } from "solid-js"

import { useReferenceFilter } from "~/component/form/reference"

import { EntitySearchDialog } from "./EntitySearchDialog"
import { useSearchTerm } from "./useSearchTerm"

type LabelSearchDialogProps = {
	onSelect: (label: Label) => void
	disabled?: boolean
	icon: JSX.Element
}

export function LabelSearchDialog(props: LabelSearchDialogProps): JSX.Element {
	const { t } = useLingui()
	const filter = useReferenceFilter("labels")
	const { searchKeyword, onInput, searchTerm } = useSearchTerm()

	const labelsQuery = useQuery(() => ({
		...LabelQueryOption.findByKeyword(searchTerm()),
		placeholderData: id,
		enabled: Boolean(searchTerm()),
	}))

	return (
		<EntitySearchDialog
			{...props}
			filter={filter}
			title={t`Search Label`}
			value={searchKeyword()}
			onInput={onInput}
			items={labelsQuery.data}
			label={(label) => label.name}
		/>
	)
}
