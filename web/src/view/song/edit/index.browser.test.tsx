import { screen, waitFor, within } from "@solidjs/testing-library"
import { QueryClient } from "@tanstack/solid-query"
import { SongQueryOption } from "@thc/query"
import { http, HttpResponse } from "msw/http"
import { ErrorBoundary } from "solid-js"
import { assert, describe, expect, it, onTestFinished } from "vitest"
import { userEvent } from "vitest/browser"

import { AppToastRegion } from "~/component/toast"
import type {
	CorrectionEditData,
	SongRef,
	SongRelationDirection,
	SongRelationType,
} from "~/hey-api"
import { createMockNamedReference } from "~/mock/reference"
import { createMockSong } from "~/mock/song"
import { languageListQueryOptions } from "~/state/language"
import { worker } from "~/test/browser"
import { CorrectionEditBoundary } from "~/view/correction/pendingCorrection"
import { renderEditor } from "~/view/entity/test/edit_form"
import {
	mockCorrectionEdit,
	mockEditorReferences,
} from "~/view/entity/test/editor"
import { EditSongPage } from "~/view/song/edit"

import { prepareSongEdit } from "./hook/useFormInitialValues"
import { loadSongEdit } from "./load"

const language = { id: 1, code: "ja", name: "Japanese" }
const relatedArtist = createMockNamedReference(2)
const song = createMockSong(5, {
	artists: [relatedArtist],
	languages: [language],
	localized_titles: [{ language, title: "曲" }],
})

async function loadSongEditor(data: CorrectionEditData) {
	const revisionCorrectionId =
		data.kind === "New" ? undefined : data.submission.correction_id
	worker.use(
		http.get("*/api/song/5/pending-correction", () =>
			HttpResponse.json({ status: "Ok", data: revisionCorrectionId ?? null }),
		),
		http.get("*/api/correction/edit/song/5", () =>
			HttpResponse.json({ status: "Ok", data }),
		),
	)
	const queryClient = new QueryClient()
	onTestFinished(() => queryClient.clear())
	queryClient.setQueryData(SongQueryOption.findById(song.id).queryKey, {
		...song,
		rating: { count: 0 },
	})
	queryClient.setQueryData(languageListQueryOptions().queryKey, {
		status: "Ok",
		data: [language],
	})
	const state = await loadSongEdit(queryClient, song.id, revisionCorrectionId)
	assert(state.kind === "Ready")
	return state
}

async function renderSongEditor(data: CorrectionEditData) {
	const state = await loadSongEditor(data)
	await renderEditor(
		() => (
			<>
				<CorrectionEditBoundary state={state}>
					{(ready) => (
						<EditSongPage
							type="edit"
							{...ready}
						/>
					)}
				</CorrectionEditBoundary>
				<AppToastRegion />
			</>
		),
		[language],
	)
}

function relation(
	relatedSong: SongRef,
	direction: SongRelationDirection,
	relation_type: SongRelationType,
	description = "",
) {
	return { song: relatedSong, direction, relation_type, description }
}

function captureSubmissions(path: string) {
	const requests: unknown[] = []
	worker.use(
		http.post(path, async ({ request }) => {
			requests.push(await request.json())
			return HttpResponse.json({
				status: "Ok",
				data: { kind: "Submitted", correction_id: 18, entity_id: 5 },
			})
		}),
	)
	return requests
}

