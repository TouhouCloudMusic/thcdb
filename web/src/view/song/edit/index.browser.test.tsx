import { screen, waitFor, within } from "@solidjs/testing-library"
import { http, HttpResponse } from "msw/http"
import { ErrorBoundary } from "solid-js"
import { assert, describe, expect, it } from "vitest"
import { userEvent } from "vitest/browser"

import type {
	CorrectionEditData,
	SongRef,
	SongRelationDirection,
	SongRelationType,
	SubmissionValidationError,
} from "~/hey-api"
import { createMockNamedReference } from "~/mock/reference"
import { createMockSong } from "~/mock/song"
import { UserContextProvider } from "~/state/user"
import { worker } from "~/test/browser"
import { CorrectionEditBoundary } from "~/view/correction/CorrectionEditBoundary"
import { createEntityEdit } from "~/view/correction/model"
import { createEditReferences } from "~/view/entity/references"
import { renderEditor } from "~/view/entity/test/edit_form"
import {
	editorUser,
	mockCorrectionEdit,
	mockEditorReferences,
} from "~/view/entity/test/editor"
import { EditSongPage } from "~/view/song/edit"

import { createSongEditor, prepareSongEdit } from "./load"

const language = { id: 1, code: "ja", name: "Japanese" }
const relatedArtist = createMockNamedReference(2)
const song = createMockSong(5)

async function renderSongEditor(data: CorrectionEditData) {
	const revisionCorrectionId =
		data.kind === "New" ? undefined : data.submission.correction_id
	worker.use(
		http.get("*/api/profile", () =>
			HttpResponse.json({ status: "Ok", data: editorUser }),
		),
		http.get("*/api/correction/edit/song/5", () =>
			HttpResponse.json({ status: "Ok", data }),
		),
	)
	const editor = createSongEditor(song.id, revisionCorrectionId)
	return renderEditor(
		() => (
			<UserContextProvider>
				<CorrectionEditBoundary editor={editor}>
					{(form) => (
						<EditSongPage
							type="edit"
							{...form}
						/>
					)}
				</CorrectionEditBoundary>
			</UserContextProvider>
		),
		[language],
	)
}

async function renderRevision() {
	const published = { title: "Published title" }
	const { router } = await renderSongEditor({
		kind: "Edit",
		references: mockEditorReferences(),
		initial: { title: "Proposed title" },
		baseline_snapshot: published,
		submission: { correction_id: 18, submission_id: 5011 },
		description: "First source",
	})

	return { router, submit: screen.getByRole("button", { name: "Submit" }) }
}

async function renderEditedRevision() {
	const editor = await renderRevision()
	await userEvent.fill(screen.getByDisplayValue("Proposed title"), "My edits")
	await userEvent.fill(
		screen.getByDisplayValue("First source"),
		"Second source",
	)
	return editor
}

function relation(
	relatedSong: SongRef,
	direction: SongRelationDirection,
	relation_type: SongRelationType,
	description = "",
) {
	return { song: relatedSong, direction, relation_type, description }
}

function rejectSubmission(
	path: string,
	kind: SubmissionValidationError["kind"],
) {
	worker.use(
		http.post(
			path,
			() =>
				HttpResponse.json(
					{ status: "Err", kind, message: "Rejected" },
					{ status: 400 },
				),
			{ once: true },
		),
	)
}

