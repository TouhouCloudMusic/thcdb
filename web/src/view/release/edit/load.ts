import * as v from "valibot"

import { DateRange, DateWithPrecision } from "~/domain/shared"
import type { MergedRelease } from "~/hey-api"
import { vMergedRelease } from "~/hey-api/valibot.gen"
import { defineCorrectionEditor } from "~/view/correction/editor"
import type { CorrectionEdit } from "~/view/correction/model"
import { createEditReferences, creditedArtists } from "~/view/entity/references"
import type { EditReferences } from "~/view/entity/references"

import type { ReleaseFormInput } from "./schema"

function prepareReleaseEdit(data: MergedRelease, references: EditReferences) {
	return {
		title: data.title,
		release_type: data.release_type,
		discs: data.discs ?? [],
		links: data.links ?? [],
		search_terms: data.search_terms ?? undefined,
		release_date: DateWithPrecision.toInput(data.release_date),
		recording_period: DateRange.toInput(data.recording_period),
		localized_titles: (data.localized_titles ?? []).map(
			({ language_id, title }) => ({
				language: references.language(language_id),
				title,
			}),
		),
		artists: creditedArtists(data.artists ?? [], references.artist),
		release_events: (data.release_events ?? []).map(references.event),
		catalog_numbers: (data.catalog_numbers ?? []).map(
			({ catalog_number, label_id }) => ({
				catalog_number,
				label: label_id == null ? undefined : references.label(label_id),
			}),
		),
		credits: (data.credits ?? []).map(({ artist_id, role_id, on }) => ({
			artist: references.artist(artist_id),
			role: references.role(role_id),
			on,
		})),
		tracks: (data.tracks ?? []).map((track) => ({
			id: track.id,
			disc_index: track.disc_index,
			display_title: track.display_title,
			duration: track.duration,
			track_number: track.track_number,
			artists: creditedArtists(track.artists, references.artist),
			song: references.song(track.song_id),
		})),
	} satisfies Partial<ReleaseFormInput["data"]>
}

const ReleaseSnapshot = v.required(vMergedRelease)
const PublishedTrackList = v.pick(ReleaseSnapshot, [
	"discs",
	"tracks",
	"credits",
])

export function publishedTrackList(edit: CorrectionEdit) {
	if (edit.kind !== "Outdated" || edit.merge.entity_type !== "Release") return
	if (!edit.merge.conflicts.some(({ fields }) => fields.includes("tracks")))
		return

	const data = v.parse(PublishedTrackList, edit.baseline_snapshot)
	if (!data.discs.length && !data.tracks.length && !data.credits.length) return

	return prepareReleaseEdit(data, createEditReferences(edit.references))
}

export const createReleaseEditor = defineCorrectionEditor(
	"Release",
	ReleaseSnapshot,
	prepareReleaseEdit,
)
