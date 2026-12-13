import type { QueryClient } from "@tanstack/solid-query"
import { notFound } from "@tanstack/solid-router"
import { LabelQueryOption } from "@thc/query"
import { Option as O } from "effect"
import * as v from "valibot"

import { vNewLabel } from "~/hey-api/valibot.gen"
import { languageListQueryOptions } from "~/state/language"
import { ensurePendingCorrectionEditable } from "~/view/correction/pendingCorrection"
import { createReferenceLoader } from "~/view/entity/references"
import { StoredLinks } from "~/view/entity/schema"

import { prepareLabelEdit } from "./hook/init"

const LabelEditSchema = v.object({
	...vNewLabel.entries,
	links: v.nullish(StoredLinks),
})

export async function loadLabelEdit(
	client: QueryClient,
	labelId: number,
	correctionId: number | undefined,
) {
	void client.prefetchQuery(languageListQueryOptions())

	const label = await client.ensureQueryData(LabelQueryOption.findById(labelId))
	if (O.isNone(label)) throw notFound()

	return ensurePendingCorrectionEditable(
		client,
		{
			entityType: "Label",
			entity: label.value,
			revisionCorrectionId: correctionId,
		},
		LabelEditSchema,
		(candidate) =>
			prepareLabelEdit(candidate, label.value, createReferenceLoader(client)),
	)
}
