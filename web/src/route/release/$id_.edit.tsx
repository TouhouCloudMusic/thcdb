import { createFileRoute } from "@tanstack/solid-router"

import { correctionEditRouteOptions } from "~/route/-correctionEdit"
import { CorrectionEditBoundary } from "~/view/correction/CorrectionEditBoundary"
import { EditReleasePage } from "~/view/release/edit"
import { createReleaseEditor } from "~/view/release/edit/load"

export const Route = createFileRoute("/release/$id_/edit")({
	...correctionEditRouteOptions,
	component: RouteComponent,
})

function RouteComponent() {
	const context = Route.useRouteContext()
	const search = Route.useSearch()

	return (
		<CorrectionEditBoundary
			editor={createReleaseEditor(context().entityId, search().correctionId)}
		>
			{(form) => (
				<EditReleasePage
					type="edit"
					{...form}
				/>
			)}
		</CorrectionEditBoundary>
	)
}
