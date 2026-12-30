import { createForm, getInput } from "@formisch/solid"
import { describe, expect, it } from "vitest"

import { createMockSongReference } from "~/mock/reference"
import { createMockRelease } from "~/mock/release"
import { createEntityEdit } from "~/view/correction/model"
import { foundReference, mockBaselineEdit } from "~/view/entity/test/editor"

import { createReleaseEditor } from "./load"
import { ReleaseFormSchema } from "./schema"

describe("release form initialization", () => {
	it("tracks retain their disc when disc and track orders differ", () => {
		expect.hasAssertions()
		const firstSong = createMockSongReference(1001)
		const secondSong = createMockSongReference(1002)
		const release = createMockRelease(1)
		const baseline = {
			title: release.title,
			release_type: release.release_type,
			release_date: null,
			recording_period: null,
			discs: [{ name: "Disc A" }, { name: "Disc B" }],
			tracks: [
				{ disc_index: 1, song_id: firstSong.id, artists: [] },
				{ disc_index: 0, song_id: secondSong.id, artists: [] },
			],
			localized_titles: [],
			search_terms: [],
			artists: [],
			release_events: [],
			catalog_numbers: [],
			credits: [],
			links: [],
		}
		const edit = mockBaselineEdit(baseline, {
			songs: [secondSong, firstSong].map(foundReference),
		})
		const { data } = createReleaseEditor(release.id, undefined).prepare(edit)
		const form = createForm({
			schema: ReleaseFormSchema,
			initialInput: createEntityEdit(release.id, edit, data).initialInput,
		})

		expect(getInput(form).data.tracks).toMatchObject([
			{ song: firstSong, disc_index: 1 },
			{ song: secondSong, disc_index: 0 },
		])
	})
})
