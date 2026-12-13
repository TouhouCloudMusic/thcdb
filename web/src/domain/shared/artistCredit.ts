import * as v from "valibot"

import { vArtistCredit } from "~/hey-api/valibot.gen"

import { EntityId, NonBlankString } from "./schema"

export const ArtistCredit = v.object({
	...vArtistCredit.entries,
	artist_id: EntityId,
	credit_name: v.nullish(NonBlankString),
})
export type ArtistCredit = v.InferInput<typeof ArtistCredit>

export const UniqueArtists = v.check(
	(credits: ArtistCredit[]) =>
		new Set(credits.map(({ artist_id }) => artist_id)).size === credits.length,
	"Duplicate artist",
)

export const ArtistCredits = v.pipe(v.array(ArtistCredit), UniqueArtists)
