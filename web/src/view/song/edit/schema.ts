import * as v from "valibot"

import { NewCorrection } from "~/domain/shared/schema"
import { NewSong, NewSongRelation, UniqueSongRelations } from "~/domain/song"
import { SONG_RELATION_DIRECTIONS } from "~/domain/song/constants"
import {
	ArtistReference,
	CreditRoleReference,
	LanguageReference,
	SelectedArtists,
	LocalizedName,
	SongReference,
} from "~/view/entity/schema"

const SongCredit = v.pipe(
	v.object({
		artist: v.message(ArtistReference, "Artist not selected"),
		role: v.optional(CreditRoleReference),
	}),
	v.transform((credit) => ({
		artist_id: credit.artist.id,
		role_id: credit.role?.id,
	})),
)

const SongRelation = v.pipe(
	v.object({
		song: v.message(SongReference, "Related song not selected"),
		direction: NewSongRelation.entries.direction,
		relation_type: NewSongRelation.entries.relation_type,
		description: NewSongRelation.entries.description,
	}),
	v.transform((relation) => ({
		related_song_id: relation.song.id,
		direction: relation.direction,
		relation_type: relation.relation_type,
		description: relation.description,
	})),
)

const SelectedLanguage = v.message(
	v.pipe(
		v.undefinedable(LanguageReference),
		v.guard((language) => language !== undefined),
	),
	"Language not selected",
)

const SongFields = v.object({
	...NewSong.entries,
	artists: SelectedArtists,
	languages: v.array(SelectedLanguage),
	localized_titles: v.array(LocalizedName),
	credits: v.array(SongCredit),
	relations: v.pipe(
		v.array(SongRelation),
		UniqueSongRelations,
		v.transform((relations) =>
			SONG_RELATION_DIRECTIONS.flatMap((direction) =>
				relations.filter((relation) => relation.direction === direction),
			),
		),
	),
})

export const SongFormSchema = NewCorrection(
	v.pipe(
		SongFields,
		v.transform(({ languages, ...data }) => ({
			...data,
			languages: languages.map((language) => language.id),
		})),
	),
)

export type SongFormInput = v.InferInput<typeof SongFormSchema>
