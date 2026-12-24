import { createFileRoute } from "@tanstack/solid-router"

import { SessionGuard } from "~/component/route"
import { EditEventPage } from "~/view/event/edit"

export const Route = createFileRoute("/event/new")({
	component: RouteComponent,
})

function RouteComponent() {
	return (
		<SessionGuard>
			<EditEventPage type="new" />
		</SessionGuard>
	)
}
