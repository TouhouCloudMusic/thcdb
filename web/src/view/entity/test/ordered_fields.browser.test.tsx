import { screen, waitFor } from "@solidjs/testing-library"
import { http, HttpResponse } from "msw/http"
import { assert, describe, expect, it } from "vitest"
import { userEvent } from "vitest/browser"

import type { CorrectionEditData } from "~/hey-api"
import { createMockEvent } from "~/mock/event"
import { createMockLabel } from "~/mock/label"
import { createMockNamedReference } from "~/mock/reference"
import { createMockTag } from "~/mock/tag"
import { worker } from "~/test/browser"
import type { CorrectionEditor } from "~/view/correction/editor"
import { createEntityEdit } from "~/view/correction/model"
import { EditEventPage } from "~/view/event/edit"
import { createEventEditor } from "~/view/event/edit/load"
import { EditLabelPage } from "~/view/label/edit"
import { createLabelEditor } from "~/view/label/edit/load"
import { EditTagPage } from "~/view/tag/edit"
import { createTagEditor } from "~/view/tag/edit/load"

import { renderEditor } from "./edit_form"
import { foundReference, mockBaselineEdit } from "./editor"

async function loadNewEdit<Data>(
	editor: CorrectionEditor<Data>,
	response: CorrectionEditData,
) {
	worker.use(
		http.get("*/api/correction/edit/:entity/:id", () =>
			HttpResponse.json({ status: "Ok", data: response }),
		),
	)
	const result = await editor.load(new AbortController().signal)
	assert(result.kind === "Ready")
	const { edit, data } = editor.prepare(result.edit)
	assert(edit.kind === "New")
	return createEntityEdit(editor.entityId, edit, data)
}

async function moveFirstItemDownAndSubmit(
	endpoint: string,
	data: object,
	baseline_snapshot: object,
) {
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
			{ data, description: "", baseline_snapshot },
		]),
	)
}

describe("corrections that only change the display order", () => {
	it("submits event names in the selected order", async () => {
		expect.hasAssertions()
		const event = createMockEvent(1)
		const basis = {
			name: event.name,
			description: "Annual convention",
			short_description: "Convention",
			dates: null,
			alternative_names: ["Alpha", "Beta"],
			links: [],
		}
		const baseline = { ...basis, location: null }
		const form = await loadNewEdit(
			createEventEditor(event.id, undefined),
			mockBaselineEdit(baseline),
		)
		await renderEditor(() => (
			<EditEventPage
				type="edit"
				{...form}
			/>
		))

		await moveFirstItemDownAndSubmit(
			"*/api/event/1",
			{
				...basis,
				alternative_names: ["Beta", "Alpha"],
			},
			baseline,
		)
	})

	it("submits tag names in the selected order", async () => {
		expect.hasAssertions()
		const tag = createMockTag(1)
		const basis = {
			name: tag.name,
			type: tag.type,
			short_description: tag.short_description,
			description: tag.description,
			relations: [{ related_tag_id: 2, type: "Derive" }],
		}
		const baseline = { ...basis, alternative_names: ["Alpha", "Beta"] }
		const edit = mockBaselineEdit(baseline, {
			tags: [{ kind: "Resolved", id: 2, name: "Blues" }],
		})
		const form = await loadNewEdit(createTagEditor(tag.id, undefined), edit)
		await renderEditor(() => (
			<EditTagPage
				type="edit"
				{...form}
			/>
		))

		await moveFirstItemDownAndSubmit(
			"*/api/tag/1",
			{
				...basis,
				alternative_names: ["Beta", "Alpha"],
			},
			baseline,
		)
	})

	it("submits label founders in the selected order", async () => {
		expect.hasAssertions()
		const label = createMockLabel(1, {
			founders: [createMockNamedReference(2), createMockNamedReference(3)],
		})
		const basis = {
			name: label.name,
			dates: { end: { value: "2023-01-01", precision: "Year" as const } },
			founders: [2, 3],
			localized_names: [],
			links: [],
		}
		const baseline = { ...basis, dates: { start: null, ...basis.dates } }
		const edit = mockBaselineEdit(baseline, {
			artists: label.founders.map(foundReference),
		})
		const form = await loadNewEdit(createLabelEditor(label.id, undefined), edit)
		await renderEditor(
			() => (
				<EditLabelPage
					type="edit"
					{...form}
				/>
			),
			[],
		)

		await moveFirstItemDownAndSubmit(
			"*/api/label/1",
			{
				...basis,
				founders: [3, 2],
			},
			baseline,
		)
	})
})