describe("song editor", () => {
	it("blocks submission until invalid published values are repaired", async () => {
		expect.hasAssertions()
		const requests = captureSubmissions("*/api/song/5")
		const basis = {
			title: "   ",
			artists: [{ artist_id: relatedArtist.id, credit_name: "" }],
			links: [" broken link "],
		}
		await renderSongEditor({
			kind: "New",
			baseline_snapshot: basis,
			basis,
		})

		const title = screen.getByDisplayValue(basis.title, {
			trim: false,
			collapseWhitespace: false,
		})
		const credit = screen.getByLabelText("Credit name")
		const link = screen.getByPlaceholderText<HTMLInputElement>("URL")
		const submit = screen.getByRole("button", { name: "Submit" })
		expect(link.value).toBe(" broken link ")

		await userEvent.click(submit)
		await waitFor(() => expect(link).toHaveAttribute("aria-invalid", "true"))

		await userEvent.fill(title, "Title")
		await userEvent.fill(link, "https://example.com/")
		await userEvent.click(submit)
		await waitFor(() => expect(credit).toHaveAccessibleDescription())
		expect(credit).toHaveAttribute("aria-invalid", "true")
		expect(credit).toHaveFocus()
		expect(requests).toHaveLength(0)

		await userEvent.fill(credit, "Artist")
		await userEvent.click(submit)
		await waitFor(() =>
			expect(requests).toMatchObject([
				{
					baseline_snapshot: basis,
					data: {
						title: "Title",
						artists: [{ artist_id: relatedArtist.id, credit_name: "Artist" }],
						links: ["https://example.com/"],
					},
				},
			]),
		)
		expect(requests[0]).not.toHaveProperty("submission_id")
	})

	it("shows both changes from the old title and resubmits against the latest published title", async () => {
		expect.hasAssertions()
		const published = { title: "Published title" }
		const requests = captureSubmissions("*/api/song/5/correction/18")
		await renderSongEditor({
			kind: "Outdated",
			baseline_snapshot: published,
			submission: { correction_id: 18, submission_id: 5011 },
			basis: published,
			description: "First source",
			proposed_changes: [
				{ path: "title", before: "Old title", after: "Proposed title" },
			],
			upstream_changes: [
				{ path: "title", before: "Old title", after: "Published title" },
			],
		})

		const [proposal, upstream] = screen.getAllByRole("listitem")
		assert(proposal && upstream)
		expect(within(proposal).getByText('"Old title"')).toBeVisible()
		expect(within(proposal).getByText('"Proposed title"')).toBeVisible()
		expect(within(upstream).getByText('"Old title"')).toBeVisible()
		expect(within(upstream).getByText('"Published title"')).toBeVisible()
		const title = screen.getByDisplayValue("Published title")
		await userEvent.fill(title, "Proposed title")
		await userEvent.click(screen.getByRole("button", { name: "Submit" }))
		await waitFor(() =>
			expect(requests).toMatchObject([
				{
					data: { title: "Proposed title" },
					description: "First source",
					baseline_snapshot: published,
					submission_id: 5011,
				},
			]),
		)
	})

	it.each([400, 409])(
		"blocks repeated submissions in flight and retains the edits and revision ID after HTTP %i",
		async (status) => {
			expect.hasAssertions()
			const published = { title: "Published title" }
			const requests: unknown[] = []
			const response = Promise.withResolvers<undefined>()
			worker.use(
				http.post("*/api/song/5/correction/18", async ({ request }) => {
					requests.push(await request.json())
					await response.promise
					return HttpResponse.json(
						{ status: "Err", message: "Rejected" },
						{ status },
					)
				}),
			)

			await renderSongEditor({
				kind: "Edit",
				basis: published,
				candidate: { title: "Proposed title" },
				baseline_snapshot: published,
				submission: { correction_id: 18, submission_id: 5011 },
				description: "First source",
			})

			await userEvent.fill(
				screen.getByDisplayValue("Proposed title"),
				"My edits",
			)
			await userEvent.fill(
				screen.getByDisplayValue("First source"),
				"Second source",
			)
			const submit = screen.getByRole("button", { name: "Submit" })
			await userEvent.click(submit)
			try {
				await waitFor(() => expect(requests).toHaveLength(1))
				expect(submit).toBeDisabled()
				await userEvent.keyboard("{Enter}")
			} finally {
				response.resolve(undefined)
			}
			const alert = await screen.findByRole("alert")
			expect(alert).toBeVisible()
			expect(requests).toHaveLength(1)
			const links = within(alert).queryAllByRole("link")
			expect(
				links.map((link) => [
					link.getAttribute("href"),
					link.getAttribute("target"),
				]),
			).toStrictEqual(status === 409 ? [["/correction/18", "_blank"]] : [])
			expect(screen.getByDisplayValue("My edits")).toBeVisible()
			expect(screen.getByDisplayValue("Second source")).toBeVisible()
			await userEvent.click(submit)
			const submission = {
				data: { title: "My edits" },
				description: "Second source",
				baseline_snapshot: published,
				submission_id: 5011,
			}
			await waitFor(() =>
				expect(requests).toMatchObject([submission, submission]),
			)
		},
	)

	it("shows the error boundary if a new correction fails unexpectedly", async () => {
		expect.hasAssertions()
		const published = { title: "Published title" }
		worker.use(
			http.post("*/api/song/5", () => {
				return HttpResponse.json(
					{ status: "Err", message: "Failed" },
					{ status: 500 },
				)
			}),
		)
		const state = await loadSongEditor({
			kind: "New",
			basis: published,
			baseline_snapshot: published,
		})
		await renderEditor(
			() => (
				<ErrorBoundary fallback={<div data-testid="submission-failed"></div>}>
					<EditSongPage
						type="edit"
						{...state}
					/>
				</ErrorBoundary>
			),
			[language],
		)
		await userEvent.fill(
			screen.getByDisplayValue("Published title"),
			"My edits",
		)
		await userEvent.click(screen.getByRole("button", { name: "Submit" }))
		await expect(
			screen.findByTestId("submission-failed"),
		).resolves.toBeInTheDocument()
	})

	it("submits relations grouped by direction in the chosen order after moving a song between groups", async () => {
		expect.hasAssertions()
		const requests = captureSubmissions("*/api/song/5")
		const basis = { title: song.title }
		const initialData = await prepareSongEdit(
			basis,
			song,
			mockEditorReferences(),
		)
		initialData.relations = [
			relation({ id: 13, title: "Fourth" }, "Source", "Cover"),
			relation({ id: 11, title: "Second" }, "Source", "Remix", "Second melody"),
			relation(
				{ id: 10, title: "First" },
				"Derived",
				"Arrangement",
				"First melody",
			),
			relation({ id: 12, title: "Third" }, "Source", "Live"),
		]
		await renderEditor(
			() => (
				<EditSongPage
					type="edit"
					entity={song}
					edit={mockCorrectionEdit(basis)}
					initialData={initialData}
				/>
			),
			[language],
		)

		const sources = within(screen.getByRole("region", { name: "Based on" }))
		const versions = within(
			screen.getByRole("region", { name: "Derived versions" }),
		)
		const second = versions.getByText("Second").closest("li")
		assert(second)
		await userEvent.click(
			within(second).getByText("Current song is the source"),
		)
		await userEvent.click(
			await screen.findByRole("option", {
				name: "Current song is the derived version",
			}),
		)

		const row = sources.getByText("Second").closest("li")
		assert(row)
		const moved = within(row)
		expect(moved.getByRole("button", { name: "Move item down" })).toBeDisabled()
		await userEvent.click(moved.getByRole("button", { name: "Move item up" }))
		await userEvent.fill(
			moved.getByPlaceholderText("Description"),
			"Updated melody",
		)
		await userEvent.click(screen.getByRole("button", { name: "Submit" }))

		const relations = [
			{
				related_song_id: 11,
				direction: "Derived",
				relation_type: "Remix",
				description: "Updated melody",
			},
			{
				related_song_id: 10,
				direction: "Derived",
				relation_type: "Arrangement",
				description: "First melody",
			},
			{
				related_song_id: 13,
				direction: "Source",
				relation_type: "Cover",
				description: "",
			},
			{
				related_song_id: 12,
				direction: "Source",
				relation_type: "Live",
				description: "",
			},
		]
		await waitFor(() =>
			expect(requests).toMatchObject([{ data: { relations } }]),
		)
	})

	it("blocks an unchanged revision and sends the original snapshot and submission ID when only the description changes", async () => {
		expect.hasAssertions()
		const candidate = {
			title: "Revised title",
			artists: [
				{
					artist_id: relatedArtist.id,
					credit_name: "Song artist",
					join_phrase: "",
				},
			],
			languages: [],
			credits: [],
			localized_titles: [{ language_id: language.id, name: "曲" }],
			links: [],
			relations: [],
		}
		const basis = { ...candidate, title: song.title }
		const baselineSnapshot = {
			...basis,
			localized_titles: [{ language_id: language.id, title: "曲" }],
		}
		const requests = captureSubmissions("*/api/song/5/correction/18")
		await renderSongEditor({
			kind: "Edit",
			baseline_snapshot: baselineSnapshot,
			submission: { correction_id: 18, submission_id: 5011 },
			basis,
			candidate,
			description: "First source",
		})

		const submit = screen.getByRole("button", { name: "Submit" })
		expect(screen.getByDisplayValue("Revised title")).toBeVisible()
		await userEvent.click(submit)
		await screen.findByRole("status")
		expect(requests).toHaveLength(0)

		await userEvent.fill(
			screen.getByDisplayValue("First source"),
			"Second source",
		)
		await userEvent.click(submit)
		await waitFor(() =>
			expect(requests).toStrictEqual([
				{
					data: candidate,
					description: "Second source",
					baseline_snapshot: baselineSnapshot,
					submission_id: 5011,
				},
			]),
		)
	})
})
