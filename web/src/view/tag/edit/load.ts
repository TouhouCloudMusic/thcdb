import type { QueryClient } from "@tanstack/solid-query"
import { notFound } from "@tanstack/solid-router"
import { TagQueryOption } from "@thc/query"
import { Option as O } from "effect"

import { vNewTag } from "~/hey-api/valibot.gen"
import { ensurePendingCorrectionEditable } from "~/view/correction/pendingCorrection"
import { createReferenceLoader } from "~/view/entity/references"

import { prepareTagEdit } from "./hook/init"

export async function loadTagEdit(
	client: QueryClient,
	tagId: number,
	correctionId: number | undefined,
) {
	const tag = await client.ensureQueryData(TagQueryOption.findById(tagId))
	if (O.isNone(tag)) throw notFound()

	return ensurePendingCorrectionEditable(
		client,
		{
			entityType: "Tag",
			entity: tag.value,
			revisionCorrectionId: correctionId,
		},
		vNewTag,
		(candidate) =>
			prepareTagEdit(candidate, tag.value, createReferenceLoader(client)),
	)
}
