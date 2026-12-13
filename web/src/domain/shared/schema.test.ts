import * as v from "valibot"
import { describe, expect, it } from "vitest"

import { ArtistCredits } from "./artistCredit"
import { EntityIdent, Location } from "./schema"

describe("entity names and artist credits", () => {
	it("rejects whitespace-only names but preserves spacing in credits", () => {
		const blank = " \u0085\u3000"
		expect(v.safeParse(EntityIdent, blank).success).toBe(false)
		const artist = { artist_id: 1, credit_name: blank, join_phrase: " " }
		expect(v.safeParse(ArtistCredits, [artist]).success).toBe(false)
		const credit = { ...artist, credit_name: "  Alice  " }
		expect(v.parse(ArtistCredits, [credit])).toStrictEqual([credit])
	})

	it("counts UTF-16 units when checking the entity name limit", () => {
		const name = "🎵".repeat(64)
		expect(v.safeParse(EntityIdent, name).success).toBe(true)
		expect(v.safeParse(EntityIdent, `${name}曲`).success).toBe(false)
	})
})

describe("location", () => {
	it("treats missing and null fields as an absent location", () => {
		expect(v.parse(Location, {})).toBeUndefined()
		expect(
			v.parse(Location, { country: null, province: null, city: null }),
		).toBeUndefined()
	})

	it.each(["", "\u0085"])(
		"rejects a blank city %j even when the country is present",
		(city) => {
			expect(v.safeParse(Location, { country: "Japan", city }).success).toBe(
				false,
			)
		},
	)
})
