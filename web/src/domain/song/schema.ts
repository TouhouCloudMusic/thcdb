import * as v from "valibot"

import { ArtistCredits } from "~/domain/shared/artistCredit"
import {
	EntityId,
	EntityIdent,
	HttpUrl,
	NewCorrection,
	NewLocalizedName,
	SearchTerms,
} from "~/domain/shared/schema"
import {
	vSongRelationDirection,
	vSongRelationType,
} from "~/hey-api/valibot.gen"

export const NewSongCredit = v.object({
	artist_id: v.message(EntityId, "Artist not selected"),
	role_id: v.optional(EntityId),
})

export type NewSongCredit = v.InferInput<typeof NewSongCredit>

export const NewSongRelation = v.object({
	related_song_id: v.message(EntityId, "Related song not selected"),
	direction: v.message(
		vSongRelationDirection,
		"Relation direction not selected",
	),
	relation_type: v.message(vSongRelationType, "Relation type not selected"),
	description: v.string(),
})

export type NewSongRelation = v.InferInput<typeof NewSongRelation>

export const UniqueSongRelations = v.check((relations: NewSongRelation[]) => {
	const relationKeys = new Set(
		relations.map(
			(relation) =>
				`${relation.related_song_id}:${relation.direction}:${relation.relation_type}`,
		),
	)
	return relationKeys.size === relations.length
}, "Duplicate relation")

export const NewSong = v.object({
	title: v.message(EntityIdent, "Title is required and must be non-empty"),
	artists: ArtistCredits,
	languages: v.array(v.message(EntityId, "Language not selected")),
	localized_titles: v.array(NewLocalizedName),
	credits: v.array(NewSongCredit),
	relations: v.pipe(v.array(NewSongRelation), UniqueSongRelations),
	search_terms: SearchTerms,
	links: v.nullish(v.array(HttpUrl)),
})
export type NewSong = v.InferInput<typeof NewSong>

export const NewSongCorrection = NewCorrection(NewSong)
export type NewSongCorrection = v.InferInput<typeof NewSongCorrection>
