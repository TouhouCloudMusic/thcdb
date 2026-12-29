import { getInput } from "@formisch/solid"
import { describe, expect, it, vi } from "vitest"

import { createMockNamedReference } from "~/mock/reference"
import { createMockTag } from "~/mock/tag"
import { createEntityEdit } from "~/view/correction/model"
import { renderEditor } from "~/view/entity/test/edit_form"
import { foundReference, mockBaselineEdit } from "~/view/entity/test/editor"
import { getCapturedForm } from "~/view/entity/test/form_mock"
import { EditTagPage } from "~/view/tag/edit"

import { createTagEditor } from "./load"

await vi.hoisted(() => import("~/view/entity/test/form_mock"))

const alternativeName = createMockNamedReference(13)
const relatedTag = foundReference(createMockNamedReference(14))
const tag = createMockTag(12, {
	type: "Genre",
})

describe("tag editor", () => {
	it("opening an existing entity for editing preserves its editable values in the form", async () => {
		expect.hasAssertions()
		const baseline = {
			name: tag.name,
			type: tag.type,
			short_description: tag.short_description,
			description: tag.description,
			alternative_names: [alternativeName.name],
			relations: [{ related_tag_id: relatedTag.id, type: "Inherit" }],
		}
		const edit = mockBaselineEdit(baseline, { tags: [relatedTag] })
		const { data } = createTagEditor(tag.id, undefined).prepare(edit)
		await renderEditor(() => (
			<EditTagPage
				type="edit"
				{...createEntityEdit(tag.id, edit, data)}
			/>
		))
		const expected = {
			description: "",
			data: {
				name: tag.name,
				type: "Genre",
				short_description: tag.short_description,
				description: tag.description,
				alternative_names: [alternativeName.name],
				relations: [{ tag: relatedTag, type: "Inherit" }],
			},
		}
		const input = getInput(getCapturedForm())
		expect(input).toMatchObject(expected)
	})
})
