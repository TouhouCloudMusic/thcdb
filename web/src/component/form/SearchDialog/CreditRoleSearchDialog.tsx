import { useLingui } from "@lingui/solid/macro"
import type { CreditRoleRef } from "@thc/api"
import type { JSX } from "solid-js"

import { EntitySearchDialog } from "./EntitySearchDialog"
import { useCreditRoleSearch } from "./useCreditRoleSearch"

type Props = {
	onSelect: (role: CreditRoleRef) => void
	filter?: (entry: CreditRoleRef) => boolean
	disabled?: boolean
	icon: JSX.Element
}

export function CreditRoleSearchDialog(props: Props): JSX.Element {
	const { t } = useLingui()
	const { searchKeyword, onInput, items } = useCreditRoleSearch(
		() => props.filter,
	)

	return (
		<EntitySearchDialog
			icon={props.icon}
			disabled={props.disabled}
			onSelect={props.onSelect}
			title={t`Search Role`}
			value={searchKeyword()}
			onInput={onInput}
			items={items()}
			label={(role) => role.name}
		/>
	)
}
