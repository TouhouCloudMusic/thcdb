import { cleanup, render, screen } from "@solidjs/testing-library"
import {
	createMemoryHistory,
	createRouter,
	RouterProvider,
} from "@tanstack/solid-router"
import { http, HttpResponse } from "msw/http"
import { afterEach, beforeEach, describe, expect, it } from "vitest"
import { userEvent } from "vitest/browser"

import type { CorrectionEditData } from "~/hey-api"
import { createMockTag } from "~/mock/tag"
import { routeTree } from "~/routeTree.gen"
import { StateProvider } from "~/state"
import { loadLocale } from "~/state/i18n/runtime"
import { QUERY_CLIENT } from "~/state/tanstack"
import { useCurrentUser } from "~/state/user"
import { worker } from "~/test/browser"
import {
	editorUser as user,
	mockEditorReferences,
} from "~/view/entity/test/editor"

const TAG_ID = 12
const tag = createMockTag(TAG_ID, { name: "Route auth fixture" })
const baseline = {
	name: tag.name,
	type: tag.type,
	short_description: tag.short_description,
	description: tag.description,
	alternative_names: [],
	relations: [],
}

function pendingEditResponse(correctionId: number, name: string) {
	const data: CorrectionEditData = {
		kind: "Edit",
		references: mockEditorReferences({
			tags: [{ kind: "Resolved", id: 78, name: "Proposed parent" }],
		}),
		submission: { correction_id: correctionId, submission_id: correctionId },
		description: "",
		baseline_snapshot: baseline,
		initial: {
			...baseline,
			name,
			relations: [{ related_tag_id: 78, type: "Inherit" }],
		},
	}
	return HttpResponse.json({ status: "Ok", data })
}

function newEditResponse(name: string) {
	const data: CorrectionEditData = {
		kind: "New",
		references: mockEditorReferences(),
		baseline_snapshot: { ...baseline, name },
	}
	return HttpResponse.json({ status: "Ok", data })
}

function createEditRouter(search: string) {
	const currentUser = useCurrentUser()
	const router = createRouter({
		routeTree,
		history: createMemoryHistory({
			initialEntries: [`/tag/${TAG_ID}/edit${search}`],
		}),
		context: { currentUser },
	})
	return { router, currentUser }
}

function setupEditRoute({
	search = "",
	profileResponse = () => HttpResponse.json({ status: "Ok", data: user }),
	editResponse = () => new HttpResponse(null, { status: 401 }),
}: {
	search?: string
	profileResponse?: () => Response | Promise<Response>
	editResponse?: (correctionId: string | null) => Response
}) {
	const edits: (string | null)[] = []
	const requests = { entity: 0, edits }
	worker.use(
		http.get("*/api/profile", profileResponse),
		http.get("*/api/tag/:id", () => {
			requests.entity += 1
			return HttpResponse.json({ status: "Ok", data: tag })
		}),
		http.get(`*/api/correction/edit/tag/${TAG_ID}`, ({ request }) => {
			const correctionId = new URL(request.url).searchParams.get(
				"correction_id",
			)
			requests.edits.push(correctionId)
			return editResponse(correctionId)
		}),
		http.get("*/api/notifications/unread-count", () =>
			HttpResponse.json({ status: "Ok", data: { count: 0 } }),
		),
		http.get(
			"*/api/user-events/stream",
			() => new HttpResponse(null, { status: 204 }),
		),
	)

	let route: ReturnType<typeof createEditRouter> | undefined
	function Routes() {
		route = createEditRouter(search)
		return <RouterProvider router={route.router} />
	}

	render(() => (
		<StateProvider initialLocale="en">
			<Routes />
		</StateProvider>
	))
	if (!route) throw new Error("Edit router did not mount")
	return { requests, ...route }
}

