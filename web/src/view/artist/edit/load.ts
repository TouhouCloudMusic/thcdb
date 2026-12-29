import * as v from "valibot"

import { DateRange } from "~/domain/shared"
import type { NewArtist } from "~/hey-api"
import { vNewArtist } from "~/hey-api/valibot.gen"
import { defineCorrectionEditor } from "~/view/correction/editor"
import { localizedNames } from "~/view/entity/references"
import type { EditReferences } from "~/view/entity/references"
import { StoredLinks } from "~/view/entity/schema"

import type { ArtistFormInput } from "./schema"

export function prepareArtistEdit(
	data: Partial<NewArtist>,
	references: EditReferences,
): Partial<ArtistFormInput["data"]> {
	return {
		...data,
		localized_names: localizedNames(data.localized_names, references.language),
		aliases: (data.aliases ?? []).map(references.artist),
		memberships: (data.memberships ?? []).map((membership) => ({
			artist: references.artist(membership.artist_id),
			roles: membership.roles.map(references.role),
			tenure: membership.tenure,
		})),
		text_aliases: data.text_aliases ?? [],
		dates: DateRange.toInput(data.dates),
		links: data.links ?? [],
	}
}

const ArtistEditSchema = v.object({
	...vNewArtist.entries,
	links: v.nullish(StoredLinks),
})

export const createArtistEditor = defineCorrectionEditor(
	"Artist",
	ArtistEditSchema,
	prepareArtistEdit,
)
