import type { QueryClient } from "@tanstack/solid-query"
import { notFound } from "@tanstack/solid-router"
import { EventQueryOption } from "@thc/query"
import { Option as O } from "effect"
import * as v from "valibot"

import { vNewEvent } from "~/hey-api/valibot.gen"
import { ensurePendingCorrectionEditable } from "~/view/correction/pendingCorrection"
import { StoredLinks } from "~/view/entity/schema"

import { prepareEventEdit } from "./hook/init"

const EventEditSchema = v.object({
	...vNewEvent.entries,
	links: v.nullish(StoredLinks),
})

export async function loadEventEdit(
	client: QueryClient,
	eventId: number,
	correctionId: number | undefined,
) {
	const event = await client.ensureQueryData(EventQueryOption.findById(eventId))
	if (O.isNone(event)) throw notFound()

	return ensurePendingCorrectionEditable(
		client,
		{
			entityType: "Event",
			entity: event.value,
			revisionCorrectionId: correctionId,
		},
		EventEditSchema,
		prepareEventEdit,
	)
}
