import type { DeepPartial } from "@formisch/solid"

import { DateWithPrecision } from "~/domain/shared"
import type { NewRelease, Release } from "~/hey-api"
import type { EntityFormProps } from "~/view/correction/pendingCorrection"
import { creditedArtists } from "~/view/entity/references"
import type { ReferenceLoader } from "~/view/entity/references"

import type { ReleaseFormInput } from "../schema"

export type ReleaseFormProps = EntityFormProps<
	Release,
	ReleaseFormInput["data"]
>

export function useReleaseFormInitialValues(
	input: ReleaseFormProps,
): DeepPartial<ReleaseFormInput> {
	return input.type === "new"
		? {
				type: "Create",
				data: {
					discs: [{ name: "" }],
				},
			}
		: {
				type: "Update",
				description: input.edit.description,
				data: input.initialData,
			}
}

export async function prepareReleaseEdit(
	data: NewRelease,
	release: Release,
	refs: ReferenceLoader,
) {
	const findArtist = refs.artist([
		...(release.artists ?? []),
		...(release.credits ?? []).map((c) => c.artist),
		...(release.tracks ?? []).flatMap((t) => t.artists ?? []),
	])
	const findRole = refs.role((release.credits ?? []).map((c) => c.role))
	const findLabel = refs.label(
		(release.catalog_nums ?? []).flatMap((c) => c.label ?? []),
	)
	const findSong = refs.song((release.tracks ?? []).map((t) => t.song))

	const [localized_titles, artists, events, catalog_nums, credits, tracks] =
		await Promise.all([
			Promise.all(
				data.localized_titles.map(async ({ language_id, title }) => ({
					language: await refs.language(language_id),
					title,
				})),
			),
			creditedArtists(data.artists, findArtist),
			Promise.all(data.events.map(refs.event(release.events ?? []))),
			Promise.all(
				data.catalog_nums.map(async ({ catalog_number, label_id }) => ({
					catalog_number,
					label: label_id == null ? undefined : await findLabel(label_id),
				})),
			),
			Promise.all(
				data.credits.map(async ({ artist_id, role_id, on }) => ({
					artist: await findArtist(artist_id),
					role: await findRole(role_id),
					on,
				})),
			),
			Promise.all(
				data.tracks.map(async (track) => ({
					id: track.id,
					disc_index: track.disc_index,
					display_title: track.display_title,
					duration: track.duration,
					track_number: track.track_number,
					artists: await creditedArtists(track.artists, findArtist),
					song: await findSong(track.song_id),
				})),
			),
		])

	return {
		...data,
		release_date: DateWithPrecision.toInput(data.release_date),
		recording_date_start: DateWithPrecision.toInput(data.recording_date_start),
		recording_date_end: DateWithPrecision.toInput(data.recording_date_end),
		localized_titles,
		artists,
		events,
		catalog_nums,
		credits,
		tracks,
	}
}
