import { getInput } from "@formisch/solid"
import { describe, expect, it, vi } from "vitest"

import type { NewLabel } from "~/hey-api"
import { createMockLabel } from "~/mock/label"
import { createMockNamedReference } from "~/mock/reference"
import { createEntityEdit } from "~/view/correction/model"
import { renderEditor } from "~/view/entity/test/edit_form"
import { foundReference, mockBaselineEdit } from "~/view/entity/test/editor"
import { getCapturedForm } from "~/view/entity/test/form_mock"
import { EditLabelPage } from "~/view/label/edit"

import { createLabelEditor } from "./load"

await vi.hoisted(() => import("~/view/entity/test/form_mock"))

const language = { id: 1, code: "ja", name: "Japanese" }
const founder = foundReference(createMockNamedReference(2))

const label = createMockLabel(9, {
	founded_date: { value: "2000-01-01", precision: "Year" },
	dissolved_date: { value: "2025-06-01", precision: "Month" },
	links: ["https://example.com/label"],
})

describe("label editor", () => {
	it("opening an existing entity for editing preserves its editable values in the form", async () => {
		expect.hasAssertions()
		const candidate: NewLabel = {
			name: label.name,
			search_terms: ["Alternate label name"],
			localized_names: [{ language_id: language.id, name: "レーベル" }],
			dates: { start: label.founded_date, end: label.dissolved_date },
			founders: [founder.id],
			links: label.links,
		}
		const edit = mockBaselineEdit(candidate, {
			artists: [founder],
			languages: [foundReference(language)],
		})
		const { data } = createLabelEditor(label.id, undefined).prepare(edit)
		await renderEditor(
			() => (
				<EditLabelPage
					type="edit"
					{...createEntityEdit(label.id, edit, data)}
				/>
			),
			[language],
		)

		const expected = {
			description: "",
			data: {
				name: label.name,
				localized_names: [
					{ language: foundReference(language), name: "レーベル" },
				],
				dates: {
					start: {
						value: new Date("2000-01-01T00:00:00Z"),
						precision: "Year",
					},
					end: {
						value: new Date("2025-06-01T00:00:00Z"),
						precision: "Month",
					},
				},
				search_terms: ["Alternate label name"],
				founders: [founder],
				links: ["https://example.com/label"],
			},
		}
		const input = getInput(getCapturedForm())

		expect(input).toStrictEqual(expected)
	})
})
