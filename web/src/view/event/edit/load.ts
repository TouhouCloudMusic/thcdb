import * as v from "valibot"

import type { NewEventCorrection } from "~/domain/event"
import { DateWithPrecision } from "~/domain/shared"
import type { NewEvent } from "~/hey-api"
import { vNewEvent } from "~/hey-api/valibot.gen"
import { defineCorrectionEditor } from "~/view/correction/editor"
import { StoredLinks } from "~/view/entity/schema"

export function prepareEventEdit(data: NewEvent): NewEventCorrection["data"] {
	return {
		...data,
		short_description: data.short_description ?? undefined,
		description: data.description ?? undefined,
		start_date: DateWithPrecision.toInput(data.start_date),
		end_date: DateWithPrecision.toInput(data.end_date),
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
