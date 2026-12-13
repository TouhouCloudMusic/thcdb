import type { QueryClient } from "@tanstack/solid-query"
import { notFound } from "@tanstack/solid-router"
import * as v from "valibot"

import { findReleaseByIdOptions } from "~/hey-api/@tanstack/solid-query.gen"
import { vNewRelease } from "~/hey-api/valibot.gen"
import { languageListQueryOptions } from "~/state/language"
import { ensurePendingCorrectionEditable } from "~/view/correction/pendingCorrection"
import { createReferenceLoader } from "~/view/entity/references"
import { StoredLinks } from "~/view/entity/schema"

import { prepareReleaseEdit } from "./hook/useFormInitialValues"

const ReleaseEditSchema = v.object({
	...vNewRelease.entries,
	links: StoredLinks,
})

export async function loadReleaseEdit(
	client: QueryClient,
	releaseId: number,
	correctionId: number | undefined,
) {
	void client.prefetchQuery(languageListQueryOptions())

	const { data: release } = await client.ensureQueryData(
		findReleaseByIdOptions({ path: { id: releaseId } }),
	)
	if (release === null) throw notFound()

	return ensurePendingCorrectionEditable(
		client,
		{
			entityType: "Release",
			entity: release,
			revisionCorrectionId: correctionId,
		},
		ReleaseEditSchema,
		(candidate) =>
			prepareReleaseEdit(candidate, release, createReferenceLoader(client)),
	)
}
