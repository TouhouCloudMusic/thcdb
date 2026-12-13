import { useQuery } from "@tanstack/solid-query"
import { createFileRoute, notFound } from "@tanstack/solid-router"
import { TagQueryOption } from "@thc/query"
import { Option as O } from "effect"
import { Show } from "solid-js"

import { entityCorrectionsOptions } from "~/hey-api/@tanstack/solid-query.gen"
import { loadEntityId } from "~/route/-entityId"
import { QUERY_CLIENT } from "~/state/tanstack"
import { EntityCorrectionListPage } from "~/view/correction/EntityCorrectionListPage"
import { entityPath } from "~/view/correction/entityMap"

export const Route = createFileRoute("/tag/$id_/corrections")({
	component: RouteComponent,
	beforeLoad: loadEntityId,
	loader: async ({ context: { entityId: parsedId } }) => {
		const data = await QUERY_CLIENT.ensureQueryData(
			TagQueryOption.findById(parsedId),
		)
		if (O.isNone(data)) {
			throw notFound()
		}

		await QUERY_CLIENT.ensureQueryData(
			entityCorrectionsOptions({
				path: entityPath("Tag", parsedId),
			}),
		)

		return data
	},
})

function RouteComponent() {
	const { entityId: tagId } = Route.useRouteContext()()
	const query = useQuery(() => TagQueryOption.findById(tagId))

	return (
		<Show when={query.data && O.getOrUndefined(query.data)}>
			{(tag) => (
				<EntityCorrectionListPage
					entityType="Tag"
					entityId={tag().id}
					entityName={tag().name}
				/>
			)}
		</Show>
	)
}
