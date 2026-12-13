import { QueryClient } from "@tanstack/solid-query"
import type { QueryKey } from "@tanstack/solid-query"
import { SongQueryOption } from "@thc/query"
import { describe, expect, it } from "vitest"

import type { EntityCorrectionsData } from "~/hey-api"
import {
	compareCorrectionsQueryKey,
	entityCorrectionsQueryKey,
	findSongByIdQueryKey,
	getCorrectionDiffQueryKey,
	getCorrectionEditDataQueryKey,
	getCorrectionQueryKey,
	getCorrectionSubmissionsQueryKey,
	pendingCorrectionQueryKey,
} from "~/hey-api/@tanstack/solid-query.gen"

import { refreshCorrectionQueries } from "./cache"

const correction = {
	correctionId: 7,
	entityType: "Song",
	entityId: 12,
} as const

function historyKey(
	entity_type: EntityCorrectionsData["path"]["entity_type"],
	id: number,
) {
	return entityCorrectionsQueryKey({ path: { entity_type, id } })
}

describe("correction query refresh", () => {
	it("loads the new submission on the first visit after resubmission, including either side of a comparison", async () => {
		expect.hasAssertions()
		const client = new QueryClient()
		const queries: QueryKey[] = [
			getCorrectionQueryKey({ path: { id: 7 } }),
			getCorrectionDiffQueryKey({ path: { id: 7 } }),
			getCorrectionSubmissionsQueryKey({ path: { id: 7 } }),
			compareCorrectionsQueryKey({ path: { id1: 7, id2: 8 } }),
			compareCorrectionsQueryKey({ path: { id1: 8, id2: 7 } }),
			pendingCorrectionQueryKey({ path: { entity_type: "song", id: 12 } }),
			getCorrectionEditDataQueryKey({
				path: { entity_type: "song", entity_id: 12 },
				query: { correction_id: 7 },
			}),
		]
		for (const key of queries) client.setQueryData(key, "old")
		const otherComparison = compareCorrectionsQueryKey({
			path: { id1: 8, id2: 12 },
		})
		const published: QueryKey = SongQueryOption.findById(12).queryKey
		client.setQueryData(otherComparison, "unchanged")
		client.setQueryData(published, "published")

		await refreshCorrectionQueries(client, {
			...correction,
			includePublishedData: false,
		})

		const refreshed = await Promise.all(
			queries.map((queryKey) =>
				client.ensureQueryData({ queryKey, queryFn: () => "new" }),
			),
		)
		expect(refreshed).toStrictEqual(queries.map(() => "new"))
		expect(client.getQueryData(otherComparison)).toBe("unchanged")
		expect(client.getQueryData(published)).toBe("published")
	})

	it("refreshes both songs and their histories when approval changes a relation", async () => {
		expect.hasAssertions()
		const client = new QueryClient()
		const queries: QueryKey[] = [12, 23].flatMap((id) => [
			SongQueryOption.findById(id).queryKey,
			findSongByIdQueryKey({ path: { id } }),
			historyKey("song", id),
			getCorrectionEditDataQueryKey({
				path: { entity_type: "song", entity_id: id },
			}),
		])
		for (const key of queries) client.setQueryData(key, "old")
		const related = getCorrectionQueryKey({ path: { id: 8 } })
		const unrelated = getCorrectionQueryKey({ path: { id: 9 } })
		client.setQueryData(related, {
			status: "Ok",
			data: { status: "Pending", entity_type: "Song", entity_id: 23 },
		})
		client.setQueryData(unrelated, {
			status: "Ok",
			data: { status: "Pending", entity_type: "Artist", entity_id: 23 },
		})

		await refreshCorrectionQueries(client, {
			...correction,
			includePublishedData: true,
		})

		for (const key of queries) expect(client.getQueryData(key)).toBeUndefined()
		expect(client.getQueryData(related)).toBeUndefined()
		expect(client.getQueryData(unrelated)).toBeDefined()
	})

	it("refreshes only the edited credit role's history", async () => {
		expect.hasAssertions()
		const client = new QueryClient()
		const history = historyKey("credit-role", 12)
		const otherRole = historyKey("credit-role", 23)
		const lyrics = historyKey("song-lyrics", 12)
		for (const key of [history, otherRole, lyrics])
			client.setQueryData(key, "old")

		await refreshCorrectionQueries(client, {
			entityType: "CreditRole",
			entityId: 12,
			includePublishedData: true,
		})

		expect(client.getQueryData(history)).toBeUndefined()
		expect(client.getQueryData(otherRole)).toBe("old")
		expect(client.getQueryData(lyrics)).toBe("old")
	})
})
