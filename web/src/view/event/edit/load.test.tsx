import { createForm, getInput } from "@formisch/solid"
import { describe, expect, it, vi } from "vitest"

import { NewEventCorrection } from "~/domain/event"
import type { NewEvent } from "~/hey-api"
import { createEntityEdit } from "~/view/correction/model"
import type { OutdatedEdit } from "~/view/correction/model"
import { mockEditorReferences } from "~/view/entity/test/editor"

import { createEventEditor } from "./load"

describe("event form initialization", () => {
	it("opens a pending correction with the proposed event and description", () => {
		const candidate: NewEvent = {
			name: "Convention",
			short_description: "Touhou convention",
			description: "Annual Touhou convention",
			dates: {
				start: { value: "2023-05-01", precision: "Day" },
				end: { value: "2023-05-03", precision: "Day" },
			},
			alternative_names: ["First", "Second"],
			location: {
				country: "Japan",
				province: null,
				city: "Tokyo",
			},
			links: ["https://example.com/events/1"],
		}
		const edit = {
			kind: "Edit" as const,
			baseline_snapshot: { name: "Published" },
			references: mockEditorReferences(),
			initial: candidate,
			description: "Revised dates",
			submission: { correction_id: 18, submission_id: 5011n },
		}
		const { data } = createEventEditor(1, 18).prepare(edit)
		const form = createForm({
			schema: NewEventCorrection,
			initialInput: createEntityEdit(
				1,
				{
					...edit,
					onPublishedChanged: vi.fn<(edit: OutdatedEdit) => void>(),
					hasLocalChanges: false,
				},
				data,
			).initialInput,
		})
		const result = getInput(form)

		expect(result).toStrictEqual({
			description: "Revised dates",
			data: {
				...candidate,
				dates: {
					start: {
						value: new Date("2023-05-01T00:00:00Z"),
						precision: "Day",
					},
					end: {
						value: new Date("2023-05-03T00:00:00Z"),
						precision: "Day",
					},
				},
			},
		})
	})
})
