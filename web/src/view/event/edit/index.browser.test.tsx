import { screen, waitFor, within } from "@solidjs/testing-library"
import { http, HttpResponse } from "msw/http"
import * as v from "valibot"
import { describe, expect, it, vi } from "vitest"
import { userEvent } from "vitest/browser"

import type { NewEvent } from "~/hey-api"
import { vCreateEventBody } from "~/hey-api/valibot.gen"
import { worker } from "~/test/browser"
import { createEntityEdit } from "~/view/correction/model"
import type { OutdatedEdit } from "~/view/correction/model"
import { renderEditor } from "~/view/entity/test/edit_form"
import { mockEditorReferences } from "~/view/entity/test/editor"
import { EditEventPage } from "~/view/event/edit"

import { createEventEditor } from "./load"

async function renderNewEvent() {
	const submissions: NewEvent[] = []
	worker.use(
		http.post("*/api/event", async ({ request }) => {
			const body = v.parse(vCreateEventBody, await request.json())
			submissions.push(body.data)
			return HttpResponse.json({
				status: "Ok",
				data: { correction_id: 18, entity_id: 1 },
			})
		}),
	)
	await renderEditor(() => <EditEventPage type="new" />)
	await userEvent.fill(
		screen.getByRole("textbox", { name: "Name" }),
		"Convention",
	)
	return submissions
}

describe("event editor", () => {
	it("requires a start before the end and submits the corrected dates together", async () => {
		expect.hasAssertions()
		const submissions = await renderNewEvent()
		const startYear = within(
			screen.getByRole("group", { name: "Start date" }),
		).getByPlaceholderText("Year")
		const endYear = within(
			screen.getByRole("group", { name: "End date" }),
		).getByPlaceholderText("Year")
		const submit = screen.getByRole("button", { name: "Submit" })
		await userEvent.fill(endYear, "2024")
		await userEvent.click(submit)
		await waitFor(() => expect(startYear).toBeInvalid())

		await userEvent.fill(startYear, "2024")
		await userEvent.click(submit)
		await waitFor(() => expect(endYear).toBeInvalid())
		expect(submissions).toHaveLength(0)

		await userEvent.fill(startYear, "2023")
		await userEvent.click(submit)
		await waitFor(() =>
			expect(submissions.map((event) => event.dates)).toStrictEqual([
				{
					start: { value: "2023-01-01", precision: "Year" },
					end: { value: "2024-01-01", precision: "Year" },
				},
			]),
		)
	})

	it("resolves a date conflict once and previews clearing the entire period", async () => {
		expect.hasAssertions()
		const before = {
			start: { value: "2023-05-01", precision: "Month" },
			end: { value: "2024-02-03", precision: "Day" },
		}
		const edit = {
			kind: "Outdated",
			submission: { correction_id: 18, submission_id: 5011n },
			description: "",
			references: mockEditorReferences(),
			baseline_snapshot: { name: "Convention", dates: before },
			merge: {
				entity_type: "Event",
				merged: { name: "Convention" },
				conflicts: [{ fields: ["dates"] }],
			},
			changes: [],
			proposed_changes: [],
			upstream_changes: [],
		} satisfies OutdatedEdit
		const { data } = createEventEditor(1, 18).prepare(edit)
		const form = createEntityEdit(
			1,
			{
				...edit,
				hasLocalChanges: false,
				onPublishedChanged: vi.fn<(edit: OutdatedEdit) => void>(),
			},
			data,
		)
		const requests: unknown[] = []
		worker.use(
			http.post(
				"*/api/correction/edit/event/1/preview",
				async ({ request }) => {
					requests.push(await request.json())
					return HttpResponse.json({
						status: "Ok",
						data: [{ path: "dates", before, after: null }],
					})
				},
			),
		)
		await renderEditor(() => (
			<EditEventPage
				type="edit"
				{...form}
			/>
		))

		const preview = screen.getByRole("button", { name: "Preview" })
		expect(preview).toBeDisabled()
		await userEvent.click(
			screen.getByRole("checkbox", { name: "Mark as resolved: Event dates" }),
		)
		await userEvent.click(preview)
		const dialog = within(await screen.findByRole("dialog"))
		expect(dialog.getByText("2023-05 – 2024-02-03")).toBeVisible()
		expect(dialog.getByText("None")).toBeVisible()
		expect(requests).toStrictEqual([
			{
				correction_id: 18,
				submission_id: 5011,
				baseline_snapshot: edit.baseline_snapshot,
				description: "",
				data: {
					name: "Convention",
					dates: null,
					alternative_names: [],
					links: [],
				},
			},
		])
	})

	it("rejects a blank province until it is cleared and trims the submitted city", async () => {
		expect.hasAssertions()
		const submissions = await renderNewEvent()
		const province = screen.getByPlaceholderText("Province")
		const submit = screen.getByRole("button", { name: "Submit" })
		await userEvent.fill(
			screen.getByPlaceholderText("City"),
			"\u0085San Francisco\u3000",
		)
		await userEvent.fill(province, "   ")
		await userEvent.click(submit)
		await waitFor(() => expect(province).toBeInvalid())
		expect(submissions).toHaveLength(0)

		await userEvent.fill(province, "")
		await waitFor(() => expect(province).toBeValid())
		await userEvent.click(submit)
		await waitFor(() =>
			expect(submissions.map((event) => event.location)).toStrictEqual([
				{ city: "San Francisco" },
			]),
		)
	})
})
