import { useQuery } from "@tanstack/solid-query"
import { createFileRoute, notFound } from "@tanstack/solid-router"
import { Show } from "solid-js"

import {
	entityCorrectionsOptions,
	findReleaseByIdOptions,
} from "~/hey-api/@tanstack/solid-query.gen"
import { loadEntityId } from "~/route/-entityId"
import { QUERY_CLIENT } from "~/state/tanstack"
import { ReleaseCorrectionHistoryPage } from "~/view/correction/ReleaseCorrectionHistoryPage"
import { entityPath } from "~/view/correction/entityMap"

export const Route = createFileRoute("/release/$id_/corrections")({
	component: RouteComponent,
	beforeLoad: loadEntityId,
	loader: async ({ context: { entityId: parsedId } }) => {
		const { data } = await QUERY_CLIENT.ensureQueryData(
			findReleaseByIdOptions({ path: { id: parsedId } }),
		)
		if (data === null) {
			throw notFound()
		}

		await QUERY_CLIENT.ensureQueryData(
			entityCorrectionsOptions({
				path: entityPath("Release", parsedId),
			}),
		)

		return data
	},
})

function RouteComponent() {
	const releaseId = Route.useRouteContext({
		select: (context) => context.entityId,
	})
	const query = useQuery(() => ({
		...findReleaseByIdOptions({ path: { id: releaseId() } }),
		throwOnError: true,
	}))
	const historyQuery = useQuery(() => ({
		...entityCorrectionsOptions({
			path: entityPath("Release", releaseId()),
		}),
		select: (response) => response.data,
		reconcile: false,
		throwOnError: true,
	}))

	return (
		<Show when={query.data?.data}>
			{(release) => (
				<Show when={historyQuery.data}>
					{(items) => (
						<ReleaseCorrectionHistoryPage
							release={release()}
							items={items()}
						/>
					)}
				</Show>
			)}
		</Show>
	)
}
