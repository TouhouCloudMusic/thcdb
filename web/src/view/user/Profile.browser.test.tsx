import { cleanup, render, screen } from "@solidjs/testing-library"
import { createSignal } from "solid-js"
import { afterEach, describe, expect, it, vi } from "vitest"
import { userEvent } from "vitest/browser"

import { I18NProvider } from "~/state/i18n"
import { loadLocale } from "~/state/i18n/runtime"

import { Profile } from "./Profile"

describe("profile follow actions", () => {
	afterEach(cleanup)

	it("keeps the requested action visible and disabled until the request succeeds", async () => {
		expect.hasAssertions()
		await loadLocale("en")
		const follow = Promise.withResolvers<undefined>()
		const unfollow = Promise.withResolvers<undefined>()
		const onLoadMoreCollections = vi.fn<() => void>()

		function ProfilePage() {
			const [isFollowing, setIsFollowing] = createSignal(false)
			const [pendingAction, setPendingAction] = createSignal<
				"follow" | "unfollow"
			>()
			const updateFollowing = async (action: "follow" | "unfollow") => {
				setPendingAction(action)
				await (action === "follow" ? follow.promise : unfollow.promise)
				setIsFollowing(action === "follow")
				setPendingAction(undefined)
			}

			return (
				<Profile
					data={{
						name: "Hakurei Reimu",
						is_following: isFollowing(),
						stats: { edit_count: 0, vote_count: 0 },
					}}
					roles={[]}
					isCurrentUser={false}
					pins={[]}
					activity={[]}
					collections={[]}
					hasMoreCollections={false}
					isFetchingMoreCollections={false}
					onLoadMoreCollections={onLoadMoreCollections}
					action={{
						pendingAction: pendingAction(),
						onFollow: () => void updateFollowing("follow"),
						onUnfollow: () => void updateFollowing("unfollow"),
					}}
				/>
			)
		}

		render(() => (
			<I18NProvider initialLocale="en">
				<ProfilePage />
			</I18NProvider>
		))

		await userEvent.click(screen.getByRole("button", { name: "Follow" }))
		expect(screen.getByRole("button", { name: "Follow" })).toBeDisabled()

		const profileName = screen.getByRole("heading", { name: "Hakurei Reimu" })
		await userEvent.click(profileName)
		follow.resolve(undefined)
		const following = await screen.findByRole("button", { name: "Following" })
		expect(following).toBeEnabled()

		await userEvent.click(following)
		await userEvent.click(profileName)
		expect(screen.getByRole("button", { name: "Unfollow" })).toBeDisabled()

		unfollow.resolve(undefined)
		await expect(
			screen.findByRole("button", { name: "Follow" }),
		).resolves.toBeEnabled()
	})
})
