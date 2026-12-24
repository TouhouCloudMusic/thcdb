import { createFileRoute } from "@tanstack/solid-router"

import { SessionGuard } from "~/component/route"
import { loadEntityId } from "~/route/-entityId"
import { QUERY_CLIENT } from "~/state/tanstack"
import { EditArtistPage } from "~/view/artist/edit"
import { loadArtistEdit } from "~/view/artist/edit/load"
import {
	getEditSearchDeps,
	pendingCorrectionEditSearchSchema,
	CorrectionEditBoundary,
} from "~/view/correction/pendingCorrection"

export const Route = createFileRoute("/artist/$id_/edit")({
	component: RouteComponent,
	beforeLoad: loadEntityId,
	validateSearch: pendingCorrectionEditSearchSchema,
	loaderDeps: getEditSearchDeps,
	loader: ({ context, deps }) =>
		loadArtistEdit(QUERY_CLIENT, context.entityId, deps.correctionId),
})

function RouteComponent() {
	const state = Route.useLoaderData()

	return (
		<SessionGuard>
			<CorrectionEditBoundary state={state()}>
				{(ready) => (
					<EditArtistPage
						type="edit"
						{...ready}
					/>
				)}
			</CorrectionEditBoundary>
		</SessionGuard>
	)
}
