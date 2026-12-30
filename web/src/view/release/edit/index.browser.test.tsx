import { getInput } from "@formisch/solid"
import { screen, waitFor, within } from "@solidjs/testing-library"
import { http, HttpResponse } from "msw/http"
import * as v from "valibot"
import { assert, describe, expect, it, vi } from "vitest"
import { userEvent } from "vitest/browser"

import type { CorrectionEditReferences, MergedRelease } from "~/hey-api"
import {
	createMockNamedReference,
	createMockSongReference,
} from "~/mock/reference"
import { createMockRelease } from "~/mock/release"
import { createMockSong } from "~/mock/song"
import { worker } from "~/test/browser"
import { createEntityEdit } from "~/view/correction/model"
import type { OutdatedEdit } from "~/view/correction/model"
import { renderEditor } from "~/view/entity/test/edit_form"
import {
	foundReference,
	mockBaselineEdit,
	mockEditorReferences,
} from "~/view/entity/test/editor"
import { getCapturedForm } from "~/view/entity/test/form_mock"
import { EditReleasePage } from "~/view/release/edit"

import { createReleaseEditor } from "./load"
import { ReleaseFormSchema } from "./schema"

await vi.hoisted(() => import("~/view/entity/test/form_mock"))

const language = { id: 1, code: "ja", name: "Japanese" }
const relatedArtist = foundReference(createMockNamedReference(2))
const role = foundReference(createMockNamedReference(3))
const song = foundReference(createMockSongReference(5))

const release = createMockRelease(7, {
	release_type: "Album",
	search_terms: ["Alternate album title"],
	release_date: { value: "2020-01-02", precision: "Day" },
	recording_date_start: { value: "2019-05-01", precision: "Month" },
	recording_date_end: { value: "2019-01-01", precision: "Year" },
})

const otherArtist = foundReference(createMockNamedReference(8))

async function renderExistingRelease(
	fields: MergedRelease,
	songs: CorrectionEditReferences["songs"] = [song],
) {
	const baseline: Required<MergedRelease> = {
		title: release.title,
		release_date: null,
		recording_period: null,
		release_type: release.release_type,
		artists: [{ artist_id: relatedArtist.id }],
		discs: [{}],
		tracks: [],
		localized_titles: [],
		search_terms: [],
		credits: [],
		release_events: [],
		catalog_numbers: [],
		links: [],
		...fields,
	}
	const edit = mockBaselineEdit(baseline, {
		artists: [relatedArtist, otherArtist],
		roles: [role],
		events: [
			{ kind: "Resolved", id: 8, name: "Convention" },
			{ kind: "Resolved", id: 6, name: "Festival" },
		],
		labels: [{ kind: "Resolved", id: 9, name: "Label" }],
		songs,
		languages: [foundReference(language)],
	})
	const { data } = createReleaseEditor(release.id, undefined).prepare(edit)
	await renderEditor(
		() => (
			<EditReleasePage
				type="edit"
				{...createEntityEdit(release.id, edit, data)}
			/>
		),
		[language],
	)
	return baseline
}

