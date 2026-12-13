import type { DeepPartial } from "@formisch/solid"

import type { NewEventCorrection } from "~/domain/event"
import { DateWithPrecision } from "~/domain/shared"
import type { Event, NewEvent } from "~/hey-api"
import type { EntityFormProps } from "~/view/correction/pendingCorrection"

export type EventWithLocation = Event & {
	location?: {
		city?: string | null
		country?: string | null
		province?: string | null
	} | null
}

export type EventFormProps = EntityFormProps<
	EventWithLocation,
	NewEventCorrection["data"]
>

export function toEventFormInitValue(
	input: EventFormProps,
): DeepPartial<NewEventCorrection> {
	if (input.type === "new") {
		return {
			type: "Create",
			data: {
				alternative_names: [],
				links: [],
			},
		}
	}

	return {
		type: "Update",
		description: input.edit.description,
		data: input.initialData,
	}
}

export function prepareEventEdit(data: NewEvent) {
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
