import { getInput } from "@formisch/solid"
import { screen, waitFor, within } from "@solidjs/testing-library"
import { http, HttpResponse } from "msw/http"
import { assert, describe, expect, it, vi } from "vitest"
import { userEvent } from "vitest/browser"

import type {
	ConflictGroupArtistEditField,
	CorrectionEditReferences,
	NewArtist,
} from "~/hey-api"
import { createMockArtist } from "~/mock/artist"
import { createMockNamedReference } from "~/mock/reference"
import { worker } from "~/test/browser"
import { EditArtistPage } from "~/view/artist/edit"
import { createEntityEdit } from "~/view/correction/model"
import type { CorrectionEdit, OutdatedEdit } from "~/view/correction/model"
import { createEditReferences } from "~/view/entity/references"
import { renderEditor } from "~/view/entity/test/edit_form"
import {
	foundReference,
	mockBaselineEdit,
	mockCorrectionEdit,
	mockEditorReferences,
} from "~/view/entity/test/editor"
import { getCapturedForm } from "~/view/entity/test/form_mock"

import { prepareArtistEdit } from "./load"

await vi.hoisted(() => import("~/view/entity/test/form_mock"))

const language = { id: 1, code: "ja", name: "Japanese" }
const relatedArtist = foundReference(createMockNamedReference(2))
const role = foundReference(createMockNamedReference(3))
const alias = foundReference(createMockNamedReference(4))
const otherArtist = foundReference(createMockNamedReference(5))
const otherRole = foundReference(createMockNamedReference(6))

const artist = createMockArtist(1, {
	artist_type: "Solo",
	text_aliases: ["Another name"],
	start_date: { value: "1990-04-01", precision: "Month" },
	end_date: { value: "2025-01-01", precision: "Year" },
	start_location: { country: "Japan", province: "Kyoto", city: "Uji" },
	current_location: { country: "Germany", province: "Bavaria", city: "Munich" },
	links: ["https://example.com/artist"],
})

