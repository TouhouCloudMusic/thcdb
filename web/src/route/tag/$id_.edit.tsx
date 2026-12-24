import { createFileRoute } from "@tanstack/solid-router"

import { SessionGuard } from "~/component/route"
import { correctionEditRouteOptions } from "~/route/-correctionEdit"
import { QUERY_CLIENT } from "~/state/tanstack"
import { CorrectionEditBoundary } from "~/view/correction/pendingCorrection"
import { EditTagPage } from "~/view/tag/edit"
import { loadTagEdit } from "~/view/tag/edit/load"

export const Route = createFileRoute("/tag/$id_/edit")({
	component: RouteComponent,
	...correctionEditRouteOptions,
	loader: ({ context, deps }) =>
		loadTagEdit(QUERY_CLIENT, context.entityId, deps.correctionId),
})

function RouteComponent() {
	const state = Route.useLoaderData()

	return (
		<SessionGuard>
			<CorrectionEditBoundary state={state()}>
				{(ready) => (
					<EditTagPage
						type="edit"
						{...ready}
					/>
				)}
			</CorrectionEditBoundary>
		</SessionGuard>
	)
}
