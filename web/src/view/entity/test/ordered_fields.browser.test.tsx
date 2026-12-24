import { screen, waitFor } from "@solidjs/testing-library"
import { http, HttpResponse } from "msw/http"
import { assert, describe, expect, it } from "vitest"
import { userEvent } from "vitest/browser"

import type { NewTag } from "~/hey-api"
import { createMockEvent } from "~/mock/event"
import { createMockLabel } from "~/mock/label"
import { createMockNamedReference } from "~/mock/reference"
import { createMockTag } from "~/mock/tag"
import { worker } from "~/test/browser"
import { createEntityEdit } from "~/view/correction/model"
import { createEditReferences } from "~/view/entity/references"
import { EditEventPage } from "~/view/event/edit"
import { prepareEventEdit } from "~/view/event/edit/load"
import { EditLabelPage } from "~/view/label/edit"
import { prepareLabelEdit } from "~/view/label/edit/load"
import { EditTagPage } from "~/view/tag/edit"
import { prepareTagEdit } from "~/view/tag/edit/load"

import { renderEditor } from "./edit_form"
import { mockCorrectionEdit } from "./editor"

async function moveFirstItemDownAndSubmit(endpoint: string, data: object) {
	const requests: unknown[] = []
	worker.use(
		http.post(endpoint, async ({ request }) => {
			requests.push(await request.json())
			return HttpResponse.json({
				status: "Ok",
				data: { correction_id: 18, entity_id: 1 },
			})
		}),
	)
	const [down] = screen.getAllByRole("button", { name: "Move item down" })
	assert(down)
	down.focus()
	await userEvent.keyboard("{Enter}")
	await userEvent.click(screen.getByRole("button", { name: "Submit" }))
	await waitFor(() =>
		expect(requests).toStrictEqual([
			{ data, description: "", baseline_snapshot: {} },
		]),
	)
}

describe("corrections that only change the display order", () => {
	it("submits event names in the selected order", async () => {
		expect.hasAssertions()
		const event = createMockEvent(1)
		const basis = {
			name: event.name,
			alternative_names: ["Alpha", "Beta"],
			links: [],
		}
		await renderEditor(() => (
			<EditEventPage
				type="edit"
				{...createEntityEdit(
					event.id,
					mockCorrectionEdit(basis),
					prepareEventEdit(basis),
				)}
			/>
		))

		await moveFirstItemDownAndSubmit("*/api/event/1", {
			...basis,
			alternative_names: ["Beta", "Alpha"],
		})
	})

	it("submits tag names in the selected order", async () => {
		expect.hasAssertions()
		const tag = createMockTag(1)
		const basis: NewTag = {
			name: tag.name,
			type: tag.type,
			alt_names: ["Alpha", "Beta"],
			relations: [{ related_tag_id: 2, type: "Derive" }],
		}
		const edit = mockCorrectionEdit(basis, { tags: [{ id: 2, name: "Blues" }] })
		const initialData = prepareTagEdit(
			basis,
			createEditReferences(edit.references),
		)
		await renderEditor(() => (
			<EditTagPage
				type="edit"
				{...createEntityEdit(tag.id, edit, initialData)}
			/>
		))

		await moveFirstItemDownAndSubmit("*/api/tag/1", {
			...basis,
			alt_names: ["Beta", "Alpha"],
		})
	})

	it("submits label founders in the selected order", async () => {
		expect.hasAssertions()
		const label = createMockLabel(1, {
			founders: [createMockNamedReference(2), createMockNamedReference(3)],
		})
		const basis = {
			name: label.name,
			founders: [2, 3],
			localized_names: [],
			links: [],
		}
		const edit = mockCorrectionEdit(basis, { artists: label.founders })
		const initialData = prepareLabelEdit(
			basis,
			createEditReferences(edit.references),
		)
		await renderEditor(
			() => (
				<EditLabelPage
					type="edit"
					{...createEntityEdit(label.id, edit, initialData)}
				/>
			),
			[],
		)

		await moveFirstItemDownAndSubmit("*/api/label/1", {
			...basis,
			founders: [3, 2],
		})
	})
})
