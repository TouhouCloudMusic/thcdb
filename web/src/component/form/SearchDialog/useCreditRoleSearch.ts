import { useQuery } from "@tanstack/solid-query"
import type { CreditRoleRef } from "@thc/api"
import { CreditRoleQueryOption } from "@thc/query"
import { id } from "@thc/toolkit"
import { createMemo } from "solid-js"
import type { Accessor } from "solid-js"

import { useReferenceFilter } from "~/component/form/reference"

import { useSearchTerm } from "./useSearchTerm"

type RoleFilter = ((role: CreditRoleRef) => boolean) | undefined

export function useCreditRoleSearch(filter: Accessor<RoleFilter>) {
	const { searchKeyword, onInput, searchTerm } = useSearchTerm()
	const rolesQuery = useQuery(() => ({
		...CreditRoleQueryOption.findByKeyword(searchTerm()),
		placeholderData: id,
		enabled: Boolean(searchTerm()),
	}))

	const isAvailable = useReferenceFilter("roles", filter)
	const items = createMemo(() =>
		rolesQuery.isPending ? [] : (rolesQuery.data?.filter(isAvailable) ?? []),
	)
	return { searchKeyword, onInput, items }
}
