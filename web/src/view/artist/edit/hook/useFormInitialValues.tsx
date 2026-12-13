import type { DeepPartial } from "@formisch/solid"

import { DateWithPrecision } from "~/domain/shared"
import type { Artist, NewArtist } from "~/hey-api"
import type { EntityFormProps } from "~/view/correction/pendingCorrection"
import { localizedNames } from "~/view/entity/references"
import type { ReferenceLoader } from "~/view/entity/references"

import type { ArtistFormInput } from "../schema"

export type ArtistFormProps = EntityFormProps<Artist, ArtistFormInput["data"]>

export function useArtistFormInitialValues(
	input: ArtistFormProps,
): DeepPartial<ArtistFormInput> {
	return input.type == "new"
		? {
				type: "Create",
				data: {
					artist_type: "Unknown",
					localized_names: [],
					aliases: [],
					text_aliases: [],
					links: [],
					memberships: [],
				},
			}
		: {
				type: "Update",
				description: input.edit.description,
				data: input.initialData,
			}
}

export async function prepareArtistEdit(
	data: NewArtist,
	artist: Artist,
	refs: ReferenceLoader,
) {
	const findArtist = refs.artist([
		...(artist.aliases ?? []),
		...(artist.memberships ?? []).map((m) => m.artist),
	])
	const findRole = refs.role(
		(artist.memberships ?? []).flatMap((m) => m.roles ?? []),
	)

	const [localized_names, aliases, memberships] = await Promise.all([
		localizedNames(data.localized_names, refs),
		Promise.all((data.aliases ?? []).map(findArtist)),
		Promise.all(
			(data.memberships ?? []).map(async (membership) => ({
				artist: await findArtist(membership.artist_id),
				roles: await Promise.all(membership.roles.map(findRole)),
				tenure: membership.tenure,
			})),
		),
	])

	return {
		...data,
		localized_names,
		aliases,
		memberships,
		text_aliases: data.text_aliases ?? [],
		start_date: DateWithPrecision.toInput(data.start_date),
		end_date: DateWithPrecision.toInput(data.end_date),
		links: data.links ?? [],
	}
}
