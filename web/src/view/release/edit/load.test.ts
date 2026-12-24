import { createForm, getInput } from "@formisch/solid"
import { describe, expect, it } from "vitest"

import { createMockSongReference } from "~/mock/reference"
import { createMockRelease } from "~/mock/release"
import { createEntityEdit } from "~/view/correction/model"
import { createEditReferences } from "~/view/entity/references"
import { mockCorrectionEdit } from "~/view/entity/test/editor"

import { prepareReleaseEdit } from "./load"
import { ReleaseFormSchema } from "./schema"

describe("release form initialization", () => {
	it("tracks retain their disc when disc and track orders differ", () => {
		expect.hasAssertions()
		const firstSong = createMockSongReference(1001)
		const secondSong = createMockSongReference(1002)
		const release = createMockRelease(1)
		const candidate = {
			title: release.title,
			release_type: release.release_type,
			discs: [{ name: "Disc A" }, { name: "Disc B" }],
			tracks: [
				{ disc_index: 1, song_id: firstSong.id, artists: [] },
				{ disc_index: 0, song_id: secondSong.id, artists: [] },
			],
			localized_titles: [],
			artists: [],
			events: [],
			catalog_nums: [],
			credits: [],
			links: [],
		}
		const edit = mockCorrectionEdit(candidate, {
			songs: [secondSong, firstSong],
		})
		const initialData = prepareReleaseEdit(
			candidate,
			createEditReferences(edit.references),
		)
		const form = createForm({
			schema: ReleaseFormSchema,
			initialInput: createEntityEdit(release.id, edit, initialData)
				.initialInput,
		})

		expect(getInput(form).data.tracks).toMatchObject([
			{ song: firstSong, disc_index: 1 },
			{ song: secondSong, disc_index: 0 },
		])
	})
})