async function renderReleaseConflict(
	artists: MergedRelease["artists"] = [{ artist_id: relatedArtist.id }],
) {
	const track = { song_id: song.id, disc_index: 0, artists: [] }
	const opening = { ...track, id: 11, display_title: "Opening" }
	const reprise = { ...track, id: 8, display_title: "Reprise" }
	const published = {
		discs: [{ id: 10, name: "Main disc" }],
		tracks: [opening, reprise],
		credits: [{ artist_id: otherArtist.id, role_id: role.id, on: [1] }],
	}
	const edit = {
		kind: "Outdated",
		references: mockEditorReferences({
			artists: [relatedArtist, otherArtist],
			roles: [role],
			songs: [song],
			events: [{ kind: "Resolved", id: 8, name: "Convention" }],
		}),
		submission: { correction_id: 18, submission_id: 5011n },
		description: "Track credits",
		baseline_snapshot: {
			...published,
			title: release.title,
			catalog_numbers: [{ catalog_number: "CAT-001" }],
			release_events: [],
		},
		merge: {
			entity_type: "Release",
			merged: {
				title: release.title,
				release_type: release.release_type,
				release_date: null,
				artists,
				release_events: [8],
			},
			conflicts: [
				{ fields: ["catalog_numbers"] },
				{ fields: ["discs", "tracks", "credits"] },
			],
		},
		changes: [],
		proposed_changes: [],
		upstream_changes: [],
	} satisfies OutdatedEdit
	const { data } = createReleaseEditor(release.id, 18).prepare(edit)
	const form = createEntityEdit(
		release.id,
		{
			...edit,
			hasLocalChanges: false,
			onPublishedChanged: vi.fn<(edit: OutdatedEdit) => void>(),
		},
		data,
	)
	await renderEditor(
		() => (
			<EditReleasePage
				type="edit"
				{...form}
			/>
		),
		[language],
	)
	return { published, opening, reprise }
}

function trackListCheckbox() {
	return screen.getByRole("checkbox", {
		name: "Mark as resolved: Discs, Tracks, Credits",
		checked: false,
	})
}

function artistRow(name: string) {
	const entry = screen.getByText(name).closest("li")
	assert(entry)
	return within(entry)
}

function submittedArtists() {
	return v.parse(ReleaseFormSchema, getInput(getCapturedForm())).data.artists
}

