import { createFileRoute } from "@tanstack/solid-router"

import { AuthGuard } from "~/component/route"
import { loadEntityId } from "~/route/-entityId"
import { QUERY_CLIENT } from "~/state/tanstack"
import {
	getEditSearchDeps,
	pendingCorrectionEditSearchSchema,
	CorrectionEditBoundary,
} from "~/view/correction/pendingCorrection"
import { EditTagPage } from "~/view/tag/edit"
import { loadTagEdit } from "~/view/tag/edit/load"

export const Route = createFileRoute("/tag/$id_/edit")({
	component: RouteComponent,
	beforeLoad: loadEntityId,
	validateSearch: pendingCorrectionEditSearchSchema,
	loaderDeps: getEditSearchDeps,
	loader: ({ context, deps }) =>
		loadTagEdit(QUERY_CLIENT, context.entityId, deps.correctionId),
})

function RouteComponent() {
	const state = Route.useLoaderData()

	return (
		<AuthGuard>
			<CorrectionEditBoundary state={state()}>
				{(ready) => (
					<EditTagPage
						type="edit"
						{...ready}
					/>
				)}
			</CorrectionEditBoundary>
		</AuthGuard>
	)
}
