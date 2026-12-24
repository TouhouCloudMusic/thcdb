import { createFileRoute } from "@tanstack/solid-router"

import { correctionEditRouteOptions } from "~/route/-correctionEdit"
import { CorrectionEditBoundary } from "~/view/correction/CorrectionEditBoundary"
import { EditTagPage } from "~/view/tag/edit"
import { createTagEditor } from "~/view/tag/edit/load"

export const Route = createFileRoute("/tag/$id_/edit")({
	...correctionEditRouteOptions,
	component: RouteComponent,
})

function RouteComponent() {
	const context = Route.useRouteContext()
	const search = Route.useSearch()

	return (
		<CorrectionEditBoundary
			editor={createTagEditor(context().entityId, search().correctionId)}
		>
			{(form) => (
				<EditTagPage
					type="edit"
					{...form}
				/>
			)}
		</CorrectionEditBoundary>
	)
}
