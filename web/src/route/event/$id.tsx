import { useQuery } from "@tanstack/solid-query"
import { createFileRoute, notFound } from "@tanstack/solid-router"
import { EventQueryOption } from "@thc/query"
import { Option as O } from "effect"
import { Show } from "solid-js"

import { entityCorrectionsOptions } from "~/hey-api/@tanstack/solid-query.gen"
import { loadEntityId } from "~/route/-entityId"
import { QUERY_CLIENT } from "~/state/tanstack"
import { entityPath } from "~/view/correction/entityMap"
import { EventInfoPage } from "~/view/event/Info"

export const Route = createFileRoute("/event/$id")({
	component: RouteComponent,
	beforeLoad: loadEntityId,
	loader: async ({ context: { entityId: parsedId } }) => {
		const [data] = await Promise.all([
			QUERY_CLIENT.ensureQueryData(EventQueryOption.findById(parsedId)),
			QUERY_CLIENT.ensureQueryData(
				entityCorrectionsOptions({
					path: entityPath("Event", parsedId),
				}),
			),
		])
		if (O.isNone(data)) {
			throw notFound()
		}
	},
})

function RouteComponent() {
	const { entityId: eventId } = Route.useRouteContext()()
	const query = useQuery(() => EventQueryOption.findById(eventId))
	const correctionHistoryQuery = useQuery(() => ({
		...entityCorrectionsOptions({
			path: entityPath("Event", eventId),
		}),
		select: (response) => response.data,
		reconcile: false,
		throwOnError: true,
	}))

	return (
		<Show when={query.isSuccess && O.getOrUndefined(query.data)}>
			{(event) => (
				<EventInfoPage
					event={event()}
					correctionHistory={correctionHistoryQuery.data ?? []}
				/>
			)}
		</Show>
	)
}
