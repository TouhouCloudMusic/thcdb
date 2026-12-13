import { createFileRoute } from "@tanstack/solid-router"
import * as v from "valibot"

import {
	compareCorrectionsOptions,
	getCorrectionOptions,
} from "~/hey-api/@tanstack/solid-query.gen"
import { loadEntityId } from "~/route/-entityId"
import { QUERY_CLIENT } from "~/state/tanstack"
import { CorrectionDetailPage } from "~/view/correction/Detail"

const searchSchema = v.object({
	compare: v.fallback(v.optional(v.number()), undefined),
})

export const Route = createFileRoute("/correction/$id")({
	component: RouteComponent,
	beforeLoad: loadEntityId,
	validateSearch: searchSchema,
	loaderDeps: ({ search }) => ({
		compareId: search.compare,
	}),
	loader: async ({ context: { entityId: parsedId }, deps }) => {
		await QUERY_CLIENT.ensureQueryData(
			getCorrectionOptions({ path: { id: parsedId } }),
		)

		const compareId = deps.compareId
		if (compareId && compareId !== parsedId) {
			await QUERY_CLIENT.ensureQueryData(
				compareCorrectionsOptions({
					path: { id1: compareId, id2: parsedId },
				}),
			)
		}
	},
})

function RouteComponent() {
	const search = Route.useSearch()
	const navigate = Route.useNavigate()
	const correctionId = Route.useRouteContext({
		select: (context) => context.entityId,
	})

	return (
		<CorrectionDetailPage
			correctionId={correctionId()}
			compareId={search().compare}
			onCompareIdChange={(value) =>
				void navigate({
					search: (prev) => ({
						...prev,
						compare: value,
					}),
				})
			}
		/>
	)
}
