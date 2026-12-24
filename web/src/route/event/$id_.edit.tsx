import { createFileRoute } from "@tanstack/solid-router"

import { SessionGuard } from "~/component/route"
import { correctionEditRouteOptions } from "~/route/-correctionEdit"
import { QUERY_CLIENT } from "~/state/tanstack"
import { CorrectionEditBoundary } from "~/view/correction/pendingCorrection"
import { EditEventPage } from "~/view/event/edit"
import { loadEventEdit } from "~/view/event/edit/load"

export const Route = createFileRoute("/event/$id_/edit")({
	component: RouteComponent,
	...correctionEditRouteOptions,
	loader: ({ context, deps }) =>
		loadEventEdit(QUERY_CLIENT, context.entityId, deps.correctionId),
})

function RouteComponent() {
	const state = Route.useLoaderData()

	return (
		<SessionGuard>
			<CorrectionEditBoundary state={state()}>
				{(ready) => (
					<EditEventPage
						type="edit"
						{...ready}
					/>
				)}
			</CorrectionEditBoundary>
		</SessionGuard>
	)
}
