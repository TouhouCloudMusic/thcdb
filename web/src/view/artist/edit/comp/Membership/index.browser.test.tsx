import { getInput, move } from "@formisch/solid"
import {
	cleanup,
	render,
	screen,
	waitFor,
	within,
} from "@solidjs/testing-library"
import { QueryClient, QueryClientProvider } from "@tanstack/solid-query"
import { http, HttpResponse } from "msw/http"
import { afterEach, assert, beforeEach, describe, expect, it } from "vitest"
import { userEvent } from "vitest/browser"

import type { CreditRoleRef, SimpleArtist } from "~/hey-api"
import { createMockNamedReference } from "~/mock/reference"
import { I18NProvider } from "~/state/i18n"
import { loadLocale } from "~/state/i18n/runtime"
import { worker } from "~/test/browser"

import { ArtistFormMembership } from "."
import { ArtistFormProvider, createArtistFormController } from "../../context"
import type { ArtistFormController } from "../../context"
import { ArtistFormArtistTypeField } from "../ArtistType"

const queryClients: QueryClient[] = []
const selectedArtist = createMockNamedReference(4)
const selectedRoles = {
	first: createMockNamedReference(14),
	second: createMockNamedReference(15),
}

type TestMembership = {
	artist: SimpleArtist
	roles: [CreditRoleRef]
	tenure: { join_year: number; leave_year: number }[]
}

function createMembership(id: number, joinYear: number, leaveYear: number) {
	return {
		artist: createMockNamedReference(id),
		roles: [createMockNamedReference(id + 10)],
		tenure: [{ join_year: joinYear, leave_year: leaveYear }],
	} satisfies TestMembership
}

function renderMemberships(memberships: TestMembership[]) {
	const queryClient = new QueryClient({
		defaultOptions: { queries: { retry: false } },
	})
	queryClients.push(queryClient)
	let controller: ArtistFormController | undefined
	const rendered = render(() => {
		controller = createArtistFormController({
			artistId: 100,
			initialInput: {
				data: {
					artist_type: "Solo",
					memberships,
				},
			},
		})
		return (
			<QueryClientProvider client={queryClient}>
				<I18NProvider initialLocale="en">
					<ArtistFormProvider value={controller}>
						<ArtistFormArtistTypeField />
						<ArtistFormMembership />
					</ArtistFormProvider>
				</I18NProvider>
			</QueryClientProvider>
		)
	})
	assert(controller)

	const header = within(rendered.container).getByText(
		"Membership",
	).parentElement
	assert(header)
	const list = header.parentElement?.querySelector("ul")
	assert(list)
	const rowFor = (artistName: string) => {
		const row = within(list).getByText(artistName).closest("li")
		assert(row)
		return row
	}

	return {
		form: controller.formStore,
		reset: controller.reset,
		header,
		list,
		rowFor,
	}
}

async function addMembership(
	header: HTMLElement,
	artist: SimpleArtist,
	artistType: "Solo" | "Multiple",
) {
	worker.use(
		http.get("*/api/artist", () =>
			HttpResponse.json({
				status: "Ok",
				data: [{ ...artist, artist_type: artistType }],
			}),
		),
	)
	await userEvent.click(within(header).getByRole("button"))
	const dialog = await screen.findByRole("dialog", { name: "Search Artist" })
	await userEvent.fill(
		within(dialog).getByPlaceholderText("Search..."),
		artist.name,
	)
	await userEvent.click(
		await within(dialog).findByRole("button", { name: artist.name }),
	)
	within(dialog).getByPlaceholderText("Search...").focus()
	await userEvent.keyboard("{Escape}")
	await waitFor(() => expect(dialog).not.toBeInTheDocument())
}

async function addRole(row: HTMLElement, role: CreditRoleRef) {
	worker.use(
		http.get("*/api/credit-role/summary", () =>
			HttpResponse.json({
				status: "Ok",
				data: [{ ...role, short_description: "" }],
			}),
		),
	)
	await userEvent.fill(
		within(row).getByPlaceholderText("Search roles..."),
		role.name,
	)
	await userEvent.click(await screen.findByRole("option", { name: role.name }))
	await userEvent.fill(within(row).getByPlaceholderText("Search roles..."), "")
}

function tenureYears(row: HTMLElement) {
	return within(row)
		.getAllByRole<HTMLInputElement>("spinbutton")
		.map((input) => input.value)
}

