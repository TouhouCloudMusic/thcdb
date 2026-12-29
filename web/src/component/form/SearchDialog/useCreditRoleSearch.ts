import { useQuery } from "@tanstack/solid-query"
import type { CreditRoleRef } from "@thc/api"
import { CreditRoleQueryOption } from "@thc/query"
import { id } from "@thc/toolkit"
import { createMemo } from "solid-js"
import type { Accessor } from "solid-js"

import { filterSearchItems, useSearchTerm } from "./useSearchTerm"

type RoleFilter = ((role: CreditRoleRef) => boolean) | undefined

export function useCreditRoleSearch(filter: Accessor<RoleFilter>) {
	const { searchKeyword, onInput, searchTerm } = useSearchTerm()
	const rolesQuery = useQuery(() => ({
		...CreditRoleQueryOption.findByKeyword(searchTerm()),
		placeholderData: id,
		enabled: Boolean(searchTerm()),
	}))

	const items = createMemo(() =>
		rolesQuery.isPending
			? []
			: (filterSearchItems(rolesQuery.data, filter()) ?? []),
	)
	return { searchKeyword, onInput, items }
}
