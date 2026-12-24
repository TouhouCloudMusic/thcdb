import { createFileRoute } from "@tanstack/solid-router"

import { SessionGuard } from "~/component/route"
import { loadEntityId } from "~/route/-entityId"
import { QUERY_CLIENT } from "~/state/tanstack"
import {
	getEditSearchDeps,
	pendingCorrectionEditSearchSchema,
	CorrectionEditBoundary,
} from "~/view/correction/pendingCorrection"
import { EditSongPage } from "~/view/song/edit"
import { loadSongEdit } from "~/view/song/edit/load"

export const Route = createFileRoute("/song/$id_/edit")({
	component: RouteComponent,
	beforeLoad: loadEntityId,
	validateSearch: pendingCorrectionEditSearchSchema,
	loaderDeps: getEditSearchDeps,
	loader: ({ context, deps }) =>
		loadSongEdit(QUERY_CLIENT, context.entityId, deps.correctionId),
})

function RouteComponent() {
	const state = Route.useLoaderData()

	return (
		<SessionGuard>
			<CorrectionEditBoundary state={state()}>
				{(ready) => (
					<EditSongPage
						type="edit"
						{...ready}
					/>
				)}
			</CorrectionEditBoundary>
		</SessionGuard>
	)
}
