import type { QueryClient } from "@tanstack/solid-query"
import { notFound } from "@tanstack/solid-router"
import { SongQueryOption } from "@thc/query"
import * as v from "valibot"

import { vNewSong } from "~/hey-api/valibot.gen"
import { languageListQueryOptions } from "~/state/language"
import { ensurePendingCorrectionEditable } from "~/view/correction/pendingCorrection"
import { createReferenceLoader } from "~/view/entity/references"
import { StoredLinks } from "~/view/entity/schema"

import { prepareSongEdit } from "./hook/useFormInitialValues"

const SongEditSchema = v.object({
	...vNewSong.entries,
	links: v.nullish(StoredLinks),
})

export async function loadSongEdit(
	client: QueryClient,
	songId: number,
	correctionId: number | undefined,
) {
	void client.prefetchQuery(languageListQueryOptions())

	const song = await client.ensureQueryData(SongQueryOption.findById(songId))
	if (song === null) throw notFound()

	return ensurePendingCorrectionEditable(
		client,
		{
			entityType: "Song",
			entity: song,
			revisionCorrectionId: correctionId,
		},
		SongEditSchema,
		(candidate) =>
			prepareSongEdit(candidate, song, createReferenceLoader(client)),
	)
}