describe("entity edit route session guard", () => {
	beforeEach(async () => loadLocale("en"))

	afterEach(() => {
		cleanup()
		QUERY_CLIENT.clear()
	})

	it.each(["", "?correctionId=91"])(
		"waits for sign-in before loading edit data at /edit%s",
		async (search) => {
			expect.hasAssertions()
			const profile = Promise.withResolvers<Response>()
			const { requests } = setupEditRoute({
				search,
				profileResponse: () => profile.promise,
			})

			try {
				await expect(
					screen.findByText("Checking session…"),
				).resolves.toBeVisible()
				expect(requests).toStrictEqual({ entity: 0, edits: [] })
			} finally {
				profile.resolve(new HttpResponse(null, { status: 401 }))
			}

			await expect(
				screen.findByText("Sign in to continue"),
			).resolves.toBeVisible()
			expect(requests).toStrictEqual({ entity: 0, edits: [] })
		},
	)

	it("keeps the draft on refresh and reloads the editor when the account changes", async () => {
		expect.hasAssertions()
		let profile = user
		let publishedName = "Original name"
		const { requests, router, currentUser } = setupEditRoute({
			editResponse: () => newEditResponse(publishedName),
			profileResponse: () => HttpResponse.json({ status: "Ok", data: profile }),
		})
		const name = await screen.findByRole("textbox", { name: "Name" })
		expect(name).toHaveValue("Original name")
		await userEvent.fill(name, "Private draft")

		profile = { ...user, name: "Aya updated" }
		await currentUser.refreshProfile()
		await router.invalidate({ sync: true })
		expect(screen.getByRole("textbox", { name: "Name" })).toHaveValue(
			"Private draft",
		)
		expect(requests.edits).toStrictEqual([null])

		profile = { ...user, id: 9, name: "Marisa" }
		publishedName = "Updated name"
		await currentUser.refreshProfile()
		await expect(
			screen.findByRole("textbox", { name: "Name" }),
		).resolves.toHaveValue("Updated name")
		expect(requests.edits).toStrictEqual([null, null])
	})

	it.each(["abc", "", "0"])(
		"shows not found for an invalid explicit correction ID: %s",
		async (correctionId) => {
			expect.hasAssertions()
			const { requests } = setupEditRoute({
				search: `?correctionId=${correctionId}`,
			})

			await expect(screen.findByText("404 Not Found")).resolves.toBeVisible()
			expect(requests.edits).toStrictEqual([])
		},
	)

	it("loads a fresh editor when the correction ID changes or is removed", async () => {
		expect.hasAssertions()
		const { requests, router } = setupEditRoute({
			search: "?correctionId=1",
			editResponse: (correctionId) =>
				correctionId === null
					? newEditResponse("New proposal")
					: pendingEditResponse(
							Number(correctionId),
							`Correction ${correctionId}`,
						),
		})
		const name = await screen.findByRole("textbox", { name: "Name" })
		expect(name).toHaveValue("Correction 1")
		expect(screen.getByText("Proposed parent")).toBeVisible()

		await router.navigate({
			to: "/tag/$id/edit",
			params: { id: String(TAG_ID) },
			search: { correctionId: 2 },
		})
		await expect(
			screen.findByDisplayValue("Correction 2"),
		).resolves.toBeVisible()

		await router.navigate({
			to: "/tag/$id/edit",
			params: { id: String(TAG_ID) },
			search: {},
		})
		await expect(
			screen.findByDisplayValue("New proposal"),
		).resolves.toBeVisible()
		expect(requests).toStrictEqual({ entity: 0, edits: ["1", "2", null] })
	})

	it.each([
		{ status: 401, message: "Sign in to continue" },
		{
			status: 403,
			message: "You do not have permission to edit this correction.",
		},
		{ status: 404, message: "404 Not Found" },
	])(
		"shows '$message' when the edit request returns $status",
		async ({ status, message }) => {
			expect.hasAssertions()
			const { requests } = setupEditRoute({
				search: "?correctionId=91",
				editResponse: () => new HttpResponse(null, { status }),
			})

			await expect(screen.findByText(message)).resolves.toBeVisible()
			expect(requests.edits).toStrictEqual(["91"])
		},
	)
})
