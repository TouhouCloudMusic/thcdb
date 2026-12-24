import * as v from "valibot"

import { DateWithPrecision } from "~/domain/shared"
import type { NewRelease } from "~/hey-api"
import { vNewRelease } from "~/hey-api/valibot.gen"
import { defineCorrectionEditor } from "~/view/correction/editor"
import { creditedArtists } from "~/view/entity/references"
import type { EditReferences } from "~/view/entity/references"
import { StoredLinks } from "~/view/entity/schema"

import type { ReleaseFormInput } from "./schema"

export function prepareReleaseEdit(
	data: NewRelease,
	references: EditReferences,
): ReleaseFormInput["data"] {
	return {
		...data,
		release_date: DateWithPrecision.toInput(data.release_date),
		recording_date_start: DateWithPrecision.toInput(data.recording_date_start),
		recording_date_end: DateWithPrecision.toInput(data.recording_date_end),
		localized_titles: data.localized_titles.map(({ language_id, title }) => ({
			language: references.language(language_id),
			title,
		})),
		artists: creditedArtists(data.artists, references.artist),
		events: data.events.map(references.event),
		catalog_nums: data.catalog_nums.map(({ catalog_number, label_id }) => ({
			catalog_number,
			label: label_id == null ? undefined : references.label(label_id),
		})),
		credits: data.credits.map(({ artist_id, role_id, on }) => ({
			artist: references.artist(artist_id),
			role: references.role(role_id),
			on,
		})),
		tracks: data.tracks.map((track) => ({
			id: track.id,
			disc_index: track.disc_index,
			display_title: track.display_title,
			duration: track.duration,
			track_number: track.track_number,
			artists: creditedArtists(track.artists, references.artist),
			song: references.song(track.song_id),
		})),
	}
}

const ReleaseEditSchema = v.object({
	...vNewRelease.entries,
	links: StoredLinks,
})

export const createReleaseEditor = defineCorrectionEditor(
	"Release",
	ReleaseEditSchema,
	prepareReleaseEdit,
)
