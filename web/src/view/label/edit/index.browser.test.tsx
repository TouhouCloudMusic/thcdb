import { getInput } from "@formisch/solid"
import { describe, expect, it, vi } from "vitest"

import type { NewLabel } from "~/hey-api"
import { createMockLabel } from "~/mock/label"
import { createMockNamedReference } from "~/mock/reference"
import { renderEditor } from "~/view/entity/test/edit_form"
import {
	mockCorrectionEdit,
	mockEditorReferences,
} from "~/view/entity/test/editor"
import { getCapturedForm } from "~/view/entity/test/form_mock"
import { EditLabelPage } from "~/view/label/edit"

import { prepareLabelEdit } from "./hook/init"

await vi.hoisted(() => import("~/view/entity/test/form_mock"))

const language = { id: 1, code: "ja", name: "Japanese" }
const founder = createMockNamedReference(2)

const label = createMockLabel(9, {
	localized_names: [{ language, name: "レーベル" }],
	founded_date: { value: "2000-01-01", precision: "Year" },
	dissolved_date: { value: "2025-06-01", precision: "Month" },
	founders: [founder],
	links: ["https://example.com/label"],
})

describe("label editor", () => {
	it("opening an existing entity for editing preserves its editable values in the form", async () => {
		expect.hasAssertions()
		const candidate: NewLabel = {
			name: label.name,
			localized_names: [{ language_id: language.id, name: "レーベル" }],
			founded_date: label.founded_date,
			dissolved_date: label.dissolved_date,
			founders: [founder.id],
			links: label.links,
		}
		const initialData = await prepareLabelEdit(
			candidate,
			label,
			mockEditorReferences([language]),
		)
		await renderEditor(
			() => (
				<EditLabelPage
					type="edit"
					entity={label}
					edit={mockCorrectionEdit(candidate)}
					initialData={initialData}
				/>
			),
			[language],
		)

		const expected = {
			type: "Update",
			description: "",
			data: {
				name: label.name,
				localized_names: [{ language, name: "レーベル" }],
				founded_date: {
					value: new Date("2000-01-01T00:00:00Z"),
					precision: "Year",
				},
				dissolved_date: {
					value: new Date("2025-06-01T00:00:00Z"),
					precision: "Month",
				},
				founders: [founder],
				links: ["https://example.com/label"],
			},
		}
		const input = getInput(getCapturedForm())

		expect(input).toStrictEqual(expected)
	})
})
