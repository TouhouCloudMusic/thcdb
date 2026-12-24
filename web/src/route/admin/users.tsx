import { createFileRoute } from "@tanstack/solid-router"
import * as v from "valibot"

import { SessionGuard } from "~/component/route"
import { AdminUsersPage } from "~/view/admin/users"

const DEFAULT_LIMIT = 20

const adminUsersSearch = v.object({
	page: v.optional(v.fallback(v.pipe(v.number(), v.minValue(1)), 1), 1),
	limit: v.optional(
		v.fallback(v.pipe(v.number(), v.minValue(1)), DEFAULT_LIMIT),
		DEFAULT_LIMIT,
	),
	keyword: v.optional(v.string()),
})

export const Route = createFileRoute("/admin/users")({
	component: RouteComponent,
	validateSearch: adminUsersSearch,
})

function RouteComponent() {
	return (
		<SessionGuard adminOnly>
			<AdminUsersPage />
		</SessionGuard>
	)
}
