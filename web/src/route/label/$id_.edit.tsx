import { createFileRoute } from "@tanstack/solid-router"

import { SessionGuard } from "~/component/route"
import { loadEntityId } from "~/route/-entityId"
import { QUERY_CLIENT } from "~/state/tanstack"
import {
	getEditSearchDeps,
	pendingCorrectionEditSearchSchema,
	CorrectionEditBoundary,
} from "~/view/correction/pendingCorrection"
import { EditLabelPage } from "~/view/label/edit"
import { loadLabelEdit } from "~/view/label/edit/load"

export const Route = createFileRoute("/label/$id_/edit")({
	component: RouteComponent,
	beforeLoad: loadEntityId,
	validateSearch: pendingCorrectionEditSearchSchema,
	loaderDeps: getEditSearchDeps,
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
