import { QueryClient, QueryObserver } from "@tanstack/solid-query"
import type { QueryKey } from "@tanstack/solid-query"
import { SongQueryOption, TagQueryOption } from "@thc/query"
import { describe, expect, it, vi } from "vitest"

import type { EntityCorrectionsData } from "~/hey-api"
import {
	compareCorrectionsQueryKey,
	entityCorrectionsQueryKey,
	exploreTagQueryKey,
	findSongByIdQueryKey,
	getCorrectionQueryKey,
	getCorrectionSubmissionsQueryKey,
	getTagsQueryKey,
	searchTagInfiniteQueryKey,
} from "~/hey-api/@tanstack/solid-query.gen"

import {
	refreshCorrectionQueries,
	refreshPublishedEntityQueries,
} from "./correction"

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
			getCorrectionSubmissionsQueryKey({ path: { id: 7 } }),
			compareCorrectionsQueryKey({ path: { id1: 7, id2: 8 } }),
			compareCorrectionsQueryKey({ path: { id1: 8, id2: 7 } }),
		]
		for (const key of queries) client.setQueryData(key, "old")
		const otherComparison = compareCorrectionsQueryKey({
			path: { id1: 8, id2: 12 },
		})
		const published: QueryKey = SongQueryOption.findById(12).queryKey
		client.setQueryData(otherComparison, "unchanged")
		client.setQueryData(published, "published")

		await refreshCorrectionQueries(client, 7)

		const refreshed = await Promise.all(
			queries.map((queryKey) =>
				client.ensureQueryData({ queryKey, queryFn: () => "new" }),
			),
		)
		expect(refreshed).toStrictEqual(queries.map(() => "new"))
		expect(client.getQueryData(otherComparison)).toBe("unchanged")
		expect(client.getQueryData(published)).toBe("published")
	})

	it("reloads cached tag names after approval", async () => {
		expect.hasAssertions()
		const client = new QueryClient()
		const queries: QueryKey[] = [
			TagQueryOption.findByKeyword("rock").queryKey,
			searchTagInfiniteQueryKey({ query: { search_term: "rock" } }),
			exploreTagQueryKey({ query: { page: 2 } }),
			getTagsQueryKey({ path: { entity_type: "song", id: 23 } }),
			["home::tags", 6],
		]
		for (const key of queries) client.setQueryData(key, "Rock")

		await refreshPublishedEntityQueries(client, {
			entityType: "Tag",
			entityId: 12,
			correctionId: 7,
		})

		const names = await Promise.all(
			queries.map((queryKey) =>
				client.ensureQueryData({ queryKey, queryFn: () => "Classic Rock" }),
			),
		)
		expect(names).toStrictEqual(queries.map(() => "Classic Rock"))
	})

	it("refreshes both sides of a song relation but only the approved song's history", async () => {
		expect.hasAssertions()
		const client = new QueryClient()
		const queries: QueryKey[] = [12, 23].flatMap((id) => [
			SongQueryOption.findById(id).queryKey,
			findSongByIdQueryKey({ path: { id } }),
		])
		queries.push(historyKey("song", 12))
		const relatedHistory = historyKey("song", 23)
		client.setQueryData(relatedHistory, "unchanged")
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

		await refreshPublishedEntityQueries(client, {
			entityType: "Song",
			entityId: 12,
			correctionId: 7,
		})

		for (const key of queries) expect(client.getQueryData(key)).toBeUndefined()
		expect(client.getQueryData(related)).toBeUndefined()
		expect(client.getQueryData(relatedHistory)).toBe("unchanged")
		expect(client.getQueryData(unrelated)).toBeDefined()
	})

	it("refetches the open correction once and clears other pending details for the same entity", async () => {
		expect.hasAssertions()
		const client = new QueryClient()
		const pending = {
			status: "Ok",
			data: { status: "Pending", entity_type: "CreditRole", entity_id: 12 },
		}
		const other = getCorrectionQueryKey({ path: { id: 8 } })
		client.setQueryData(other, pending)
		const unrelated = getCorrectionQueryKey({ path: { id: 9 } })
		client.setQueryData(unrelated, {
			...pending,
			data: { ...pending.data, entity_id: 23 },
		})
		const queryFn = vi.fn<() => typeof pending>(() => ({
			status: "Ok",
			data: { ...pending.data, status: "Approved" },
		}))
		const observer = new QueryObserver(client, {
			queryKey: getCorrectionQueryKey({ path: { id: 7 } }),
			initialData: pending,
			staleTime: Infinity,
			queryFn,
		})
		const unsubscribe = observer.subscribe(vi.fn())

		try {
			await refreshPublishedEntityQueries(client, {
				entityType: "CreditRole",
				entityId: 12,
				correctionId: 7,
			})

			expect(queryFn).toHaveBeenCalledTimes(1)
			expect(observer.getCurrentResult().data?.data.status).toBe("Approved")
			expect(client.getQueryData(other)).toBeUndefined()
			expect(client.getQueryData(unrelated)).toBeDefined()
		} finally {
			unsubscribe()
			client.clear()
		}
	})

	it("refreshes only the edited credit role's history", async () => {
		expect.hasAssertions()
		const client = new QueryClient()
		const history = historyKey("credit-role", 12)
		const otherRole = historyKey("credit-role", 23)
		const lyrics = historyKey("song-lyrics", 12)
		for (const key of [history, otherRole, lyrics])
			client.setQueryData(key, "old")

		await refreshPublishedEntityQueries(client, {
			entityType: "CreditRole",
			entityId: 12,
			correctionId: 7,
		})

		expect(client.getQueryData(history)).toBeUndefined()
		expect(client.getQueryData(otherRole)).toBe("old")
		expect(client.getQueryData(lyrics)).toBe("old")
	})
})
