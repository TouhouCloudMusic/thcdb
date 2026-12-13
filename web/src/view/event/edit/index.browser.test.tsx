import { screen, waitFor } from "@solidjs/testing-library"
import { http, HttpResponse } from "msw/http"
import * as v from "valibot"
import { describe, expect, it } from "vitest"
import { userEvent } from "vitest/browser"

import type { NewEvent } from "~/hey-api"
import { vCreateEventBody } from "~/hey-api/valibot.gen"
import { worker } from "~/test/browser"
import { renderEditor } from "~/view/entity/test/edit_form"
import { EditEventPage } from "~/view/event/edit"

describe("event editor", () => {
	it("rejects a blank province until it is cleared and trims the submitted city", async () => {
		expect.hasAssertions()
		const locations: NewEvent["location"][] = []
		worker.use(
			http.post("*/api/event", async ({ request }) => {
				const body = v.parse(vCreateEventBody, await request.json())
				locations.push(body.data.location)
				return HttpResponse.json({
					status: "Ok",
					data: { kind: "Submitted", correction_id: 18, entity_id: 1 },
				})
			}),
		)
		await renderEditor(() => <EditEventPage type="new" />)
		await userEvent.fill(
			screen.getByRole("textbox", { name: "Name" }),
			"Convention",
		)
		const province = screen.getByPlaceholderText("Province")
		const submit = screen.getByRole("button", { name: "Submit" })
		await userEvent.fill(
			screen.getByPlaceholderText("City"),
			"\u0085San Francisco\u3000",
		)
		await userEvent.fill(province, "   ")
		await userEvent.click(submit)
		await waitFor(() => expect(province).toBeInvalid())
		expect(locations).toHaveLength(0)

		await userEvent.fill(province, "")
		await waitFor(() => expect(province).toBeValid())
		await userEvent.click(submit)
		await waitFor(() =>
			expect(locations).toStrictEqual([{ city: "San Francisco" }]),
		)
	})
})
