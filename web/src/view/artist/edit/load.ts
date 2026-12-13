import type { QueryClient } from "@tanstack/solid-query"
import { notFound } from "@tanstack/solid-router"
import { ArtistQueryOption } from "@thc/query"
import { Option as O } from "effect"
import * as v from "valibot"

import { vNewArtist } from "~/hey-api/valibot.gen"
import { languageListQueryOptions } from "~/state/language"
import { ensurePendingCorrectionEditable } from "~/view/correction/pendingCorrection"
import { createReferenceLoader } from "~/view/entity/references"
import { StoredLinks } from "~/view/entity/schema"

import { prepareArtistEdit } from "./hook/useFormInitialValues"

const ArtistEditSchema = v.object({
	...vNewArtist.entries,
	links: v.nullish(StoredLinks),
})

export async function loadArtistEdit(
	client: QueryClient,
	artistId: number,
	correctionId: number | undefined,
) {
	void client.prefetchQuery(languageListQueryOptions())

	const artist = await client.ensureQueryData(
		ArtistQueryOption.findById(artistId),
	)
	if (O.isNone(artist)) throw notFound()

	return ensurePendingCorrectionEditable(
		client,
		{
			entityType: "Artist",
			entity: artist.value,
			revisionCorrectionId: correctionId,
		},
		ArtistEditSchema,
		(candidate) =>
			prepareArtistEdit(candidate, artist.value, createReferenceLoader(client)),
	)
}
