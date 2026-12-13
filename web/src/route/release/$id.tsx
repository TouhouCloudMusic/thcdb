import { useLingui } from "@lingui/solid/macro"
import { useMutation, useQuery } from "@tanstack/solid-query"
import { createFileRoute, notFound } from "@tanstack/solid-router"
import { produce } from "immer"

import { showToast } from "~/component/toast"
import {
	entityCorrectionsOptions,
	findReleaseByIdOptions,
	setRatingMutation,
} from "~/hey-api/@tanstack/solid-query.gen"
import { loadEntityId } from "~/route/-entityId"
import { QUERY_CLIENT } from "~/state/tanstack"
import { useCurrentUser } from "~/state/user"
import { createEntityVisit } from "~/state/visit"
import { entityPath } from "~/view/correction/entityMap"
import type { EntityRatingModel } from "~/view/rating/EntityRating"
import { ReleaseInfoPage } from "~/view/release/Info"

export const Route = createFileRoute("/release/$id")({
	component: RouteComponent,
	beforeLoad: loadEntityId,
	loader: async ({ context: { entityId: parsedId } }) => {
		const [data] = await Promise.all([
			QUERY_CLIENT.ensureQueryData(
				findReleaseByIdOptions({ path: { id: parsedId } }),
			),
			QUERY_CLIENT.ensureQueryData(
				entityCorrectionsOptions({
					path: entityPath("Release", parsedId),
				}),
			),
		])

		if (data.data === null) {
			throw notFound()
		}

		return data.data
	},
})

function RouteComponent() {
	const { t } = useLingui()
	const user = useCurrentUser()
	const loaderData = Route.useLoaderData()

	const releaseId = Route.useRouteContext({
		select: (context) => context.entityId,
	})

	const query = useQuery(() =>
		findReleaseByIdOptions({ path: { id: releaseId() } }),
	)

	const saveRating = useMutation(setRatingMutation)

	const rating: EntityRatingModel = {
		state() {
			const summary = query.data?.data?.rating
			if (!summary) return { status: "loading" }

			const status =
				user.session.status === "authenticated"
					? saveRating.isPending
						? "saving"
						: "ready"
					: "readonly"

			return { status, summary }
		},
		setRating(value) {
			const id = releaseId()

			saveRating.mutate(
				{ path: { target_type: "release", id }, body: { rating: value } },
				{
					onSuccess: (response) =>
						QUERY_CLIENT.setQueryData(
							findReleaseByIdOptions({ path: { id } }).queryKey,
							(data) =>
								produce(data, (draft) => {
									if (draft?.data) draft.data.rating = response.data
								}),
						),
					onError: () => {
						saveRating.reset()
						showToast({ tone: "error", title: t`Could not update rating` })
					},
				},
			)
		},
	}

	const correctionHistoryQuery = useQuery(() =>
		entityCorrectionsOptions({
			path: entityPath("Release", releaseId()),
		}),
	)

	createEntityVisit("release", () => query.data?.data?.id)

	return (
		<ReleaseInfoPage
			release={query.data?.data ?? loaderData()}
			correctionHistory={correctionHistoryQuery.data?.data ?? []}
			rating={rating}
		/>
	)
}
