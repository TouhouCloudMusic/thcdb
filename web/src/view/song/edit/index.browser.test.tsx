import { screen, waitFor, within } from "@solidjs/testing-library"
import { http, HttpResponse } from "msw/http"
import { ErrorBoundary } from "solid-js"
import { ValiError } from "valibot"
import { assert, describe, expect, it } from "vitest"
import { userEvent } from "vitest/browser"

import type {
	CorrectionEditData,
	SongRef,
	SongRelationDirection,
	SongRelationType,
	SubmissionValidationError,
} from "~/hey-api"
import { getCorrectionQueryKey } from "~/hey-api/@tanstack/solid-query.gen"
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
	foundReference,
	mockBaselineEdit,
	mockCorrectionEdit,
	mockEditorReferences,
} from "~/view/entity/test/editor"
import { EditSongPage } from "~/view/song/edit"

import { createSongEditor, prepareSongEdit } from "./load"

const language = { id: 1, code: "ja", name: "Japanese" }
const relatedArtist = foundReference(createMockNamedReference(2))
const song = createMockSong(5)
const publishedSong = {
	title: "Published title",
	search_terms: ["Other title"],
}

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
	kind: Exclude<SubmissionValidationError["kind"], "InvalidReferences">,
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

function publishedChanged(edit: CorrectionEditData) {
	return HttpResponse.json(
		{
			status: "Err",
			kind: "PublishedChanged",
			correction_id: 18,
			edit,
			message: "Changed",
		},
		{ status: 409 },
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

async function renderSongConflicts() {
	const published = {
		title: "Published title",
		search_terms: ["Published alias"],
	}
	const languages = { path: "languages", before: [], after: [language.id] }
	const title = {
		path: "title",
		before: "Old title",
		after: "Proposed title",
	}
	const terms = {
		path: "search_terms",
		before: ["Old alias"],
		after: ["Proposed alias"],
	}
	await renderSongEditor({
		kind: "Outdated",
		references: mockEditorReferences({
			languages: [foundReference(language)],
		}),
		baseline_snapshot: published,
		submission: { correction_id: 18, submission_id: 5011 },
		merge: {
			entity_type: "Song",
			merged: { languages: [language.id], artists: [] },
			conflicts: [{ fields: ["title"] }, { fields: ["search_terms"] }],
		},
		description: "First source",
		changes: [languages],
		proposed_changes: [title, languages, terms],
		upstream_changes: [
			{ ...title, after: published.title },
			{ ...terms, after: published.search_terms },
		],
	})

	return { published, languages }
}

async function markResolved(field: string) {
	await userEvent.click(
		screen.getByRole("checkbox", { name: `Mark as resolved: ${field}` }),
	)
}

describe("song editor", () => {
	it("keeps the credit name and join phrase when replacing an invalid artist", async () => {
		expect.hasAssertions()
		const requests = captureSubmissions("*/api/song/5")
		const replacement = createMockNamedReference(7)
		const credit = {
			artist_id: 17,
			credit_name: "Spring",
			join_phrase: " feat. ",
		}
		await renderSongEditor({
			kind: "New",
			references: mockEditorReferences({
				artists: [{ kind: "Unresolved", id: 17 }],
			}),
			initial: { title: "Song", artists: [credit] },
			baseline_snapshot: {},
		})
		worker.use(
			http.get("*/api/artist", () =>
				HttpResponse.json({
					status: "Ok",
					data: [{ ...replacement, artist_type: "Solo" }],
				}),
			),
		)
		await userEvent.click(screen.getByRole("button", { name: "Replace" }))
		const dialog = within(
			await screen.findByRole("dialog", { name: "Search Artist" }),
		)
		await userEvent.fill(
			dialog.getByPlaceholderText("Search..."),
			replacement.name,
		)
		await userEvent.click(
			await dialog.findByRole("button", { name: replacement.name }),
		)
		await userEvent.click(await screen.findByRole("button", { name: "Submit" }))
		await waitFor(() =>
			expect(requests).toMatchObject([
				{ data: { artists: [{ ...credit, artist_id: replacement.id }] } },
			]),
		)
	})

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

	it("submits an empty list after removing the last search term", async () => {
		expect.hasAssertions()
		const requests = captureSubmissions("*/api/song/5")
		await renderSongEditor({
			...mockBaselineEdit(publishedSong),
			initial: publishedSong,
		})
		expect(screen.getByRole("textbox", { name: "Search term" })).toHaveValue(
			"Other title",
		)
		await userEvent.click(
			screen.getByRole("button", { name: "Remove search term" }),
		)
		await userEvent.click(screen.getByRole("button", { name: "Submit" }))
		await waitFor(() =>
			expect(requests).toMatchObject([{ data: { search_terms: [] } }]),
		)
	})

	it("keeps search terms cleared on resubmission and reloads the revised changes", async () => {
		expect.hasAssertions()
		const requests = captureSubmissions("*/api/song/5/correction/18")
		const { router, queryClient } = await renderSongEditor({
			kind: "Edit",
			references: mockEditorReferences(),
			baseline_snapshot: publishedSong,
			submission: { correction_id: 18, submission_id: 5011 },
			initial: { title: publishedSong.title, search_terms: [] },
			description: "First source",
		})
		const queryKey = getCorrectionQueryKey({ path: { id: 18 } })
		queryClient.setQueryData(queryKey, "old")

		await userEvent.fill(
			screen.getByDisplayValue(publishedSong.title),
			"Revised title",
		)
		await userEvent.click(screen.getByRole("button", { name: "Submit" }))
		await waitFor(() =>
			expect(router.history.location.pathname).toBe("/correction/18"),
		)
		expect(requests).toMatchObject([
			{
				baseline_snapshot: publishedSong,
				submission_id: 5011,
				data: { title: "Revised title", search_terms: [] },
			},
		])
		const detail = await queryClient.ensureQueryData({
			queryKey,
			queryFn: () => "revised",
		})
		expect(detail).toBe("revised")
	})

	it("requires each invalid language selection to be replaced and preserves the localized title", async () => {
		expect.hasAssertions()
		const requests = captureSubmissions("*/api/song/5")
		await renderSongEditor({
			kind: "New",
			references: mockEditorReferences({
				languages: [{ kind: "Unresolved", id: 42 }],
				roles: [{ kind: "Unresolved", id: language.id }],
			}),
			baseline_snapshot: {},
			initial: {
				title: "Spring",
				languages: [42],
				localized_titles: [{ language_id: 42, name: "春" }],
			},
		})
		const submit = screen.getByRole("button", { name: "Submit" })
		const [first, second] = screen.getAllByRole("combobox", {
			name: "[Invalid language reference#42]",
		})
		assert(first && second)
		first.focus()
		await userEvent.keyboard("{Enter}")
		expect(first).toHaveAccessibleName("[Invalid language reference#42]")
		await userEvent.keyboard("{ArrowDown}{Enter}")
		await waitFor(() => expect(first).toHaveValue(language.name))
		expect(submit).toBeDisabled()
		await userEvent.fill(second, language.name)
		await userEvent.click(
			await screen.findByRole("option", { name: language.name }),
		)
		await userEvent.click(submit)
		await waitFor(() =>
			expect(requests).toMatchObject([
				{
					data: {
						languages: [language.id],
						localized_titles: [{ language_id: language.id, name: "春" }],
					},
				},
			]),
		)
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

	it("rejects artist conflict fields in a song merge", async () => {
		expect.hasAssertions()
		worker.use(
			http.get("*/api/correction/edit/song/5", () =>
				HttpResponse.json({
					status: "Ok",
					data: {
						kind: "Outdated",
						references: mockEditorReferences(),
						baseline_snapshot: { title: "Published title" },
						submission: { correction_id: 18, submission_id: 5011 },
						description: "First source",
						changes: [],
						proposed_changes: [],
						upstream_changes: [],
						merge: {
							entity_type: "Song",
							merged: { title: "Published title" },
							conflicts: [{ fields: ["artist_type"] }],
						},
					},
				}),
			),
		)
		const editor = createSongEditor(song.id, 18)
		await expect(
			editor.load(new AbortController().signal),
		).rejects.toBeInstanceOf(ValiError)
	})

	it("only compares the two versions of the selected conflict with the original", async () => {
		expect.hasAssertions()
		await renderSongConflicts()
		expect(screen.getByRole("button", { name: "Preview" })).toBeDisabled()
		const compareTitle = screen.getByText("Compare changes to Title")
		await userEvent.click(compareTitle)
		assert(compareTitle.parentElement)
		const comparison = within(compareTitle.parentElement)
		expect(comparison.getByText('"Proposed title"')).toBeVisible()
		expect(comparison.getByText('"Published title"')).toBeVisible()
		expect(comparison.getAllByText('"Old title"')).toHaveLength(2)
		expect(comparison.getAllByRole("listitem")).toHaveLength(2)
	})

	it("keeps the resolution and description when editing all fields", async () => {
		expect.hasAssertions()
		await renderSongConflicts()
		const editAll = screen.getByRole("button", { name: "Edit all fields" })
		expect(
			screen.queryByText("Languages", { selector: "label" }),
		).not.toBeInTheDocument()
		await userEvent.fill(screen.getByPlaceholderText("Title"), "Manual title")
		await userEvent.fill(screen.getByDisplayValue("First source"), "New source")
		await markResolved("Title")
		expect(editAll).toBeDisabled()
		await markResolved("Search terms")
		await userEvent.click(editAll)
		expect(screen.getByText("Languages", { selector: "label" })).toBeVisible()
		expect(screen.getByDisplayValue("Manual title")).toBeVisible()
		expect(screen.getByDisplayValue("New source")).toBeVisible()
	})

	it("requires every conflict to be resolved in the form and submits only the previewed draft", async () => {
		expect.hasAssertions()
		const { published, languages } = await renderSongConflicts()
		const requests = captureSubmissions("*/api/song/5/correction/18")
		const previews: unknown[] = []
		worker.use(
			http.post("*/api/correction/edit/song/5/preview", async ({ request }) => {
				previews.push(await request.json())
				return HttpResponse.json({
					status: "Ok",
					data: [
						{ path: "title", before: published.title, after: "Final title" },
						languages,
						{ path: "search_terms", before: published.search_terms, after: [] },
					],
				})
			}),
		)
		const preview = screen.getByRole("button", { name: "Preview" })
		const titleInput = screen.getByPlaceholderText("Title")
		expect(titleInput).toHaveValue("")
		await userEvent.fill(titleInput, "Final title")
		await markResolved("Title")
		expect(preview).toBeDisabled()
		await userEvent.click(titleInput)
		await userEvent.keyboard("{Enter}")
		await markResolved("Search terms")
		await userEvent.click(preview)
		const dialog = within(await screen.findByRole("dialog"))
		expect(dialog.getByText('"Final title"')).toBeVisible()
		const submission = {
			data: {
				title: "Final title",
				artists: [],
				credits: [],
				languages: [language.id],
				localized_titles: [],
				search_terms: [],
				links: [],
				relations: [],
			},
			description: "First source",
			baseline_snapshot: published,
			submission_id: 5011,
		}
		expect({ previews, requests }).toStrictEqual({
			previews: [{ ...submission, correction_id: 18 }],
			requests: [],
		})
		await userEvent.click(
			dialog.getByRole("button", { name: "Confirm and submit" }),
		)
		await waitFor(() => expect(requests).toStrictEqual([submission]))
	})

	it("reveals an invalid merged link on preview and resets to the conflict step", async () => {
		expect.hasAssertions()
		await renderSongEditor({
			kind: "Outdated",
			references: mockEditorReferences(),
			baseline_snapshot: { title: "Published title" },
			submission: { correction_id: 18, submission_id: 5011 },
			merge: {
				entity_type: "Song",
				merged: { links: ["invalid"] },
				conflicts: [{ fields: ["title"] }],
			},
			description: "First source",
			changes: [],
			proposed_changes: [],
			upstream_changes: [],
		})
		const title = screen.getByPlaceholderText("Title")
		const resolution = screen.getByRole("checkbox", {
			name: "Mark as resolved: Title",
		})
		const source = screen.getByDisplayValue("First source")
		expect(screen.queryByDisplayValue("invalid")).not.toBeInTheDocument()
		await userEvent.fill(title, "Final title")
		await userEvent.fill(source, "New source")
		await userEvent.click(resolution)
		await userEvent.click(screen.getByRole("button", { name: "Preview" }))
		const link = await screen.findByDisplayValue("invalid")
		await waitFor(() => expect(link).toHaveFocus())
		await userEvent.fill(link, "https://example.com/current")
		expect(link).toBeVisible()
		const form = title.closest("form")
		assert(form)
		form.reset()
		expect(resolution).not.toBeChecked()
		expect(
			screen.getByRole("button", { name: "Edit all fields" }),
		).toBeDisabled()
	})

	it("keeps manual edits and advances the baseline when preview encounters a second conflict", async () => {
		expect.hasAssertions()
		const updatePath = "*/api/song/5/correction/18"
		const previewPath = "*/api/correction/edit/song/5/preview"
		const requests = captureSubmissions(updatePath)
		const currentLink = "https://example.com/new"
		const editedLink = "https://example.com/mine"
		const artists = [{ artist_id: relatedArtist.id }]
		const current = {
			artists,
			title: "New title",
			links: [currentLink],
		}
		const latest = { ...current, links: ["https://example.com/latest"] }
		const title = {
			path: "title",
			before: "Published title",
			after: "My edits",
		}
		const draft = {
			kind: "Outdated",
			references: mockEditorReferences({ artists: [relatedArtist] }),
			baseline_snapshot: current,
			submission: { correction_id: 18, submission_id: 5011 },
			merge: {
				entity_type: "Song",
				merged: { links: current.links, artists },
				conflicts: [{ fields: ["title"] }],
			},
			description: "Second source",
			changes: [],
			proposed_changes: [title],
			upstream_changes: [
				{ ...title, after: current.title },
				{ path: "links", before: [], after: current.links },
			],
		} satisfies CorrectionEditData
		const resolved = {
			path: "title",
			before: current.title,
			after: "Manual title",
		}
		const links = {
			path: "links",
			before: current.links,
			after: [editedLink],
		}
		const previews: unknown[] = []
		worker.use(
			http.post(updatePath, () => publishedChanged(draft), { once: true }),
			http.post(
				previewPath,
				async ({ request }) => {
					previews.push(await request.json())
					return publishedChanged({
						...draft,
						references: mockEditorReferences({
							artists: [{ kind: "Unresolved", id: relatedArtist.id }],
						}),
						baseline_snapshot: latest,
						merge: {
							entity_type: "Song",
							merged: { title: resolved.after, artists },
							conflicts: [{ fields: ["links"] }],
						},
						changes: [resolved],
						proposed_changes: [resolved, links],
						upstream_changes: [{ ...links, after: latest.links }],
					})
				},
				{ once: true },
			),
		)

		const { submit } = await renderEditedRevision()
		await userEvent.click(submit)
		const resolveTitle = await screen.findByRole("checkbox", {
			name: "Mark as resolved: Title",
		})
		await userEvent.fill(screen.getByPlaceholderText("Title"), resolved.after)
		await userEvent.click(resolveTitle)
		await userEvent.click(
			screen.getByRole("button", { name: "Edit all fields" }),
		)
		await userEvent.fill(screen.getByDisplayValue(currentLink), editedLink)
		await userEvent.click(screen.getByRole("button", { name: "Preview" }))

		const resolveLinks = await screen.findByRole("checkbox", {
			name: "Mark as resolved: Links",
		})
		const preview = screen.getByRole("button", { name: "Preview" })
		expect(resolveLinks).not.toBeChecked()
		await userEvent.click(resolveLinks)
		expect(preview).toBeDisabled()
		expect(screen.getByText("[Invalid artist reference#2]")).toBeVisible()
		await userEvent.click(screen.getByRole("button", { name: "Remove artist" }))
		worker.use(
			http.post(previewPath, async ({ request }) => {
				previews.push(await request.json())
				return HttpResponse.json({
					status: "Ok",
					data: [resolved, { path: "links", before: latest.links, after: [] }],
				})
			}),
		)
		await userEvent.click(preview)
		const confirm = await screen.findByRole("button", {
			name: "Confirm and submit",
		})
		const submission = {
			submission_id: 5011,
			baseline_snapshot: latest,
			description: "Second source",
			data: { title: resolved.after, links: [], artists: [] },
		}
		expect({ previews, requests }).toMatchObject({
			previews: [
				{
					baseline_snapshot: current,
					data: { title: resolved.after, links: links.after, artists },
					description: "Second source",
				},
				submission,
			],
			requests: [],
		})
		await userEvent.click(confirm)
		await waitFor(() => expect(requests).toMatchObject([submission]))
	})

	it("allows editing after an empty merge and prevents confirming a preview with no changes", async () => {
		expect.hasAssertions()
		const published = { title: "Same title" }
		const change = {
			path: "title",
			before: "Old title",
			after: published.title,
		}
		worker.use(
			http.post("*/api/correction/edit/song/5/preview", () =>
				HttpResponse.json({ status: "Ok", data: [] }),
			),
		)
		await renderSongEditor({
			kind: "Outdated",
			references: mockEditorReferences(),
			baseline_snapshot: published,
			submission: { correction_id: 18, submission_id: 5011 },
			merge: { entity_type: "Song", merged: published, conflicts: [] },
			description: "First source",
			changes: [],
			proposed_changes: [change],
			upstream_changes: [change],
		})
		expect(screen.getByText("No changes detected.")).toBeVisible()
		await userEvent.click(
			screen.getByText("Compare both versions with the original"),
		)
		expect(screen.getAllByText('"Same title"')).toHaveLength(2)
		const preview = screen.getByRole("button", { name: "Preview" })
		await userEvent.click(preview)
		const dialog = within(await screen.findByRole("dialog"))
		expect(
			dialog.queryByRole("button", { name: "Confirm and submit" }),
		).not.toBeInTheDocument()
		await userEvent.click(
			dialog.getByRole("button", { name: "Continue editing" }),
		)
		await waitFor(() => expect(preview).toHaveFocus())
		await userEvent.fill(screen.getByDisplayValue("Same title"), "A new title")
		expect(screen.getByDisplayValue("A new title")).toBeVisible()
	})

	it("keeps the edited draft available for retry when preview fails", async () => {
		expect.hasAssertions()
		const published = { title: "Published title" }
		const previewPath = "*/api/correction/edit/song/5/preview"
		worker.use(
			http.post(previewPath, () =>
				HttpResponse.json(
					{ status: "Err", message: "Request failed" },
					{ status: 500 },
				),
			),
		)
		await renderSongEditor({
			kind: "Outdated",
			references: mockEditorReferences(),
			baseline_snapshot: published,
			submission: { correction_id: 18, submission_id: 5011 },
			merge: { entity_type: "Song", merged: published, conflicts: [] },
			description: "First source",
			changes: [],
			proposed_changes: [],
			upstream_changes: [],
		})
		const preview = screen.getByRole("button", { name: "Preview" })
		await userEvent.fill(screen.getByDisplayValue(published.title), "My edits")
		await userEvent.click(preview)
		await expect(screen.findByRole("alert")).resolves.toBeVisible()
		expect(screen.getByDisplayValue("My edits")).toBeVisible()

		worker.use(
			http.post(previewPath, () =>
				HttpResponse.json({
					status: "Ok",
					data: [{ path: "title", before: published.title, after: "My edits" }],
				}),
			),
		)
		await userEvent.click(preview)
		const dialog = within(await screen.findByRole("dialog"))
		expect(dialog.getByText('"My edits"')).toBeVisible()
	})

	it("keeps the draft when confirmation rejects an artist and requires a new preview after removal", async () => {
		expect.hasAssertions()
		const updatePath = "*/api/song/5/correction/18"
		const requests = captureSubmissions(updatePath)
		const previews: unknown[] = []
		const published = { title: "Published title" }
		const submission = { correction_id: 18, submission_id: 5011 }
		const artists = [{ artist_id: relatedArtist.id }]
		worker.use(
			http.post("*/api/correction/edit/song/5/preview", async ({ request }) => {
				previews.push(await request.json())
				return HttpResponse.json({
					status: "Ok",
					data: [{ path: "title", before: published.title, after: "My edits" }],
				})
			}),
			http.post(
				updatePath,
				() =>
					HttpResponse.json(
						{
							status: "Err",
							kind: "InvalidReferences",
							references: mockEditorReferences({
								artists: [{ kind: "Unresolved", id: relatedArtist.id }],
							}),
						},
						{ status: 400 },
					),
				{ once: true },
			),
		)
		await renderSongEditor({
			kind: "Outdated",
			references: mockEditorReferences({ artists: [relatedArtist] }),
			baseline_snapshot: published,
			submission,
			merge: {
				entity_type: "Song",
				merged: { ...published, artists },
				conflicts: [],
			},
			description: "First source",
			changes: [],
			proposed_changes: [],
			upstream_changes: [],
		})

		const preview = screen.getByRole("button", { name: "Preview" })
		await userEvent.fill(screen.getByDisplayValue(published.title), "My edits")
		await userEvent.fill(screen.getByDisplayValue("First source"), "New source")
		await userEvent.click(preview)
		await userEvent.click(
			await screen.findByRole("button", { name: "Confirm and submit" }),
		)
		await expect(
			screen.findByText("[Invalid artist reference#2]"),
		).resolves.toBeVisible()
		expect(preview).toBeDisabled()
		await userEvent.click(screen.getByDisplayValue("My edits"))
		await userEvent.keyboard("{Enter}")

		await userEvent.click(screen.getByRole("button", { name: "Remove artist" }))
		await userEvent.click(preview)
		const confirm = await screen.findByRole("button", {
			name: "Confirm and submit",
		})
		const repaired = {
			submission_id: submission.submission_id,
			baseline_snapshot: published,
			description: "New source",
			data: { title: "My edits", artists: [] },
		}
		expect(previews).toMatchObject([
			{ data: { artists } },
			{ ...repaired, correction_id: submission.correction_id },
		])
		expect(requests).toHaveLength(0)
		await userEvent.click(confirm)
		await waitFor(() => expect(requests).toMatchObject([repaired]))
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
			expect(
				screen.getByDisplayValue("My edits").closest("form"),
			).toHaveAttribute("inert")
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
