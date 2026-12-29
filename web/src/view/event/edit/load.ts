import * as v from "valibot"

import type { NewEventCorrection } from "~/domain/event"
import { DateRange } from "~/domain/shared"
import type { NewEvent } from "~/hey-api"
import { vNewEvent } from "~/hey-api/valibot.gen"
import { defineCorrectionEditor } from "~/view/correction/editor"
import { StoredLinks } from "~/view/entity/schema"

function prepareEventEdit(
	data: Partial<NewEvent>,
): Partial<NewEventCorrection["data"]> {
	return {
		...data,
		short_description: data.short_description ?? undefined,
		description: data.description ?? undefined,
		dates: DateRange.toInput(data.dates),
		alternative_names: data.alternative_names ?? [],
		location: data.location ?? undefined,
		links: data.links ?? [],
	}
}

const EventEditSchema = v.object({
	...vNewEvent.entries,
	links: v.nullish(StoredLinks),
})

export const createEventEditor = defineCorrectionEditor(
	"Event",
	EventEditSchema,
	prepareEventEdit,
)