describe("release editor", () => {
	it("new releases start with one unnamed disc", async () => {
		expect.hasAssertions()
		await renderEditor(() => <EditReleasePage type="new" />, [language])
		expect(getInput(getCapturedForm())).toMatchObject({
			data: { discs: [{ name: "" }] },
		})
	})

	it("requires a disc on an empty release and creates it with the first track", async () => {
		expect.hasAssertions()
		await renderExistingRelease({ discs: [] })
		expect(screen.queryByText(/Disc 1 \(default\)/u)).toBeNull()
		const actions = screen.getByRole("button", {
			name: "Add disc",
		}).parentElement
		assert(actions)
		await userEvent.click(screen.getByRole("button", { name: "Submit" }))
		const error = await within(actions).findByRole("alert")
		expect(error).toBeVisible()
		await userEvent.click(screen.getByRole("button", { name: "Add track" }))
		expect(error).not.toBeInTheDocument()
		expect(getInput(getCapturedForm())).toMatchObject({
			data: { discs: [{ name: "" }], tracks: [{ disc_index: 0 }] },
		})
	})

	it("adds a track to the restored disc after resetting a newly added disc", async () => {
		expect.hasAssertions()
		await renderExistingRelease({ discs: [{ id: 10, name: "Main disc" }] })
		const add = screen.getByRole("button", { name: "Add disc" })
		const form = add.closest("form")
		assert(form)
		await userEvent.click(add)
		expect(screen.queryByText("Main disc")).toBeNull()
		form.reset()
		await userEvent.click(screen.getByRole("button", { name: "Add track" }))
		expect(getInput(getCapturedForm())).toMatchObject({
			data: {
				discs: [{ id: 10, name: "Main disc" }],
				tracks: [{ disc_index: 0 }],
			},
		})
	})

	it("opening an existing release preserves its editable values", async () => {
		expect.hasAssertions()
		await renderExistingRelease({
			localized_titles: [{ language_id: language.id, title: "アルバム" }],
			search_terms: release.search_terms,
			release_date: release.release_date ?? null,
			recording_period: {
				start: release.recording_date_start,
				end: release.recording_date_end,
			},
			artists: [
				{
					artist_id: relatedArtist.id,
					credit_name: "Album artist",
					join_phrase: " feat. ",
				},
			],
			release_events: [8],
			catalog_numbers: [{ catalog_number: "CAT-001", label_id: 9 }],
			credits: [{ artist_id: relatedArtist.id, role_id: role.id, on: [0] }],
			discs: [{ id: 10, name: "Main disc" }],
			tracks: [
				{
					id: 11,
					disc_index: 0,
					song_id: song.id,
					display_title: "Track title",
					track_number: "A1",
					duration: 185_123,
					artists: [
						{
							artist_id: relatedArtist.id,
							credit_name: "Track artist",
							join_phrase: "",
						},
					],
				},
			],
			links: ["https://example.com/release"],
		})

		expect(getInput(getCapturedForm())).toStrictEqual({
			description: "",
			data: {
				title: release.title,
				release_type: "Album",
				localized_titles: [
					{ language: foundReference(language), title: "アルバム" },
				],
				search_terms: ["Alternate album title"],
				release_date: {
					value: new Date("2020-01-02T00:00:00Z"),
					precision: "Day",
				},
				recording_period: {
					start: {
						value: new Date("2019-05-01T00:00:00Z"),
						precision: "Month",
					},
					end: {
						value: new Date("2019-01-01T00:00:00Z"),
						precision: "Year",
					},
				},
				artists: [
					{
						...relatedArtist,
						credit_name: "Album artist",
						join_phrase: " feat. ",
					},
				],
				release_events: [{ kind: "Resolved", id: 8, name: "Convention" }],
				catalog_numbers: [
					{
						catalog_number: "CAT-001",
						label: { kind: "Resolved", id: 9, name: "Label" },
					},
				],
				credits: [{ artist: relatedArtist, role, on: [0] }],
				discs: [{ id: 10, name: "Main disc" }],
				tracks: [
					{
						id: 11,
						artists: [
							{
								...relatedArtist,
								credit_name: "Track artist",
								join_phrase: "",
							},
						],
						disc_index: 0,
						display_title: "Track title",
						duration: 185_123,
						song,
						track_number: "A1",
					},
				],
				links: ["https://example.com/release"],
			},
		})
	})

	it("blocks submission until an invalid song is replaced and keeps the track and its credits", async () => {
		expect.hasAssertions()
		const replacement = createMockSong(23)
		const requests: unknown[] = []
		worker.use(
			http.get("*/api/song", () =>
				HttpResponse.json({ status: "Ok", data: [replacement] }),
			),
			http.post("*/api/release/7", async ({ request }) => {
				requests.push(await request.json())
				return HttpResponse.json({
					status: "Ok",
					data: { correction_id: 18, entity_id: release.id },
				})
			}),
		)

		const intro = foundReference(createMockSongReference(7))
		const firstTrack = { id: 8, song_id: intro.id, disc_index: 0, artists: [] }
		const track = {
			id: 11,
			song_id: song.id,
			disc_index: 1,
			display_title: "Opening",
			artists: [],
		}
		const baseline = await renderExistingRelease(
			{
				release_events: [8],
				catalog_numbers: [{ catalog_number: "CAT-001", label_id: 9 }],
				discs: [
					{ id: 10, name: "Main disc" },
					{ id: 12, name: "Bonus disc" },
				],
				tracks: [firstTrack, track],
				credits: [{ artist_id: relatedArtist.id, role_id: role.id, on: [1] }],
			},
			[intro, { kind: "Unresolved", id: song.id }],
		)
		const submit = screen.getByRole("button", { name: "Submit" })
		expect(submit).toBeDisabled()
		await userEvent.click(screen.getByRole("button", { name: "Go to first" }))
		const displayTitle = screen.getByDisplayValue("Opening")
		await userEvent.fill(displayTitle, "Prelude")
		await userEvent.keyboard("{Enter}")

		const row = displayTitle.closest("li")
		assert(row)
		expect(within(row).getByText("[Invalid song reference#5]")).toBeVisible()
		const picker = row.querySelector('button[aria-haspopup="dialog"]')
		assert(picker)
		await userEvent.click(picker)
		const dialog = await screen.findByRole("dialog", { name: "Search Song" })
		const input = within(dialog).getByPlaceholderText("Search...")
		await userEvent.fill(input, replacement.title)
		await userEvent.click(
			await within(dialog).findByRole("button", { name: replacement.title }),
		)
		await userEvent.click(input)
		await userEvent.keyboard("{Escape}")
		await waitFor(() => expect(dialog).not.toBeInTheDocument())
		expect(requests).toHaveLength(0)

		await userEvent.click(submit)
		await waitFor(() =>
			expect(requests).toStrictEqual([
				{
					baseline_snapshot: baseline,
					description: "",
					data: {
						title: release.title,
						release_type: release.release_type,
						recording_period: null,
						artists: baseline.artists,
						discs: baseline.discs,
						localized_titles: [],
						search_terms: [],
						credits: baseline.credits,
						release_events: [8],
						catalog_numbers: [{ catalog_number: "CAT-001", label_id: 9 }],
						links: [],
						tracks: [
							firstTrack,
							{ ...track, song_id: replacement.id, display_title: "Prelude" },
						],
					},
				},
			]),
		)
	})

	it("requires a disc to resolve the track list and all conflicts to preview", async () => {
		expect.hasAssertions()
		await renderReleaseConflict()
		expect(trackListCheckbox()).toBeDisabled()
		await userEvent.click(screen.getByRole("button", { name: "Add disc" }))
		const preview = screen.getByRole("button", { name: "Preview" })
		await userEvent.click(trackListCheckbox())
		expect(preview).toBeDisabled()
		await userEvent.click(
			screen.getByRole("checkbox", {
				name: "Mark as resolved: Catalog Numbers",
			}),
		)
		expect(preview).toBeEnabled()
	})

	it("preview returns to the disc with a missing song and focuses its error", async () => {
		expect.hasAssertions()
		await renderReleaseConflict()
		await userEvent.click(
			screen.getByRole("button", {
				name: "Load published track list for editing",
			}),
		)
		await userEvent.click(screen.getByRole("button", { name: "Add track" }))
		await userEvent.click(screen.getByRole("button", { name: "Add disc" }))
		expect(screen.queryByText("No song selected")).toBeNull()

		await userEvent.click(trackListCheckbox())
		await userEvent.click(
			screen.getByRole("checkbox", {
				name: "Mark as resolved: Catalog Numbers",
			}),
		)
		await userEvent.click(screen.getByRole("button", { name: "Preview" }))

		const error = await screen.findByRole("alert")
		expect(error).toHaveFocus()
		expect(screen.getByText("Main disc")).toBeVisible()
		expect(screen.queryByText("No song selected")).toBeNull()
	})

	it("preview reveals and focuses the artist list error when the merge leaves no artists", async () => {
		expect.hasAssertions()
		await renderReleaseConflict([])
		expect(screen.queryByText("Artists", { selector: "label" })).toBeNull()
		await userEvent.click(screen.getByRole("button", { name: "Add disc" }))
		await userEvent.click(trackListCheckbox())
		await userEvent.click(
			screen.getByRole("checkbox", {
				name: "Mark as resolved: Catalog Numbers",
			}),
		)
		await userEvent.click(screen.getByRole("button", { name: "Preview" }))

		const artists = await screen.findByText("Artists", { selector: "label" })
		const list = artists.parentElement?.nextElementSibling
		assert(list)
		await waitFor(() =>
			expect(list.querySelector("[data-form-error]")).toHaveFocus(),
		)
	})

	it("loads published tracks only on request and keeps their IDs and credit assignments while editing a conflict", async () => {
		expect.hasAssertions()
		const { published, opening, reprise } = await renderReleaseConflict()

		expect(getInput(getCapturedForm())).toMatchObject({
			data: { discs: [], tracks: [], credits: [] },
		})
		const addDisc = screen.getByRole("button", { name: "Add disc" })
		const editor = addDisc.closest("form")
		assert(editor)
		await userEvent.click(addDisc)
		await userEvent.click(screen.getByRole("button", { name: "Add disc" }))
		editor.reset()
		expect(trackListCheckbox()).toBeDisabled()
		const load = screen.getByRole("button", {
			name: "Load published track list for editing",
		})
		await userEvent.click(load)
		expect(trackListCheckbox()).toBeEnabled()
		await userEvent.fill(screen.getByDisplayValue("Reprise"), "Finale")
		expect(
			v.parse(ReleaseFormSchema, getInput(getCapturedForm())).data,
		).toMatchObject({
			title: release.title,
			catalog_numbers: [],
			release_events: [8],
			discs: published.discs,
			tracks: [opening, { ...reprise, display_title: "Finale" }],
			credits: published.credits,
		})
	})

	it("keeps edits on cancel and clears only the track list resolution on replacement", async ({
		onTestFinished,
	}) => {
		expect.hasAssertions()
		const { published } = await renderReleaseConflict()
		const confirm = vi.spyOn(globalThis, "confirm").mockReturnValue(false)
		onTestFinished(() => confirm.mockRestore())
		const load = screen.getByRole("button", {
			name: "Load published track list for editing",
		})
		await userEvent.click(load)

		const catalogHeader = screen.getByText("Catalog Numbers", {
			selector: "label",
		}).parentElement
		assert(catalogHeader)
		await userEvent.click(within(catalogHeader).getByRole("button"))
		await userEvent.fill(screen.getByPlaceholderText("Catalog No."), "CAT-002")
		const catalog = screen.getByRole("checkbox", {
			name: "Mark as resolved: Catalog Numbers",
		})
		await userEvent.click(catalog)
		await userEvent.fill(screen.getByDisplayValue("Reprise"), "Finale")
		await userEvent.click(
			screen.getByRole("checkbox", { name: "Disc 1 Track 1" }),
		)
		await userEvent.click(screen.getByRole("button", { name: "Add disc" }))
		const tracks = trackListCheckbox()
		await userEvent.click(tracks)
		const edited = getInput(getCapturedForm())
		const resolved = { name: /^Mark as resolved:/u, checked: true }

		await userEvent.click(load)
		expect(getInput(getCapturedForm())).toStrictEqual(edited)
		expect(screen.getAllByRole("checkbox", resolved)).toStrictEqual([
			catalog,
			tracks,
		])

		confirm.mockReturnValueOnce(true)
		await userEvent.click(load)
		expect(screen.getAllByRole("checkbox", resolved)).toStrictEqual([catalog])
		expect(
			v.parse(ReleaseFormSchema, getInput(getCapturedForm())).data,
		).toMatchObject({
			...published,
			catalog_numbers: [{ catalog_number: "CAT-002" }],
			release_events: [8],
		})
	})

	it("moving an event changes its position on screen and in the submission data", async () => {
		expect.hasAssertions()
		await renderExistingRelease({ release_events: [6, 8] })

		const event = screen.getByText("Festival").closest("li")
		assert(event)
		expect(event.nextElementSibling).toHaveTextContent("Convention")
		await userEvent.click(
			within(event).getByRole("button", { name: "Move item down" }),
		)
		expect(event.previousElementSibling).toHaveTextContent("Convention")
		expect(
			v.parse(ReleaseFormSchema, getInput(getCapturedForm())).data
				.release_events,
		).toStrictEqual([8, 6])
	})

	it("reordering discs and repeated songs keeps each credit on the same tracks", async () => {
		expect.hasAssertions()
		const trackInput = { song_id: song.id, artists: [] }
		await renderExistingRelease({
			discs: [
				{ id: 10, name: "Main disc" },
				{ id: 4, name: "Bonus disc" },
			],
			tracks: [
				{ ...trackInput, id: 11, disc_index: 0, display_title: "Opening" },
				{ ...trackInput, id: 8, disc_index: 1, display_title: "Bonus" },
				{ ...trackInput, id: 3, disc_index: 0, display_title: "Reprise" },
			],
			credits: [{ artist_id: relatedArtist.id, role_id: role.id, on: [0, 1] }],
		})

		const disc = screen.getByText("Main disc").parentElement
		assert(disc)
		await userEvent.click(
			within(disc).getByRole("button", { name: "Move item down" }),
		)
		const track = screen.getByDisplayValue("Reprise").closest("li")
		assert(track)
		await userEvent.click(
			within(track).getByRole("button", { name: "Move item up" }),
		)
		expect(
			screen.getAllByRole("checkbox", { name: /^Disc /u, checked: true }),
		).toStrictEqual([
			screen.getByRole("checkbox", { name: "Disc 1 Track 1" }),
			screen.getByRole("checkbox", { name: "Disc 2 Track 2" }),
		])

		const { data } = v.parse(ReleaseFormSchema, getInput(getCapturedForm()))
		expect(data).toMatchObject({
			discs: [
				{ id: 4, name: "Bonus disc" },
				{ id: 10, name: "Main disc" },
			],
			tracks: [
				{ id: 3, disc_index: 1, song_id: song.id, display_title: "Reprise" },
				{ id: 8, disc_index: 0, song_id: song.id, display_title: "Bonus" },
				{ id: 11, disc_index: 1, song_id: song.id, display_title: "Opening" },
			],
			credits: [{ artist_id: relatedArtist.id, role_id: role.id, on: [1, 2] }],
		})

		await userEvent.click(screen.getByRole("button", { name: "Previous disc" }))
		await userEvent.click(screen.getByRole("button", { name: "Add track" }))
		const added = screen.getByText("No song selected").closest("li")
		assert(added)
		await userEvent.click(
			within(added).getByRole("button", { name: "Move item up" }),
		)
		expect(getInput(getCapturedForm())).toMatchObject({
			data: {
				tracks: [
					{ id: 3, disc_index: 1 },
					{ id: undefined, disc_index: 0, song: undefined },
					{ id: 11, disc_index: 1 },
					{ id: 8, disc_index: 0 },
				],
				credits: [{ on: [2, 3] }],
			},
		})
	})

	it("moving an artist keeps the credit name and exact join phrase with that artist", async () => {
		expect.hasAssertions()
		await renderExistingRelease({
			artists: [{ artist_id: relatedArtist.id }, { artist_id: otherArtist.id }],
		})

		const guest = artistRow(otherArtist.name)
		await userEvent.fill(
			guest.getByRole("textbox", { name: "Credit name" }),
			"Guest",
		)
		await userEvent.click(
			guest.getByRole("checkbox", { name: "Custom join phrase" }),
		)
		await userEvent.fill(
			guest.getByRole("textbox", { name: "Join phrase" }),
			" feat. ",
		)
		await userEvent.click(guest.getByRole("button", { name: "Move item up" }))
		await userEvent.click(
			artistRow(relatedArtist.name).getByRole("checkbox", {
				name: "Custom join phrase",
			}),
		)

		const guestCredit = {
			artist_id: otherArtist.id,
			credit_name: "Guest",
			join_phrase: " feat. ",
		}
		const albumCredit = {
			artist_id: relatedArtist.id,
			credit_name: undefined,
			join_phrase: "",
		}
		expect(submittedArtists()).toStrictEqual([guestCredit, albumCredit])

		await userEvent.clear(guest.getByRole("textbox", { name: "Credit name" }))
		await userEvent.click(
			artistRow(otherArtist.name).getByRole("checkbox", {
				name: "Custom join phrase",
			}),
		)
		expect(submittedArtists()).toStrictEqual([
			{ ...guestCredit, credit_name: null, join_phrase: null },
			albumCredit,
		])
	})
})
