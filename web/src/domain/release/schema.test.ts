import * as v from "valibot"
import { describe, expect, it } from "vitest"

import { createMockReleaseInput } from "~/mock/release"

import { CreditInput, ReleaseInput } from "./schema"

describe("release credit scope", () => {
	it("submits a release-wide credit when no tracks are selected", () => {
		expect.hasAssertions()
		for (const on of [undefined, null, []]) {
			expect(
				v.parse(CreditInput, { artist_id: 1, role_id: 2, on }),
			).toStrictEqual({
				artist_id: 1,
				role_id: 2,
				on: null,
			})
		}
	})

	it("lists each credited track once in ascending index order", () => {
		expect.hasAssertions()
		expect(
			v.parse(CreditInput, { artist_id: 1, role_id: 2, on: [10, 2, 0, 2] }).on,
		).toStrictEqual([0, 2, 10])
	})

	it("allows the first track but rejects references outside the release", () => {
		expect.hasAssertions()
		const release = createMockReleaseInput(1, {
			tracks: [{ song_id: 3, disc_index: 0, artists: [{ artist_id: 1 }] }],
		})

		expect(
			v.parse(ReleaseInput, {
				...release,
				credits: [{ artist_id: 1, role_id: 2, on: [0] }],
			}).credits,
		).toStrictEqual([{ artist_id: 1, role_id: 2, on: [0] }])

		for (const index of [-1, 1]) {
			expect(
				v.safeParse(ReleaseInput, {
					...release,
					credits: [{ artist_id: 1, role_id: 2, on: [index] }],
				}).success,
				`track index ${index}`,
			).toBe(false)
		}
	})
})
