import { partialMatchKey } from "@tanstack/solid-query"
import type { Query, QueryClient, QueryKey } from "@tanstack/solid-query"
import { EventQueryOption, LabelQueryOption } from "@thc/query"

import { correctionEditPath, entityPath } from "~/domain/entity/path"
import type { EntityType, GetCorrectionResponse } from "~/hey-api"
import {
	entityCorrectionsQueryKey,
	findCreditRoleByIdQueryKey,
	findEventByIdQueryKey,
	findLabelByIdQueryKey,
	findReleaseByIdQueryKey,
	getCorrectionDiffQueryKey,
	getCorrectionEditDataQueryKey,
	getCorrectionQueryKey,
	getCorrectionSubmissionsQueryKey,
	pendingCorrectionQueryKey,
} from "~/hey-api/@tanstack/solid-query.gen"

const artistDetails = [["artist::profile"], [{ _id: "findArtistById" }]]
const songDetails = [["song::info"], [{ _id: "findSongById" }]]
const releaseDetails = [{ _id: "findReleaseById" }]
const artistCredits = [
	["artist::appearances"],
	["artist::discographies"],
	["artist::discographies::init"],
	[{ _id: "getArtistCredits" }],
]

function publishedEntityQueryKeys(
	entityType: EntityType,
	id: number,
): QueryKey[] {
	const options = { path: { id } }
	switch (entityType) {
		case "Artist": {
			return [
				...artistDetails,
				...artistCredits,
				...songDetails,
				releaseDetails,
				["label::profile"],
				[{ _id: "findLabelById" }],
			]
		}
		case "Song": {
			return [...songDetails, releaseDetails, ...artistCredits]
		}
		case "Tag": {
			return [["tag::detail"], [{ _id: "findTagById" }]]
		}
		case "SongLyrics": {
			return [[{ _id: "findSongLyricsById" }], ...songDetails]
		}
		case "Release": {
			return [
				findReleaseByIdQueryKey(options),
				...songDetails,
				...artistCredits,
			]
		}
		case "Label": {
			return [
				LabelQueryOption.findById(id).queryKey,
				findLabelByIdQueryKey(options),
				releaseDetails,
			]
		}
		case "Event": {
			return [
				EventQueryOption.findById(id).queryKey,
				findEventByIdQueryKey(options),
				releaseDetails,
			]
		}
		case "CreditRole": {
			return [
				findCreditRoleByIdQueryKey(options),
				[{ _id: "findManyCreditRolesSummary" }],
				...artistDetails,
				...songDetails,
				releaseDetails,
				...artistCredits,
			]
		}
	}
}

export async function refreshCorrectionQueries(
	queryClient: QueryClient,
	{
		correctionId,
		entityType,
		entityId,
		includePublishedData,
	}: {
		correctionId?: number
		entityType: EntityType
		entityId: number
		includePublishedData: boolean
	},
) {
	const path = entityPath(entityType, entityId)
	const keys: QueryKey[] = [
		pendingCorrectionQueryKey({ path }),
		getCorrectionEditDataQueryKey({
			path: correctionEditPath(entityType, entityId),
		}),
	]
	if (correctionId !== undefined) {
		const options = { path: { id: correctionId } }
		keys.push(
			getCorrectionQueryKey(options),
			getCorrectionDiffQueryKey(options),
			getCorrectionSubmissionsQueryKey(options),
			[{ _id: "compareCorrections", path: { id1: correctionId } }],
			[{ _id: "compareCorrections", path: { id2: correctionId } }],
		)
	}

	const affectsRelatedEntities =
		includePublishedData
		&& (entityType === "Artist"
			|| entityType === "Song"
			|| entityType === "Tag"
			|| entityType === "SongLyrics")
	if (includePublishedData) {
		keys.push(...publishedEntityQueryKeys(entityType, entityId))
		if (affectsRelatedEntities) {
			const allOfType = { entity_type: path.entity_type }
			keys.push(
				[{ _id: "entityCorrections", path: allOfType }],
				[{ _id: "getCorrectionEditData", path: allOfType }],
			)
		} else {
			keys.push(entityCorrectionsQueryKey({ path }))
		}
	}

	const predicate = ({ queryKey }: Query) => {
		if (
			includePublishedData
			&& partialMatchKey(queryKey, [{ _id: "getCorrection" }])
		) {
			const detail =
				queryClient.getQueryData<GetCorrectionResponse>(queryKey)?.data
			if (
				detail?.status === "Pending"
				&& detail.entity_type === entityType
				&& (affectsRelatedEntities || detail.entity_id === entityId)
			)
				return true
		}
		return keys.some((key) => partialMatchKey(queryKey, key))
	}

	queryClient.removeQueries({ type: "inactive", predicate })
	await queryClient.invalidateQueries({ predicate })
}
