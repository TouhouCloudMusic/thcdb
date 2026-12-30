import * as v from "valibot"

import type { NewSong } from "~/hey-api"
import { vNewSong } from "~/hey-api/valibot.gen"
import { defineCorrectionEditor } from "~/view/correction/editor"
import { creditedArtists, localizedNames } from "~/view/entity/references"
import type { EditReferences } from "~/view/entity/references"
import { StoredLinks } from "~/view/entity/schema"

import type { SongFormInput } from "./schema"

export function prepareSongEdit(
	data: Partial<NewSong>,
	references: EditReferences,
): Partial<SongFormInput["data"]> {
	return {
		...data,
		search_terms: data.search_terms ?? undefined,
		artists: creditedArtists(data.artists ?? [], references.artist),
		languages: (data.languages ?? []).map(references.language),
		localized_titles: localizedNames(
			data.localized_titles,
			references.language,
		),
		credits: (data.credits ?? []).map(({ artist_id, role_id }) => ({
			artist: references.artist(artist_id),
			role: role_id == null ? undefined : references.role(role_id),
		})),
		relations: (data.relations ?? []).map((relation) => ({
			description: relation.description,
			direction: relation.direction,
			relation_type: relation.relation_type,
			song: references.song(relation.related_song_id),
		})),
		links: data.links ?? [],
	}
}

const SongEditSchema = v.object({
	...vNewSong.entries,
	links: v.nullish(StoredLinks),
})

export const createSongEditor = defineCorrectionEditor(
	"Song",
	SongEditSchema,
	prepareSongEdit,
)
