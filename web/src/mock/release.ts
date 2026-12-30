import { faker } from "@faker-js/faker"
import type { Release } from "@thc/api"

import { RELEASE_TYPES } from "~/domain/release/constants"
import type { ReleaseInput } from "~/domain/release/schema"
import type { ReleaseListItem } from "~/hey-api"

const RELEASE_COVER_URL = "/img/cover/release/1.png"

const ARTIST_NAMES = [
	"SOUND HOLIC",
	"IOSYS",
	"Alstroemeria Records",
	"Silver Forest",
	"COOL&CREATE",
]

const LABEL_NAMES = [
	"THCDB Records",
	"Touhou Label",
	"Doujin Sounds",
	"Indie Circle",
]

const EVENT_NAMES = ["Comiket", "Reitaisai", "M3", "Touhou Live"]

export function createMockReleaseListItem(
	id: number,
	override?: Partial<ReleaseListItem>,
): ReleaseListItem {
	faker.seed(id)
	return {
		id,
		title: faker.music.album(),
		release_type: faker.helpers.arrayElement(RELEASE_TYPES),
		artists: faker.helpers
			.arrayElements(ARTIST_NAMES, 2)
			.map((name, index) => ({ id: id * 10 + index, name })),
		cover_art_url: RELEASE_COVER_URL,
		release_date: {
			precision: "Day",
			value: faker.date
				.between({ from: "2000-01-01", to: "2025-12-31" })
				.toISOString()
				.slice(0, 10),
		},
		catalog_numbers: [`THC-${id}`],
		...override,
	}
}

export function createMockReleaseInput(
	id: number,
	override?: Partial<ReleaseInput>,
): ReleaseInput {
	faker.seed(id)

	return {
		title: faker.music.album(),
		release_type: faker.helpers.arrayElement(RELEASE_TYPES),
		artists: [{ artist_id: faker.number.int({ min: 1, max: 1000 }) }],
		release_date: undefined,
		recording_period: { start: undefined, end: undefined },
		localized_titles: [],
		release_events: [],
		catalog_numbers: [],
		credits: [],
		discs: [{}],
		tracks: [],
		links: [],
		...override,
	}
}

export const createMockRelease = (
	id: number,
	override?: Partial<Release>,
): Release => {
	faker.seed(id)

	const title = faker.music.album()
	const artistCount = faker.number.int({ min: 1, max: 2 })
	const artistNames = faker.helpers.arrayElements(ARTIST_NAMES, artistCount)
	const releaseType = faker.helpers.arrayElement(RELEASE_TYPES)
	const hasCover = faker.number.int({ min: 0, max: 3 }) !== 0

	const precision = faker.helpers.arrayElement([
		"Day",
		"Month",
		"Year",
	] as const)
	const dateValue = faker.date
		.between({ from: new Date(2000, 0, 1), to: new Date() })
		.toISOString()
		.slice(0, 10)

	const hasReleaseDate = faker.number.int({ min: 0, max: 4 }) !== 0
	const releaseDate = hasReleaseDate ? { precision, value: dateValue } : null

	const catalogCount = faker.number.int({ min: 0, max: 2 })
	const catalogNumbers = Array.from({ length: catalogCount }, (_, idx) => {
		const labelName = faker.helpers.arrayElement(LABEL_NAMES)
		const hasLabel = faker.number.int({ min: 0, max: 1 }) === 1

		return {
			catalog_number: `${labelName.slice(0, 3).toUpperCase()}-${id}-${idx + 1}`,
			label: hasLabel
				? {
						id: faker.number.int({ min: 1, max: 1000 }),
						name: labelName,
					}
				: null,
		}
	})

	const hasEvent = faker.number.int({ min: 0, max: 2 }) === 1
	const events = hasEvent
		? [
				{
					id: faker.number.int({ min: 1, max: 1000 }),
					name: faker.helpers.arrayElement(EVENT_NAMES),
				},
			]
		: undefined

	const hasLocalizedTitle = faker.number.int({ min: 0, max: 2 }) === 1
	const localizedTitles = hasLocalizedTitle
		? [
				{
					language: { id: 1, code: "ja", name: "Japanese" },
					title: `【JP】${title}`,
				},
			]
		: undefined

	return {
		id,
		title,
		release_type: releaseType,
		artists: artistNames.map((name) => ({
			id: faker.number.int({ min: 1, max: 1000 }),
			name,
		})),
		cover_art_url: hasCover ? RELEASE_COVER_URL : null,
		release_date: releaseDate,
		catalog_nums: catalogNumbers.length > 0 ? catalogNumbers : undefined,
		events,
		localized_titles: localizedTitles,
		search_terms: [],
		...override,
	}
}

export const createMockReleases = (count: number, startId = 1): Release[] => {
	return Array.from({ length: count }, (_, i) => createMockRelease(startId + i))
}

type ExploreParams = {
	limit: number
	cursor: number
	release_type?: Release["release_type"][]
	sort_field?: "release_date" | "created_at" | "updated_at"
	sort_direction?: "asc" | "desc"
}

function compareReleases(
	a: Release,
	b: Release,
	sort_field: ExploreParams["sort_field"],
	sort_direction: ExploreParams["sort_direction"],
) {
	if (sort_field === "release_date") {
		if (!a.release_date && !b.release_date) {
			return a.id - b.id
		}
		if (!a.release_date) {
			return 1
		}
		if (!b.release_date) {
			return -1
		}

		const value = a.release_date.value.localeCompare(b.release_date.value)
		if (value !== 0) {
			return sort_direction === "desc" ? -value : value
		}
		return a.id - b.id
	}

	const value = a.id - b.id
	return sort_direction === "desc" ? -value : value
}

export const createMockPaginatedReleases = (
	params: ExploreParams,
): { items: Release[]; next_cursor: number | null } => {
	const { limit, cursor, release_type, sort_field, sort_direction } = params
	const MOCK_TOTAL = 100

	let allReleases = createMockReleases(MOCK_TOTAL, 1)

	if (release_type && release_type.length > 0) {
		allReleases = allReleases.filter((r) =>
			release_type.includes(r.release_type),
		)
	}

	if (sort_field) {
		allReleases.sort((a, b) =>
			compareReleases(a, b, sort_field, sort_direction),
		)
	}

	const startIdx = cursor
	const endIdx = Math.min(cursor + limit, allReleases.length)
	const items = allReleases.slice(startIdx, endIdx)
	const nextCursor = endIdx < allReleases.length ? endIdx : null

	return {
		items,
		next_cursor: nextCursor,
	}
}
