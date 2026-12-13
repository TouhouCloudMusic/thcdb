import { describe, expect, it } from "vitest"

import { mockCorrectionEdit } from "~/view/entity/test/editor"

import { correctionSubmissionIssue } from "./editor"

const revision = {
	kind: "Edit" as const,
	baseline_snapshot: {},
	submission: { correction_id: 5, submission_id: 42 },
	description: "Source notes",
}

const home = "https://example.com/"
const other = "https://example.com/other"
const blues = { related_tag_id: 2, type: "Inherit" }
const swing = { related_tag_id: 3, type: "Derive" }
const artists = [{ artist_id: 1 }, { artist_id: 2 }]
const intro = { song_id: 2, disc_index: 0, artists }
const outro = { song_id: 3, disc_index: 0, artists: [] }

describe("correction submission", () => {
	it.each([
		{
			action:
				"rejects a description change when the proposal matches the published data",
			title: "Original title",
			description: "Updated source",
			issue: "empty",
		},
		{
			action:
				"rejects an unchanged revision when the form fills in omitted collections",
			title: "Revised title",
			description: revision.description,
			issue: "duplicate",
		},
		{
			action: "accepts a different proposal with the same description",
			title: "Another title",
			description: revision.description,
			issue: undefined,
		},
	])("$action", ({ title, description, issue }) => {
		const edit = {
			...revision,
			basis: { title: "Original title", artists },
			candidate: { title: "Revised title", artists, credits: null },
		}
		const data = { artists, title, credits: [], links: [] }
		expect(correctionSubmissionIssue("Song", edit, { data, description })).toBe(
			issue,
		)
	})

	it("treats a change in membership role order as an edit", () => {
		const membership = { artist_id: 2, roles: [4, 3] }
		const edit = mockCorrectionEdit({ memberships: [membership] })
		const issue = (roles: number[]) =>
			correctionSubmissionIssue("Artist", edit, {
				description: "",
				data: { memberships: [{ ...membership, roles }] },
			})
		expect(issue([4, 3])).toBe("empty")
		expect(issue([3, 4])).toBeUndefined()
	})

	it.each([
		{ field: "aliases", data: { aliases: [3, 2] } },
		{ field: "text_aliases", data: { text_aliases: ["Second", "First"] } },
	])("accepts reordering only the artist's $field", ({ data }) => {
		const basis = { aliases: [2, 3], text_aliases: ["First", "Second"] }
		const proposal = { data: { ...basis, ...data }, description: "" }
		expect(
			correctionSubmissionIssue("Artist", mockCorrectionEdit(basis), proposal),
		).toBeUndefined()
	})

	it.each([
		{
			action:
				"ignores duplicate URLs after normalizing the host and default port",
			links: ["https://EXAMPLE.com:443", other, home],
			issue: "empty",
		},
		{
			action: "accepts links reordered by their first occurrence",
			links: [other, home, other],
			issue: undefined,
		},
	])("$action", ({ links, issue }) => {
		const edit = mockCorrectionEdit({ links: [home, other] })
		const proposal = { data: { links }, description: "" }
		expect(correctionSubmissionIssue("Event", edit, proposal)).toBe(issue)
	})

	it("accepts removing one copy of a repeated event alias", () => {
		const edit = mockCorrectionEdit({
			alternative_names: ["First", "First", "Second"],
		})
		const data = { alternative_names: ["First", "Second"] }
		expect(
			correctionSubmissionIssue("Event", edit, { data, description: "" }),
		).toBeUndefined()
	})

	it.each([
		{
			action: "rejects unchanged tag relations",
			relations: [blues, swing],
			issue: "duplicate",
		},
		{
			action: "accepts reordered tag relations",
			relations: [swing, blues],
			issue: undefined,
		},
		{
			action: "accepts a different relation type for the same tag",
			relations: [{ ...blues, type: "Derive" }, swing],
			issue: undefined,
		},
	])("$action", ({ relations, issue }) => {
		const edit = {
			...revision,
			basis: { relations: [] },
			candidate: { relations: [blues, swing] },
		}
		const proposal = { data: { relations }, description: edit.description }
		expect(correctionSubmissionIssue("Tag", edit, proposal)).toBe(issue)
	})

	it.each([
		{ title: "Published", on: [2, 0, 2], issue: "empty" },
		{ title: "Revised", on: [2, 0], issue: "duplicate" },
		{ title: "Revised", on: [1, 2], issue: undefined },
	])(
		"compares release credit scopes as sets for $title with tracks $on",
		({ title, on, issue }) => {
			const scoped = { artist_id: 1, role_id: 6, on: [0, 2] }
			const album = { artist_id: 2, role_id: 6, on: null }
			const edit = {
				...revision,
				basis: { title: "Published", credits: [scoped, album] },
				candidate: { title: "Revised", credits: [scoped, album] },
			}
			const data = {
				title,
				credits: [
					{ ...scoped, on },
					{ ...album, on: [] },
				],
			}
			const original = structuredClone(data)
			expect(
				correctionSubmissionIssue("Release", edit, {
					data,
					description: edit.description,
				}),
			).toBe(issue)
			expect(data).toStrictEqual(original)
		},
	)

	it.each([
		{ field: "release artists", data: { artists: artists.toReversed() } },
		{
			field: "track artists",
			data: { tracks: [{ ...intro, artists: artists.toReversed() }, outro] },
		},
		{ field: "tracks", data: { tracks: [outro, intro] } },
	])("accepts a change to the order of $field alone", ({ data }) => {
		const basis = { artists, tracks: [intro, outro] }
		const proposal = { data: { ...basis, ...data }, description: "" }
		expect(
			correctionSubmissionIssue("Release", mockCorrectionEdit(basis), proposal),
		).toBeUndefined()
	})
})
