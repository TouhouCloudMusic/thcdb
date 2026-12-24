import type { QueryKey } from "@tanstack/solid-query"
import { EventQueryOption, LabelQueryOption, TagQueryOption } from "@thc/query"

import type { EntityType } from "~/hey-api"
import {
	exploreArtistQueryKey,
	exploreEventQueryKey,
	exploreLabelQueryKey,
	exploreReleaseQueryKey,
	exploreSongQueryKey,
	exploreTagQueryKey,
	findCreditRoleByIdQueryKey,
	findEventByIdQueryKey,
	findLabelByIdQueryKey,
	findReleaseByIdQueryKey,
	getHomeQueryKey,
} from "~/hey-api/@tanstack/solid-query.gen"
import type * as sdk from "~/hey-api/sdk.gen"

function operationKey(id: keyof typeof sdk): QueryKey {
	return [{ _id: id }]
}

const artistDetails = [["artist::profile"], operationKey("findArtistById")]
const songDetails = [["song::info"], operationKey("findSongById")]
const releaseDetails = operationKey("findReleaseById")
const artistCredits = [
	["artist::appearances"],
	["artist::discographies"],
	["artist::discographies::init"],
	operationKey("getArtistCredits"),
]

const labelLists = [exploreLabelQueryKey(), operationKey("searchLabel")]
const songLists = [
	exploreSongQueryKey(),
	operationKey("searchSong"),
	[{ _id: "findTagEntities", query: { entity_type: "song" } }],
]
const releaseLists = [
	exploreReleaseQueryKey(),
	operationKey("searchRelease"),
	[{ _id: "findTagEntities", query: { entity_type: "release" } }],
]

type AffectedQueries = {
	queries: QueryKey[]
	pendingCorrections: "entity" | "type"
}

export function affectedQueries(
	entityType: EntityType,
	id: number,
): AffectedQueries {
	const options = { path: { id } }
	switch (entityType) {
		case "Artist": {
			return {
				pendingCorrections: "type",
				queries: [
					...artistDetails,
					...artistCredits,
					["artist::keyword"],
					exploreArtistQueryKey(),
					operationKey("searchArtist"),
					getHomeQueryKey(),
					[{ _id: "findTagEntities", query: { entity_type: "artist" } }],
					...songDetails,
					...songLists,
					releaseDetails,
					...releaseLists,
					[LabelQueryOption.QUERY_KEYS.DETAIL_ID],
					operationKey("findLabelById"),
					...labelLists,
				],
			}
		}
		case "Song": {
			return {
				pendingCorrections: "type",
				queries: [
					...songDetails,
					...songLists,
					releaseDetails,
					...artistCredits,
					getHomeQueryKey(),
				],
			}
		}
		case "Tag": {
			return {
				pendingCorrections: "type",
				queries: [
					[TagQueryOption.QUERY_KEYS.DETAIL_ID],
					[TagQueryOption.QUERY_KEYS.DETAIL_KEYWORD],
					operationKey("findTagById"),
					operationKey("getTags"),
					operationKey("searchTag"),
					exploreTagQueryKey(),
					["home::tags"],
					getHomeQueryKey(),
				],
			}
		}
		case "SongLyrics": {
			return {
				pendingCorrections: "type",
				queries: [operationKey("findSongLyricsById"), ...songDetails],
			}
		}
		case "Release": {
			return {
				pendingCorrections: "entity",
				queries: [
					findReleaseByIdQueryKey(options),
					...releaseLists,
					getHomeQueryKey(),
					...songDetails,
					...songLists,
					...artistCredits,
				],
			}
		}
		case "Label": {
			return {
				pendingCorrections: "entity",
				queries: [
					LabelQueryOption.findById(id).queryKey,
					[LabelQueryOption.QUERY_KEYS.DETAIL_KEYWORD],
					findLabelByIdQueryKey(options),
					...labelLists,
					releaseDetails,
				],
			}
		}
		case "Event": {
			return {
				pendingCorrections: "entity",
				queries: [
					EventQueryOption.findById(id).queryKey,
					[EventQueryOption.QUERY_KEYS.DETAIL_KEYWORD],
					findEventByIdQueryKey(options),
					exploreEventQueryKey(),
					operationKey("searchEvent"),
					["home::events"],
					releaseDetails,
				],
			}
		}
		case "CreditRole": {
			return {
				pendingCorrections: "entity",
				queries: [
					findCreditRoleByIdQueryKey(options),
					["credit-role::summary"],
					operationKey("findManyCreditRolesSummary"),
					...artistDetails,
					...songDetails,
					releaseDetails,
					...artistCredits,
				],
			}
		}
	}
}
