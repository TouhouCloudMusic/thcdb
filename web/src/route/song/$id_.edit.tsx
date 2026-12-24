import { createFileRoute } from "@tanstack/solid-router"

import { correctionEditRouteOptions } from "~/route/-correctionEdit"
import { CorrectionEditBoundary } from "~/view/correction/CorrectionEditBoundary"
import { EditSongPage } from "~/view/song/edit"
import { createSongEditor } from "~/view/song/edit/load"

export const Route = createFileRoute("/song/$id_/edit")({
	...correctionEditRouteOptions,
	component: RouteComponent,
})

function RouteComponent() {
	const context = Route.useRouteContext()
	const search = Route.useSearch()

	return (
		<CorrectionEditBoundary
			editor={createSongEditor(context().entityId, search().correctionId)}
		>
			{(form) => (
				<EditSongPage
					type="edit"
					{...form}
				/>
			)}
		</CorrectionEditBoundary>
	)
}
