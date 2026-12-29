import * as v from "valibot"

import type { DateRange } from "~/hey-api"
import type { nil } from "~/type"

import * as DateWithPrecision from "./date_with_precision"

export const InputSchema = v.object({
	start: v.undefinedable(DateWithPrecision.Schema),
	end: v.undefinedable(DateWithPrecision.Schema),
})

export const Schema = v.pipe(
	InputSchema,
	v.transform((dates) => (dates.start || dates.end ? dates : null)),
)

export function toInput(dates: DateRange | nil) {
	return {
		start: DateWithPrecision.toInput(dates?.start),
		end: DateWithPrecision.toInput(dates?.end),
	}
}