async function chooseArtistType(option: string) {
	await userEvent.click(screen.getByRole("button", { name: /Artist Type/u }))
	await userEvent.click(await screen.findByRole("option", { name: option }))
}

describe("artist memberships", () => {
	beforeEach(() => loadLocale("en"))

	afterEach(() => {
		cleanup()
		for (const queryClient of queryClients) queryClient.clear()
		queryClients.length = 0
	})

	it("switching from solo artist to group changes the search from groups to solo artists", async () => {
		expect.hasAssertions()
		const { header } = renderMemberships([])
		const filters: string[][] = []
		worker.use(
			http.get("*/api/artist", ({ request }) => {
				filters.push(new URL(request.url).searchParams.getAll("artist_type"))
				return HttpResponse.json({
					status: "Ok",
					data: [
						{ id: 1, name: "Example group", artist_type: "Multiple" },
						{ id: 2, name: "Example member", artist_type: "Solo" },
						{ id: 3, name: "Example unknown", artist_type: "Unknown" },
					],
				})
			}),
		)
		const trigger = within(header).getByRole("button")
		await userEvent.click(trigger)
		const dialog = await screen.findByRole("dialog", { name: "Search Artist" })
		await userEvent.fill(
			within(dialog).getByPlaceholderText("Search..."),
			"Example",
		)
		await within(dialog).findByRole("button", { name: "Example group" })
		expect(within(dialog).getAllByRole("listitem")).toHaveLength(1)
		expect(filters).toStrictEqual([["Multiple"]])
		await userEvent.keyboard("{Escape}")
		await waitFor(() => expect(dialog).not.toBeInTheDocument())

		await chooseArtistType("Group")
		await userEvent.click(trigger)
		const reopened = await screen.findByRole("dialog", {
			name: "Search Artist",
		})
		await within(reopened).findByRole("button", { name: "Example member" })
		expect(within(reopened).getAllByRole("listitem")).toHaveLength(1)
		await waitFor(() => expect(filters).toStrictEqual([["Multiple"], ["Solo"]]))
	})

	it("switching artist types restores membership drafts and clears the role search", async () => {
		expect.hasAssertions()
		const original = createMembership(1, 2001, 2009)
		const { header, list, rowFor } = renderMemberships([original])
		await userEvent.fill(
			within(rowFor(original.artist.name)).getByPlaceholderText("Leave year"),
			"",
		)

		await chooseArtistType("Group")
		await addMembership(header, selectedArtist, "Solo")
		await addRole(rowFor(selectedArtist.name), selectedRoles.first)
		const member = within(rowFor(selectedArtist.name))
		await userEvent.click(
			member.getByRole("button", { name: "Add membership period" }),
		)
		await userEvent.fill(member.getByPlaceholderText("Join year"), "2024")

		await chooseArtistType("Solo Artist")
		const group = within(rowFor(original.artist.name))
		expect(group.getByText(original.roles[0].name)).toBeVisible()
		expect(tenureYears(list)).toStrictEqual(["2001", ""])
		await userEvent.fill(group.getByPlaceholderText("Search roles..."), "Vocal")

		await chooseArtistType("Group")
		const restored = within(rowFor(selectedArtist.name))
		expect(restored.getByText(selectedRoles.first.name)).toBeVisible()
		expect(tenureYears(list)).toStrictEqual(["2024", ""])
		expect(restored.getByPlaceholderText("Search roles...")).toHaveValue("")
	})

	it("keeps a changed membership order marked as unsaved after switching artist types", async () => {
		expect.hasAssertions()
		const first = createMembership(1, 2001, 2009)
		const second = createMembership(2, 2010, 2020)
		const { form } = renderMemberships([first, second])
		move(form, { path: ["data", "memberships"], from: 0, to: 1 })

		await chooseArtistType("Group")
		await chooseArtistType("Solo Artist")

		expect(getInput(form, { path: ["data", "memberships"] })).toMatchObject([
			second,
			first,
		])
		expect(form.isDirty).toBe(true)
	})

	it("replacing a membership with another artist clears the previous roles and tenure", async () => {
		expect.hasAssertions()
		const original = createMembership(1, 2001, 2009)
		const { form, header, rowFor } = renderMemberships([original])
		await userEvent.click(
			within(rowFor(original.artist.name)).getByRole("button", {
				name: "Remove",
			}),
		)
		await addMembership(header, selectedArtist, "Multiple")
		const memberships = getInput(form, { path: ["data", "memberships"] })
		expect(memberships).toMatchObject([
			{ artist: selectedArtist, roles: [], tenure: [] },
		])
	})

	it("selecting a role updates only the chosen group membership", async () => {
		expect.hasAssertions()
		const existing = createMembership(1, 2001, 2009)
		const { form, header, rowFor } = renderMemberships([existing])
		await addMembership(header, selectedArtist, "Multiple")
		await addRole(rowFor(selectedArtist.name), selectedRoles.first)
		expect(
			within(rowFor(existing.artist.name)).getByText(existing.roles[0].name),
		).toBeVisible()
		expect(
			within(rowFor(selectedArtist.name)).getByText(selectedRoles.first.name),
		).toBeVisible()
		expect(getInput(form, { path: ["data", "memberships"] })).toMatchObject([
			existing,
			{
				artist: selectedArtist,
				roles: [selectedRoles.first],
				tenure: [],
			},
		])
	})

	it("removing a membership preserves the other memberships' roles and tenure", async () => {
		expect.hasAssertions()
		const first = createMembership(1, 2001, 2009)
		const second = createMembership(2, 2010, 2020)
		const third = createMembership(99, 2017, 2021)
		third.tenure.push({ join_year: 2022, leave_year: 2023 })
		const { form, rowFor } = renderMemberships([first, second, third])

		await userEvent.click(
			within(rowFor(first.artist.name)).getByRole("button", { name: "Remove" }),
		)
		expect(getInput(form, { path: ["data", "memberships"] })).toMatchObject([
			second,
			third,
		])
		const thirdRow = within(rowFor(third.artist.name))
		await userEvent.click(thirdRow.getByRole("button", { name: "Remove role" }))
		await addRole(rowFor(third.artist.name), selectedRoles.second)
		await userEvent.click(
			thirdRow.getByRole("button", { name: "Add membership period" }),
		)
		const addedTenure = thirdRow
			.getAllByRole("button", { name: "Remove membership period" })[2]
			?.closest("li")
		assert(addedTenure)
		await userEvent.fill(
			within(addedTenure).getByPlaceholderText("Join year"),
			"2024",
		)
		await userEvent.fill(
			within(addedTenure).getByPlaceholderText("Leave year"),
			"2025",
		)
		const [, removeSecondTenure] = thirdRow.getAllByRole("button", {
			name: "Remove membership period",
		})
		assert(removeSecondTenure)
		await userEvent.click(removeSecondTenure)

		expect(getInput(form, { path: ["data", "memberships"] })).toMatchObject([
			second,
			{
				artist: third.artist,
				roles: [selectedRoles.second],
				tenure: [
					{ join_year: 2017, leave_year: 2021 },
					{ join_year: 2024, leave_year: 2025 },
				],
			},
		])
		thirdRow.getByText(selectedRoles.second.name)
		expect(tenureYears(rowFor(third.artist.name))).toStrictEqual([
			"2017",
			"2021",
			"2024",
			"2025",
		])
		const secondRow = rowFor(second.artist.name)
		within(secondRow).getByText(second.roles[0].name)
		expect(tenureYears(secondRow)).toStrictEqual(["2010", "2020"])
	})

	it("reset restores the original memberships and discards drafts for other artist types", async () => {
		expect.hasAssertions()
		const original = createMembership(1, 2001, 2009)
		const { form, reset, header, rowFor } = renderMemberships([original])
		await userEvent.click(
			within(rowFor(original.artist.name)).getByRole("button", {
				name: "Remove",
			}),
		)
		await chooseArtistType("Group")
		await addMembership(header, selectedArtist, "Solo")
		await chooseArtistType("Solo Artist")

		reset()
		const restoredRow = rowFor(original.artist.name)
		within(restoredRow).getByText(original.roles[0].name)
		expect(tenureYears(restoredRow)).toStrictEqual(["2001", "2009"])

		await addRole(restoredRow, selectedRoles.first)
		expect(getInput(form, { path: ["data", "memberships"] })).toMatchObject([
			{ ...original, roles: [...original.roles, selectedRoles.first] },
		])

		await chooseArtistType("Group")
		expect(getInput(form, { path: ["data", "memberships"] })).toStrictEqual([])
	})
})
