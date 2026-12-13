import { getInput } from "@formisch/solid"
import { screen, waitFor, within } from "@solidjs/testing-library"
import { http, HttpResponse } from "msw/http"
import { assert, describe, expect, it, vi } from "vitest"
import { userEvent } from "vitest/browser"

import type { NewArtist } from "~/hey-api"
import { createMockArtist } from "~/mock/artist"
import { createMockNamedReference } from "~/mock/reference"
import { worker } from "~/test/browser"
import { EditArtistPage } from "~/view/artist/edit"
import { renderEditor } from "~/view/entity/test/edit_form"
import {
	mockCorrectionEdit,
	mockEditorReferences,
} from "~/view/entity/test/editor"
import { getCapturedForm } from "~/view/entity/test/form_mock"

import { prepareArtistEdit } from "./hook/useFormInitialValues"

await vi.hoisted(() => import("~/view/entity/test/form_mock"))

const language = { id: 1, code: "ja", name: "Japanese" }
const relatedArtist = createMockNamedReference(2)
const role = createMockNamedReference(3)
const alias = createMockNamedReference(4)
const otherArtist = createMockNamedReference(5)
const otherRole = createMockNamedReference(6)

const artist = createMockArtist(1, {
	artist_type: "Solo",
	localized_names: [{ language, name: "アーティスト" }],
	aliases: [alias],
	text_aliases: ["Another name"],
	start_date: { value: "1990-04-01", precision: "Month" },
	end_date: { value: "2025-01-01", precision: "Year" },
	start_location: { country: "Japan", province: "Kyoto", city: "Uji" },
	current_location: { country: "Germany", province: "Bavaria", city: "Munich" },
	memberships: [
		{
			artist: relatedArtist,
			roles: [role],
			tenure: [{ join_year: 2010, leave_year: 2020 }],
		},
		{ artist: otherArtist, roles: [otherRole] },
	],
	links: ["https://example.com/artist"],
})

async function renderExistingArtist(
	order?: Pick<NewArtist, "aliases" | "text_aliases" | "links" | "memberships">,
) {
	const candidate: NewArtist = {
		name: artist.name,
		artist_type: artist.artist_type,
		aliases: [alias.id],
		localized_names: [{ language_id: language.id, name: "アーティスト" }],
		text_aliases: artist.text_aliases,
		start_date: artist.start_date,
		end_date: artist.end_date,
		start_location: artist.start_location,
		current_location: artist.current_location,
		links: artist.links,
		memberships: [
			{
				artist_id: relatedArtist.id,
				roles: [role.id],
				tenure: [{ join_year: 2010, leave_year: 2020 }],
			},
		],
		...order,
	}
	const initialData = await prepareArtistEdit(
		candidate,
		artist,
		mockEditorReferences([language]),
	)
	await renderEditor(
		() => (
			<EditArtistPage
				type="edit"
				entity={artist}
				edit={mockCorrectionEdit(candidate)}
				initialData={initialData}
			/>
		),
		[language],
	)
	return candidate
}

function captureArtistUpdates() {
	const requests: unknown[] = []
	worker.use(
		http.post("*/api/artist/1", async ({ request }) => {
			requests.push(await request.json())
			return HttpResponse.json({
				status: "Ok",
				data: { kind: "Submitted", correction_id: 18, entity_id: 1 },
			})
		}),
	)
	return requests
}

async function submitArtistUpdate(requests: unknown[], expected: NewArtist) {
	await userEvent.click(screen.getByRole("button", { name: "Submit" }))
	await waitFor(() =>
		expect(requests).toStrictEqual([
			{ data: expected, description: "", baseline_snapshot: {} },
		]),
	)
}

