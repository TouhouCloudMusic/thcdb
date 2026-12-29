import { t } from "@lingui/core/macro"
import * as v from "valibot"

import { DateRange } from "~/domain/shared"
import {
	EntityIdent,
	HttpUrl,
	Location,
	NewCorrection,
} from "~/domain/shared/schema"

const EventDates = v.pipe(
	DateRange.InputSchema,
	v.forward(
		v.check(
			({ start, end }) => !end || start !== undefined,
			() => t`Enter a start date when you specify an end date.`,
		),
		["start"],
	),
	v.forward(
		v.check(
			({ start, end }) => !start || !end || start.value < end.value,
			() => t`The end date must be after the start date.`,
		),
		["end"],
	),
	v.transform(({ start, end }) => (start ? { start, end } : null)),
)

export const NewEvent = v.object({
	name: v.message(EntityIdent, "Name is required and must be non-empty"),
	short_description: v.optional(v.string()),
	description: v.optional(v.string()),
	dates: EventDates,
	alternative_names: v.optional(
		v.array(v.message(EntityIdent, "Name is required and must be non-empty")),
	),
	location: v.nullish(Location),
	links: v.nullish(v.array(HttpUrl)),
})
export type NewEvent = v.InferInput<typeof NewEvent>

export const NewEventCorrection = NewCorrection(NewEvent)
export type NewEventCorrection = v.InferInput<typeof NewEventCorrection>
