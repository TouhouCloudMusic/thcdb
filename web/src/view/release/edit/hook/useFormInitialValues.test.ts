import { createForm, getInput } from "@formisch/solid"
import { describe, expect, it } from "vitest"

import { createMockSongReference } from "~/mock/reference"
import { createMockRelease } from "~/mock/release"
import {
	mockCorrectionEdit,
	mockEditorReferences,
} from "~/view/entity/test/editor"

import { ReleaseFormSchema } from "../schema"
import {
	prepareReleaseEdit,
	useReleaseFormInitialValues,
} from "./useFormInitialValues"

describe("release form initialization", () => {
	it("new releases start with one unnamed disc", () => {
		expect(
			useReleaseFormInitialValues({ type: "new" }).data?.discs,
		).toStrictEqual([{ name: "" }])
	})

	it("tracks retain their disc when disc and track orders differ", async () => {
		expect.hasAssertions()
		const firstSong = createMockSongReference(1001)
		const secondSong = createMockSongReference(1002)
		const release = createMockRelease(1, {
			discs: [
				{ id: 1, name: "Disc A" },
				{ id: 2, name: "Disc B" },
			],
			tracks: [
				{ id: 101, disc_id: 2, song: firstSong, artists: [] },
				{ id: 102, disc_id: 1, song: secondSong, artists: [] },
			],
		})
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
		const initialData = await prepareReleaseEdit(
			candidate,
			release,
			mockEditorReferences(),
		)
		const form = createForm({
			schema: ReleaseFormSchema,
			initialInput: useReleaseFormInitialValues({
				type: "edit",
				entity: release,
				edit: mockCorrectionEdit(candidate),
				initialData,
			}),
		})

		expect(getInput(form).data.tracks).toMatchObject([
			{ song: firstSong, disc_index: 1 },
			{ song: secondSong, disc_index: 0 },
		])
	})
})