function captureSubmissions(path: string) {
	const requests: unknown[] = []
	worker.use(
		http.post(path, async ({ request }) => {
			requests.push(await request.json())
			return HttpResponse.json({
				status: "Ok",
				data: { correction_id: 18, entity_id: 5 },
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
			references: mockEditorReferences({ artists: [relatedArtist] }),
			baseline_snapshot: basis,
			initial: basis,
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

	it("keeps the original snapshot when retrying an empty proposal", async () => {
		expect.hasAssertions()
		const basis = { title: "Published title" }
		const baselineSnapshot = { ...basis, localized_titles: [] }
		const { router } = await renderSongEditor({
			kind: "New",
			references: mockEditorReferences(),
			baseline_snapshot: baselineSnapshot,
			initial: basis,
		})

		rejectSubmission("*/api/song/5", "EmptyProposal")
		const title = screen.getByDisplayValue(basis.title)
		const submit = screen.getByRole("button", { name: "Submit" })

		await userEvent.click(submit)
		await expect(screen.findByRole("alert")).resolves.toBeVisible()

		const submissions = captureSubmissions("*/api/song/5")
		await userEvent.fill(title, "My title")
		await userEvent.click(submit)
		await waitFor(() =>
			expect(router.history.location.pathname).toBe("/correction/18"),
		)
		expect(submissions).toStrictEqual([
			{
				baseline_snapshot: baselineSnapshot,
				description: "",
				data: {
					title: "My title",
					artists: [],
					credits: [],
					languages: [],
					localized_titles: [],
					links: [],
					relations: [],
				},
			},
		])
	})

	it("shows both changes from the old title and resubmits against the latest published title", async () => {
		expect.hasAssertions()
		const published = { title: "Published title" }
		const requests = captureSubmissions("*/api/song/5/correction/18")
		await renderSongEditor({
			kind: "Outdated",
			references: mockEditorReferences(),
			baseline_snapshot: published,
			submission: { correction_id: 18, submission_id: 5011 },
			initial: published,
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

	it("blocks repeated submissions in flight and allows a corrected retry after validation fails", async () => {
		expect.hasAssertions()
		const requests: unknown[] = []
		const response = Promise.withResolvers<undefined>()
		worker.use(
			http.post("*/api/song/5/correction/18", async ({ request }) => {
				requests.push(await request.json())
				await response.promise
				return HttpResponse.json(
					{
						status: "Err",
						kind: "InvalidInput",
						message: "Rejected",
					},
					{ status: 400 },
				)
			}),
		)

		const { router, submit } = await renderEditedRevision()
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
		expect(within(alert).queryByRole("link")).not.toBeInTheDocument()
		expect(screen.getByDisplayValue("Second source")).toBeVisible()
		const submission = {
			data: { title: "My edits" },
			description: "Second source",
			baseline_snapshot: { title: "Published title" },
			submission_id: 5011,
		}
		expect(requests).toMatchObject([submission])

		const retries = captureSubmissions("*/api/song/5/correction/18")
		await userEvent.fill(screen.getByDisplayValue("My edits"), "Fixed title")
		await userEvent.click(submit)
		await waitFor(() =>
			expect(router.history.location.pathname).toBe("/correction/18"),
		)
		expect(retries).toMatchObject([
			{ ...submission, data: { title: "Fixed title" } },
		])
	})

	it("keeps edits and links to the latest correction when another revision was submitted first", async () => {
		expect.hasAssertions()
		worker.use(
			http.post("*/api/song/5/correction/18", () =>
				HttpResponse.json(
					{
						status: "Err",
						kind: "SubmissionChanged",
						correction_id: 18,
						message: "Rejected",
					},
					{ status: 409 },
				),
			),
		)

		const { submit } = await renderEditedRevision()
		await userEvent.click(submit)

		const alert = await screen.findByRole("alert")
		const link = within(alert).getByRole("link")
		expect(link).toHaveAttribute("href", "/correction/18")
		expect(link).toHaveAttribute("target", "_blank")
		const { x, y, width, height } = link.getBoundingClientRect()
		expect(document.elementFromPoint(x + width / 2, y + height / 2)).toBe(link)
		expect(screen.getByDisplayValue("My edits")).toBeVisible()
		expect(screen.getByDisplayValue("Second source")).toBeVisible()
	})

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
		const edit = mockCorrectionEdit(published)
		const initialData = prepareSongEdit(
			published,
			createEditReferences(edit.references),
		)
		await renderEditor(
			() => (
				<ErrorBoundary fallback={<div data-testid="submission-failed"></div>}>
					<EditSongPage
						type="edit"
						{...createEntityEdit(song.id, edit, initialData)}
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
		const edit = mockCorrectionEdit(basis)
		const initialData = prepareSongEdit(
			basis,
			createEditReferences(edit.references),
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
					{...createEntityEdit(song.id, edit, initialData)}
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

	it("allows a description-only change after the server rejects a duplicate submission", async () => {
		expect.hasAssertions()
		const path = "*/api/song/5/correction/18"
		rejectSubmission(path, "DuplicateSubmission")
		const { submit } = await renderRevision()
		await userEvent.click(submit)
		await expect(screen.findByRole("alert")).resolves.toBeVisible()

		const requests = captureSubmissions(path)
		await userEvent.fill(
			screen.getByDisplayValue("First source"),
			"Second source",
		)
		await userEvent.click(submit)
		await waitFor(() =>
			expect(requests).toMatchObject([
				{
					data: { title: "Proposed title" },
					description: "Second source",
					baseline_snapshot: { title: "Published title" },
					submission_id: 5011,
				},
			]),
		)
	})
})
