import { createFileRoute } from "@tanstack/solid-router"

import { correctionEditRouteOptions } from "~/route/-correctionEdit"
import { CorrectionEditBoundary } from "~/view/correction/CorrectionEditBoundary"
import { EditEventPage } from "~/view/event/edit"
import { createEventEditor } from "~/view/event/edit/load"

export const Route = createFileRoute("/event/$id_/edit")({
	...correctionEditRouteOptions,
	component: RouteComponent,
})

function RouteComponent() {
	const context = Route.useRouteContext()
	const search = Route.useSearch()

	return (
		<CorrectionEditBoundary
			editor={createEventEditor(context().entityId, search().correctionId)}
		>
			{(form) => (
				<EditEventPage
					type="edit"
					{...form}
				/>
			)}
		</CorrectionEditBoundary>
	)
}
