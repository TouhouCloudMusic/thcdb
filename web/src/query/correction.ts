import { partialMatchKey } from "@tanstack/solid-query"
import type { Query, QueryClient, QueryKey } from "@tanstack/solid-query"

import { entityPath } from "~/domain/entity/path"
import type { EntityType, GetCorrectionResponse } from "~/hey-api"
import {
	entityCorrectionsQueryKey,
	getCorrectionQueryKey,
	getCorrectionSubmissionsQueryKey,
} from "~/hey-api/@tanstack/solid-query.gen"

import { affectedQueries } from "./catalog"

function correctionQueryKeys(correctionId: number): QueryKey[] {
	const options = { path: { id: correctionId } }
	return [
		getCorrectionQueryKey(options),
		getCorrectionSubmissionsQueryKey(options),
		[{ _id: "compareCorrections", path: { id1: correctionId } }],
		[{ _id: "compareCorrections", path: { id2: correctionId } }],
	]
}

async function refreshQueries(
	client: QueryClient,
	predicate: (query: Query) => boolean,
) {
	client.removeQueries({ type: "inactive", predicate })
	await client.invalidateQueries({ predicate })
}

export async function refreshCorrectionQueries(
	client: QueryClient,
	correctionId: number,
) {
	const keys = correctionQueryKeys(correctionId)
	await refreshQueries(client, ({ queryKey }) =>
		keys.some((key) => partialMatchKey(queryKey, key)),
	)
}

type PublishedEntity = {
	entityType: EntityType
	entityId: number
	correctionId: number
}

export async function refreshPublishedEntityQueries(
	client: QueryClient,
	target: PublishedEntity,
) {
	const { entityType, entityId, correctionId } = target
	const { queries, pendingCorrections } = affectedQueries(entityType, entityId)
	const keys = [
		...correctionQueryKeys(correctionId),
		entityCorrectionsQueryKey({ path: entityPath(entityType, entityId) }),
		...queries,
	]

	await refreshQueries(client, ({ queryKey }) => {
		if (keys.some((key) => partialMatchKey(queryKey, key))) return true
		if (!partialMatchKey(queryKey, [{ _id: "getCorrection" }])) return false

		const detail = client.getQueryData<GetCorrectionResponse>(queryKey)?.data
		return (
			detail?.status === "Pending"
			&& detail.entity_type === entityType
			&& (pendingCorrections === "type" || detail.entity_id === entityId)
		)
	})
}
