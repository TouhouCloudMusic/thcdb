import { cleanup, render, screen } from "@solidjs/testing-library"
import type { UserProfile } from "@thc/api"
import { http, HttpResponse } from "msw/http"
import { afterEach, describe, expect, it } from "vitest"
import { userEvent } from "vitest/browser"

import { I18NProvider } from "~/state/i18n"
import { loadLocale } from "~/state/i18n/runtime"
import { QUERY_CLIENT } from "~/state/tanstack"
import type { UserStore } from "~/state/user"
import { useCurrentUser, UserContextProvider } from "~/state/user"
import { worker } from "~/test/browser"

import { SessionGuard } from "../route"

function Editor() {
	const user = useCurrentUser()
	return <input aria-label={user.profile?.name} />
}

describe("admin session changes", () => {
	afterEach(() => {
		cleanup()
		QUERY_CLIENT.clear()
	})

	it("keeps input on profile refresh and clears it when switching admins", async () => {
		expect.hasAssertions()
		await loadLocale("en")
		let profile: UserProfile = {
			id: 1,
			name: "Aya",
			last_login: "2026-07-13T00:00:00Z",
			roles: [{ id: 3, name: "Admin" }],
			permissions: [],
			stats: { edit_count: 0, vote_count: 0 },
		}
		worker.use(
			http.get("*/api/profile", () =>
				HttpResponse.json({ status: "Ok", data: profile }),
			),
		)

		let currentUser: UserStore | undefined
		function Page() {
			currentUser = useCurrentUser()
			return (
				<SessionGuard adminOnly>
					<Editor />
				</SessionGuard>
			)
		}

		render(() => (
			<I18NProvider initialLocale="en">
				<UserContextProvider>
					<Page />
				</UserContextProvider>
			</I18NProvider>
		))
		if (!currentUser) throw new Error("Admin page did not mount")
		await userEvent.fill(
			await screen.findByRole("textbox", { name: "Aya" }),
			"Private draft",
		)

		profile = { ...profile, name: "Aya updated" }
		await currentUser.refreshProfile()
		expect(screen.getByRole("textbox", { name: "Aya updated" })).toHaveValue(
			"Private draft",
		)

		profile = { ...profile, id: 2, name: "Marisa" }
		await currentUser.refreshProfile()
		expect(screen.getByRole("textbox", { name: "Marisa" })).toHaveValue("")
	})
})
