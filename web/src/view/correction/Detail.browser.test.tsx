import {
	cleanup,
	render,
	screen,
	waitFor,
	within,
} from "@solidjs/testing-library"
import {
	createMemoryHistory,
	createRouter,
	RouterProvider,
} from "@tanstack/solid-router"
import { http, HttpResponse } from "msw/http"
import { afterEach, beforeEach, describe, expect, it } from "vitest"
import { userEvent } from "vitest/browser"

import { USER_PERMISSION_NAMES } from "~/domain/user/constants"
import type { CorrectionDetail, PendingReview, UserProfile } from "~/hey-api"
import { getCorrectionQueryKey } from "~/hey-api/@tanstack/solid-query.gen"
import {
	AUTHOR_KAZE,
	MOCK_CORRECTION_COMPARE,
	MOCK_CORRECTION_DETAIL,
	MOCK_CORRECTION_HISTORY,
} from "~/mock/correction"
import { routeTree } from "~/routeTree.gen"
import { StateProvider } from "~/state"
import { loadLocale } from "~/state/i18n/runtime"
import { QUERY_CLIENT } from "~/state/tanstack"
import { createUserStore } from "~/state/user"
import "~/style/style.css"
import { worker } from "~/test/browser"

const upstreamChange = {
	path: "name",
	before: "Old name",
	after: "Published name",
}
const invalidReferences: PendingReview["issues"] = [
	{
		kind: "InvalidReference",
		reference: { entity_type: "CreditRole", id: 3021 },
	},
	{
		kind: "InvalidReference",
		reference: { entity_type: "Language", id: 42 },
	},
]

const membershipIssues: PendingReview["issues"] = [
	{
		kind: "InvalidMembershipReference",
		reference: { reason: "Missing", artist_id: 42 },
	},
	{
		kind: "InvalidMembershipReference",
		reference: {
			reason: "TypeMismatch",
			artist_id: 73,
			expected: "Multiple",
			actual: "Solo",
		},
	},
]

const DETAIL_PATH = "*/api/correction/104"
const COMPARE_PATH = "*/api/correction/98/compare/104"

function openCorrection({
	compare = false,
	review = { upstream_changes: [], issues: [] },
	user = {
		id: 8,
		name: "Aya",
		permissions: [USER_PERMISSION_NAMES.CorrectionManage],
	},
}: {
	compare?: boolean
	review?: PendingReview
	user?: Pick<UserProfile, "id" | "name" | "permissions">
} = {}) {
	const detail: CorrectionDetail = {
		...MOCK_CORRECTION_DETAIL,
		is_subscribed: false,
		review,
		proposed_changes: [
			{ path: "name", before: "Old name", after: "Proposed name" },
		],
	}
	const requests = { detail: 0, compare: 0 }
	worker.use(
		http.get("*/api/profile", () =>
			HttpResponse.json({
				status: "Ok",
				data: {
					...user,
					last_login: detail.created_at,
					roles: [],
					stats: { edit_count: 0, vote_count: 0 },
				},
			}),
		),
		http.get("*/api/notifications/unread-count", () =>
			HttpResponse.json({ status: "Ok", data: { count: 0 } }),
		),
		http.get(
			"*/api/user-events/stream",
			() => new HttpResponse(null, { status: 204 }),
		),
		http.get(DETAIL_PATH, () => {
			requests.detail += 1
			return HttpResponse.json({ status: "Ok", data: detail })
		}),
		http.get("*/api/artist/24/corrections", () =>
			HttpResponse.json({ status: "Ok", data: MOCK_CORRECTION_HISTORY }),
		),
		http.get(COMPARE_PATH, () => {
			requests.compare += 1
			return HttpResponse.json({
				status: "Ok",
				data: {
					...MOCK_CORRECTION_COMPARE[98],
					target_submission_id: 5013,
					changes: [
						{ path: "name", before: "Earlier name", after: "Next name" },
					],
				},
			})
		}),
	)
	const router = createRouter({
		routeTree,
		history: createMemoryHistory({
			initialEntries: [
				compare ? "/correction/104?compare=98" : "/correction/104",
			],
		}),
		context: { currentUser: createUserStore() },
	})
	render(() => (
		<StateProvider initialLocale="en">
			<RouterProvider router={router} />
		</StateProvider>
	))
	return { detail, requests }
}

async function confirmDecision(name: "Close correction" | "Approve") {
	await userEvent.click(await screen.findByRole("button", { name }))
	const dialog = await screen.findByRole("dialog", { name: /correction\?/iu })
	await userEvent.click(within(dialog).getByRole("button", { name }))
	await waitFor(() => expect(dialog).not.toBeInTheDocument())
}

