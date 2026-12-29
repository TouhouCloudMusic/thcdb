import * as v from "valibot"

import { ArtistCredit, UniqueArtists } from "~/domain/shared/artistCredit"
import type { Reference } from "~/domain/shared/reference"
import { EntityId, NewLocalizedName } from "~/domain/shared/schema"
import {
	vCreditRoleRef,
	vLanguage,
	vSimpleArtist,
	vSongRef,
} from "~/hey-api/valibot.gen"

export const StoredLinks = v.array(v.string())

interface ReferencedEntity {
	id: number
}

export function referenceSchema<Entries extends v.ObjectEntries>(
	entries: Entries,
) {
	const schema = v.object({ ...entries, id: EntityId })
	type Entity = ReferencedEntity & v.InferInput<typeof schema>
	return v.custom<Reference<Entity>>((value) => v.is(schema, value))
}

export const ArtistReference = referenceSchema(vSimpleArtist.entries)
export const CreditRoleReference = referenceSchema(vCreditRoleRef.entries)
export const LanguageReference = referenceSchema(vLanguage.entries)
export const SongReference = referenceSchema(vSongRef.entries)

const selectedArtist = v.pipe(
	v.union([
		v.object({
			kind: v.literal("Unresolved"),
			id: EntityId,
			credit_name: ArtistCredit.entries.credit_name,
			join_phrase: ArtistCredit.entries.join_phrase,
		}),
		v.object({
			...vSimpleArtist.entries,
			id: EntityId,
			kind: v.optional(v.literal("Resolved")),
			credit_name: ArtistCredit.entries.credit_name,
			join_phrase: ArtistCredit.entries.join_phrase,
		}),
	]),
	v.check((entry) => entry.kind !== "Unresolved"),
	v.transform(({ id, credit_name, join_phrase }): ArtistCredit => ({
		artist_id: id,
		credit_name,
		join_phrase,
	})),
)
export const SelectedArtists = v.pipe(v.array(selectedArtist), UniqueArtists)

export const LocalizedName = v.pipe(
	v.object({
		language: v.message(LanguageReference, "Language not selected"),
		name: NewLocalizedName.entries.name,
	}),
	v.transform(({ language, name }) => ({ language_id: language.id, name })),
)