async function renderExistingArtist(
	order?: Pick<NewArtist, "aliases" | "text_aliases" | "links" | "memberships">,
	roles: CorrectionEditReferences["roles"] = [role, otherRole],
) {
	const candidate: NewArtist = {
		name: artist.name,
		artist_type: artist.artist_type,
		aliases: [alias.id],
		localized_names: [{ language_id: language.id, name: "アーティスト" }],
		text_aliases: artist.text_aliases,
		dates: { start: artist.start_date, end: artist.end_date },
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
	const edit = mockCorrectionEdit(candidate, {
		artists: [relatedArtist, alias, otherArtist],
		roles,
		languages: [foundReference(language)],
	})
	const initialData = prepareArtistEdit(
		candidate,
		createEditReferences(edit.references),
	)
	await renderEditor(
		() => (
			<EditArtistPage
				type="edit"
				{...createEntityEdit(artist.id, edit, initialData)}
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
				data: { correction_id: 18, entity_id: 1 },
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

async function renderArtistConflict(
	fields: ConflictGroupArtistEditField["fields"],
	changes?: Pick<OutdatedEdit, "proposed_changes" | "upstream_changes">,
) {
	const edit = {
		...mockBaselineEdit({}),
		kind: "Outdated",
		submission: { correction_id: 18, submission_id: 5011n },
		description: "",
		merge: {
			entity_type: "Artist",
			merged: { name: artist.name },
			conflicts: [{ fields }],
		},
		changes: [],
		proposed_changes: changes?.proposed_changes ?? [],
		upstream_changes: changes?.upstream_changes ?? [],
		hasLocalChanges: false,
		onPublishedChanged: vi.fn<(edit: OutdatedEdit) => void>(),
	} satisfies CorrectionEdit
	const data = prepareArtistEdit(
		edit.merge.merged,
		createEditReferences(edit.references),
	)
	await renderEditor(
		() => (
			<EditArtistPage
				type="edit"
				{...createEntityEdit(artist.id, edit, data)}
			/>
		),
		[language],
	)
}

describe("artist editor", () => {
	it.each<ConflictGroupArtistEditField>([
		{ fields: ["artist_type", "memberships"] },
		{ fields: ["memberships", "artist_type"] },
		{ fields: ["memberships"] },
	])("confirms $fields once after the membership field", async ({ fields }) => {
		expect.hasAssertions()
		await renderArtistConflict(fields)
		const preview = screen.getByRole("button", { name: "Preview" })
		expect(preview).toBeDisabled()
		const resolution = screen.getByRole("checkbox", {
			name: /Mark as resolved/u,
		})
		expect(
			screen.getByText("Membership").compareDocumentPosition(resolution),
		).toBe(Node.DOCUMENT_POSITION_FOLLOWING)
		await userEvent.click(resolution)
		expect(preview).toBeEnabled()
	})

	it("shows both text alias changes from the artist snapshot", async () => {
		expect.hasAssertions()
		await renderArtistConflict(["text_aliases"], {
			proposed_changes: [
				{ path: "text_alias", before: [], after: ["My alias"] },
			],
			upstream_changes: [
				{ path: "text_alias", before: [], after: ["Published alias"] },
			],
		})
		await userEvent.click(screen.getByText("Compare changes to Text Aliases"))
		expect(screen.getByText(/"My alias"/u)).toBeVisible()
		expect(screen.getByText(/"Published alias"/u)).toBeVisible()
	})

	it("replaces an invalid membership role in place without offering an already selected role", async () => {
		expect.hasAssertions()
		const requests = captureArtistUpdates()
		const membership = {
			artist_id: relatedArtist.id,
			roles: [17, role.id],
			tenure: [{ join_year: 2010, leave_year: 2020 }],
		}
		const candidate = await renderExistingArtist(
			{ memberships: [membership] },
			[{ kind: "Unresolved", id: 17 }, role],
		)
		worker.use(
			http.get("*/api/credit-role/summary", () =>
				HttpResponse.json({
					status: "Ok",
					data: [role, otherRole].map(({ id, name }) => ({
						id,
						name,
						short_description: "",
					})),
				}),
			),
		)
		expect(screen.getByRole("button", { name: "Submit" })).toBeDisabled()
		await userEvent.click(screen.getByRole("button", { name: "Search Role" }))
		const dialog = within(
			await screen.findByRole("dialog", { name: "Search Role" }),
		)
		await userEvent.fill(
			dialog.getByPlaceholderText("Search..."),
			otherRole.name,
		)
		const replacement = await dialog.findByRole("button", {
			name: otherRole.name,
		})
		expect(dialog.queryByRole("button", { name: role.name })).toBeNull()
		await userEvent.click(replacement)
		await waitFor(() =>
			expect(screen.getByRole("button", { name: "Submit" })).toBeEnabled(),
		)

		await submitArtistUpdate(requests, {
			...candidate,
			memberships: [{ ...membership, roles: [otherRole.id, role.id] }],
		})
	})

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

	it("excludes a rejected alias from search and blocks submission when reset restores it", async () => {
		expect.hasAssertions()
		worker.use(
			http.get("*/api/artist", () =>
				HttpResponse.json({
					status: "Ok",
					data: [alias, otherArtist].map(({ id, name }) => ({
						id,
						name,
						artist_type: "Solo",
					})),
				}),
			),
			http.post("*/api/artist/1", () =>
				HttpResponse.json(
					{
						status: "Err",
						kind: "InvalidReferences",
						references: mockEditorReferences({
							artists: [{ kind: "Unresolved", id: alias.id }],
						}),
					},
					{ status: 400 },
				),
			),
		)
		await renderExistingArtist()
		const submit = screen.getByRole("button", { name: "Submit" })
		const form = submit.closest("form")
		assert(form)
		await userEvent.click(submit)
		const invalidAlias = await screen.findByText("[Invalid artist reference#4]")
		const row = invalidAlias.closest("li")
		assert(row)
		await userEvent.click(within(row).getByRole("button", { name: "Remove" }))
		expect(submit).toBeEnabled()

		const header = screen.getByText("Aliases").parentElement
		assert(header)
		await userEvent.click(within(header).getByRole("button"))
		const dialog = within(
			await screen.findByRole("dialog", { name: "Search Artist" }),
		)
		await userEvent.fill(
			dialog.getByPlaceholderText("Search..."),
			otherArtist.name,
		)
		const replacement = await dialog.findByRole("button", {
			name: otherArtist.name,
		})
		expect(dialog.queryByRole("button", { name: alias.name })).toBeNull()
		await userEvent.click(replacement)
		await userEvent.keyboard("{Escape}")
		await expect(screen.findByText(otherArtist.name)).resolves.toBeVisible()

		form.reset()

		expect(screen.getByText("[Invalid artist reference#4]")).toBeVisible()
		expect(submit).toBeDisabled()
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
			description: "",
			data: {
				name: artist.name,
				artist_type: "Solo",
				localized_names: [
					{ language: foundReference(language), name: "アーティスト" },
				],
				aliases: [alias],
				text_aliases: ["Another name"],
				dates: {
					start: {
						value: new Date("1990-04-01T00:00:00Z"),
						precision: "Month",
					},
					end: {
						value: new Date("2025-01-01T00:00:00Z"),
						precision: "Year",
					},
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