describe("correction review", () => {
	beforeEach(async () => loadLocale("en"))

	afterEach(() => {
		cleanup()
		QUERY_CLIENT.clear()
	})

	it("shows the updated subscription without reloading the correction", async () => {
		expect.hasAssertions()
		worker.use(
			http.post(`${DETAIL_PATH}/subscription`, () =>
				HttpResponse.json({ status: "Ok", data: { subscribed: true } }),
			),
		)
		const { requests } = openCorrection()

		await userEvent.click(
			await screen.findByRole("button", { name: "Subscribe" }),
		)

		await expect(
			screen.findByRole("button", { name: "Unsubscribe" }),
		).resolves.toBeVisible()
		expect(requests.detail).toBe(1)
	})

	it("lets the original author close an outdated correction but not approve it", async () => {
		expect.hasAssertions()
		const { detail } = openCorrection({
			user: { id: 12, name: "Rin Hoshino", permissions: [] },
			review: { upstream_changes: [upstreamChange], issues: [] },
		})
		const decisions: Record<string, string>[] = []
		worker.use(
			http.post(DETAIL_PATH, ({ request }) => {
				decisions.push(Object.fromEntries(new URL(request.url).searchParams))
				detail.status = "Closed"
				detail.review = null
				return HttpResponse.json({ status: "Ok", message: "Closed" })
			}),
		)
		await expect(screen.findByText('"Published name"')).resolves.toBeVisible()
		expect(screen.queryByRole("button", { name: "Approve" })).toBeNull()
		await confirmDecision("Close correction")
		await screen.findByText("Closed")
		expect(screen.queryByText('"Published name"')).toBeNull()
		expect(decisions).toStrictEqual([
			{ decision: "Close", submission_id: "5012" },
		])
		expect(
			screen.queryByRole("button", { name: "Close correction" }),
		).toBeNull()
	})

	it("hides the close action from a non-author without moderation rights", async () => {
		expect.hasAssertions()
		openCorrection({
			user: { ...AUTHOR_KAZE, permissions: [] },
		})
		await screen.findByRole("textbox", { name: "Add a comment..." })
		expect(
			screen.queryByRole("button", { name: "Close correction" }),
		).toBeNull()
	})

	it.each([
		{
			conflict: "the published data changes",
			review: { upstream_changes: [upstreamChange], issues: [] },
			feedback: ['"Published name"'],
		},
		{
			conflict: "referenced entities become invalid",
			review: { upstream_changes: [], issues: invalidReferences },
			feedback: [
				"[Invalid credit role reference#3021]",
				"[Invalid language reference#42]",
			],
		},
		{
			conflict: "memberships become invalid",
			review: { upstream_changes: [], issues: membershipIssues },
			feedback: ["[Invalid artist reference#42]", /#73\b.*Group.*Solo Artist/u],
		},
	])(
		"blocks approval and keeps the draft comment when $conflict",
		async ({ review, feedback }) => {
			expect.hasAssertions()
			const { detail } = openCorrection()
			const decisions: Record<string, string>[] = []
			worker.use(
				http.post(DETAIL_PATH, ({ request }) => {
					decisions.push(Object.fromEntries(new URL(request.url).searchParams))
					detail.review = review
					return HttpResponse.json({ status: "Err" }, { status: 409 })
				}),
			)
			await screen.findByText('"Proposed name"')
			const draft = await screen.findByRole("textbox", {
				name: "Add a comment...",
			})
			await userEvent.fill(draft, "Check the source")
			await confirmDecision("Approve")

			const main = within(screen.getByRole("main"))
			const messages = review.issues.length
				? within(await main.findByRole("alert"))
				: main
			await waitFor(() => {
				for (const message of feedback)
					expect(messages.getByText(message)).toBeVisible()
				expect(
					screen.getByRole("button", { name: "Close correction" }),
				).toBeEnabled()
			})
			expect(decisions).toStrictEqual([
				{ decision: "Approve", submission_id: "5012" },
			])
			expect(
				screen.getByRole("textbox", { name: "Add a comment..." }),
			).toHaveValue("Check the source")
			expect(screen.getByRole("link", { name: "Edit" })).toBeVisible()
			expect(screen.getByRole("button", { name: "Approve" })).toBeDisabled()
		},
	)

	it("dismisses the approval dialog when a new submission replaces the one under review", async () => {
		expect.hasAssertions()
		const { detail } = openCorrection()
		await userEvent.click(
			await screen.findByRole("button", { name: "Approve" }),
		)
		const dialog = await screen.findByRole("dialog")

		detail.latest_submission_id += 1
		await QUERY_CLIENT.invalidateQueries({
			queryKey: getCorrectionQueryKey({ path: { id: detail.id } }),
		})

		await waitFor(() => expect(dialog).not.toBeInTheDocument())
		expect(screen.getByRole("button", { name: "Approve" })).toBeEnabled()
	})

	it("blocks decisions until the comparison and detail show the same submission", async () => {
		expect.hasAssertions()
		const { detail, requests } = openCorrection({ compare: true })
		const draft = await screen.findByRole("textbox", {
			name: "Add a comment...",
		})
		await userEvent.fill(draft, "Compare sources")
		const retry = await screen.findByRole("button", { name: "Refresh" })
		for (const name of ["Approve", "Close correction"]) {
			expect(screen.getByRole("button", { name })).toBeDisabled()
		}
		expect(screen.queryByText('"Earlier name"')).toBeNull()
		expect(requests).toStrictEqual({ detail: 2, compare: 2 })
		detail.latest_submission_id = 5013
		await userEvent.click(retry)
		await screen.findByText('"Earlier name"')
		expect(screen.getByRole("button", { name: "Approve" })).toBeEnabled()
		expect(
			screen.getByRole("textbox", { name: "Add a comment..." }),
		).toHaveValue("Compare sources")
	})
})
