import { getInput } from "@formisch/solid"
import { screen, within } from "@solidjs/testing-library"
import * as v from "valibot"
import { assert, describe, expect, it, vi } from "vitest"
import { userEvent } from "vitest/browser"

import type { NewRelease } from "~/hey-api"
import {
	createMockNamedReference,
	createMockSongReference,
} from "~/mock/reference"
import { createMockRelease } from "~/mock/release"
import { renderEditor } from "~/view/entity/test/edit_form"
import {
	mockCorrectionEdit,
	mockEditorReferences,
} from "~/view/entity/test/editor"
import { getCapturedForm } from "~/view/entity/test/form_mock"
import { EditReleasePage } from "~/view/release/edit"

import { prepareReleaseEdit } from "./hook/useFormInitialValues"
import { ReleaseFormSchema } from "./schema"

await vi.hoisted(() => import("~/view/entity/test/form_mock"))

const language = { id: 1, code: "ja", name: "Japanese" }
const relatedArtist = createMockNamedReference(2)
const role = createMockNamedReference(3)
const song = createMockSongReference(5)

const release = createMockRelease(7, {
	release_type: "Album",
	localized_titles: [{ language, title: "アルバム" }],
	release_date: { value: "2020-01-02", precision: "Day" },
	recording_date_start: { value: "2019-05-01", precision: "Month" },
	recording_date_end: { value: "2019-01-01", precision: "Year" },
	artists: [relatedArtist],
	events: [{ id: 8, name: "Convention" }],
	catalog_nums: [
		{ catalog_number: "CAT-001", label: { id: 9, name: "Label" } },
	],
	credits: [{ artist: relatedArtist, role, on: [0] }],
	discs: [{ id: 10, name: "Main disc" }],
	tracks: [
		{
			id: 11,
			disc_id: 10,
			song,
			display_title: "Track title",
			track_number: "A1",
			duration: 185_123,
			artists: [relatedArtist],
		},
	],
	links: ["https://example.com/release"],
})

async function renderExistingRelease(
	fields: Partial<NewRelease>,
	album = release,
) {
	const candidate: NewRelease = {
		title: album.title,
		release_type: album.release_type,
		artists: [{ artist_id: relatedArtist.id }],
		discs: [{}],
		tracks: [],
		localized_titles: [],
		credits: [],
		events: [],
		catalog_nums: [],
		links: [],
		...fields,
	}
	const initialData = await prepareReleaseEdit(
		candidate,
		album,
		mockEditorReferences([language]),
	)
	await renderEditor(
		() => (
			<EditReleasePage
				type="edit"
				entity={album}
				edit={mockCorrectionEdit(candidate)}
				initialData={initialData}
			/>
		),
		[language],
	)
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
	it("opening an existing release preserves its editable values", async () => {
		expect.hasAssertions()
		await renderExistingRelease({
			localized_titles: [{ language_id: language.id, title: "アルバム" }],
			release_date: release.release_date,
			recording_date_start: release.recording_date_start,
			recording_date_end: release.recording_date_end,
			artists: [
				{
					artist_id: relatedArtist.id,
					credit_name: "Album artist",
					join_phrase: " feat. ",
				},
			],
			events: [8],
			catalog_nums: [{ catalog_number: "CAT-001", label_id: 9 }],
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
			type: "Update",
			description: "",
			data: {
				title: release.title,
				release_type: "Album",
				localized_titles: [{ language, title: "アルバム" }],
				release_date: {
					value: new Date("2020-01-02T00:00:00Z"),
					precision: "Day",
				},
				recording_date_start: {
					value: new Date("2019-05-01T00:00:00Z"),
					precision: "Month",
				},
				recording_date_end: {
					value: new Date("2019-01-01T00:00:00Z"),
					precision: "Year",
				},
				artists: [
					{
						...relatedArtist,
						credit_name: "Album artist",
						join_phrase: " feat. ",
					},
				],
				events: [{ id: 8, name: "Convention" }],
				catalog_nums: [
					{ catalog_number: "CAT-001", label: { id: 9, name: "Label" } },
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

	it("moving an event changes its position on screen and in the submission data", async () => {
		expect.hasAssertions()
		const album = {
			...release,
			events: [
				{ id: 8, name: "Convention" },
				{ id: 6, name: "Festival" },
			],
		}
		await renderExistingRelease({ events: [6, 8] }, album)

		const event = screen.getByText("Festival").closest("li")
		assert(event)
		expect(event.nextElementSibling).toHaveTextContent("Convention")
		await userEvent.click(
			within(event).getByRole("button", { name: "Move item down" }),
		)
		expect(event.previousElementSibling).toHaveTextContent("Convention")
		expect(
			v.parse(ReleaseFormSchema, getInput(getCapturedForm())).data.events,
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
		const otherArtist = createMockNamedReference(8)
		const album = { ...release, artists: [relatedArtist, otherArtist] }
		await renderExistingRelease(
			{
				artists: [
					{ artist_id: relatedArtist.id },
					{ artist_id: otherArtist.id },
				],
			},
			album,
		)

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
