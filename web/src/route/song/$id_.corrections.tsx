import { useQuery } from "@tanstack/solid-query"
import { createFileRoute } from "@tanstack/solid-router"
import { SongQueryOption } from "@thc/query"

import { entityCorrectionsOptions } from "~/hey-api/@tanstack/solid-query.gen"
import { loadEntityId } from "~/route/-entityId"
import { QUERY_CLIENT } from "~/state/tanstack"
import { EntityCorrectionListPage } from "~/view/correction/EntityCorrectionListPage"
import { entityPath } from "~/view/correction/entityMap"

export const Route = createFileRoute("/song/$id_/corrections")({
	component: RouteComponent,
	beforeLoad: loadEntityId,
	loader: async ({ context: { entityId: parsedId } }) => {
		await QUERY_CLIENT.ensureQueryData(SongQueryOption.findById(parsedId))
		await QUERY_CLIENT.ensureQueryData(
			entityCorrectionsOptions({
				path: entityPath("Song", parsedId),
			}),
		)
	},
})

function RouteComponent() {
	const { entityId: songId } = Route.useRouteContext()()
	const query = useQuery(() => SongQueryOption.findById(songId))

	return (
		<EntityCorrectionListPage
			entityType="Song"
			entityId={songId}
			entityName={query.data?.title ?? `Song #${songId}`}
		/>
	)
}
