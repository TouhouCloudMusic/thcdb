import { createFileRoute } from "@tanstack/solid-router"

import { correctionEditRouteOptions } from "~/route/-correctionEdit"
import { EditArtistPage } from "~/view/artist/edit"
import { createArtistEditor } from "~/view/artist/edit/load"
import { CorrectionEditBoundary } from "~/view/correction/CorrectionEditBoundary"

export const Route = createFileRoute("/artist/$id_/edit")({
	...correctionEditRouteOptions,
	component: RouteComponent,
})

function RouteComponent() {
	const context = Route.useRouteContext()
	const search = Route.useSearch()

	return (
		<CorrectionEditBoundary
			editor={createArtistEditor(context().entityId, search().correctionId)}
		>
			{(form) => (
				<EditArtistPage
					type="edit"
					{...form}
				/>
			)}
		</CorrectionEditBoundary>
	)
}
