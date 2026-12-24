import { createFileRoute } from "@tanstack/solid-router"

import { correctionEditRouteOptions } from "~/route/-correctionEdit"
import { CorrectionEditBoundary } from "~/view/correction/CorrectionEditBoundary"
import { EditLabelPage } from "~/view/label/edit"
import { createLabelEditor } from "~/view/label/edit/load"

export const Route = createFileRoute("/label/$id_/edit")({
	...correctionEditRouteOptions,
	component: RouteComponent,
})

function RouteComponent() {
	const context = Route.useRouteContext()
	const search = Route.useSearch()

	return (
		<CorrectionEditBoundary
			editor={createLabelEditor(context().entityId, search().correctionId)}
		>
			{(form) => (
				<EditLabelPage
					type="edit"
					{...form}
				/>
			)}
		</CorrectionEditBoundary>
	)
}
