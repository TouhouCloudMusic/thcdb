import { createFileRoute } from "@tanstack/solid-router"

import { SessionGuard } from "~/component/route"
import { correctionEditRouteOptions } from "~/route/-correctionEdit"
import { QUERY_CLIENT } from "~/state/tanstack"
import { CorrectionEditBoundary } from "~/view/correction/pendingCorrection"
import { EditLabelPage } from "~/view/label/edit"
import { loadLabelEdit } from "~/view/label/edit/load"

export const Route = createFileRoute("/label/$id_/edit")({
	component: RouteComponent,
	...correctionEditRouteOptions,
	loader: ({ context, deps }) =>
		loadLabelEdit(QUERY_CLIENT, context.entityId, deps.correctionId),
})

function RouteComponent() {
	const state = Route.useLoaderData()

	return (
		<SessionGuard>
			<CorrectionEditBoundary state={state()}>
				{(ready) => (
					<EditLabelPage
						type="edit"
						{...ready}
					/>
				)}
			</CorrectionEditBoundary>
		</SessionGuard>
	)
}
