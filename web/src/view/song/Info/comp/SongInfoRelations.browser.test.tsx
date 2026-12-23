import { cleanup, render, screen, within } from "@solidjs/testing-library"
import {
	createMemoryHistory,
	createRootRoute,
	createRouter,
	RouterContextProvider,
} from "@tanstack/solid-router"
import { afterEach, beforeEach, describe, expect, it } from "vitest"
import { userEvent } from "vitest/browser"

import type { SongRelation, SongRelationSummary, SongRelease } from "~/hey-api"
import { I18NProvider } from "~/state/i18n"
import { loadLocale } from "~/state/i18n/runtime"

import { SongInfoRelations } from "./SongInfoRelations"

function summary(
	id: number,
	title: string,
	songRelease: SongRelationSummary["release"] = null,
): SongRelationSummary {
	return { id, title, artists: [], release: songRelease }
}

function relation(
	song: SongRelationSummary,
	direction: SongRelation["direction"],
): SongRelation {
	return {
		song,
		direction,
		type: "Arrangement",
		description: "",
	}
}

function renderRelations(relations: SongRelation[]) {
	const router = createRouter({
		routeTree: createRootRoute(),
		history: createMemoryHistory({ initialEntries: ["/"] }),
	})

	return render(() => (
		<RouterContextProvider router={router}>
			{() => (
				<I18NProvider initialLocale="en">
					<SongInfoRelations relations={relations} />
				</I18NProvider>
			)}
		</RouterContextProvider>
	))
}

function release(id: number, date: string | null): SongRelease {
	return {
		id,
		title: `Release ${id}`,
		track_positions: [],
		release_date: date ? { value: date, precision: "Day" } : null,
	}
}

function visibleSongTitles() {
	return within(screen.getByRole("list", { name: "Relations" }))
		.getAllByRole("link")
		.filter((link) => link.getAttribute("href")?.startsWith("/song/"))
		.map((link) => link.textContent)
}

describe("song relations", () => {
	beforeEach(async () => loadLocale("en"))

	afterEach(cleanup)

	it("links artists in credited order and preserves the join phrases", () => {
		expect.hasAssertions()
		const song = summary(1, "Arrangement")
		song.artists = [
			{ id: 3, name: "Zed", credit_name: "Z", join_phrase: "  feat. " },
			{ id: 1, name: "A", join_phrase: "" },
			{ id: 3, name: "Zed", credit_name: "Z2" },
			{ id: 2, name: "B", join_phrase: "!" },
		]
		renderRelations([relation(song, "Derived")])

		const list = screen.getByRole("list", { name: "Relations" })
		expect(list.textContent).toContain("Z  feat. AZ2, B!")
		const artistLinks = within(list)
			.getAllByRole("link")
			.filter((link) => link.getAttribute("href")?.startsWith("/artist/"))
		expect(
			artistLinks.map((link) => [link.textContent, link.getAttribute("href")]),
		).toStrictEqual([
			["Z", "/artist/3"],
			["A", "/artist/1"],
			["Z2", "/artist/3"],
			["B", "/artist/2"],
		])
	})

	it("keeps the saved order until the reader sorts by release date", async () => {
		expect.hasAssertions()
		renderRelations([
			relation(summary(1, "Unknown date", release(10, null)), "Derived"),
			relation(summary(2, "Later song", release(20, "2020-01-01")), "Derived"),
			relation(
				summary(3, "Earlier song", release(30, "2002-08-11")),
				"Derived",
			),
			relation(summary(4, "Unreleased song"), "Derived"),
		])

		expect(visibleSongTitles()).toStrictEqual([
			"Unknown date",
			"Later song",
			"Earlier song",
			"Unreleased song",
		])
		screen.getByRole("button", { name: /^Sort by /u }).focus()
		await userEvent.keyboard("{ArrowRight}")
		expect(visibleSongTitles()).toStrictEqual([
			"Earlier song",
			"Later song",
			"Unknown date",
			"Unreleased song",
		])
		await userEvent.keyboard("{ArrowRight}")
		expect(visibleSongTitles()).toStrictEqual([
			"Later song",
			"Earlier song",
			"Unknown date",
			"Unreleased song",
		])
	})
})
