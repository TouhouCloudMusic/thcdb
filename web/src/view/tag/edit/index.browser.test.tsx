import { getInput } from "@formisch/solid"
import { describe, expect, it, vi } from "vitest"

import type { NewTag } from "~/hey-api"
import { createMockNamedReference } from "~/mock/reference"
import { createMockTag } from "~/mock/tag"
import { renderEditor } from "~/view/entity/test/edit_form"
import {
	mockCorrectionEdit,
	mockEditorReferences,
} from "~/view/entity/test/editor"
import { getCapturedForm } from "~/view/entity/test/form_mock"
import { EditTagPage } from "~/view/tag/edit"

import { prepareTagEdit } from "./hook/init"

await vi.hoisted(() => import("~/view/entity/test/form_mock"))

const alternativeName = createMockNamedReference(13)
const relatedTag = createMockNamedReference(14)
const tag = createMockTag(12, {
	type: "Genre",
	alt_names: [alternativeName],
	relations: [{ tag: { ...relatedTag, type: "Genre" }, type: "Inherit" }],
})

describe("tag editor", () => {
	it("opening an existing entity for editing preserves its editable values in the form", async () => {
		expect.hasAssertions()
		const candidate: NewTag = {
			name: tag.name,
			type: tag.type,
			short_description: tag.short_description,
			description: tag.description,
			alt_names: [alternativeName.name],
			relations: [{ related_tag_id: relatedTag.id, type: "Inherit" }],
		}
		const initialData = await prepareTagEdit(
			candidate,
			tag,
			mockEditorReferences(),
		)
		await renderEditor(() => (
			<EditTagPage
				type="edit"
				entity={tag}
				edit={mockCorrectionEdit(candidate)}
				initialData={initialData}
			/>
		))
		const expected = {
			type: "Update",
			description: "",
			data: {
				name: tag.name,
				type: "Genre",
				short_description: tag.short_description,
				description: tag.description,
				alt_names: [alternativeName.name],
				relations: [{ tag: relatedTag, type: "Inherit" }],
			},
		}
		const input = getInput(getCapturedForm())
		expect(input).toMatchObject(expected)
	})
})
