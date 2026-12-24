import { createFileRoute } from "@tanstack/solid-router"

import { SessionGuard } from "~/component/route"
import { correctionEditRouteOptions } from "~/route/-correctionEdit"
import { QUERY_CLIENT } from "~/state/tanstack"
import { CorrectionEditBoundary } from "~/view/correction/pendingCorrection"
import { EditReleasePage } from "~/view/release/edit"
import { loadReleaseEdit } from "~/view/release/edit/load"

export const Route = createFileRoute("/release/$id_/edit")({
	component: RouteComponent,
	...correctionEditRouteOptions,
	loader: ({ context, deps }) =>
		loadReleaseEdit(QUERY_CLIENT, context.entityId, deps.correctionId),
})

function RouteComponent() {
	const state = Route.useLoaderData()

	return (
		<SessionGuard>
			<CorrectionEditBoundary state={state()}>
				{(ready) => (
					<EditReleasePage
						type="edit"
						{...ready}
					/>
				)}
			</CorrectionEditBoundary>
		</SessionGuard>
	)
}