describe("artist editor", () => {
	it("submits memberships and their roles in the selected order with each membership's original periods", async () => {
		expect.hasAssertions()
		const requests = captureArtistUpdates()
		const first = {
			artist_id: relatedArtist.id,
			roles: [role.id, otherRole.id],
			tenure: [{ join_year: 2010, leave_year: 2020 }],
		}
		const second = {
			artist_id: otherArtist.id,
			roles: [],
			tenure: [],
		}
		const candidate = await renderExistingArtist({
			memberships: [first, second],
		})
		const header = screen.getByText(relatedArtist.name).parentElement
		assert(header)
		await userEvent.click(
			within(header).getByRole("button", { name: "Move item down" }),
		)
		const badge = screen.getByText(otherRole.name).closest("li")
		assert(badge)
		await userEvent.click(
			within(badge).getByRole("button", { name: "Move item up" }),
		)

		await submitArtistUpdate(requests, {
			...candidate,
			memberships: [second, { ...first, roles: [otherRole.id, role.id] }],
		})
	})

	it("submits reordered aliases and links without changing any other artist fields", async () => {
		expect.hasAssertions()
		const requests = captureArtistUpdates()
		const candidate = await renderExistingArtist({
			aliases: [alias.id, relatedArtist.id],
			text_aliases: ["First name", "Second name"],
			links: ["https://example.com/a", "https://example.com/b"],
		})
		const aliasRow = screen.getByText(alias.name).closest("li")
		const nameRow = screen.getByDisplayValue("Second name").closest("li")
		const linkRow = screen
			.getByDisplayValue("https://example.com/a")
			.closest("li")
		assert(aliasRow && nameRow && linkRow)
		expect(
			within(aliasRow).getByRole("button", { name: "Move item up" }),
		).toBeDisabled()
		await userEvent.click(
			within(aliasRow).getByRole("button", { name: "Move item down" }),
		)
		expect(
			within(aliasRow).getByRole("button", { name: "Move item down" }),
		).toBeDisabled()
		await userEvent.click(
			within(nameRow).getByRole("button", { name: "Move item up" }),
		)
		await userEvent.click(
			within(linkRow).getByRole("button", { name: "Move item down" }),
		)

		await submitArtistUpdate(requests, {
			...candidate,
			aliases: [relatedArtist.id, alias.id],
			text_aliases: ["Second name", "First name"],
			links: ["https://example.com/b", "https://example.com/a"],
		})
	})

	it("rejects blank fields, then clears the start location and trims the current city", async () => {
		expect.hasAssertions()
		const requests = captureArtistUpdates()
		const candidate = await renderExistingArtist()
		const country = screen.getByDisplayValue("Japan")
		const province = screen.getByDisplayValue("Bavaria")
		const submit = screen.getByRole("button", { name: "Submit" })
		await userEvent.fill(country, "  ")
		await userEvent.fill(province, "\u3000")
		await userEvent.click(submit)
		await waitFor(() => expect(country).toBeInvalid())
		expect(province).toBeInvalid()
		expect(requests).toHaveLength(0)

		await userEvent.fill(country, "")
		await userEvent.fill(screen.getByDisplayValue("Kyoto"), "")
		await userEvent.fill(screen.getByDisplayValue("Uji"), "")
		await userEvent.fill(screen.getByDisplayValue("Germany"), "")
		await userEvent.fill(province, "")
		await userEvent.fill(screen.getByDisplayValue("Munich"), "  Berlin  ")

		const data = { ...candidate, current_location: { city: "Berlin" } }
		delete data.start_location
		await submitArtistUpdate(requests, data)
	})

	it("switching to Unknown submits no memberships even if a hidden year is invalid", async () => {
		expect.hasAssertions()
		const requests = captureArtistUpdates()
		const candidate = await renderExistingArtist()
		await userEvent.fill(screen.getByPlaceholderText("Join year"), "2010.5")
		await userEvent.click(screen.getByRole("button", { name: /Artist Type/u }))
		await userEvent.click(
			await screen.findByRole("option", { name: "Unknown" }),
		)
		expect(screen.queryByText(relatedArtist.name)).toBeNull()
		const header = screen.getByText("Membership").parentElement
		assert(header)
		expect(within(header).getByRole("button")).toBeDisabled()

		await submitArtistUpdate(requests, {
			...candidate,
			artist_type: "Unknown",
			memberships: [],
		})
	})

	it("resetting the form restores the artist type and memberships together", async () => {
		expect.hasAssertions()
		await renderExistingArtist()
		const selector = screen.getByRole("button", { name: /Artist Type/u })
		const form = selector.closest("form")
		assert(form)
		await userEvent.click(selector)
		await userEvent.click(await screen.findByRole("option", { name: "Group" }))
		expect(screen.queryByText(relatedArtist.name)).toBeNull()

		form.reset()

		expect(selector).toHaveTextContent("Solo Artist")
		expect(screen.getByText(relatedArtist.name)).toBeVisible()
		expect(getCapturedForm().isDirty).toBe(false)
	})

	it("opening an existing entity for editing preserves its editable values in the form", async () => {
		expect.hasAssertions()
		await renderExistingArtist()
		const expected = {
			type: "Update",
			description: "",
			data: {
				name: artist.name,
				artist_type: "Solo",
				localized_names: [{ language, name: "アーティスト" }],
				aliases: [alias],
				text_aliases: ["Another name"],
				start_date: {
					value: new Date("1990-04-01T00:00:00Z"),
					precision: "Month",
				},
				end_date: {
					value: new Date("2025-01-01T00:00:00Z"),
					precision: "Year",
				},
				start_location: { country: "Japan", province: "Kyoto", city: "Uji" },
				current_location: {
					country: "Germany",
					province: "Bavaria",
					city: "Munich",
				},
				memberships: [
					{
						artist: relatedArtist,
						roles: [role],
						tenure: [{ join_year: 2010, leave_year: 2020 }],
					},
				],
				links: ["https://example.com/artist"],
			},
		}
		const input = getInput(getCapturedForm())

		expect(input).toStrictEqual(expected)
	})
})
