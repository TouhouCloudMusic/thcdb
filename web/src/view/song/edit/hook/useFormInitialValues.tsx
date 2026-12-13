import type { DeepPartial } from "@formisch/solid"

import type { NewSong, Song } from "~/hey-api"
import type { EntityFormProps } from "~/view/correction/pendingCorrection"
import { creditedArtists, localizedNames } from "~/view/entity/references"
import type { ReferenceLoader } from "~/view/entity/references"

import type { SongFormInput } from "../schema"

export type SongFormProps = EntityFormProps<Song, SongFormInput["data"]>

export function useSongFormInitialValues(
	input: SongFormProps,
): DeepPartial<SongFormInput> {
	return input.type === "new"
		? {
				type: "Create",
				data: {
					links: [],
				},
			}
		: {
				type: "Update",
				description: input.edit.description,
				data: input.initialData,
			}
}

export async function prepareSongEdit(
	data: NewSong,
	song: Song,
	refs: ReferenceLoader,
) {
	const findArtist = refs.artist([
		...(song.artists ?? []),
		...(song.credits ?? []).map((c) => c.artist),
	])
	const findRole = refs.role((song.credits ?? []).flatMap((c) => c.role ?? []))
	const findSong = refs.song((song.relations ?? []).map((r) => r.song))

	const [artists, languages, localized_titles, credits, relations] =
		await Promise.all([
			creditedArtists(data.artists ?? [], findArtist),
			Promise.all((data.languages ?? []).map(refs.language)),
			localizedNames(data.localized_titles, refs),
			Promise.all(
				(data.credits ?? []).map(async ({ artist_id, role_id }) => ({
					artist: await findArtist(artist_id),
					role: role_id == null ? undefined : await findRole(role_id),
				})),
			),
			Promise.all(
				(data.relations ?? []).map(async (relation) => ({
					description: relation.description,
					direction: relation.direction,
					relation_type: relation.relation_type,
					song: await findSong(relation.related_song_id),
				})),
			),
		])

	return {
		...data,
		artists,
		languages,
		localized_titles,
		credits,
		relations,
		links: data.links ?? [],
	}
}
