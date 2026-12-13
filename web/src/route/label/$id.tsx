import { useQuery } from "@tanstack/solid-query"
import { createFileRoute, notFound } from "@tanstack/solid-router"
import { LabelQueryOption } from "@thc/query"
import { Option as O } from "effect"
import { Show } from "solid-js"

import { entityCorrectionsOptions } from "~/hey-api/@tanstack/solid-query.gen"
import { loadEntityId } from "~/route/-entityId"
import { QUERY_CLIENT } from "~/state/tanstack"
import { entityPath } from "~/view/correction/entityMap"
import { LabelInfoPage } from "~/view/label/Info"

export const Route = createFileRoute("/label/$id")({
	component: RouteComponent,
	beforeLoad: loadEntityId,
	loader: async ({ context: { entityId: parsedId } }) => {
		const [data] = await Promise.all([
			QUERY_CLIENT.ensureQueryData(LabelQueryOption.findById(parsedId)),
			QUERY_CLIENT.ensureQueryData(
				entityCorrectionsOptions({
					path: entityPath("Label", parsedId),
				}),
			),
		])
		if (O.isNone(data)) {
			throw notFound()
		}
		return data
	},
})

function RouteComponent() {
	const { entityId: labelId } = Route.useRouteContext()()
	const query = useQuery(() => LabelQueryOption.findById(labelId))
	const correctionHistoryQuery = useQuery(() => ({
		...entityCorrectionsOptions({
			path: entityPath("Label", labelId),
		}),
		select: (response) => response.data,
		reconcile: false,
		throwOnError: true,
	}))

	return (
		<Show when={query.data && O.getOrThrowWith(query.data, () => notFound())}>
			{(label) => (
				<LabelInfoPage
					label={label()}
					correctionHistory={correctionHistoryQuery.data ?? []}
				/>
			)}
		</Show>
	)
}
